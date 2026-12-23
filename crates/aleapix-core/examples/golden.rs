use aleapix_core::*;
fn main() -> Result<()> {
    let mut e = Encoder::new(EncodeOptions {
        profile: Profile::Fast,
        ..Default::default()
    });
    e.add_image(
        Image {
            width: 2,
            height: 1,
            channels: 3,
            pixels: vec![1, 2, 3, 4, 5, 6],
        },
        1,
    )?;
    e.write_to(std::env::args().nth(1).expect("destination"))
}
