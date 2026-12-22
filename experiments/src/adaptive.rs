//! Selection over the Phase 2 codecs. A partition keeps independently indexed archives.
use crate::{
    codec::{Archive, LEVEL, Method},
    dataset::{self, COUNT, Collection, Result, WIDTH},
    shuffle, timed,
};
use std::path::Path;

pub(super) const CANDIDATES: [Method; 5] = [
    Method::Independent,
    Method::IndependentZstd,
    Method::Collective,
    Method::Delta,
    Method::Deduplicated,
];

// Sample 16 contiguous rows to retain horizontal and vertical codec context.
pub(super) fn predict(images: &[Vec<u8>]) -> Result<Method> {
    if images
        .iter()
        .enumerate()
        .any(|(i, p)| images[..i].contains(p))
    {
        return Ok(Method::Deduplicated);
    }
    let row = WIDTH as usize * 3;
    let samples: Vec<_> = images
        .iter()
        .map(|image| &image[120 * row..136 * row])
        .collect();
    sample_rule(&samples)
}

pub(super) fn sample_rule(samples: &[&[u8]]) -> Result<Method> {
    let base = samples[0];
    let cost = |data: &[u8]| -> Result<usize> { Ok(zstd::bulk::compress(data, LEVEL)?.len()) };
    let mut separate = cost(base)?;
    let mut delta = separate;
    let mut absolute = 0usize;
    for image in &samples[1..] {
        separate += cost(image)?;
        let residual: Vec<_> = base
            .iter()
            .zip(*image)
            .map(|(&a, &b)| {
                absolute += a.abs_diff(b) as usize;
                a ^ b
            })
            .collect();
        delta += cost(&residual)?;
    }
    let joint = cost(&samples.concat())?;
    if joint * 10 < separate * 9 && joint <= delta {
        return Ok(Method::Collective);
    }
    if absolute < 35 * base.len() * (samples.len() - 1) && delta * 10 < separate * 9 {
        return Ok(Method::Delta);
    }
    // Predict whether PNG's spatial filtering will pay off via horizontal residuals.
    let differences: Vec<_> = samples
        .iter()
        .flat_map(|s| {
            s.iter()
                .skip(3)
                .zip(s.iter())
                .map(|(a, b)| a.wrapping_sub(*b))
        })
        .collect();
    if separate > samples.len() * 1024 && cost(&differences)? * 10 < separate * 9 {
        return Ok(Method::Independent);
    }
    Ok(Method::IndependentZstd)
}

struct Plan {
    groups: Vec<Archive>,
    // The leading byte identifies a partition and its width. End offsets are
    // relative to the payload area. A bare archive already identifies its codec.
    directory: Vec<u8>,
    choices: Vec<&'static str>,
    candidates: Vec<String>,
}

impl Plan {
    fn encode(data: &Collection, selector: &str, width: usize) -> Result<Self> {
        if !matches!(width, 2 | 4 | 8) {
            return Err("invalid partition".into());
        }
        let mut plan = Self {
            groups: Vec::new(),
            directory: Vec::new(),
            choices: Vec::new(),
            candidates: Vec::new(),
        };
        if width < COUNT {
            plan.directory.push(128 + width as u8);
        }
        let mut end = 0u32;
        for (images, sources) in data.pixels.chunks(width).zip(data.sources.chunks(width)) {
            let methods = match selector {
                "oracle" => CANDIDATES.to_vec(),
                "heuristic" => vec![predict(images)?],
                "png" => vec![Method::Independent],
                "zstd" => vec![Method::IndependentZstd],
                _ => return Err("unknown selector".into()),
            };
            let mut best: Option<(Method, Archive)> = None;
            let mut costs = Vec::new();
            for method in methods {
                let archive = method.encode_group(images, sources)?;
                costs.push(archive.size().to_string());
                if best
                    .as_ref()
                    .is_none_or(|(_, current)| archive.size() < current.size())
                {
                    best = Some((method, archive));
                }
            }
            let (method, archive) = best.unwrap();
            end += u32::try_from(archive.size())?;
            if width < COUNT {
                plan.directory.extend(end.to_le_bytes());
            }
            plan.groups.push(archive);
            plan.choices.push(method.name());
            plan.candidates.push(costs.join("/"));
        }
        Ok(plan)
    }

    fn size(&self) -> usize {
        self.directory.len() + self.groups.iter().map(Archive::size).sum::<usize>()
    }
    fn metadata(&self) -> usize {
        self.directory.len()
            + self
                .groups
                .iter()
                .map(Archive::metadata_size)
                .sum::<usize>()
    }
    fn locate(&self, i: usize) -> Result<(&Archive, usize)> {
        if i >= COUNT {
            return Err("invalid index".into());
        }
        let width = self
            .directory
            .first()
            .map_or(COUNT, |v| usize::from(v & 127));
        Ok((&self.groups[i / width], i % width))
    }
    fn one(&self, i: usize) -> Result<Vec<u8>> {
        let (group, local) = self.locate(i)?;
        group.decode_one(local)
    }
    fn full(&self) -> Result<Vec<Vec<u8>>> {
        let mut images = Vec::with_capacity(COUNT);
        for group in &self.groups {
            images.extend(group.decode_all()?);
        }
        Ok(images)
    }
}

pub(super) fn peak_bytes() -> Result<i64> {
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::uninit();
    // SAFETY: getrusage fills the supplied struct on success.
    if unsafe { libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) } != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    // SAFETY: success above initialized usage.
    let rss = unsafe { usage.assume_init() }.ru_maxrss;
    Ok(if cfg!(target_os = "macos") {
        rss
    } else {
        rss * 1024
    })
}

pub fn measure(root: &Path, name: &str, selector: &str, width: usize) -> Result<()> {
    let data = dataset::load_case(root, name)?;
    let mut state = 0x414c455033;
    let mut previous = None;
    for trial in 0..=31 {
        let (plan, encode) = timed(|| Plan::encode(&data, selector, width))?;
        let (images, full) = timed(|| plan.full())?;
        if images != data.pixels {
            return Err("full mismatch".into());
        }
        drop(images);
        let mut order: Vec<_> = (0..COUNT).collect();
        shuffle(&mut order, &mut state);
        let mut singles = Vec::new();
        for i in order {
            let (pixels, elapsed) = timed(|| plan.one(i))?;
            if pixels != data.pixels[i] {
                return Err("single mismatch".into());
            }
            let (group, local) = plan.locate(i)?;
            let (bytes, refs, processed) = group.retrieval_cost(local)?;
            singles.push(format!(
                "{i}:{elapsed:.3}:{}:{refs}:{processed}",
                bytes + plan.directory.len()
            ));
        }
        let reference: usize = plan.groups.iter().map(Archive::reference_size).sum();
        let info = format!(
            "{},{},{},{},{}",
            plan.size(),
            plan.metadata(),
            reference,
            plan.choices.join("|"),
            plan.candidates.join("|")
        );
        if previous.as_ref().is_some_and(|p| p != &info) {
            return Err("unstable output".into());
        }
        previous = Some(info.clone());
        if trial > 0 {
            println!(
                "{trial},{info},{encode:.3},{full:.3},{},{}",
                singles.join("|"),
                peak_bytes()?
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partitions_preserve_order_and_charge_offsets() -> Result<()> {
        let pixels: Vec<_> = [1, 1, 2, 3, 4, 4, 5, 6]
            .iter()
            .map(|&v| vec![v; dataset::PIXEL_BYTES])
            .collect();
        let data = Collection {
            name: "mixed",
            sources: vec![vec![]; COUNT],
            pixels,
        };
        for width in [2, 4, 8] {
            for selector in ["oracle", "heuristic"] {
                let plan = Plan::encode(&data, selector, width)?;
                assert_eq!(plan.full()?, data.pixels);
                for i in 0..COUNT {
                    assert_eq!(plan.one(i)?, data.pixels[i]);
                }
                assert!(plan.one(COUNT).is_err());
                assert_eq!(
                    plan.directory.len(),
                    if width == 8 { 0 } else { 1 + 4 * COUNT / width }
                );
                if selector == "oracle" {
                    for (group, sizes) in plan.groups.iter().zip(plan.candidates) {
                        assert_eq!(
                            Some(group.size()),
                            sizes.split('/').map(|s| s.parse::<usize>().unwrap()).min()
                        );
                    }
                }
            }
        }
        Ok(())
    }
}
