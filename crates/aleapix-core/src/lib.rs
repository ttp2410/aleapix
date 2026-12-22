//! Experimental lossless image-set encoding and indexed retrieval.
pub use aleapix_format::{Entry, Error, Limits, Metadata, Result};
use aleapix_format::{serialize, total_weight};
use rand::RngCore;
mod cache;
use cache::{Cache, Key, elapsed};
pub use cache::{CacheMode, EncodeStats};
use std::time::Instant;
use std::{
    fs::File,
    io::{Cursor, Read, Seek, Write},
    path::Path,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub channels: u8,
    pub pixels: Vec<u8>,
}
impl Image {
    fn entry(&self, weight: u64) -> Entry {
        Entry {
            width: self.width,
            height: self.height,
            channels: self.channels,
            weight,
            method: 2,
            frame: 0,
            auxiliary: 0,
            group: 0,
        }
    }
    pub fn validate(&self, limits: &Limits) -> Result<()> {
        if self.entry(1).bytes(limits)? != self.pixels.len() {
            return Err(Error::Invalid("pixel length"));
        }
        Ok(())
    }
}
pub struct Archive<R> {
    reader: R,
    metadata: Metadata,
    limits: Limits,
}
impl Archive<File> {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::open_with_limits(path, Limits::default())
    }
    pub fn open_with_limits(path: impl AsRef<Path>, limits: Limits) -> Result<Self> {
        Self::from_reader(File::open(path)?, limits)
    }
}
impl Archive<Cursor<Vec<u8>>> {
    pub fn from_memory(bytes: Vec<u8>) -> Result<Self> {
        Self::from_reader(Cursor::new(bytes), Limits::default())
    }
}
impl<R: Read + Seek> Archive<R> {
    pub fn from_reader(mut reader: R, limits: Limits) -> Result<Self> {
        let metadata = Metadata::read(&mut reader, &limits)?;
        Ok(Self {
            reader,
            metadata,
            limits,
        })
    }
    pub fn metadata(&self) -> &Metadata {
        &self.metadata
    }
    pub fn image_count(&self) -> usize {
        self.metadata.entries.len()
    }
    pub fn weights(&self) -> Vec<u64> {
        self.metadata.entries.iter().map(|e| e.weight).collect()
    }
    pub fn payload_bytes(&self, index: usize) -> Result<u64> {
        let e = self
            .metadata
            .entries
            .get(index)
            .ok_or(Error::Invalid("index"))?;
        let mut n = self.metadata.frames[e.frame as usize].length;
        if e.method == 4 {
            n += self.metadata.frames[self.metadata.entries[e.auxiliary as usize].frame as usize]
                .length
        }
        Ok(n)
    }
    pub fn expected_bytes(&self, weights: &[u64]) -> Result<f64> {
        if weights.len() != self.image_count() {
            return Err(Error::Invalid("weight count"));
        }
        let total = total_weight(weights.iter().copied())?;
        let sum = weights.iter().enumerate().try_fold(0u128, |a, (i, w)| {
            Ok::<_, Error>(
                a + (*w as u128)
                    * (self.payload_bytes(i)? as u128 + self.metadata.header_bytes as u128),
            )
        })?;
        Ok(sum as f64 / total as f64)
    }
    pub fn decode(&mut self, index: usize) -> Result<Image> {
        let e = self
            .metadata
            .entries
            .get(index)
            .ok_or(Error::Invalid("index"))?
            .clone();
        let n = e.bytes(&self.limits)?;
        let b = self.metadata.payload(&mut self.reader, e.frame as usize)?;
        let pixels = match e.method {
            1 => decode_png(&b, &e, n)?,
            6 => decode_webp(&b, &e, n)?,
            3 => {
                let k = self
                    .metadata
                    .entries
                    .iter()
                    .filter(|v| v.frame == e.frame)
                    .count();
                let all = inflate(&b, n * k)?;
                all[e.auxiliary as usize * n..(e.auxiliary as usize + 1) * n].to_vec()
            }
            4 => {
                let base = self.decode(e.auxiliary as usize)?;
                inflate(&b, n)?
                    .iter()
                    .zip(base.pixels)
                    .map(|(a, b)| a ^ b)
                    .collect()
            }
            _ => inflate(&b, n)?,
        };
        Ok(Image {
            width: e.width,
            height: e.height,
            channels: e.channels,
            pixels,
        })
    }
    pub fn sample_index(&self, rng: &mut impl RngCore) -> Result<usize> {
        let total = total_weight(self.metadata.entries.iter().map(|e| e.weight))?;
        let cutoff = total.wrapping_neg() % total;
        let mut ticket = loop {
            let x = rng.next_u64();
            if x >= cutoff {
                break x % total;
            }
        };
        for (i, e) in self.metadata.entries.iter().enumerate() {
            if ticket < e.weight {
                return Ok(i);
            }
            ticket -= e.weight
        }
        Err(Error::Invalid("weights"))
    }
    pub fn decode_random_with(&mut self, rng: &mut impl RngCore) -> Result<(usize, Image)> {
        let i = self.sample_index(rng)?;
        Ok((i, self.decode(i)?))
    }
    pub fn decode_random(&mut self) -> Result<(usize, Image)> {
        self.decode_random_with(&mut rand::rng())
    }
    pub fn decode_with_weights(
        &mut self,
        w: &[u64],
        rng: &mut impl RngCore,
    ) -> Result<(usize, Image)> {
        if w.len() != self.image_count() {
            return Err(Error::Invalid("weight count"));
        }
        let i = sample(w, rng)?;
        Ok((i, self.decode(i)?))
    }
    pub fn verify(&mut self) -> Result<()> {
        for i in 0..self.image_count() {
            self.decode(i)?;
        }
        Ok(())
    }
}
pub fn sample(weights: &[u64], rng: &mut impl RngCore) -> Result<usize> {
    let total = total_weight(weights.iter().copied())?;
    let cutoff = total.wrapping_neg() % total;
    let mut ticket = loop {
        let x = rng.next_u64();
        if x >= cutoff {
            break x % total;
        }
    };
    for (i, &w) in weights.iter().enumerate() {
        if ticket < w {
            return Ok(i);
        }
        ticket -= w
    }
    Err(Error::Invalid("weights"))
}
fn codec(e: impl std::fmt::Display) -> Error {
    Error::Codec(e.to_string())
}
fn inflate(b: &[u8], n: usize) -> Result<Vec<u8>> {
    let mut decoder = zstd::bulk::Decompressor::new().map_err(codec)?;
    decoder
        .set_parameter(zstd::zstd_safe::DParameter::WindowLogMax(28))
        .map_err(codec)?;
    let out = decoder.decompress(b, n).map_err(codec)?;
    if out.len() != n {
        return Err(Error::Invalid("decoded length"));
    }
    Ok(out)
}
fn png_color(c: u8) -> png::ColorType {
    match c {
        1 => png::ColorType::Grayscale,
        3 => png::ColorType::Rgb,
        _ => png::ColorType::Rgba,
    }
}
fn decode_png(b: &[u8], e: &Entry, n: usize) -> Result<Vec<u8>> {
    let mut decoder = png::Decoder::new(Cursor::new(b));
    decoder.set_limits(png::Limits {
        bytes: n.saturating_add(1 << 20),
    });
    let mut d = decoder.read_info().map_err(codec)?;
    if d.info().width != e.width
        || d.info().height != e.height
        || d.info().color_type != png_color(e.channels)
        || d.info().bit_depth != png::BitDepth::Eight
        || d.info().animation_control.is_some()
    {
        return Err(Error::Invalid("PNG geometry"));
    }
    let mut out = vec![0; n];
    let info = d.next_frame(&mut out).map_err(codec)?;
    if info.buffer_size() != n {
        return Err(Error::Invalid("PNG length"));
    }
    d.finish().map_err(codec)?;
    Ok(out)
}
fn pack_png(i: &Image) -> Result<Vec<u8>> {
    let mut b = vec![];
    {
        let mut e = png::Encoder::new(&mut b, i.width, i.height);
        e.set_color(png_color(i.channels));
        e.set_depth(png::BitDepth::Eight);
        e.set_compression(png::Compression::High);
        e.write_header()
            .map_err(codec)?
            .write_image_data(&i.pixels)
            .map_err(codec)?;
    }
    Ok(b)
}
fn pack_webp(i: &Image) -> Result<Vec<u8>> {
    let mut b = vec![];
    image_webp::WebPEncoder::new(&mut b)
        .encode(
            &i.pixels,
            i.width,
            i.height,
            if i.channels == 3 {
                image_webp::ColorType::Rgb8
            } else {
                image_webp::ColorType::Rgba8
            },
        )
        .map_err(codec)?;
    Ok(b)
}
fn decode_webp(b: &[u8], e: &Entry, n: usize) -> Result<Vec<u8>> {
    let mut d = image_webp::WebPDecoder::new(Cursor::new(b)).map_err(codec)?;
    d.set_memory_limit(n.saturating_mul(8).saturating_add(1 << 20));
    if d.dimensions() != (e.width, e.height)
        || d.is_lossy()
        || d.is_animated()
        || d.has_alpha() != (e.channels == 4)
    {
        return Err(Error::Invalid("WebP geometry"));
    }
    let mut out = vec![0; n];
    d.read_image(&mut out).map_err(codec)?;
    Ok(out)
}
fn z(b: &[u8]) -> Result<Vec<u8>> {
    zstd::bulk::compress(b, 3).map_err(codec)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Fast,
    Balanced,
    Compact,
    ProbabilityAware,
    Robust,
}
#[derive(Clone, Debug)]
pub struct EncodeOptions {
    pub profile: Profile,
    pub allowance_percent: u8,
    pub limits: Limits,
    pub cache: CacheMode,
    pub webp: bool,
}
impl Default for EncodeOptions {
    fn default() -> Self {
        Self {
            profile: Profile::Balanced,
            allowance_percent: 5,
            limits: Limits::default(),
            cache: CacheMode::Bounded,
            webp: false,
        }
    }
}
pub struct Encoder {
    options: EncodeOptions,
    images: Vec<Image>,
    weights: Vec<u64>,
}
#[derive(Clone)]
struct Edge {
    start: usize,
    end: usize,
    method: u8,
    base: usize,
    size: usize,
    access: Vec<usize>,
    frames: usize,
}
struct Recipe {
    entries: Vec<Entry>,
    keys: Vec<Key>,
}
fn group(
    images: &[Image],
    weights: &[u64],
    start: usize,
    method: u8,
    base: usize,
    cache: &Cache<'_>,
) -> Recipe {
    let mut entries = images
        .iter()
        .zip(weights)
        .map(|(i, &w)| i.entry(w))
        .collect::<Vec<_>>();
    let mut keys = vec![];
    if method == 3 {
        keys.push(Key::Collective(
            (start..start + images.len()).map(|i| cache.id(i)).collect(),
        ));
        for (i, e) in entries.iter_mut().enumerate() {
            e.method = 3;
            e.auxiliary = i as u32;
        }
    } else {
        for (i, e) in entries.iter_mut().enumerate() {
            e.method = method;
            let id = cache.id(start + i);
            let key = if method == 4 && i != base {
                e.auxiliary = base as u32;
                let b = cache.id(start + base);
                Key::Pair(id.min(b), id.max(b))
            } else {
                if method == 4 {
                    e.method = 2
                }
                Key::Single(if matches!(method, 1 | 6) { method } else { 2 }, id)
            };
            if method == 5
                && let Some(j) = keys.iter().position(|k| k == &key)
            {
                e.frame = j as u32;
                continue;
            }
            e.frame = keys.len() as u32;
            keys.push(key);
        }
    }
    Recipe { entries, keys }
}
#[derive(Clone)]
struct State {
    size: usize,
    cost: u128,
    path: Vec<usize>,
}
fn search(edges: &[Edge], w: &[u64], cap: usize, width: usize) -> Vec<State> {
    let mut dp = vec![vec![State {
        size: 48,
        cost: 48 * w.iter().map(|&v| v as u128).sum::<u128>(),
        path: vec![],
    }]];
    let total = w.iter().map(|&v| v as u128).sum::<u128>();
    for end in 1..=w.len() {
        let mut next = vec![];
        for (id, e) in edges.iter().enumerate().filter(|(_, e)| e.end == end) {
            let cost = e
                .access
                .iter()
                .zip(&w[e.start..e.end])
                .map(|(c, w)| *c as u128 * *w as u128)
                .sum::<u128>()
                + (32 * (e.end - e.start) + 48 * frame_count(e)) as u128 * total;
            for p in &dp[e.start] {
                if let Some(size) = p.size.checked_add(e.size)
                    && size <= cap
                {
                    let mut path = p.path.clone();
                    path.push(id);
                    next.push(State {
                        size,
                        cost: p.cost + cost,
                        path,
                    })
                }
            }
        }
        next.sort_by_key(|s| (s.size, s.cost));
        let mut best = u128::MAX;
        next.retain(|s| {
            if s.cost < best {
                best = s.cost;
                true
            } else {
                false
            }
        });
        if width >= 2 && next.len() > width {
            let n = next.len();
            next = (0..width)
                .map(|j| next[j * (n - 1) / (width - 1)].clone())
                .collect()
        }
        dp.push(next);
    }
    dp.pop().unwrap()
}
// Frame count is stored separately from compressed sizes.
fn frame_count(e: &Edge) -> usize {
    e.frames
}
impl Encoder {
    pub fn new(options: EncodeOptions) -> Self {
        Self {
            options,
            images: vec![],
            weights: vec![],
        }
    }
    pub fn add_image(&mut self, image: Image, weight: u64) -> Result<()> {
        image.validate(&self.options.limits)?;
        if self.images.len() >= self.options.limits.images {
            return Err(Error::Limit("image count"));
        }
        let bytes = self.images.iter().try_fold(image.pixels.len(), |a, p| {
            a.checked_add(p.pixels.len())
                .ok_or(Error::Limit("input bytes"))
        })?;
        if bytes > self.options.limits.input_bytes {
            return Err(Error::Limit("input bytes"));
        }
        self.images.push(image);
        self.weights.push(weight);
        Ok(())
    }
    pub fn encode(&self) -> Result<Vec<u8>> {
        Ok(self.encode_profiled()?.0)
    }
    pub fn encode_profiled(&self) -> Result<(Vec<u8>, EncodeStats)> {
        let build_start = Instant::now();
        let l = &self.options.limits;
        total_weight(self.weights.iter().copied())?;
        let n = self.images.len();
        let mut edges = vec![];
        let mut cache = Cache::new(&self.images, l.candidate_bytes, self.options.cache);
        for end in 1..=n {
            for start in end.saturating_sub(8)..end {
                let images = &self.images[start..end];
                let k = images.len();
                if k > 1
                    && (self.options.profile == Profile::Fast
                        || images
                            .iter()
                            .any(|i| !i.entry(1).compatible(&images[0].entry(1))))
                {
                    continue;
                }
                let raw = images.iter().map(|i| i.pixels.len()).sum::<usize>();
                if raw > l.group_bytes || raw > l.candidate_bytes {
                    if k == 1 {
                        return Err(Error::Limit("candidate scratch"));
                    }
                    continue;
                }
                let methods = if self.options.profile == Profile::Fast {
                    vec![(2, 0)]
                } else if k == 1 {
                    {
                        let mut m = vec![(1, 0), (2, 0)];
                        if self.options.webp && images[0].channels != 1 {
                            m.push((6, 0))
                        }
                        m
                    }
                } else {
                    let mut m = vec![(3, 0), (5, 0)];
                    if l.reference_depth > 0 {
                        m.extend((0..k).map(|i| (4, i)));
                    }
                    m
                };
                for (method, base) in methods {
                    let g = group(
                        images,
                        &self.weights[start..end],
                        start,
                        method,
                        base,
                        &cache,
                    );
                    let lengths = g
                        .keys
                        .iter()
                        .map(|key| cache.len(key))
                        .collect::<Result<Vec<_>>>()?;
                    let payload = lengths.iter().sum::<usize>();
                    if lengths.iter().any(|&f| f > l.group_bytes) {
                        continue;
                    }
                    let size = 32 * k + 48 * g.keys.len() + payload;
                    let access = g
                        .entries
                        .iter()
                        .map(|e| {
                            lengths[e.frame as usize]
                                + if e.method == 4 {
                                    lengths[g.entries[base].frame as usize]
                                } else {
                                    0
                                }
                        })
                        .collect();
                    edges.push(Edge {
                        start,
                        end,
                        method,
                        base,
                        size,
                        access,
                        frames: g.keys.len(),
                    });
                }
            }
        }
        cache.stats.build_us = elapsed(build_start);
        let search_start = Instant::now();
        if l.frontier < 2 {
            return Err(Error::Limit("frontier"));
        }
        let uniform = vec![1; n];
        let paths = search(
            &edges,
            &uniform,
            usize::try_from(l.archive_bytes).unwrap_or(usize::MAX),
            l.frontier,
        );
        let minimum = paths.first().ok_or(Error::Limit("no candidates"))?.size;
        let cap = (minimum.saturating_mul(100 + self.options.allowance_percent as usize) / 100)
            .min(usize::try_from(l.archive_bytes).unwrap_or(usize::MAX));
        let u = paths.iter().rev().find(|p| p.size <= cap).unwrap();
        let informed = matches!(
            self.options.profile,
            Profile::ProbabilityAware | Profile::Robust
        );
        let aware = if informed {
            search(&edges, &self.weights, cap, l.frontier)
        } else {
            vec![]
        };
        let score = |p: &State| {
            p.path
                .iter()
                .map(|&id| {
                    let e = &edges[id];
                    e.access
                        .iter()
                        .zip(&self.weights[e.start..e.end])
                        .map(|(a, w)| *a as u128 * *w as u128)
                        .sum::<u128>()
                })
                .sum::<u128>()
                + ((48
                    + p.path
                        .iter()
                        .map(|&id| 32 * (edges[id].end - edges[id].start) + 48 * edges[id].frames)
                        .sum::<usize>()) as u128)
                    * self.weights.iter().map(|&w| w as u128).sum::<u128>()
        };
        let p = match self.options.profile {
            Profile::Compact => &paths[0],
            Profile::ProbabilityAware => aware.last().ok_or(Error::Limit("search"))?,
            Profile::Robust => [u, aware.last().unwrap_or(u)]
                .into_iter()
                .min_by_key(|p| (score(p), p.size))
                .unwrap(),
            _ => u,
        };
        cache.stats.search_us = elapsed(search_start);
        let serialize_start = Instant::now();
        let mut entries = vec![];
        let mut frames = vec![];
        for (gid, &id) in p.path.iter().enumerate() {
            let e = &edges[id];
            let mut g = group(
                &self.images[e.start..e.end],
                &self.weights[e.start..e.end],
                e.start,
                e.method,
                e.base,
                &cache,
            );
            for v in &mut g.entries {
                v.group = gid as u32;
                v.frame += frames.len() as u32;
                if v.method == 4 {
                    v.auxiliary += e.start as u32
                }
            }
            entries.extend(g.entries);
            for key in &g.keys {
                frames.push(cache.materialize(key)?)
            }
        }
        let b = serialize(&entries, &frames, l)?;
        if b.len() != p.size {
            return Err(Error::Invalid("size accounting"));
        }
        cache.stats.serialize_us = elapsed(serialize_start);
        Ok((b, cache.stats))
    }
    pub fn write_to(&self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        let bytes = self.encode()?;
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut temp = tempfile::NamedTempFile::new_in(parent)?;
        temp.write_all(&bytes)?;
        temp.persist_noclobber(path)
            .map_err(|e| Error::Io(e.error))?;
        Ok(())
    }
}

#[cfg(test)]
mod optimization_tests {
    use super::*;
    #[test]
    fn cache_and_webp_exact() -> Result<()> {
        let images = (0..4)
            .map(|i| Image {
                width: 16,
                height: 16,
                channels: 4,
                pixels: (0..1024)
                    .map(|j| if j % 4 == 3 { 0 } else { (j + i % 2) as u8 })
                    .collect(),
            })
            .collect::<Vec<_>>();
        let encoded = pack_webp(&images[0])?;
        let mut entry = images[0].entry(1);
        entry.method = 6;
        let bytes = serialize(&[entry], &[encoded], &Limits::default())?;
        let mut a = Archive::from_memory(bytes)?;
        assert_eq!(a.metadata().minor_version, 2);
        assert_eq!(a.decode(0)?, images[0]);
        let mut baseline = None;
        for mode in [
            CacheMode::Disabled,
            CacheMode::Retained,
            CacheMode::Bounded,
            CacheMode::LengthOnly,
        ] {
            let mut enc = Encoder::new(EncodeOptions {
                profile: Profile::Robust,
                cache: mode,
                ..Default::default()
            });
            for img in &images {
                enc.add_image(img.clone(), 1)?
            }
            let (bytes, stats) = enc.encode_profiled()?;
            if let Some(b) = &baseline {
                assert_eq!(b, &bytes);
                assert!(stats.hits > 0)
            } else {
                baseline = Some(bytes.clone())
            }
            let mut a = Archive::from_memory(bytes)?;
            for (i, img) in images.iter().enumerate() {
                assert_eq!(&a.decode(i)?, img)
            }
        }
        Ok(())
    }
    #[test]
    fn actual_candidates_match_oracle() -> Result<()> {
        let images = (0..4)
            .map(|i| Image {
                width: 8,
                height: 8,
                channels: 3,
                pixels: (0..192).map(|j| (j + i % 2) as u8).collect(),
            })
            .collect::<Vec<_>>();
        let weights = [0, 9, 1, 2];
        let mut cache = Cache::new(&images, 1 << 20, CacheMode::Bounded);
        let mut edges = vec![];
        for end in 1..=4 {
            for start in 0..end {
                let k = end - start;
                let mut methods = if k == 1 {
                    vec![(1, 0), (2, 0), (6, 0)]
                } else {
                    vec![(3, 0), (5, 0)]
                };
                if k > 1 {
                    methods.extend((0..k).map(|b| (4, b)))
                }
                for (method, base) in methods {
                    let g = group(
                        &images[start..end],
                        &weights[start..end],
                        start,
                        method,
                        base,
                        &cache,
                    );
                    let lengths = g
                        .keys
                        .iter()
                        .map(|key| cache.len(key))
                        .collect::<Result<Vec<_>>>()?;
                    let access = g
                        .entries
                        .iter()
                        .map(|e| {
                            lengths[e.frame as usize]
                                + if e.method == 4 {
                                    lengths[g.entries[base].frame as usize]
                                } else {
                                    0
                                }
                        })
                        .collect();
                    edges.push(Edge {
                        start,
                        end,
                        method,
                        base,
                        size: 32 * k + 48 * lengths.len() + lengths.iter().sum::<usize>(),
                        access,
                        frames: lengths.len(),
                    });
                }
            }
        }
        fn enumerate(
            edges: &[Edge],
            w: &[u64],
            start: usize,
            size: usize,
            cost: u128,
            out: &mut Vec<(usize, u128)>,
        ) {
            if start == w.len() {
                out.push((size, cost));
                return;
            }
            for e in edges.iter().filter(|e| e.start == start) {
                let metadata = 32 * (e.end - e.start) + 48 * e.frames;
                let local = e
                    .access
                    .iter()
                    .zip(&w[e.start..e.end])
                    .map(|(&a, &b)| a as u128 * b as u128)
                    .sum::<u128>();
                enumerate(
                    edges,
                    w,
                    e.end,
                    size + e.size,
                    cost + local + metadata as u128 * w.iter().map(|&x| x as u128).sum::<u128>(),
                    out,
                );
            }
        }
        let mut oracle = vec![];
        enumerate(
            &edges,
            &weights,
            0,
            48,
            48 * weights.iter().map(|&w| w as u128).sum::<u128>(),
            &mut oracle,
        );
        let min = oracle.iter().map(|x| x.0).min().unwrap();
        for pct in [0, 1, 5, 10, 20] {
            let cap = min * (100 + pct) / 100;
            let expected = oracle
                .iter()
                .filter(|p| p.0 <= cap)
                .map(|p| (p.1, p.0))
                .min();
            assert_eq!(
                search(&edges, &weights, cap, 0)
                    .last()
                    .map(|p| (p.cost, p.size)),
                expected
            );
            let mut encoder = Encoder::new(EncodeOptions {
                webp: true,
                profile: Profile::Robust,
                allowance_percent: pct as u8,
                ..Default::default()
            });
            for (p, w) in images.iter().zip(weights) {
                encoder.add_image(p.clone(), w)?
            }
            let mut a = Archive::from_memory(encoder.encode()?)?;
            assert!(a.metadata().size as usize <= cap);
            assert_eq!(
                a.expected_bytes(&weights)? * 12.,
                expected.unwrap().0 as f64
            );
            a.verify()?;
        }
        Ok(())
    }
    #[test]
    fn optimizer_matches_enumeration() {
        let edges = vec![
            Edge {
                start: 0,
                end: 1,
                method: 2,
                base: 0,
                size: 90,
                access: vec![10],
                frames: 1,
            },
            Edge {
                start: 1,
                end: 2,
                method: 2,
                base: 0,
                size: 100,
                access: vec![20],
                frames: 1,
            },
            Edge {
                start: 0,
                end: 2,
                method: 3,
                base: 0,
                size: 145,
                access: vec![33, 33],
                frames: 1,
            },
            Edge {
                start: 0,
                end: 2,
                method: 4,
                base: 0,
                size: 195,
                access: vec![10, 25],
                frames: 2,
            },
        ];
        for w in [[1, 1], [0, 2], [9, 1]] {
            for cap in 190..260 {
                let oracle = [vec![0, 1], vec![2], vec![3]]
                    .into_iter()
                    .filter_map(|ids| {
                        let size = 48 + ids.iter().map(|&i| edges[i].size).sum::<usize>();
                        let metadata = 48
                            + ids
                                .iter()
                                .map(|&i| {
                                    32 * (edges[i].end - edges[i].start) + 48 * edges[i].frames
                                })
                                .sum::<usize>();
                        let cost = metadata as u128 * (w[0] + w[1]) as u128
                            + ids
                                .iter()
                                .map(|&i| {
                                    edges[i]
                                        .access
                                        .iter()
                                        .zip(&w[edges[i].start..edges[i].end])
                                        .map(|(&a, &b)| a as u128 * b as u128)
                                        .sum::<u128>()
                                })
                                .sum::<u128>();
                        (size <= cap).then_some((cost, size))
                    })
                    .min();
                assert_eq!(
                    search(&edges, &w, cap, 32).last().map(|s| (s.cost, s.size)),
                    oracle
                );
            }
        }
    }
}
