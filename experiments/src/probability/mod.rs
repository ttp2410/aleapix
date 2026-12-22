//! Experimental probability-aware archive and workload model.
use crate::{
    adaptive::CANDIDATES,
    codec::{Archive, Method},
    dataset::Result,
};
mod bench;
pub(crate) mod refinement;
mod search;
pub(super) use bench::run;

struct Weights {
    values: Vec<u64>,
    cumulative: Vec<u64>,
    total: u64,
}
impl Weights {
    fn new(values: Vec<u64>) -> Result<Self> {
        if values.is_empty() || values.len() > 128 {
            return Err("invalid weight count".into());
        }
        let mut cumulative = Vec::new();
        let mut total = 0u64;
        for &w in &values {
            total = total.checked_add(w).ok_or("weight overflow")?;
            cumulative.push(total);
        }
        if total == 0 {
            return Err("zero total weight".into());
        }
        Ok(Self {
            values,
            cumulative,
            total,
        })
    }
    fn parse(input: &str) -> Result<Self> {
        let (numerators, denominator) = input
            .split_once('/')
            .map_or((input, None), |(a, b)| (a, Some(b)));
        let weights = Self::new(
            numerators
                .split(',')
                .map(str::parse)
                .collect::<std::result::Result<_, _>>()?,
        )?;
        if let Some(d) = denominator
            && d.parse::<u64>()? != weights.total
        {
            return Err("probabilities must sum to one".into());
        }
        Ok(weights)
    }
    fn sample_index(&self, state: &mut u64) -> usize {
        let cutoff = self.total.wrapping_neg() % self.total;
        loop {
            *state = state.wrapping_add(0x9e3779b97f4a7c15);
            let mut x = *state;
            x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
            x ^= x >> 31;
            if x >= cutoff {
                return self.cumulative.partition_point(|&v| v <= x % self.total);
            }
        }
    }
}

struct Group {
    inner: Archive,
    base: usize,
}
impl Group {
    fn slot(&self, i: usize) -> usize {
        if i == 0 {
            self.base
        } else if i == self.base {
            0
        } else {
            i
        }
    }
    fn method(&self) -> Method {
        Method::ALL[self.inner.bytes[0] as usize]
    }
    fn access(&self, i: usize) -> Result<(usize, usize, usize)> {
        self.inner.retrieval_cost(self.slot(i))
    }
}
struct Layout(Vec<Group>);
impl Layout {
    fn pack(groups: &[&Group]) -> Vec<u8> {
        let mut bytes = vec![groups.len() as u8];
        let mut end = 1 + groups.len() * 5;
        for g in groups {
            end += g.inner.size();
            bytes.extend((end as u32).to_le_bytes());
            bytes.push(g.base as u8);
        }
        for g in groups {
            bytes.extend_from_slice(&g.inner.bytes);
        }
        bytes
    }
    fn parse(bytes: &[u8]) -> Result<Self> {
        let k = usize::from(*bytes.first().ok_or("empty archive")?);
        let mut pos = 1 + 5 * k;
        if !(1..=128).contains(&k) || pos >= bytes.len() {
            return Err("invalid directory".into());
        }
        let mut groups = Vec::new();
        let mut n = 0;
        for entry in bytes[1..pos].as_chunks::<5>().0 {
            let end = u32::from_le_bytes(entry[..4].try_into()?) as usize;
            let inner = Archive::from_bytes(bytes.get(pos..end).ok_or("bad end offset")?.to_vec())?;
            let group = Group {
                inner,
                base: entry[4] as usize,
            };
            n += group.inner.count;
            if n > 128
                || group.base >= group.inner.count
                || (group.base != 0 && group.method() != Method::Delta)
                || groups
                    .first()
                    .is_some_and(|g: &Group| g.inner.side != group.inner.side)
            {
                return Err("bad group metadata".into());
            }
            groups.push(group);
            pos = end;
        }
        if pos != bytes.len() {
            return Err("trailing bytes".into());
        }
        Ok(Self(groups))
    }
    fn count(&self) -> usize {
        self.0.iter().map(|g| g.inner.count).sum()
    }
    fn locate(&self, mut i: usize) -> Result<(&Group, usize)> {
        for g in &self.0 {
            if i < g.inner.count {
                return Ok((g, i));
            }
            i -= g.inner.count;
        }
        Err("invalid logical index".into())
    }
    fn decode(&self, i: usize) -> Result<Vec<u8>> {
        let (g, j) = self.locate(i)?;
        g.inner.decode_one(g.slot(j))
    }
    fn decode_random(&self, w: &Weights, state: &mut u64) -> Result<(usize, Vec<u8>)> {
        if self.count() != w.values.len() {
            return Err("weight length mismatch".into());
        }
        let i = w.sample_index(state);
        Ok((i, self.decode(i)?))
    }
    fn full(&self) -> Result<Vec<Vec<u8>>> {
        let mut images = Vec::new();
        for g in &self.0 {
            let mut part = g.inner.decode_all()?;
            part.swap(0, g.base);
            images.extend(part);
        }
        Ok(images)
    }
}

#[cfg(test)]
mod tests;
