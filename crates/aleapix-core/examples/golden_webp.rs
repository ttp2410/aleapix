//! Regenerate experimental ALP 0.2 WebP compatibility fixture.
use aleapix_core::{Entry, Limits, Result};
fn main() -> Result<()> {
    let mut frame = vec![];
    let pixels = [7, 8, 9, 0, 200, 1, 2, 255];
    image_webp::WebPEncoder::new(&mut frame)
        .encode(&pixels, 2, 1, image_webp::ColorType::Rgba8)
        .map_err(|e| aleapix_core::Error::Codec(e.to_string()))?;
    let entry = Entry {
        width: 2,
        height: 1,
        channels: 4,
        method: 6,
        weight: 1,
        frame: 0,
        auxiliary: 0,
        group: 0,
    };
    let bytes = aleapix_format::serialize(&[entry], &[frame], &Limits::default())?;
    let path = std::env::args().nth(1).expect("destination");
    use std::io::Write;
    std::fs::File::create_new(path)?.write_all(&bytes)?;
    Ok(())
}
