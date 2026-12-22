#![no_main]
//! Release coverage-guided harness with repaired table and payload digests.
use aleapix_core::{Archive, Limits};
use libfuzzer_sys::fuzz_target;
use sha2::{Digest, Sha256};
use std::io::Cursor;

fn exercise(bytes: Vec<u8>) {
    let limits = Limits {
        archive_bytes: 1 << 20,
        images: 32,
        dimension: 128,
        pixels: 16_384,
        image_bytes: 65_536,
        group_bytes: 262_144,
        metadata_bytes: 4096,
        frame_bytes: 262_144,
        ..Limits::default()
    };
    if let Ok(mut archive) = Archive::from_reader(Cursor::new(bytes), limits) {
        for index in 0..archive.image_count() {
            let _ = archive.payload_bytes(index);
            let _ = archive.decode(index);
        }
        let _ = archive.decode(archive.image_count());
        let _ = archive.expected_bytes(&archive.weights());
        let _ = archive.verify();
    }
}

fuzz_target!(|data: &[u8]| {
    exercise(data.to_vec());
    if data.len() < 48 {
        return;
    }
    let mut bytes = data.to_vec();
    let n = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    let f = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    if n > 32 || f > 32 {
        return;
    }
    let start = 48 + 32 * n;
    let end = start + 48 * f;
    if end > bytes.len() {
        return;
    }
    // Repair each checksum only after range validation. This reaches codec
    // parsers and structural checks even when the fuzzer changes a frame.
    for i in 0..f {
        let entry = start + 48 * i;
        let offset = u64::from_le_bytes(bytes[entry..entry + 8].try_into().unwrap());
        let length = u64::from_le_bytes(bytes[entry + 8..entry + 16].try_into().unwrap());
        if let (Ok(a), Some(b)) = (
            usize::try_from(offset),
            offset
                .checked_add(length)
                .and_then(|n| usize::try_from(n).ok()),
        ) {
            if a >= end && a <= b && b <= bytes.len() {
                let hash = Sha256::digest(&bytes[a..b]);
                bytes[entry + 16..entry + 48].copy_from_slice(&hash);
            }
        }
    }
    let hash = Sha256::digest(&bytes[48..end]);
    bytes[16..48].copy_from_slice(&hash);
    exercise(bytes);
});
