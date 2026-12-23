use super::*;
use file::Indexed;
use image_webp::{ColorType, WebPDecoder, WebPEncoder};
use std::io::{Cursor, Read, Write};
use zip::write::SimpleFileOptions;

pub(super) fn weights(w: &Weights) -> Vec<u8> {
    let mut bytes = w
        .values
        .iter()
        .flat_map(|x| x.to_le_bytes())
        .collect::<Vec<_>>();
    bytes.push(w.values.len() as u8);
    bytes
}
pub(super) fn manifest(path: &Path) -> Result<Weights> {
    let bytes = fs::read(path)?;
    let (&n, data) = bytes.split_last().ok_or("empty weights")?;
    if n == 0 || data.len() != 8 * n as usize {
        return Err("bad weights".into());
    }
    Weights::new(
        data.as_chunks::<8>()
            .0
            .iter()
            .map(|b| u64::from_le_bytes(*b))
            .collect(),
    )
}
pub(super) struct Deployment<'a> {
    pub dir: &'a Path,
    pub mode: &'a str,
    pub data: &'a [Vec<u8>],
    pub side: u32,
    pub w: &'a Weights,
}
pub(super) struct Size {
    pub total: usize,
    pub meta: usize,
    pub prob: usize,
    pub min: usize,
    pub ec: f64,
}
pub(super) fn internal(m: &str) -> bool {
    matches!(
        m,
        "uniform" | "aware" | "robust" | "selective" | "sidecar" | "caller"
    )
}
impl Deployment<'_> {
    pub fn encode(&self) -> Result<Size> {
        let Self {
            dir,
            mode,
            data,
            side,
            w,
        } = *self;
        let record = weights(w);
        let prob = if matches!(mode, "caller" | "png-code") {
            0
        } else {
            record.len()
        };
        let path = dir.join("bundle");
        if internal(mode) {
            let mut bank = Cache::limited(data, side, 8, false, 64 << 20)?;
            let g = &bank.graph;
            let min = g.minimum() + prob;
            let cap = min * 105 / 100 - prob;
            let limit = min * 120 / 100 - prob;
            let equal = Weights::new(vec![1; data.len()])?;
            let u = if mode == "aware" {
                vec![]
            } else {
                solve(g, &equal, limit, false)
            };
            let uniform = pick(&u, cap);
            let dual = matches!(mode, "robust" | "caller" | "sidecar");
            let informed =
                mode == "aware" || dual || mode == "selective" && screen(g, w, uniform.unwrap());
            let a = if informed {
                solve(g, w, limit, false)
            } else {
                vec![]
            };
            let aware = pick(&a, cap);
            let ind = if dual {
                solve(g, &equal, limit, true)
            } else {
                vec![]
            };
            let p = if dual {
                choose(g, w, cap, &[uniform, aware, u.first(), ind.first()])
                    .unwrap()
                    .1
            } else {
                aware.or(uniform).unwrap()
            };
            let ec = numerator(g, w, p) as f64 / w.total as f64 + prob as f64;
            let mut bytes = bank.pack(p)?;
            if mode == "sidecar" {
                fs::write(dir.join("weights"), &record)?
            } else if mode != "caller" {
                bytes.extend(&record)
            }
            fs::write(&path, bytes)?;
            return Ok(Size {
                total: p.size + prob,
                meta: 0,
                prob,
                min,
                ec,
            });
        }
        if prob > 0 {
            fs::write(dir.join("weights"), record)?
        }
        let mut entries = vec![];
        for x in data {
            let mut out = vec![];
            match mode {
                "png" | "zip" | "png-code" => {
                    out = crate::dataset::encode_square(x, png::Compression::High, side)?
                }
                "webp" => WebPEncoder::new(&mut out).encode(x, side, side, ColorType::Rgb8)?,
                "rgb-zstd" => {
                    out.extend(side.to_le_bytes());
                    out.extend(zstd::bulk::compress(x, 3)?)
                }
                "tar" => {
                    out.extend(side.to_le_bytes());
                    out.extend(x)
                }
                "source" | "source-zip" | "source-tar" => out = x.clone(),
                _ => return Err("unsupported deployment".into()),
            }
            entries.push(out);
        }
        let raw = entries.iter().map(Vec::len).sum::<usize>();
        let mut total = raw;
        let mut meta = if mode == "rgb-zstd" {
            4 * entries.len()
        } else {
            0
        };
        let mut ec = entries
            .iter()
            .zip(&w.values)
            .map(|(x, &p)| x.len() as f64 * p as f64)
            .sum::<f64>()
            / w.total as f64;
        if mode.ends_with("zip") {
            let mut zip = zip::ZipWriter::new(Cursor::new(vec![]));
            for (i, bytes) in entries.iter().enumerate() {
                zip.start_file(
                    i.to_string(),
                    SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
                )?;
                zip.write_all(bytes)?;
            }
            let bytes = zip.finish()?.into_inner();
            total = bytes.len();
            meta = total - raw;
            fs::write(path, bytes)?;
        } else if mode.ends_with("tar") {
            let mut tar = tar::Builder::new(vec![]);
            for (i, bytes) in entries.iter().enumerate() {
                let mut h = tar::Header::new_ustar();
                h.set_size(bytes.len() as u64);
                h.set_mode(0o644);
                tar.append_data(&mut h, i.to_string(), bytes.as_slice())?;
            }
            let bytes = zstd::bulk::compress(&tar.into_inner()?, 3)?;
            total = bytes.len();
            ec = total as f64;
            fs::write(path, bytes)?;
        } else {
            for (i, x) in entries.iter().enumerate() {
                fs::write(dir.join(i.to_string()), x)?
            }
        }
        Ok(Size {
            total: total + prob,
            meta: meta + prob,
            prob,
            min: 0,
            ec: ec + (if mode.ends_with("zip") { meta } else { 0 }) as f64 + prob as f64,
        })
    }
}
pub(super) fn decode(mode: &str, bytes: Vec<u8>, side: u32, i: usize) -> Result<Vec<u8>> {
    if mode.ends_with("tar") {
        let mut archive = tar::Archive::new(zstd::stream::read::Decoder::new(Cursor::new(bytes))?);
        for entry in archive.entries()? {
            let mut e = entry?;
            if e.path()?.as_ref() == Path::new(&i.to_string()) {
                let mut out = vec![];
                e.read_to_end(&mut out)?;
                if mode == "tar" {
                    if !out.starts_with(&side.to_le_bytes()) {
                        return Err("wrong geometry".into());
                    }
                    return Ok(out.split_off(4));
                }
                return Ok(out);
            }
        }
        return Err("no member".into());
    }
    match mode {
        "png" | "png-code" | "zip" => crate::dataset::decode_square(&bytes, side),
        "webp" => {
            let mut decoder = WebPDecoder::new(Cursor::new(bytes))?;
            if decoder.dimensions() != (side, side) || decoder.is_lossy() {
                return Err("wrong WebP".into());
            }
            let mut pixels = vec![0; 3 * (side as usize).pow(2)];
            decoder.read_image(&mut pixels)?;
            Ok(pixels)
        }
        "rgb-zstd" if bytes.starts_with(&side.to_le_bytes()) => Ok(zstd::bulk::decompress(
            &bytes[4..],
            3 * (side as usize).pow(2),
        )?),
        "source" | "source-zip" => Ok(bytes),
        _ => Err("unknown codec".into()),
    }
}
pub(super) fn sample(args: &[String]) -> Result<()> {
    let [path, seed, output] = args else {
        return Err("sample bundle seed new-output.rgb".into());
    };
    let (mut archive, w) = Indexed::embedded(Path::new(path))?;
    let (index, rgb) = archive.random(&w, &mut seed.parse()?)?;
    fs::File::create_new(output)?.write_all(&rgb)?;
    println!("{index}");
    Ok(())
}
#[test]
fn embedded_roundtrip() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("ap42-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let data = vec![vec![5; 12288], vec![3; 12288], vec![5; 12288]];
    let w = Weights::new(vec![0, 0, 1])?;
    let size = Deployment {
        dir: &dir,
        mode: "robust",
        data: &data,
        side: 64,
        w: &w,
    }
    .encode()?;
    let path = dir.join("bundle");
    let (mut file, parsed) = Indexed::embedded(&path)?;
    assert_eq!(file.random(&parsed, &mut 41)?, (2, data[2].clone()));
    let bytes = fs::read(&path)?;
    assert_eq!(bytes.len(), size.total);
    assert_eq!(parsed.values, w.values);
    let end = bytes.len() - 25;
    for cut in [0, 1, 24, 25, 26] {
        fs::write(&path, &bytes[..bytes.len() - cut])?;
        assert_eq!(Indexed::embedded(&path).is_ok(), cut == 0);
    }
    for bad in [[0, 0, 0], [u64::MAX, 1, 0]] {
        let mut x = bytes[..end].to_vec();
        x.extend(bad.into_iter().flat_map(u64::to_le_bytes));
        x.push(3);
        fs::write(&path, x)?;
        assert!(Indexed::embedded(&path).is_err());
    }
    let mut x = bytes;
    x[1..5].fill(255);
    fs::write(&path, x)?;
    assert!(Indexed::embedded(&path).is_err());
    fs::remove_dir_all(dir)?;
    Ok(())
}
