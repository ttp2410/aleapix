use aleapix_core::{Archive, EncodeOptions, Encoder, Image, Profile};
use clap::{Parser, Subcommand, ValueEnum};
use rand::{SeedableRng, rngs::StdRng};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[derive(Parser)]
#[command(version, about = "Experimental lossless weighted image archives")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}
#[derive(Clone, Copy, ValueEnum)]
enum Policy {
    Fast,
    Balanced,
    Compact,
    ProbabilityAware,
    Robust,
}
impl From<Policy> for Profile {
    fn from(p: Policy) -> Self {
        match p {
            Policy::Fast => Self::Fast,
            Policy::Balanced => Self::Balanced,
            Policy::Compact => Self::Compact,
            Policy::ProbabilityAware => Self::ProbabilityAware,
            Policy::Robust => Self::Robust,
        }
    }
}
#[derive(Subcommand)]
enum Command {
    Pack {
        input: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(long)]
        weights: Option<PathBuf>,
        #[arg(long, value_enum, default_value = "balanced")]
        profile: Policy,
        /// Enable experimental WebP candidate (ALP 0.2 if selected).
        #[arg(long)]
        webp: bool,
        /// Accounted candidate payload and scratch pool in MiB.
        #[arg(long,default_value_t=64,value_parser=clap::value_parser!(u16).range(1..=1024))]
        memory_mib: u16,
        /// Report input and encoding progress to stderr.
        #[arg(long)]
        progress: bool,
    },
    Inspect {
        archive: PathBuf,
        #[arg(long)]
        json: bool,
    },
    Extract {
        archive: PathBuf,
        #[arg(long)]
        index: usize,
        #[arg(short, long)]
        output: PathBuf,
    },
    Random {
        archive: PathBuf,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(short, long)]
        output: PathBuf,
    },
    Unpack {
        archive: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
    },
    Verify {
        archive: PathBuf,
    },
}
fn read_image(path: &Path) -> Result<Image> {
    let reader = image::ImageReader::open(path)?.with_guessed_format()?;
    if !matches!(
        reader.format(),
        Some(image::ImageFormat::Png | image::ImageFormat::Jpeg)
    ) {
        return Err("only PNG and JPEG supported".into());
    }
    // Reject animated PNG before DynamicImage decoding.
    if reader.format() == Some(image::ImageFormat::Png) {
        let decoder =
            image::codecs::png::PngDecoder::new(std::io::BufReader::new(fs::File::open(path)?))?;
        if decoder.is_apng()? {
            return Err("animated PNG unsupported".into());
        }
    }
    let mut reader = reader;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 << 20);
    reader.limits(limits);
    let image = reader.decode()?;
    let width = image.width();
    let height = image.height();
    let (channels, pixels) = match image {
        image::DynamicImage::ImageLuma8(x) => (1, x.into_raw()),
        image::DynamicImage::ImageRgb8(x) => (3, x.into_raw()),
        image::DynamicImage::ImageRgba8(x) => (4, x.into_raw()),
        _ => return Err("unsupported pixel representation".into()),
    };
    Ok(Image {
        width,
        height,
        channels,
        pixels,
    })
}
fn write_png(path: &Path, i: Image) -> Result<()> {
    use image::ImageEncoder;
    let color = match i.channels {
        1 => image::ExtendedColorType::L8,
        3 => image::ExtendedColorType::Rgb8,
        4 => image::ExtendedColorType::Rgba8,
        _ => return Err("unsupported color".into()),
    };
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    image::codecs::png::PngEncoder::new(&mut tmp)
        .write_image(&i.pixels, i.width, i.height, color)?;
    tmp.flush()?;
    tmp.persist_noclobber(path)?;
    Ok(())
}
fn run() -> Result<()> {
    match Cli::parse().command {
        Command::Pack {
            input,
            output,
            weights,
            profile,
            webp,
            memory_mib,
            progress,
        } => {
            let mut paths = fs::read_dir(input)?
                .map(|r| r.map(|e| e.path()))
                .collect::<std::io::Result<Vec<_>>>()?;
            paths.retain(|p| {
                p.is_file()
                    && p.extension().and_then(|x| x.to_str()).is_some_and(|x| {
                        matches!(x.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg")
                    })
            });
            paths.sort();
            let w: Vec<u64> = if let Some(p) = weights {
                serde_json::from_slice(&fs::read(p)?)?
            } else {
                vec![1; paths.len()]
            };
            if w.len() != paths.len() {
                return Err("weights must match sorted image count".into());
            }
            let mut e = Encoder::new(EncodeOptions {
                profile: profile.into(),
                webp,
                limits: aleapix_core::Limits {
                    candidate_bytes: usize::from(memory_mib) << 20,
                    ..Default::default()
                },
                ..Default::default()
            });
            for (i, (path, w)) in paths.iter().zip(w).enumerate() {
                if progress {
                    eprintln!("Reading image {} of {}", i + 1, paths.len())
                }
                e.add_image(read_image(path)?, w)?
            }
            if progress {
                eprintln!("Selecting compression and writing archive")
            }
            e.write_to(output)?;
            if progress {
                eprintln!("Archive complete")
            }
        }
        Command::Inspect { archive, json } => {
            let a = Archive::open(archive)?;
            let m = a.metadata();
            let pixel_bytes = m
                .entries
                .iter()
                .map(|e| e.width as u64 * e.height as u64 * e.channels as u64)
                .sum::<u64>();
            let info = serde_json::json!({"format_version":format!("0.{}",m.minor_version),"image_count":a.image_count(),"groups":m.entries.last().unwrap().group+1,"archive_bytes":m.size,"metadata_bytes":m.header_bytes,"pixel_bytes":pixel_bytes,"expected_retrieval_bytes":a.expected_bytes(&a.weights())?,"images":m.entries.iter().enumerate().map(|(i,e)|serde_json::json!({"index":i,"width":e.width,"height":e.height,"channels":e.channels,"weight":e.weight,"method":e.method,"group":e.group,"payload_bytes":a.payload_bytes(i).unwrap()})).collect::<Vec<_>>()});
            if json {
                println!("{}", serde_json::to_string_pretty(&info)?)
            } else {
                println!(
                    "ALP 0.{} | {} images | {} bytes | {} metadata bytes | {} raw pixel bytes",
                    m.minor_version,
                    a.image_count(),
                    m.size,
                    m.header_bytes,
                    pixel_bytes
                );
                for v in info["images"].as_array().unwrap() {
                    println!("{v}")
                }
            }
        }
        Command::Extract {
            archive,
            index,
            output,
        } => write_png(&output, Archive::open(archive)?.decode(index)?)?,
        Command::Random {
            archive,
            seed,
            output,
        } => {
            let mut a = Archive::open(archive)?;
            let (i, p) = if let Some(s) = seed {
                a.decode_random_with(&mut StdRng::seed_from_u64(s))?
            } else {
                a.decode_random()?
            };
            write_png(&output, p)?;
            println!("{i}")
        }
        Command::Unpack { archive, output } => {
            let mut a = Archive::open(archive)?;
            fs::create_dir(&output)?;
            for i in 0..a.image_count() {
                write_png(&output.join(format!("{i:06}.png")), a.decode(i)?)?
            }
        }
        Command::Verify { archive } => {
            Archive::open(archive)?.verify()?;
            println!("Verified")
        }
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("aleapix: {e}");
        std::process::exit(1)
    }
}
