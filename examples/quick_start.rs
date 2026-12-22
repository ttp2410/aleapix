//! Demonstrates the public facade using three generated RGB images.
use aleapix::{Archive, EncodeOptions, Encoder, Image, Result};

fn main() -> Result<()> {
    let path = std::env::args().nth(1).expect("supply a new archive path");
    let mut encoder = Encoder::new(EncodeOptions::default());
    for (value, weight) in [(20, 80), (30, 15), (40, 5)] {
        encoder.add_image(
            Image {
                width: 2,
                height: 2,
                channels: 3,
                pixels: vec![value; 12],
            },
            weight,
        )?;
    }
    encoder.write_to(&path)?;
    let mut archive = Archive::open(&path)?;
    let (index, image) = archive.decode_random()?;
    println!("Selected {index}: {} bytes", image.pixels.len());
    archive.verify()
}
