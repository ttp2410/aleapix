//! Versioned metadata and frame validation for ALP 0.1.
use sha2::{Digest, Sha256};
use std::io::{Read, Seek, SeekFrom};
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid archive: {0}")]
    Invalid(&'static str),
    #[error("resource limit: {0}")]
    Limit(&'static str),
    #[error("unsupported version or feature")]
    Unsupported,
    #[error("integrity mismatch")]
    Integrity,
    #[error("codec: {0}")]
    Codec(String),
}
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Clone, Debug)]
pub struct Limits {
    pub archive_bytes: u64,
    pub images: usize,
    pub dimension: u32,
    pub image_bytes: usize,
    pub group_bytes: usize,
    pub metadata_bytes: usize,
    pub candidate_bytes: usize,
    pub input_bytes: usize,
    pub frontier: usize,
    pub pixels: usize,
    pub frame_bytes: usize,
    pub reference_depth: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            archive_bytes: 1 << 34,
            images: 1024,
            dimension: 8192,
            image_bytes: 128 << 20,
            group_bytes: 256 << 20,
            metadata_bytes: 4 << 20,
            candidate_bytes: 64 << 20,
            input_bytes: 512 << 20,
            frontier: 32,
            pixels: 64 << 20,
            frame_bytes: 256 << 20,
            reference_depth: 1,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub width: u32,
    pub height: u32,
    pub channels: u8,
    pub method: u8,
    pub weight: u64,
    pub frame: u32,
    pub auxiliary: u32,
    pub group: u32,
}
impl Entry {
    pub fn bytes(&self, l: &Limits) -> Result<usize> {
        if !matches!(self.channels, 1 | 3 | 4) || self.width == 0 || self.height == 0 {
            return Err(Error::Invalid("geometry"));
        }
        if self.width > l.dimension || self.height > l.dimension {
            return Err(Error::Limit("dimension"));
        }
        let n = (self.width as usize)
            .checked_mul(self.height as usize)
            .and_then(|n| n.checked_mul(self.channels as usize))
            .ok_or(Error::Limit("image bytes"))?;
        if n > l.image_bytes || n / self.channels as usize > l.pixels || n > l.frame_bytes {
            return Err(Error::Limit("image bytes"));
        }
        Ok(n)
    }
    pub fn compatible(&self, b: &Self) -> bool {
        (self.width, self.height, self.channels) == (b.width, b.height, b.channels)
    }
}
#[derive(Clone, Debug)]
pub struct Frame {
    pub offset: u64,
    pub length: u64,
    pub digest: [u8; 32],
}
#[derive(Clone, Debug)]
pub struct Metadata {
    pub entries: Vec<Entry>,
    pub frames: Vec<Frame>,
    pub size: u64,
    pub header_bytes: usize,
    pub minor_version: u8,
}
fn digest(x: &[u8]) -> [u8; 32] {
    Sha256::digest(x).into()
}
fn u32at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(b[i..i + 4].try_into().unwrap())
}
fn u64at(b: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(b[i..i + 8].try_into().unwrap())
}
pub fn total_weight(weights: impl IntoIterator<Item = u64>) -> Result<u64> {
    let n = weights.into_iter().try_fold(0u64, |a, b| {
        a.checked_add(b).ok_or(Error::Invalid("weight overflow"))
    })?;
    if n == 0 {
        return Err(Error::Invalid("zero total weight"));
    }
    Ok(n)
}
impl Metadata {
    pub fn read(r: &mut (impl Read + Seek), l: &Limits) -> Result<Self> {
        let size = r.seek(SeekFrom::End(0))?;
        if size > l.archive_bytes {
            return Err(Error::Limit("archive bytes"));
        }
        r.seek(SeekFrom::Start(0))?;
        let mut h = [0; 48];
        r.read_exact(&mut h)?;
        if &h[..4] != b"ALP\0" {
            return Err(Error::Invalid("magic"));
        }
        let webp = h[4..8] == [0, 2, 1, 0];
        if h[4..8] != [0, 1, 0, 0] && !webp {
            return Err(Error::Unsupported);
        }
        let n = u32at(&h, 8) as usize;
        let f = u32at(&h, 12) as usize;
        if n == 0 || n > l.images || f == 0 || f > n {
            return Err(Error::Limit("counts"));
        }
        let len = n
            .checked_mul(32)
            .and_then(|v| f.checked_mul(48).and_then(|x| v.checked_add(x)))
            .ok_or(Error::Limit("metadata"))?;
        let header_bytes = 48usize.checked_add(len).ok_or(Error::Limit("metadata"))?;
        if header_bytes > l.metadata_bytes || header_bytes as u64 > size {
            return Err(Error::Limit("metadata"));
        }
        let mut b = vec![0; len];
        r.read_exact(&mut b)?;
        if digest(&b) != h[16..48] {
            return Err(Error::Integrity);
        }
        let mut entries = Vec::with_capacity(n);
        for e in b[..32 * n].as_chunks::<32>().0 {
            if e[10..12] != [0, 0] {
                return Err(Error::Unsupported);
            }
            entries.push(Entry {
                width: u32at(e, 0),
                height: u32at(e, 4),
                channels: e[8],
                method: e[9],
                weight: u64at(e, 12),
                frame: u32at(e, 20),
                auxiliary: u32at(e, 24),
                group: u32at(e, 28),
            });
        }
        let mut frames = vec![];
        let mut pos = header_bytes as u64;
        for f in b[32 * n..].as_chunks::<48>().0 {
            let offset = u64at(f, 0);
            let length = u64at(f, 8);
            if offset != pos || length == 0 || length > l.archive_bytes {
                return Err(Error::Invalid("frame range"));
            }
            pos = pos
                .checked_add(length)
                .ok_or(Error::Invalid("offset overflow"))?;
            if pos > size {
                return Err(Error::Invalid("truncated frame"));
            }
            if length > l.group_bytes as u64 {
                return Err(Error::Limit("compressed frame"));
            }
            frames.push(Frame {
                offset,
                length,
                digest: f[16..48].try_into().unwrap(),
            });
        }
        if pos != size {
            return Err(Error::Invalid("trailing bytes"));
        }
        total_weight(entries.iter().map(|e| e.weight))?;
        let mut used = vec![vec![]; frames.len()];
        for (i, e) in entries.iter().enumerate() {
            if e.bytes(l)? > l.group_bytes {
                return Err(Error::Limit("group"));
            }
            if (i == 0 && e.group != 0)
                || (i > 0
                    && e.group != entries[i - 1].group
                    && Some(e.group) != entries[i - 1].group.checked_add(1))
            {
                return Err(Error::Invalid("group order"));
            }
            used.get_mut(e.frame as usize)
                .ok_or(Error::Invalid("frame index"))?
                .push(i);
            match e.method {
                1 | 2 | 5 if e.auxiliary == 0 => (),
                6 if webp && matches!(e.channels, 3 | 4) && e.auxiliary == 0 => (),
                3 => (),
                4 => {
                    if l.reference_depth == 0 {
                        return Err(Error::Limit("reference depth"));
                    }
                    let base = entries
                        .get(e.auxiliary as usize)
                        .ok_or(Error::Invalid("base"))?;
                    if base.method != 2 || base.group != e.group || !e.compatible(base) {
                        return Err(Error::Invalid("base"));
                    }
                }
                1 | 2 | 5 => return Err(Error::Invalid("auxiliary")),
                _ => return Err(Error::Unsupported),
            }
        }
        for indices in used {
            let first = &entries[*indices.first().ok_or(Error::Invalid("unused frame"))?];
            if first.method == 3 {
                if first
                    .bytes(l)?
                    .checked_mul(indices.len())
                    .ok_or(Error::Limit("group"))?
                    > l.group_bytes.min(l.frame_bytes)
                {
                    return Err(Error::Limit("group"));
                }
                for (slot, i) in indices.into_iter().enumerate() {
                    let e = &entries[i];
                    if e.method != 3
                        || e.group != first.group
                        || !e.compatible(first)
                        || e.auxiliary as usize != slot
                    {
                        return Err(Error::Invalid("collective slots"));
                    }
                }
            } else if indices.len() > 1
                && (!matches!(first.method, 2 | 5)
                    || indices.iter().any(|&i| {
                        let e = &entries[i];
                        !matches!(e.method, 2 | 5) || !e.compatible(first)
                    }))
            {
                return Err(Error::Invalid("shared frame"));
            }
        }
        Ok(Self {
            entries,
            frames,
            size,
            header_bytes,
            minor_version: h[5],
        })
    }
    pub fn payload(&self, r: &mut (impl Read + Seek), i: usize) -> Result<Vec<u8>> {
        let f = self.frames.get(i).ok_or(Error::Invalid("frame index"))?;
        r.seek(SeekFrom::Start(f.offset))?;
        let mut b = vec![0; usize::try_from(f.length).map_err(|_| Error::Limit("frame"))?];
        r.read_exact(&mut b)?;
        if digest(&b) != f.digest {
            return Err(Error::Integrity);
        }
        Ok(b)
    }
}
pub fn serialize(entries: &[Entry], frames: &[Vec<u8>], l: &Limits) -> Result<Vec<u8>> {
    if entries.is_empty()
        || entries.len() > l.images
        || entries.len() > u32::MAX as usize
        || frames.len() > entries.len()
    {
        return Err(Error::Limit("counts"));
    }
    let header = entries
        .len()
        .checked_mul(32)
        .and_then(|n| frames.len().checked_mul(48).and_then(|f| n.checked_add(f)))
        .and_then(|n| n.checked_add(48))
        .ok_or(Error::Limit("metadata"))?;
    if header > l.metadata_bytes {
        return Err(Error::Limit("metadata"));
    }
    let mut table = vec![];
    for e in entries {
        table.extend(e.width.to_le_bytes());
        table.extend(e.height.to_le_bytes());
        table.extend([e.channels, e.method, 0, 0]);
        table.extend(e.weight.to_le_bytes());
        table.extend(e.frame.to_le_bytes());
        table.extend(e.auxiliary.to_le_bytes());
        table.extend(e.group.to_le_bytes());
    }
    let mut pos = (48 + table.len() + 48 * frames.len()) as u64;
    for f in frames {
        table.extend(pos.to_le_bytes());
        table.extend((f.len() as u64).to_le_bytes());
        table.extend(digest(f));
        pos = pos
            .checked_add(f.len() as u64)
            .ok_or(Error::Limit("archive"))?
    }
    if pos > l.archive_bytes {
        return Err(Error::Limit("archive"));
    }
    let mut b = if entries.iter().any(|e| e.method == 6) {
        b"ALP\0\0\x02\x01\0".to_vec()
    } else {
        b"ALP\0\0\x01\0\0".to_vec()
    };
    b.extend((entries.len() as u32).to_le_bytes());
    b.extend((frames.len() as u32).to_le_bytes());
    b.extend(digest(&table));
    b.extend(table);
    for f in frames {
        b.extend(f)
    }
    Metadata::read(&mut std::io::Cursor::new(&b), l)?;
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metadata_validation() {
        let l = Limits::default();
        let entry = Entry {
            width: 1,
            height: 1,
            channels: 3,
            method: 2,
            weight: 1,
            frame: 0,
            auxiliary: 0,
            group: 0,
        };
        let valid = serialize(std::slice::from_ref(&entry), &[vec![1, 2, 3]], &l).unwrap();
        for (offset, bytes) in [
            (48 + 20, 99u32.to_le_bytes().to_vec()),
            (48 + 32, 0u64.to_le_bytes().to_vec()),
            (48 + 12, 0u64.to_le_bytes().to_vec()),
            (48, u32::MAX.to_le_bytes().to_vec()),
            (48 + 9, vec![99]),
        ] {
            let mut b = valid.clone();
            b[offset..offset + bytes.len()].copy_from_slice(&bytes);
            let hash = digest(&b[48..128]);
            b[16..48].copy_from_slice(&hash);
            assert!(Metadata::read(&mut std::io::Cursor::new(b), &l).is_err());
        }
    }
}
