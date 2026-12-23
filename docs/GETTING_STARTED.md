# Getting started

Install the published experimental alpha with Rust 1.99.1 and Cargo.

```sh
cargo install aleapix-cli --version 0.1.0-alpha.1 --locked
```

To install from a repository checkout, use the path-based command below.

```sh
cargo install --path crates/aleapix-cli --locked
aleapix pack ./images --profile robust --weights weights.json -o assets.alp
aleapix inspect assets.alp --json
aleapix extract assets.alp --index 0 -o first.png
aleapix random assets.alp --seed 42 -o selected.png
aleapix unpack assets.alp -o unpacked
aleapix verify assets.alp
```

Use a JSON array such as [80,15,5] matching the lexicographically sorted paths. Omit weights for uniform sampling. Every output path must be new. Unpack uses numbered filenames and requires a fresh directory. File extensions PNG/JPG/JPEG are accepted in a directory. Inputs with unsupported pixel formats produce errors.

Add the published facade to your Cargo project.

```toml
[dependencies]
aleapix = "=0.1.0-alpha.1"
```

```rust
use aleapix::{Archive, Encoder, EncodeOptions, Image, Result};
fn main() -> Result<()> {
    let mut encoder = Encoder::new(EncodeOptions::default());
    for (v, w) in [(20,80),(30,15),(40,5)] {
        encoder.add_image(Image { width: 2, height: 2, channels: 3, pixels: vec![v;12] }, w)?;
    }
    encoder.write_to("assets.alp")?;
    let mut archive = Archive::open("assets.alp")?;
    let (index, image) = archive.decode_random()?;
    println!("Selected {index}: {} bytes", image.pixels.len());
    archive.verify()
}
```
Use the same pattern for game skins, expression variants and product color variants. For deterministic draws, add `rand = "0.9"` to your dependencies and pass a seeded RNG to `decode_random_with`. For changed request weights use `decode_with_weights` with a compatible RNG. Changing weights in the serialized archive currently requires writing a new archive.

### Phase 5.1 options

```sh
aleapix pack ./images --profile robust --memory-mib 32 --webp --weights weights.json -o assets.alp
aleapix inspect assets.alp --json
aleapix random assets.alp --seed 42 -o selected.png
aleapix verify assets.alp
```

Omit --webp to retain the ALP 0.1 method family. WebP is considered only in non-Fast profiles. Memory MiB configures the candidate scratch and retained payload pool. The library equivalent is EncodeOptions with webp true and Limits.candidate_bytes set to the desired byte count. A selected WebP frame causes version 0.2 output. All supported pixels are exact, including transparent RGB in RGBA8.

## Alpha release preparation

The owner has approved MIT OR Apache-2.0. The local installation command above was verified using an isolated installation root. The library facade example lives in examples/quick_start.rs and runs with cargo run --example quick_start -- NEW_ARCHIVE. The four packages aleapix, aleapix-core, aleapix-format and aleapix-cli are published at 0.1.0-alpha.1. Registry-only API compilation and CLI installation passed on macOS ARM64. See [the alpha release review](../results/ALPHA_RELEASE_REVIEW.md#17-owner-authorized-cratesio-publication) for evidence and remaining GitHub release steps.
