use crate::dataset::{self, COUNT, Collection, Result, WIDTH};
use std::collections::HashMap;

pub const LEVEL: i32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Original,
    Independent,
    Collective,
    Delta,
    IndependentZstd,
    Deduplicated,
}

impl Method {
    pub const ALL: [Self; 6] = [
        Self::Original,
        Self::Independent,
        Self::Collective,
        Self::Delta,
        Self::IndependentZstd,
        Self::Deduplicated,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Original => "original_png",
            Self::Independent => "independent_png",
            Self::Collective => "collective_zstd",
            Self::Delta => "reference_delta",
            Self::IndependentZstd => "independent_zstd",
            Self::Deduplicated => "deduplicated_zstd",
        }
    }

    pub fn encode(self, collection: &Collection) -> Result<Archive> {
        self.encode_group(&collection.pixels, &collection.sources)
    }

    pub fn encode_group(self, pixels: &[Vec<u8>], sources: &[Vec<u8>]) -> Result<Archive> {
        self.encode_square(pixels, sources, WIDTH)
    }
    pub fn encode_square(
        self,
        pixels: &[Vec<u8>],
        sources: &[Vec<u8>],
        side: u32,
    ) -> Result<Archive> {
        let count = pixels.len();
        if !(1..=COUNT).contains(&count)
            || !matches!(side, 64 | 96 | 128 | 256 | 384 | 512 | 1024 | 1536)
            || pixels.iter().any(|p| p.len() != (side * side * 3) as usize)
            || sources.len() != count
        {
            return Err("invalid experimental collection geometry".into());
        }
        let mut mapping = Vec::new();
        let chunks = match self {
            Self::Original => sources.to_vec(),
            Self::Independent => pixels
                .iter()
                .map(|p| dataset::encode_square(p, png::Compression::High, side))
                .collect::<Result<_>>()?,
            Self::Collective => vec![zstd::bulk::compress(&pixels.concat(), LEVEL)?],
            Self::IndependentZstd => pixels
                .iter()
                .map(|p| Ok(zstd::bulk::compress(p, LEVEL)?))
                .collect::<Result<_>>()?,
            Self::Delta => {
                let reference = &pixels[0];
                let mut chunks = vec![zstd::bulk::compress(reference, LEVEL)?];
                for image in &pixels[1..] {
                    chunks.push(zstd::bulk::compress(&xor(reference, image), LEVEL)?);
                }
                chunks
            }
            Self::Deduplicated => {
                let mut unique = HashMap::<&[u8], usize>::new();
                let mut chunks = Vec::new();
                for pixels in pixels {
                    let index = match unique.get(pixels.as_slice()) {
                        Some(&index) => index,
                        None => {
                            let index = chunks.len();
                            chunks.push(zstd::bulk::compress(pixels, LEVEL)?);
                            unique.insert(pixels, index);
                            index
                        }
                    };
                    mapping.push(index);
                }
                chunks
            }
        };
        Archive::pack(self, side, count, chunks, &mapping)
    }
}

fn xor(a: &[u8], b: &[u8]) -> Vec<u8> {
    a.iter().zip(b).map(|(x, y)| x ^ y).collect()
}

// Private benchmark envelope only. Deduplication adds a u32 payload index per image.
#[derive(Debug)]
pub struct Archive {
    pub(super) bytes: Vec<u8>,
    pub(super) side: u32,
    pub(super) count: usize,
    method: Method,
    offsets: Vec<usize>,
    mapping: Vec<usize>,
}

const HEADER: usize = 6 * 4;

impl Archive {
    pub(crate) fn pack(
        method: Method,
        side: u32,
        count: usize,
        chunks: Vec<Vec<u8>>,
        mapping: &[usize],
    ) -> Result<Self> {
        let mut bytes = Vec::new();
        for value in [
            method as u32,
            count as u32,
            side,
            side,
            3,
            chunks.len() as u32,
        ] {
            bytes.extend(value.to_le_bytes());
        }
        let mut offset = HEADER + (chunks.len() + 1) * 8 + mapping.len() * 4;
        for chunk in &chunks {
            bytes.extend((offset as u64).to_le_bytes());
            offset += chunk.len();
        }
        bytes.extend((offset as u64).to_le_bytes());
        for &index in mapping {
            bytes.extend((index as u32).to_le_bytes());
        }
        for chunk in chunks {
            bytes.extend(chunk);
        }
        Self::from_bytes(bytes)
    }

    pub(super) fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
        if bytes.len() < HEADER {
            return Err("truncated header".into());
        }
        let field =
            |index: usize| u32::from_le_bytes(bytes[index * 4..index * 4 + 4].try_into().unwrap());
        let method = *Method::ALL.get(field(0) as usize).ok_or("invalid method")?;
        let side = field(2);
        let count = field(1) as usize;
        if !(1..=COUNT).contains(&count)
            || !matches!(side, 64 | 96 | 128 | 256 | 384 | 512 | 1024 | 1536)
            || field(3) != side
            || field(4) != 3
        {
            return Err("invalid image metadata".into());
        }
        let n = field(5) as usize;
        let map_count = if method == Method::Deduplicated {
            count
        } else {
            0
        };
        let valid_count = match method {
            Method::Collective => n == 1,
            Method::Deduplicated => (1..=count).contains(&n),
            _ => n == count,
        };
        if !valid_count {
            return Err("invalid payload count".into());
        }
        let table_end = HEADER + (n + 1) * 8;
        let metadata = table_end + map_count * 4;
        if bytes.len() < metadata {
            return Err("truncated metadata".into());
        }
        let offsets = bytes[HEADER..table_end]
            .as_chunks::<8>()
            .0
            .iter()
            .map(|chunk| usize::try_from(u64::from_le_bytes(*chunk)))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        if offsets[0] != metadata
            || offsets[n] != bytes.len()
            || offsets.windows(2).any(|pair| pair[0] >= pair[1])
        {
            return Err("invalid payload offsets or truncated data".into());
        }
        let mapping: Vec<_> = bytes[table_end..metadata]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|chunk| u32::from_le_bytes(*chunk) as usize)
            .collect();
        if mapping.iter().any(|&index| index >= n)
            || (map_count != 0 && (0..n).any(|index| !mapping.contains(&index)))
        {
            return Err("invalid deduplication mapping".into());
        }
        Ok(Self {
            side,
            count,
            bytes,
            method,
            offsets,
            mapping,
        })
    }

    fn chunk(&self, index: usize) -> &[u8] {
        &self.bytes[self.offsets[index]..self.offsets[index + 1]]
    }
    pub fn size(&self) -> usize {
        self.bytes.len()
    }
    pub fn metadata_size(&self) -> usize {
        self.offsets[0]
    }
    pub fn payload_count(&self) -> usize {
        self.offsets.len() - 1
    }
    pub fn reference_size(&self) -> usize {
        if self.method == Method::Delta {
            self.chunk(0).len()
        } else {
            0
        }
    }
    fn check_index(&self, index: usize) -> Result<()> {
        if index >= self.count {
            return Err("invalid image index".into());
        }
        Ok(())
    }

    pub fn retrieval_cost(&self, index: usize) -> Result<(usize, usize, usize)> {
        self.check_index(index)?;
        let (payload, refs, processed) = match self.method {
            Method::Collective => (self.chunk(0).len(), 0, self.count),
            Method::Delta if index != 0 => (self.chunk(0).len() + self.chunk(index).len(), 1, 2),
            Method::Deduplicated => (self.chunk(self.mapping[index]).len(), 0, 1),
            _ => (self.chunk(index).len(), 0, 1),
        };
        Ok((self.metadata_size() + payload, refs, processed))
    }

    fn decompress(&self, index: usize, expected: usize) -> Result<Vec<u8>> {
        let pixels = zstd::bulk::decompress(self.chunk(index), expected)?;
        if pixels.len() != expected {
            return Err("wrong decompressed size".into());
        }
        Ok(pixels)
    }

    pub fn decode_one(&self, index: usize) -> Result<Vec<u8>> {
        let length = (self.side * self.side * 3) as usize;
        self.check_index(index)?;
        match self.method {
            Method::Original | Method::Independent => {
                dataset::decode_square(self.chunk(index), self.side)
            }
            Method::IndependentZstd => self.decompress(index, length),
            Method::Deduplicated => self.decompress(self.mapping[index], length),
            Method::Collective => {
                let pixels = self.decompress(0, self.count * length)?;
                Ok(pixels[index * length..(index + 1) * length].to_vec())
            }
            Method::Delta => {
                let reference = self.decompress(0, length)?;
                if index == 0 {
                    return Ok(reference);
                }
                Ok(xor(&reference, &self.decompress(index, length)?))
            }
        }
    }

    pub fn decode_all(&self) -> Result<Vec<Vec<u8>>> {
        let length = (self.side * self.side * 3) as usize;
        match self.method {
            Method::Collective => Ok(self
                .decompress(0, self.count * length)?
                .chunks_exact(length)
                .map(|image| image.to_vec())
                .collect()),
            Method::Delta => {
                let mut images = vec![self.decompress(0, length)?];
                for index in 1..self.count {
                    images.push(xor(&images[0], &self.decompress(index, length)?));
                }
                Ok(images)
            }
            Method::Deduplicated => {
                let unique = (0..self.payload_count())
                    .map(|i| self.decompress(i, length))
                    .collect::<Result<Vec<_>>>()?;
                Ok(self.mapping.iter().map(|&i| unique[i].clone()).collect())
            }
            _ => (0..self.count)
                .map(|index| self.decode_one(index))
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dataset::PIXEL_BYTES;

    fn collection() -> Collection {
        let pixels: Vec<_> = (0..COUNT)
            .map(|i| vec![(i % 3) as u8; PIXEL_BYTES])
            .collect();
        let sources = pixels
            .iter()
            .map(|p| dataset::encode_png(p, png::Compression::Fast).unwrap())
            .collect();
        Collection {
            name: "test",
            sources,
            pixels,
        }
    }

    #[test]
    fn lossless_round_trip_and_invalid_indices() {
        let collection = collection();
        for method in Method::ALL {
            let archive = method.encode(&collection).unwrap();
            assert_eq!(archive.decode_all().unwrap(), collection.pixels);
            for i in 0..COUNT {
                assert_eq!(archive.decode_one(i).unwrap(), collection.pixels[i]);
            }
            assert!(archive.decode_one(COUNT).is_err());
            assert!(archive.decode_one(usize::MAX).is_err());
            assert!(archive.retrieval_cost(COUNT).is_err());
            if method == Method::Deduplicated {
                assert_eq!(archive.payload_count(), 3);
                assert_eq!(archive.metadata_size(), 24 + 4 * 8 + COUNT * 4);
                assert_eq!(archive.mapping, vec![0, 1, 2, 0, 1, 2, 0, 1]);
            }
        }
    }

    #[test]
    fn malformed_metadata_and_truncated_envelopes() {
        let collection = collection();
        for method in Method::ALL {
            let archive = method.encode(&collection).unwrap();
            for field in 0..6 {
                let mut broken = archive.bytes.clone();
                broken[field * 4..field * 4 + 4].fill(255);
                assert!(Archive::from_bytes(broken).is_err());
            }
            for length in [
                0,
                HEADER - 1,
                archive.metadata_size() - 1,
                archive.size() - 1,
            ] {
                assert!(Archive::from_bytes(archive.bytes[..length].to_vec()).is_err());
            }
            let mut broken = archive.bytes.clone();
            broken[HEADER..HEADER + 8].fill(0);
            assert!(Archive::from_bytes(broken).is_err());
            if method == Method::Deduplicated {
                let mut broken = archive.bytes.clone();
                let start = archive.metadata_size() - COUNT * 4;
                broken[start..start + 4].fill(255);
                assert!(Archive::from_bytes(broken).is_err());
            }
            // Simulate a shortened last payload with an adjusted final offset.
            let mut broken = archive.bytes.clone();
            broken.truncate(archive.size() - 8);
            let end = HEADER + archive.payload_count() * 8;
            let length = broken.len() as u64;
            broken[end..end + 8].copy_from_slice(&length.to_le_bytes());
            assert!(Archive::from_bytes(broken).unwrap().decode_all().is_err());
        }
    }
}
