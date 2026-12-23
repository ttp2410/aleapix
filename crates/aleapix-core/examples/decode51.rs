//! Separate warm file read, lookup, SHA-256 and complete decode measurements.
use aleapix_core::*;
use rand::{SeedableRng, rngs::StdRng};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    time::Instant,
};
fn main() -> Result<()> {
    let args = std::env::args().collect::<Vec<_>>();
    let group = &args[1];
    let n: usize = args[2].parse().unwrap();
    let side: u32 = args[3].parse().unwrap();
    let mut encoder = Encoder::new(EncodeOptions {
        profile: Profile::Robust,
        ..Default::default()
    });
    for i in 0..n {
        encoder.add_image(
            Image {
                width: side,
                height: side,
                channels: 3,
                pixels: std::fs::read(format!("datasets/p42/{group}-{i}.rgb"))?,
            },
            if i == 0 { 4 * (n - 1) as u64 } else { 1 },
        )?
    }
    let d = tempfile::tempdir()?;
    let path = d.path().join("bundle");
    encoder.write_to(&path)?;
    let mut archive = Archive::open(&path)?;
    let mut file = File::open(&path)?;
    let mut rng = StdRng::seed_from_u64(51);
    println!("group,index,lookup_us,read_us,hash_us,decode_us,sampling_us,bytes");
    for _ in 0..100 {
        let t = Instant::now();
        let i = archive.sample_index(&mut rng)?;
        let sampling = t.elapsed().as_secs_f64() * 1e6;
        let t = Instant::now();
        let e = &archive.metadata().entries[i];
        let mut frames = vec![e.frame as usize];
        if e.method == 4 {
            frames.push(archive.metadata().entries[e.auxiliary as usize].frame as usize)
        }
        let frames = frames
            .iter()
            .map(|&f| archive.metadata().frames[f].clone())
            .collect::<Vec<_>>();
        let lookup = t.elapsed().as_secs_f64() * 1e6;
        let mut read = 0.;
        let mut hash = 0.;
        let mut bytes = 0;
        for f in frames {
            let t = Instant::now();
            file.seek(SeekFrom::Start(f.offset))?;
            let mut data = vec![0; f.length as usize];
            file.read_exact(&mut data)?;
            read += t.elapsed().as_secs_f64() * 1e6;
            let t = Instant::now();
            assert_eq!(Sha256::digest(&data).as_slice(), f.digest);
            hash += t.elapsed().as_secs_f64() * 1e6;
            bytes += f.length;
        }
        let t = Instant::now();
        archive.decode(i)?;
        let decode = t.elapsed().as_secs_f64() * 1e6;
        println!("{group},{i},{lookup},{read},{hash},{decode},{sampling},{bytes}");
    }
    Ok(())
}
