use super::*;
use std::{
    collections::{HashMap, VecDeque},
    time::Instant,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheMode {
    Bounded,
    Retained,
    LengthOnly,
    Disabled,
}

#[derive(Clone, Debug, Default)]
pub struct EncodeStats {
    pub compressions: usize,
    pub hits: usize,
    pub evictions: usize,
    pub recompressions: usize,
    pub peak_payload_bytes: usize,
    pub peak_scratch_bytes: usize,
    pub build_us: f64,
    pub search_us: f64,
    pub serialize_us: f64,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
pub(crate) enum Key {
    Single(u8, usize),
    Pair(usize, usize),
    Collective(Vec<usize>),
}
pub(crate) struct Cache<'a> {
    images: &'a [Image],
    canonical: Vec<usize>,
    records: HashMap<Key, (usize, Option<Vec<u8>>)>,
    fifo: VecDeque<Key>,
    scratch: Vec<u8>,
    limit: usize,
    retained: usize,
    mode: CacheMode,
    pub stats: EncodeStats,
}
impl<'a> Cache<'a> {
    pub fn new(images: &'a [Image], limit: usize, mode: CacheMode) -> Self {
        let mut seen = HashMap::new();
        let canonical = images
            .iter()
            .enumerate()
            .map(|(i, p)| {
                *seen
                    .entry((p.width, p.height, p.channels, p.pixels.as_slice()))
                    .or_insert(i)
            })
            .collect();
        Self {
            images,
            canonical,
            records: HashMap::new(),
            fifo: VecDeque::new(),
            scratch: vec![],
            limit,
            retained: 0,
            mode,
            stats: EncodeStats::default(),
        }
    }
    pub fn id(&self, i: usize) -> usize {
        self.canonical[i]
    }
    fn trim(&mut self, needed: usize) {
        if self.mode != CacheMode::Bounded {
            return;
        }
        while self
            .retained
            .saturating_add(needed)
            .saturating_add(self.scratch.capacity())
            > self.limit
        {
            let Some(key) = self.fifo.pop_front() else {
                break;
            };
            if let Some(bytes) = self.records.get_mut(&key).unwrap().1.take() {
                self.retained -= bytes.capacity();
                self.stats.evictions += 1;
            }
        }
    }
    fn compress(&mut self, k: &Key) -> Result<Vec<u8>> {
        self.stats.compressions += 1;
        let mut bytes = match k {
            Key::Single(1, i) => pack_png(&self.images[*i])?,
            Key::Single(6, i) => pack_webp(&self.images[*i])?,
            Key::Single(_, i) => z(&self.images[*i].pixels)?,
            Key::Pair(a, b) => {
                let n = self.images[*a].pixels.len();
                self.scratch.clear();
                if self.scratch.capacity() < n {
                    self.scratch = Vec::with_capacity(n)
                }
                self.trim(0);
                self.scratch.extend(
                    self.images[*a]
                        .pixels
                        .iter()
                        .zip(&self.images[*b].pixels)
                        .map(|(a, b)| a ^ b),
                );
                z(&self.scratch)?
            }
            Key::Collective(ids) => {
                let n = ids.iter().map(|i| self.images[*i].pixels.len()).sum();
                self.scratch.clear();
                if self.scratch.capacity() < n {
                    self.scratch = Vec::with_capacity(n)
                }
                self.trim(0);
                for &i in ids {
                    self.scratch.extend_from_slice(&self.images[i].pixels)
                }
                z(&self.scratch)?
            }
        };
        self.stats.peak_scratch_bytes = self.stats.peak_scratch_bytes.max(self.scratch.capacity());
        bytes.shrink_to_fit();
        Ok(bytes)
    }
    pub fn len(&mut self, k: &Key) -> Result<usize> {
        if let Some((n, _)) = self.records.get(k) {
            self.stats.hits += 1;
            return Ok(*n);
        }
        let bytes = self.compress(k)?;
        let n = bytes.len();
        if self.mode != CacheMode::Disabled {
            self.trim(bytes.capacity());
            let keep = self.mode == CacheMode::Retained
                || self.mode == CacheMode::Bounded
                    && self
                        .retained
                        .saturating_add(bytes.capacity())
                        .saturating_add(self.scratch.capacity())
                        <= self.limit;
            let value = if keep {
                self.retained += bytes.capacity();
                self.stats.peak_payload_bytes = self.stats.peak_payload_bytes.max(self.retained);
                self.fifo.push_back(k.clone());
                Some(bytes)
            } else {
                None
            };
            self.records.insert(k.clone(), (n, value));
        }
        Ok(n)
    }
    pub fn materialize(&mut self, k: &Key) -> Result<Vec<u8>> {
        if let Some((_, Some(b))) = self.records.get(k) {
            self.stats.hits += 1;
            return Ok(b.clone());
        }
        self.stats.recompressions += 1;
        self.compress(k)
    }
}
pub(crate) fn elapsed(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1e6
}
