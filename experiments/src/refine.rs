//! Experimental, contiguous image groups. All candidates reuse Phase 2 codecs.
use crate::{
    adaptive::{CANDIDATES, peak_bytes, sample_rule},
    codec::{Archive, LEVEL, Method},
    dataset::Result,
    shuffle, timed,
};
use Method::*;
use std::{fs, path::Path, time::Instant};

fn sample(image: &[u8], side: usize, kind: &str) -> Vec<u8> {
    let mut data = Vec::new();
    let mut rectangle = |x: usize, y: usize, w: usize, h: usize| {
        for row in y..y + h {
            let start = (row * side + x) * 3;
            data.extend_from_slice(&image[start..start + w * 3]);
        }
    };
    let h = side / 16;
    match kind {
        "center" => rectangle(0, (side - h) / 2, side, h),
        "bands" => {
            for y in [0, side / 2, side - h / 3] {
                rectangle(0, y, side, h / 3)
            }
        }
        "sides" => {
            for x in [0, side - h / 2] {
                rectangle(x, 0, h / 2, side)
            }
        }
        "random" => {
            let mut positions: Vec<_> = (0..256).collect();
            let mut seed = 31026;
            shuffle(&mut positions, &mut seed);
            for &i in &positions[..16] {
                rectangle(i % 16 * h, i / 16 * h, h, h);
            }
        }
        _ => {
            let block = if kind == "large" { 2 * h } else { h };
            for y in 0..4 {
                for x in 0..4 {
                    rectangle(x * (side - block) / 3, y * (side - block) / 3, block, block);
                }
            }
        }
    }
    data
}

fn candidates(images: &[Vec<u8>], side: usize, mode: &str) -> Result<Vec<Method>> {
    match mode {
        "oracle" => return Ok(CANDIDATES.to_vec()),
        "png" => return Ok(vec![Independent]),
        "zstd" => return Ok(vec![IndependentZstd]),
        _ => {}
    }
    let duplicates = images
        .iter()
        .enumerate()
        .filter(|(i, p)| images[..*i].contains(p))
        .count();
    let legacy = matches!(mode, "legacy" | "sample_only");
    if legacy && duplicates > 0 {
        return Ok(vec![Deduplicated]);
    }
    let kind = match mode {
        "legacy" | "center" => "center",
        "sample_only" | "refined" => "grid",
        _ => mode,
    };
    let samples: Vec<_> = images.iter().map(|p| sample(p, side, kind)).collect();
    let slices: Vec<_> = samples.iter().map(Vec::as_slice).collect();
    let initial = sample_rule(&slices)?;
    if legacy {
        return Ok(vec![initial]);
    }
    let mut histogram = [0usize; 256];
    let mut horizontal = Vec::new();
    let mut vertical = Vec::new();
    let stride = match kind {
        "center" | "bands" => side,
        "sides" => side / 32,
        "large" => side / 8,
        _ => side / 16,
    } * 3;
    for strip in &samples {
        for &v in strip {
            histogram[v as usize] += 1;
        }
        for row in strip.chunks_exact(stride) {
            horizontal.extend(row[3..].iter().zip(row).map(|(a, b)| a.wrapping_sub(*b)));
        }
        vertical.extend(
            strip[stride..]
                .iter()
                .zip(strip)
                .map(|(a, b)| a.wrapping_sub(*b)),
        );
    }
    let total = samples.len() * samples[0].len();
    let entropy = histogram
        .iter()
        .filter(|&&n| n > 0)
        .map(|&n| {
            let p = n as f64 / total as f64;
            -p * p.log2()
        })
        .sum::<f64>();
    let cost = |v: &[u8]| -> Result<f64> {
        Ok(zstd::bulk::compress(v, LEVEL)?.len() as f64 / v.len() as f64)
    };
    let gradient = cost(&horizontal)?.min(cost(&vertical)?);
    let joint = cost(&samples.concat())?;
    let ratio = duplicates as f64 / images.len() as f64;
    // Full-frame comparisons prevent a cheap proxy from forcing a bad shared codec.
    let mut methods = vec![IndependentZstd, Collective];
    if duplicates > 0 {
        methods.push(Deduplicated);
    }
    let diff = images
        .iter()
        .skip(1)
        .map(|p| distance(&images[0], p))
        .sum::<usize>()
        / images.len().saturating_sub(1).max(1);
    if diff < 48 || initial == Delta {
        methods.push(Delta);
    }
    if entropy < 7.96
        && ratio < 0.6
        && (initial == Independent || gradient < joint * 1.08 || (joint > 0.50 && diff >= 32))
    {
        methods.push(Independent);
    }
    Ok(methods)
}

fn distance(a: &[u8], b: &[u8]) -> usize {
    let mut count = 0;
    let mut difference = 0;
    for (x, y) in a.iter().zip(b).step_by(97) {
        difference += x.abs_diff(*y) as usize;
        count += 1;
    }
    difference / count
}

// Split at large changes in similarity to the group reference. Bound dependency
// spans in long runs of weakly related images.
pub(crate) fn boundaries(images: &[Vec<u8>]) -> Vec<usize> {
    let mut ends = Vec::new();
    let mut start = 0;
    for i in 1..images.len() {
        let d = distance(&images[start], &images[i]);
        let adjacent = distance(&images[i - 1], &images[i]);
        if (d > 34 && adjacent > 30) || (i - start >= 4 && d > 18) {
            ends.push(i);
            start = i;
        }
    }
    ends.push(images.len());
    ends
}

fn layouts(images: &[Vec<u8>], layout: &str) -> Vec<Vec<usize>> {
    let n = images.len();
    let fixed = |width| (width..n).step_by(width).chain([n]).collect::<Vec<_>>();
    let mut list = match layout {
        "all" => vec![vec![n], fixed(4), fixed(2), boundaries(images)],
        "adaptive" => vec![vec![n], boundaries(images)],
        "pairs" => vec![fixed(2)],
        "fours" => vec![fixed(4)],
        _ => vec![vec![n]],
    };
    list.sort();
    list.dedup();
    list
}

// A single group uses the historical bare envelope. A partition stores a
// high-bit group count and cumulative u32 end offsets. Inner counts give order.
pub(super) struct Set(pub(super) Vec<Archive>);
impl Set {
    fn overhead(&self) -> usize {
        if self.0.len() == 1 {
            0
        } else {
            1 + 4 * self.0.len()
        }
    }
    fn size(&self) -> usize {
        self.overhead() + self.0.iter().map(Archive::size).sum::<usize>()
    }
    fn serialize(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.size());
        if self.0.len() > 1 {
            bytes.push(128 + self.0.len() as u8);
            let mut end = self.overhead();
            for group in &self.0 {
                end += group.size();
                bytes.extend((end as u32).to_le_bytes());
            }
        }
        for group in &self.0 {
            bytes.extend(&group.bytes);
        }
        bytes
    }
    pub(super) fn parse(bytes: &[u8]) -> Result<Self> {
        let tag = *bytes.first().ok_or("missing tag")?;
        if tag < 128 {
            return Ok(Self(vec![Archive::from_bytes(bytes.to_vec())?]));
        }
        let n = usize::from(tag - 128);
        let mut start = 1 + n * 4;
        if !(2..=8).contains(&n) || start >= bytes.len() {
            return Err("invalid directory".into());
        }
        let mut groups = Vec::new();
        let mut total = 0;
        for offset in bytes[1..start].as_chunks::<4>().0 {
            let end = u32::from_le_bytes(*offset) as usize;
            let group =
                Archive::from_bytes(bytes.get(start..end).ok_or("invalid offset")?.to_vec())?;
            total += group.count;
            if total > 8
                || groups
                    .first()
                    .is_some_and(|first: &Archive| first.side != group.side)
            {
                return Err("invalid geometry".into());
            }
            groups.push(group);
            start = end;
        }
        if start != bytes.len() {
            return Err("trailing data".into());
        }
        Ok(Self(groups))
    }
    fn locate(&self, mut i: usize) -> Result<(&Archive, usize)> {
        for group in &self.0 {
            if i < group.count {
                return Ok((group, i));
            }
            i -= group.count;
        }
        Err("invalid index".into())
    }
    fn one(&self, i: usize) -> Result<Vec<u8>> {
        let (group, index) = self.locate(i)?;
        group.decode_one(index)
    }
    fn full(&self) -> Result<Vec<Vec<u8>>> {
        let mut pixels = Vec::new();
        for group in &self.0 {
            pixels.extend(group.decode_all()?);
        }
        Ok(pixels)
    }
}

pub(super) fn encode(images: &[Vec<u8>], side: usize, mode: &str) -> Result<(Vec<u8>, f64)> {
    let (rule, layout) = mode.split_once('-').unwrap_or((mode, "whole"));
    let mut winner: Option<Set> = None;
    let (options, mut sampling) = timed(|| Ok(layouts(images, layout)))?;
    let sources = vec![Vec::new(); images.len()];
    for ends in options {
        let mut groups = Vec::new();
        let mut start = 0;
        for end in ends {
            let pixels = &images[start..end];
            let before = Instant::now();
            let methods = candidates(pixels, side, rule)?;
            sampling += before.elapsed().as_secs_f64() * 1e6;
            let mut best: Option<Archive> = None;
            for method in methods {
                let archive = method.encode_square(pixels, &sources[start..end], side as u32)?;
                if best.as_ref().is_none_or(|b| archive.size() < b.size()) {
                    best = Some(archive);
                }
            }
            groups.push(best.unwrap());
            start = end;
        }
        let set = Set(groups);
        if winner.as_ref().is_none_or(|w| set.size() < w.size()) {
            winner = Some(set);
        }
    }
    Ok((winner.unwrap().serialize(), sampling))
}

pub fn worker(root: &Path, name: &str, n: usize, side: usize, mode: &str) -> Result<()> {
    if !(2..=8).contains(&n) || !matches!(side, 64 | 96 | 128 | 256) {
        return Err("unsupported dimensions".into());
    }
    let images = (0..n)
        .map(|i| fs::read(root.join(format!("{name}-{i}.rgb"))))
        .collect::<std::io::Result<Vec<_>>>()?;
    if images.iter().any(|p| p.len() != side * side * 3) {
        return Err("invalid RGB data".into());
    }
    let mut state = 31026;
    let mut previous = None;
    for trial in 0..=7 {
        let ((bytes, sample_us), encode_us) = timed(|| encode(&images, side, mode))?;
        let hash = <sha2::Sha256 as sha2::Digest>::digest(&bytes);
        if previous.replace(hash).is_some_and(|v| v != hash) {
            return Err("unstable bytes".into());
        }
        let (set, parse_us) = timed(|| Set::parse(&bytes))?;
        let (decoded, full_us) = timed(|| set.full())?;
        if decoded != images {
            return Err("full mismatch".into());
        }
        drop(decoded);
        let mut order: Vec<_> = (0..n).collect();
        shuffle(&mut order, &mut state);
        let mut singles = Vec::new();
        for i in order {
            let (result, elapsed) = timed(|| set.one(i))?;
            if result != images[i] {
                return Err("index mismatch".into());
            }
            let (group, local) = set.locate(i)?;
            let (cost, refs, processed) = group.retrieval_cost(local)?;
            singles.push(format!(
                "{i}:{elapsed:.3}:{}:{refs}:{processed}",
                cost + set.overhead()
            ));
        }
        let metadata = set.overhead() + set.0.iter().map(Archive::metadata_size).sum::<usize>();
        let reference: usize = set.0.iter().map(Archive::reference_size).sum();
        let groups = set
            .0
            .iter()
            .map(|g| format!("{}:{}", g.count, Method::ALL[g.bytes[0] as usize].name()))
            .collect::<Vec<_>>()
            .join("|");
        if trial > 0 {
            println!(
                "{trial},{},{metadata},{reference},{groups},{sample_us:.3},{encode_us:.3},{parse_us:.3},{full_us:.3},{},{},{hash:x}",
                bytes.len(),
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
    fn mixed_boundaries_order_and_accounting() -> Result<()> {
        let images: Vec<_> = [0, 0, 0, 240, 200, 200]
            .iter()
            .map(|&v| vec![v; 64 * 64 * 3])
            .collect();
        assert_eq!(boundaries(&images), vec![3, 4, 6]);
        let options = candidates(&images, 64, "refined")?;
        assert!(options.contains(&Deduplicated) && options.contains(&Collective));
        for mode in [
            "legacy",
            "sample_only",
            "refined-adaptive",
            "legacy-adaptive",
            "oracle-all",
            "refined-pairs",
            "refined-fours",
        ] {
            let bytes = encode(&images, 64, mode)?.0;
            assert_eq!(bytes, encode(&images, 64, mode)?.0);
            let set = Set::parse(&bytes)?;
            assert_eq!(set.size(), bytes.len());
            assert_eq!(set.serialize(), bytes);
            assert_eq!(set.full()?, images);
            for (i, p) in images.iter().enumerate() {
                assert_eq!(set.one(i)?, *p);
            }
            assert!(set.one(6).is_err());
            assert!(set.one(usize::MAX).is_err());
            assert!(Set::parse(&bytes[..bytes.len() - 1]).is_err());
            if mode == "refined-pairs" {
                assert_eq!(set.overhead(), 13);
                let mut broken = bytes;
                broken[1..5].fill(255);
                assert!(Set::parse(&broken).is_err());
            }
        }
        Ok(())
    }
    #[test]
    fn localized_edit_and_legacy_equivalence() -> Result<()> {
        let base = vec![23; 256 * 256 * 3];
        let mut edited = base.clone();
        edited[..64].fill(10);
        assert_eq!(sample(&base, 256, "center"), sample(&edited, 256, "center"));
        assert_ne!(sample(&base, 256, "grid"), sample(&edited, 256, "grid"));
        let data = vec![base, edited];
        assert_eq!(
            candidates(&data, 256, "legacy")?,
            vec![crate::adaptive::predict(&data)?]
        );
        assert_eq!(
            sample(&data[0], 256, "random"),
            sample(&data[0], 256, "random")
        );
        Ok(())
    }
    #[test]
    fn phase_three_regressions() -> Result<()> {
        let mut data = vec![vec![0; 64 * 64 * 3]; 8];
        for (i, row) in data.iter_mut().enumerate() {
            for (j, p) in row.iter_mut().enumerate() {
                *p = ((j + 15 * i) % 239 + i * 2) as u8;
            }
        }
        for mode in [
            "refined",
            "center",
            "bands",
            "sides",
            "random",
            "large",
            "oracle-all",
        ] {
            let bytes = encode(&data, 64, mode)?.0;
            assert_eq!(Set::parse(&bytes)?.full()?, data);
        }
        Ok(())
    }
}
