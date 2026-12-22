use super::*;
use std::collections::{HashMap, VecDeque};

#[derive(Hash, PartialEq, Eq, Clone, Debug)]
enum Frame {
    Png(usize),
    Zstd(usize),
    Pair(usize, usize),
    Block(Vec<usize>),
}
struct Recipe {
    frames: Vec<Frame>,
    map: Vec<usize>,
}
pub(super) struct Cache<'a> {
    data: &'a [Vec<u8>],
    side: u32,
    frames: HashMap<Frame, (usize, Vec<u8>)>,
    recipes: Vec<Recipe>,
    scratch: Vec<u8>,
    pub graph: Graph,
    pub calls: usize,
    pub hits: usize,
    pub evicted: usize,
    pub peak_payload: usize,
    pub scratch_bytes: usize,
}
impl<'a> Cache<'a> {
    fn compress(&mut self, key: &Frame) -> Result<Vec<u8>> {
        self.calls += 1;
        let input = match key {
            Frame::Png(i) => {
                return crate::dataset::encode_square(
                    &self.data[*i],
                    png::Compression::High,
                    self.side,
                );
            }
            Frame::Zstd(i) => &self.data[*i],
            Frame::Pair(i, j) => {
                self.scratch.clear();
                self.scratch
                    .extend(self.data[*i].iter().zip(&self.data[*j]).map(|(a, b)| a ^ b));
                &self.scratch
            }
            Frame::Block(ids) => {
                self.scratch.clear();
                for &i in ids {
                    self.scratch.extend_from_slice(&self.data[i]);
                }
                &self.scratch
            }
        };
        Ok(zstd::bulk::compress(input, 3)?)
    }
    pub fn build(
        data: &'a [Vec<u8>],
        side: u32,
        max: usize,
        old: bool,
        keep: bool,
    ) -> Result<Self> {
        Self::limited(data, side, max, old, if keep { usize::MAX } else { 0 })
    }
    // The bounded pool covers retained payload capacities and the shared
    // input scratch. Keep lengths after FIFO eviction for exact planning.
    pub fn limited(
        data: &'a [Vec<u8>],
        side: u32,
        max: usize,
        old: bool,
        limit: usize,
    ) -> Result<Self> {
        let bounded = limit != 0 && limit != usize::MAX;
        let reserve = if bounded {
            data[0].len() * data.len().min(max)
        } else {
            0
        };
        if reserve > limit {
            return Err("scratch exceeds pool".into());
        }
        let scratch = Vec::with_capacity(reserve);
        let scratch_bytes = scratch.capacity();
        let available = limit
            .checked_sub(scratch_bytes)
            .ok_or("scratch exceeds pool")?;
        let mut fifo = VecDeque::new();
        let mut retained = 0;
        let mut this = Self {
            data,
            side,
            frames: HashMap::new(),
            recipes: vec![],
            scratch,
            scratch_bytes,
            evicted: 0,
            peak_payload: 0,
            graph: Graph::new(data.len()),
            calls: 0,
            hits: 0,
        };
        let mut seen = HashMap::new();
        let ids = data
            .iter()
            .enumerate()
            .map(|(i, x)| *seen.entry(x.as_slice()).or_insert(i))
            .collect::<Vec<_>>();
        for (start, end) in intervals(data.len(), max, old) {
            let images = &ids[start..end];
            let k = images.len();
            for method in CANDIDATES {
                for base in 0..if method == Method::Delta { k } else { 1 } {
                    if old && data.len() > 8 && base != 0 && base + 1 != k {
                        continue;
                    }
                    let mut map = vec![];
                    let mut frames = vec![];
                    for j in 0..k {
                        let i = images[if j == 0 {
                            base
                        } else if j == base {
                            0
                        } else {
                            j
                        }];
                        let b = images[base];
                        match method {
                            Method::Independent => frames.push(Frame::Png(i)),
                            Method::IndependentZstd => frames.push(Frame::Zstd(i)),
                            Method::Deduplicated => {
                                let id = frames
                                    .iter()
                                    .position(|v| v == &Frame::Zstd(i))
                                    .unwrap_or_else(|| {
                                        frames.push(Frame::Zstd(i));
                                        frames.len() - 1
                                    });
                                map.push(id);
                            }
                            Method::Collective => {
                                frames.push(if k == 1 {
                                    Frame::Zstd(i)
                                } else {
                                    Frame::Block(images.to_vec())
                                });
                                break;
                            }
                            Method::Delta if j == 0 => frames.push(Frame::Zstd(b)),
                            Method::Delta => frames.push(if i == b {
                                Frame::Pair(0, 0)
                            } else {
                                Frame::Pair(i.min(b), i.max(b))
                            }),
                            _ => unreachable!(),
                        }
                    }
                    let mut lengths = vec![];
                    for key in &frames {
                        let len = if let Some((len, _)) = this.frames.get(key) {
                            this.hits += 1;
                            *len
                        } else {
                            let mut bytes = this.compress(key)?;
                            if bounded {
                                bytes.shrink_to_fit();
                            }
                            let len = bytes.len();
                            let capacity = bytes.capacity();
                            let payload = if capacity <= available {
                                while retained > available - capacity {
                                    let victim = fifo.pop_front().ok_or("cache accounting")?;
                                    let slot = &mut this.frames.get_mut(&victim).unwrap().1;
                                    retained -= slot.capacity();
                                    *slot = Vec::new();
                                    this.evicted += 1;
                                }
                                if bounded {
                                    fifo.push_back(key.clone());
                                }
                                retained += capacity;
                                this.peak_payload = this.peak_payload.max(retained);
                                bytes
                            } else {
                                vec![]
                            };
                            this.frames.insert(key.clone(), (len, payload));
                            len
                        };
                        lengths.push(len);
                    }
                    let h = 32 + 8 * frames.len() + 4 * map.len();
                    let mut access = (0..k)
                        .map(|i| {
                            h + match method {
                                Method::Collective => lengths[0],
                                Method::Delta if i > 0 => lengths[0] + lengths[i],
                                Method::Deduplicated => lengths[map[i]],
                                _ => lengths[i],
                            }
                        })
                        .collect::<Vec<_>>();
                    access.swap(0, base);
                    this.graph.push(Edge {
                        start,
                        method,
                        base,
                        size: 5 + h + lengths.iter().sum::<usize>(),
                        access,
                    });
                    this.recipes.push(Recipe { frames, map });
                }
            }
        }
        this.scratch_bytes = this.scratch.capacity();
        if bounded && this.scratch_bytes + this.peak_payload > limit {
            return Err("pool limit exceeded".into());
        }
        Ok(this)
    }
    pub fn pack(&mut self, path: &PathCost) -> Result<Vec<u8>> {
        let mut groups = vec![];
        for &id in &path.ids {
            let mut chunks = vec![];
            for key in self.recipes[id].frames.clone() {
                let bytes = if self.frames[&key].1.is_empty() {
                    self.compress(&key)?
                } else {
                    self.frames[&key].1.clone()
                };
                assert_eq!(bytes.len(), self.frames[&key].0);
                chunks.push(bytes);
            }
            let e = &self.graph.edges[id];
            let inner = Archive::pack(
                e.method,
                self.side,
                e.access.len(),
                chunks,
                &self.recipes[id].map,
            )?;
            groups.push(Group {
                inner,
                base: e.base,
            });
        }
        let bytes = Layout::pack(&groups.iter().collect::<Vec<_>>());
        assert_eq!(bytes.len(), path.size);
        Ok(bytes)
    }
}
