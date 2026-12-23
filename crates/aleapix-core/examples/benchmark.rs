//! One process per frozen collection/profile with direct file-backed reads.
use aleapix_core::*;
use rand::{SeedableRng, rngs::StdRng};
use std::{fs, time::Instant};
fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let (root, group, n, side, profile) = (
        &args[0],
        &args[1],
        args[2].parse::<usize>().unwrap(),
        args[3].parse::<u32>().unwrap(),
        &args[4],
    );
    let policy = match profile.as_str() {
        "fast" => Profile::Fast,
        "balanced" => Profile::Balanced,
        "compact" => Profile::Compact,
        "aware" => Profile::ProbabilityAware,
        _ => Profile::Robust,
    };
    let mut encoder = Encoder::new(EncodeOptions {
        profile: policy,
        ..Default::default()
    });
    let mut source = vec![];
    for i in 0..n {
        let p = Image {
            width: side,
            height: side,
            channels: 3,
            pixels: fs::read(format!("{root}/{group}-{i}.rgb"))?,
        };
        encoder.add_image(p.clone(), if i == 0 { 4 * (n - 1) as u64 } else { 1 })?;
        source.push(p)
    }
    let d = tempfile::tempdir()?;
    let path = d.path().join("test.alp");
    let t = Instant::now();
    encoder.write_to(&path)?;
    let encode = t.elapsed().as_secs_f64() * 1e6;
    let t = Instant::now();
    let mut a = Archive::open(&path)?;
    let open = t.elapsed().as_secs_f64() * 1e6;
    let mut indexed = 0.;
    let mut payload = 0;
    for _ in 0..3 {
        for (i, p) in source.iter().enumerate() {
            let t = Instant::now();
            let q = a.decode(i)?;
            indexed += t.elapsed().as_secs_f64() * 1e6;
            assert_eq!(&q, p);
            payload += a.payload_bytes(i)?
        }
    }
    let mut rng = StdRng::seed_from_u64(42);
    let mut random = 0.;
    for _ in 0..20 {
        let t = Instant::now();
        let (i, p) = a.decode_random_with(&mut rng)?;
        random += t.elapsed().as_secs_f64() * 1e6;
        assert_eq!(p, source[i])
    }
    let t = Instant::now();
    a.verify()?;
    let verify = t.elapsed().as_secs_f64() * 1e6;
    println!(
        "{group},{profile},{n},{side},{},{},{encode},{open},{},{},{verify},{},{}",
        a.metadata().size,
        a.metadata().header_bytes,
        indexed / (3 * n) as f64,
        random / 20.,
        payload as f64 / (3 * n) as f64,
        a.expected_bytes(&a.weights())?
    );
    Ok(())
}
