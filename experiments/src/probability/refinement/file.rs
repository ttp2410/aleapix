//! Index directory and group headers once. Reads after open touch only payloads.
use super::*;
use std::io::{Read, Seek, SeekFrom};

#[derive(Default, Clone, Copy)]
pub(super) struct Stats {
    pub bytes: usize,
    pub reads: usize,
    pub seek_us: f64,
    pub lookup_us: f64,
    pub io_us: f64,
}
struct Reader {
    f: fs::File,
    stats: Stats,
}
impl Reader {
    fn range(&mut self, start: usize, n: usize) -> Result<Vec<u8>> {
        let t = Instant::now();
        self.f.seek(SeekFrom::Start(start as u64))?;
        self.stats.seek_us += t.elapsed().as_secs_f64() * 1e6;
        let mut bytes = vec![0; n];
        self.f.read_exact(&mut bytes)?;
        self.stats.bytes += n;
        self.stats.reads += 1;
        self.stats.io_us += t.elapsed().as_secs_f64() * 1e6;
        Ok(bytes)
    }
}
struct Index {
    base: usize,
    method: Method,
    n: usize,
    offsets: Vec<usize>,
    map: Vec<usize>,
}
pub(super) struct Indexed {
    reader: Reader,
    groups: Vec<Index>,
    side: u32,
    pub metadata: Stats,
    pub count: usize,
}
impl Indexed {
    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self::load(path, false)?.0)
    }
    pub fn embedded(path: &Path) -> Result<(Self, Weights)> {
        let (file, w) = Self::load(path, true)?;
        Ok((file, w.ok_or("missing weights")?))
    }
    fn load(path: &Path, embedded: bool) -> Result<(Self, Option<Weights>)> {
        let f = fs::File::open(path)?;
        let mut len = usize::try_from(f.metadata()?.len())?;
        let mut reader = Reader {
            f,
            stats: Stats::default(),
        };
        let weights = if embedded {
            let count = reader.range(len.checked_sub(1).ok_or("empty archive")?, 1)?[0] as usize;
            if !(1..=128).contains(&count) {
                return Err("invalid probability count".into());
            }
            len = len
                .checked_sub(1 + 8 * count)
                .ok_or("truncated probability record")?;
            let values = reader
                .range(len, 8 * count)?
                .as_chunks::<8>()
                .0
                .iter()
                .map(|v| u64::from_le_bytes(*v))
                .collect();
            Some(Weights::new(values)?)
        } else {
            None
        };
        let k = reader.range(0, 1)?[0] as usize;
        if !(1..=128).contains(&k) {
            return Err("invalid directory".into());
        }
        let dir = reader.range(1, 5 * k)?;
        let mut pos = 1 + 5 * k;
        let mut groups = vec![];
        let mut count = 0;
        let mut side = 0;
        for entry in dir.as_chunks::<5>().0 {
            let end = u32::from_le_bytes(entry[..4].try_into()?) as usize;
            if end > len || end < pos + 40 {
                return Err("invalid extent".into());
            }
            let base = entry[4] as usize;
            let head = reader.range(pos, 24)?;
            let field = |i: usize| u32::from_le_bytes(head[i * 4..i * 4 + 4].try_into().unwrap());
            let method = *Method::ALL.get(field(0) as usize).ok_or("unknown method")?;
            let n = field(1) as usize;
            let f = field(5) as usize;
            if side == 0 {
                side = field(2)
            }
            if !(1..=8).contains(&n)
                || base >= n
                || (base != 0 && method != Method::Delta)
                || !matches!(side, 64 | 96 | 128 | 256 | 384 | 512 | 1024 | 1536)
                || field(2) != side
                || field(3) != side
                || field(4) != 3
                || !match method {
                    Method::Collective => f == 1,
                    Method::Deduplicated => (1..=n).contains(&f),
                    Method::Original => false,
                    _ => f == n,
                }
            {
                return Err("bad header".into());
            }
            let table = 8 * (f + 1);
            let extra = if method == Method::Deduplicated {
                4 * n
            } else {
                0
            };
            if pos + 24 + table + extra >= end {
                return Err("truncated index".into());
            }
            let buf = reader.range(pos + 24, table + extra)?;
            let mut offsets = vec![];
            for field in buf[..table].as_chunks::<8>().0 {
                let rel = usize::try_from(u64::from_le_bytes(*field))?;
                if rel > end - pos {
                    return Err("offset overflow".into());
                }
                offsets.push(pos + rel);
            }
            let map = buf[table..]
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| u32::from_le_bytes(*b) as usize)
                .collect::<Vec<_>>();
            if offsets[0] != pos + 24 + table + extra
                || offsets[f] != end
                || offsets.windows(2).any(|v| v[0] >= v[1])
                || map.iter().any(|&j| j >= f)
                || (extra > 0 && (0..f).any(|j| !map.contains(&j)))
            {
                return Err("bad offsets or mapping".into());
            }
            count += n;
            groups.push(Index {
                base,
                method,
                n,
                offsets,
                map,
            });
            pos = end;
        }
        if pos != len || count > 128 || weights.as_ref().is_some_and(|w| w.values.len() != count) {
            return Err("invalid archive length".into());
        }
        Ok((
            Self {
                metadata: reader.stats,
                reader,
                groups,
                side,
                count,
            },
            weights,
        ))
    }
    pub fn decode(&mut self, mut i: usize) -> Result<(Vec<u8>, Stats)> {
        let start = Instant::now();
        let g = self
            .groups
            .iter()
            .find(|g| {
                if i >= g.n {
                    i -= g.n;
                    false
                } else {
                    true
                }
            })
            .ok_or("invalid index")?;
        let j = if i == 0 {
            g.base
        } else if i == g.base {
            0
        } else {
            i
        };
        self.reader.stats = Stats {
            lookup_us: start.elapsed().as_secs_f64() * 1e6,
            ..Stats::default()
        };
        let mut read = |slot: usize| {
            self.reader
                .range(g.offsets[slot], g.offsets[slot + 1] - g.offsets[slot])
        };
        let n = 3 * (self.side as usize).pow(2);
        let inflate = |b: Vec<u8>, len| -> Result<Vec<u8>> {
            let x = zstd::bulk::decompress(&b, len)?;
            if x.len() != len {
                return Err("bad output size".into());
            }
            Ok(x)
        };
        let pixels = match g.method {
            Method::Independent => crate::dataset::decode_square(&read(j)?, self.side)?,
            Method::Collective => inflate(read(0)?, g.n * n)?[n * j..n * (j + 1)].to_vec(),
            Method::Delta if j != 0 => {
                let mut base = inflate(read(0)?, n)?;
                for (a, b) in base.iter_mut().zip(inflate(read(j)?, n)?) {
                    *a ^= b
                }
                base
            }
            Method::Deduplicated => inflate(read(g.map[j])?, n)?,
            _ => inflate(read(j)?, n)?,
        };
        Ok((pixels, self.reader.stats))
    }
    pub fn random(&mut self, w: &Weights, state: &mut u64) -> Result<(usize, Vec<u8>)> {
        if w.values.len() != self.count {
            return Err("weights mismatch".into());
        }
        let i = w.sample_index(state);
        Ok((i, self.decode(i)?.0))
    }
}

pub(super) fn cold(args: &[String]) -> Result<()> {
    let [path, index] = args else {
        return Err("cold file index".into());
    };
    let i = index.parse()?;
    let begin = Instant::now();
    let (mut file, parse) = timed(|| Indexed::open(Path::new(path)))?;
    let (pixels, stats) = file.decode(i)?;
    let total = begin.elapsed().as_secs_f64() * 1e6;
    use sha2::{Digest, Sha256};
    println!(
        "{parse},{total},{},{},{:x}",
        file.metadata.bytes + stats.bytes,
        file.metadata.reads + stats.reads,
        Sha256::digest(pixels)
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranges_and_corruption() -> Result<()> {
        let path = std::env::temp_dir().join(format!("alea41-test-{}", std::process::id()));
        let data = (0..4).map(|i| vec![i % 3; 12288]).collect::<Vec<_>>();
        let b = naive(&data, 64, 4)?;
        for edge in b.edges.iter().filter(|e| e.costs.len() == 4) {
            let mut bytes = Layout::pack(&[&edge.group]);
            fs::write(&path, &bytes)?;
            let mut file = Indexed::open(&path)?;
            for (i, x) in data.iter().enumerate() {
                let (y, stats) = file.decode(i)?;
                assert_eq!(*x, y);
                assert_eq!(file.metadata.bytes + stats.bytes, edge.costs[i] + 6);
                if edge.group.method() == Method::Independent {
                    assert!(stats.bytes + file.metadata.bytes < bytes.len())
                }
            }
            assert!(file.decode(4).is_err());
            let w = Weights::parse("0,0,0,1")?;
            assert_eq!(file.random(&w, &mut 1)?.0, 3);
            fs::write(&path, &bytes[..bytes.len() - 1])?;
            assert!(Indexed::open(&path).is_err());
            bytes[30..38].fill(255);
            fs::write(&path, &bytes)?;
            assert!(Indexed::open(&path).is_err());
        }
        fs::remove_file(path)?;
        Ok(())
    }
}
