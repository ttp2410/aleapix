# Aleapix

An adaptive lossless image-set compression and probability-aware random retrieval library written in Rust.

Aleapix stores ordered image collections and retrieval weights in one indexed ALP archive. It combines established compressors and image-set redundancy strategies so applications can reconstruct supported pixels and sample a logical image without the original files.

**Experimental alpha candidate 0.1.0-alpha.1.** ALP 0.1 and the optional WebP extension ALP 0.2 are experimental. The software is suitable for trusted research fixtures and application prototypes. Local macOS arm64 validation passed. Remote Linux, Windows and macOS 15 Intel validation passed using Rust 1.99.1. Hosted arm64 macOS jobs were cancelled before runner allocation.

## Installation

Require Rust 1.99.1 (verified toolchain) and a C toolchain for Zstandard. From a repository checkout:

```sh
cargo install --path crates/aleapix-cli --locked
aleapix --help
```

The package is named aleapix-cli and its executable is aleapix. After registry publication, the planned command is `cargo install aleapix-cli --version 0.1.0-alpha.1`. Registry installation is currently unavailable.

## CLI quick start

Place three static PNG or JPEG images inside a directory named images. Create weights.json with the JSON array `[80,15,5]`, matching lexicographically sorted paths. Omit the weights option for equal probabilities.

```sh
aleapix pack ./images --profile robust --weights weights.json -o demo.alp
aleapix inspect demo.alp --json
aleapix verify demo.alp
aleapix random demo.alp --seed 42 -o random.png
aleapix extract demo.alp --index 0 -o image.png
aleapix unpack demo.alp -o extracted
```

Output paths must be new. Add `--webp` to evaluate WebP Lossless, `--memory-mib 32` to set the accounted candidate pool, or `--progress` for encoding status. An archive that selects WebP uses ALP 0.2.

## Rust API quick start

From the repository root run the tested example with a new archive path.

```sh
cargo run --example quick_start -- sample.alp
```

For another local Cargo project use `aleapix = { path = "/path/to/aleapix" }` in its dependencies. Once the library is published the planned registry dependency is `aleapix = "0.1.0-alpha.1"`.

```rust
use aleapix::{Archive, EncodeOptions, Encoder, Image, Result};

fn main() -> Result<()> {
    let mut encoder = Encoder::new(EncodeOptions::default());
    for (value, weight) in [(20, 80), (30, 15), (40, 5)] {
        encoder.add_image(Image {
            width: 2, height: 2, channels: 3, pixels: vec![value; 12]
        }, weight)?;
    }
    encoder.write_to("assets.alp")?;
    let mut archive = Archive::open("assets.alp")?;
    let (index, image) = archive.decode_random()?;
    println!("Selected {index}: {} bytes", image.pixels.len());
    archive.verify()
}
```

Direct indexing and seeded sampling are described in [getting started](docs/GETTING_STARTED.md) and [API design](docs/API_DESIGN.md).

## Compression and pixel support

- Independent PNG and Zstandard, collective Zstandard, XOR reference encoding, exact deduplication, and optional independent WebP Lossless.
- RGB8, RGBA8 including fully transparent pixels, grayscale8, and mixed image dimensions. The CLI accepts static PNG/JPEG and rejects unsupported pixel representations.
- Embedded integer weights, deterministic sampling with a seed, individual indexed extraction, and SHA-256 frame/metadata checks.

| Profile | Meaning |
|---|---|
| Fast | Singleton Zstandard and limited search |
| Balanced | Uniform-access optimization within a storage allowance (default) |
| Compact | Minimum storage in the evaluated candidate family |
| Probability-aware | Minimize modeled weighted retrieval bytes |
| Robust | Choose a feasible weighted or uniform solution by weighted cost |

## Benchmark evidence

On an Apple M4 Pro with Rust 1.99.1, Phase 5.1 compared five profiles across 11 frozen Phase 5 collections, including mixed trios, duplicates, sprites, UI, product variants, noise and a 128-image collection. Normalized RGB8 pixels and complete serialized archive bytes were compared with PNG High and Zstandard level 3 settings held constant.

| Robust comparison | Phase 5 | Phase 5.1 | Encoding reduction |
|---|---:|---:|---:|
| Instrumented median | 44.39 ms | 26.11 ms | 41.18% |
| Matched atomic-write median | 42.26 ms | 27.56 ms | 34.79% |

Opt-in WebP reduced aggregate archive bytes by 12.21% on the same 11-collection panel. Storage advantages depend on redundancy and codec suitability. For unrelated images independent files can be more efficient. The probability-specific effect was small on some earlier confirmation panels. Read the complete [measured results](results/PHASE_5_1_REVIEW.md) and [reproduction instructions](docs/EXPERIMENTS.md). Historical external comparisons are clearly labeled in the report.

## Limitations

Supported normalized pixels are preserved. EXIF, ICC, original encoded input bytes and arbitrary sample formats are outside the current contract. The optimizer's modeled bytes and candidate pool are bounded as documented, with no hard total-process memory or physically measured disk I/O guarantee. SHA-256 provides corruption detection. The alpha has limited security testing and should be used with trusted inputs. Public format compatibility is experimental.

## Research and documentation

The [research index](research/README.md) links historical experiments and negative results. The research package stays separate from the runtime workspace.

- [Format specification](docs/FORMAT_SPECIFICATION.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Known limitations](docs/LIMITATIONS.md)
- [Release review](results/ALPHA_RELEASE_REVIEW.md)
- [Release notes](docs/releases/v0.1.0-alpha.1.md)

## Contributing and license

See [CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md) and [CHANGELOG.md](CHANGELOG.md). Project code is available under either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) at your option. Third-party content and datasets retain their respective terms.
