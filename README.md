<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/hero-dark.svg">
    <img alt="Aleapix" src="docs/assets/hero-light.svg" width="620">
  </picture>
</h1>

<h3 align="center">Multiple images. One archive.</h3>

<p align="center">An experimental Rust library and CLI for adaptive lossless image-set compression and probability-aware random retrieval.</p>

<p align="center">
  <a href="docs/releases/v0.1.0-alpha.1.md"><img alt="Experimental alpha 0.1.0-alpha.1" src="docs/assets/badge-alpha.svg"></a>
  <a href="docs/GETTING_STARTED.md"><img alt="Verified Rust 1.99.1" src="docs/assets/badge-rust.svg"></a>
  <a href="#contributing-and-license"><img alt="MIT OR Apache-2.0" src="docs/assets/badge-license.svg"></a>
</p>

<p align="center">
  <a href="#quick-start">Quick Start</a> ·
  <a href="#benchmarks">Benchmarks</a> ·
  <a href="#documentation">Documentation</a> ·
  <a href="#research">Research</a>
</p>

## From image set to archive

Aleapix packs related or unrelated images into a single indexed `.alp` file with embedded retrieval weights. The archive contains the data needed to reconstruct each supported image and retrieve it independently of the original files.

<picture>
  <source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/assets/workflow-mobile-dark.svg">
  <source media="(max-width: 600px)" srcset="docs/assets/workflow-mobile-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/workflow-dark.svg">
  <img alt="Illustrative workflow: three image inputs and weights enter adaptive packing, producing one self-contained ALP archive with compressed frames and an index. Decode by image index or weighted draw." src="docs/assets/workflow-light.svg" width="920">
</picture>

### Weighted random retrieval

Every logical image has an integer weight. A random draw selects an image with probability proportional to its weight. Direct index access is also available. Seeded draws make sampling reproducible.

<picture>
  <source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/assets/weighted-retrieval-mobile-dark.svg">
  <source media="(max-width: 600px)" srcset="docs/assets/weighted-retrieval-mobile-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/weighted-retrieval-dark.svg">
  <img alt="Illustrative sampling probabilities of Summit (80%, weight 80), Dusk (15%, weight 15) and Coast (5%, weight 5)." src="docs/assets/weighted-retrieval-light.svg" width="920">
</picture>

## Features

| Capability | Details |
| --- | --- |
| **Adaptive compression** | Selects among independent PNG/Zstandard, collective Zstandard, XOR reference encoding and exact deduplication. Optional independent WebP Lossless uses ALP 0.2 when selected. |
| **Exact supported pixels** | RGB8, RGBA8 (including hidden RGB at zero alpha), grayscale8 and mixed image dimensions. The CLI accepts static PNG/JPEG inputs. |
| **Indexed and random access** | Extract individual images or sample with embedded integer weights and an optional seed. |
| **Configurable trade-offs** | Fast, Balanced (default), Compact, Probability-aware and Robust profiles target different storage and modeled retrieval costs. |
| **Integrity and resource limits** | SHA-256 metadata/frame checks, configurable decoding limits and bounded candidate-payload accounting. |

See [profiles and API design](docs/API_DESIGN.md) for selection behavior and [format specification](docs/FORMAT_SPECIFICATION.md) for archive versions and methods.

## Quick Start

### Install from crates.io

Requires the verified Rust 1.99.1 toolchain and a C toolchain for Zstandard. Aleapix **0.1.0-alpha.1** is an experimental alpha published on crates.io.

```sh
cargo install aleapix-cli --version 0.1.0-alpha.1 --locked
aleapix --help
```

[aleapix-cli on crates.io](https://crates.io/crates/aleapix-cli/0.1.0-alpha.1) · [Library on crates.io](https://crates.io/crates/aleapix/0.1.0-alpha.1) · [GitHub pre-release](https://github.com/ttp2410/aleapix/releases/tag/v0.1.0-alpha.1)

Apple Silicon macOS users can also download the [verified ARM64 archive](https://github.com/ttp2410/aleapix/releases/download/v0.1.0-alpha.1/aleapix-v0.1.0-alpha.1-macos-aarch64.tar.gz) and [SHA256SUMS](https://github.com/ttp2410/aleapix/releases/download/v0.1.0-alpha.1/SHA256SUMS). See the [release notes](docs/releases/v0.1.0-alpha.1.md) for verification and extraction commands.

### Build from source

```sh
git clone https://github.com/ttp2410/aleapix.git
cd aleapix
cargo install --path crates/aleapix-cli --locked
```

### CLI

Try the included [original demo images](docs/assets/demo/) using weights `[80, 15, 5]` in lexicographic filename order. Run from the repository root with fresh output paths.

```sh
aleapix pack docs/assets/demo --profile robust --progress \
  --weights docs/assets/demo/weights.json -o demo.alp
aleapix inspect demo.alp --json
aleapix verify demo.alp
aleapix random demo.alp --seed 42 -o random.png
aleapix extract demo.alp --index 0 -o image.png
aleapix unpack demo.alp -o extracted
```

<p align="center">
  <img src="docs/assets/terminal-demo.gif" alt="Recorded Aleapix CLI output: pack three demo images, verify the ALP archive and run a seeded random draw." width="920">
  <br>
  <sub>Playback of an actual CLI run using the bundled illustrative images. <a href="docs/assets/terminal-demo.txt">Recorded transcript</a>.</sub>
</p>

Use your own directory of PNG/JPEG images in place of `docs/assets/demo`. Omit `--weights` for equal probabilities. Pass `--webp` to evaluate WebP Lossless, or `--memory-mib 32` to configure the accounted candidate pool. Output paths must be new.

### Rust API

Use the published `aleapix` facade in your own Cargo project.

```toml
[dependencies]
aleapix = "=0.1.0-alpha.1"
```

```rust
use aleapix::{Archive, EncodeOptions, Encoder, Image, Result};

fn main() -> Result<()> {
    let mut encoder = Encoder::new(EncodeOptions::default());
    for (value, weight) in [(20, 80), (30, 15), (40, 5)] {
        encoder.add_image(Image {
            width: 2,
            height: 2,
            channels: 3,
            pixels: vec![value; 12],
        }, weight)?;
    }
    encoder.write_to("assets.alp")?;

    let mut archive = Archive::open("assets.alp")?;
    let (index, image) = archive.decode_random()?;
    println!("Selected {index}: {} bytes", image.pixels.len());
    archive.verify()
}
```

Run the equivalent checked-in [example](examples/quick_start.rs) from the Aleapix repository.

```sh
cargo run --locked --example quick_start -- sample.alp
```

For explicit indexing, seeded RNGs and runtime weight overrides, see the [developer guide](docs/GETTING_STARTED.md).

## Benchmarks

<picture>
  <source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/assets/benchmarks-mobile-dark.svg">
  <source media="(max-width: 600px)" srcset="docs/assets/benchmarks-mobile-light.svg">
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/benchmarks-dark.svg">
  <img alt="Phase 5.1 measured Robust results: matched atomic-write median encoding 42.26 ms to 27.56 ms, 34.79% lower. Aggregate archive size 5,497,124 bytes to 4,825,714 bytes with opt-in WebP, 12.21% lower." src="docs/assets/benchmarks-light.svg" width="920">
</picture>

| Verified comparison | Reference | Phase 5.1 | Reduction |
| --- | ---: | ---: | ---: |
| Matched atomic-write median | 42.26 ms | 27.56 ms | **34.79%** |
| Instrumented median | 44.39 ms | 26.11 ms | 41.18% |
| Aggregate archive bytes, opt-in WebP | 5,497,124 | 4,825,714 | **12.21%** |

Measurements use the Robust profile on 11 frozen collections, two observations per collection and variant, Apple M4 Pro, Rust 1.99.1, normalized RGB8 and complete serialized archive sizes. Original-family comparisons hold PNG High and Zstandard level 3 constant. The instrumented encoding comparison uses different write paths. The atomic-write repeat controls that difference. Opt-in WebP expands the candidate family and can increase decoding latency.

Storage benefits vary by content and workload. Independent codecs can be more efficient, particularly for unrelated inputs. Earlier experiments found limited general advantage from probability-aware compression. External codec measurements are historical and were not freshly rerun for Phase 5.1.

[Full Phase 5.1 assessment](results/PHASE_5_1_REVIEW.md) · [Atomic-write data](results/phase5_1/atomic.csv) · [Matched raw data](results/phase5_1/matched/raw.csv) · [Reproduction methodology](docs/EXPERIMENTS.md#phase-51-matched-benchmark)

## Practical use cases

| Candidate workload | Why investigate Aleapix? |
| --- | --- |
| Game sprites and skins | Repeated frames and color variants can share compressed representations. |
| Product image variants | Package related views and assign higher weights to frequently displayed images. |
| UI assets and themes | Group similar screenshots or themed variants with indexed access. |
| Research workloads | Compare storage and retrieval under reproducible, configurable access distributions. |

Results depend on redundancy, input geometry and access patterns. See the [practical evaluation](docs/PRACTICAL_USE_CASES.md) and [Phase 4.2 results](results/PHASE_4_2_REVIEW.md).

## Research

Aleapix explores inter-image redundancy, adaptive method selection and the trade-off between complete archive size and expected retrieval cost. Its experimental optimizer combines established compression techniques and a bounded candidate search. Research code, frozen manifests, negative results and source snapshots are preserved separately from the runtime library.

| Research area | Evidence |
| --- | --- |
| Problem definition and related work | [Proposal](docs/PROPOSAL.md) · [Literature](docs/LITERATURE.md) |
| Controlled baselines and adaptive selection | [Phase 2.1](results/PHASE_2_1_REVIEW.md) · [Phase 3.1](results/PHASE_3_1_REVIEW.md) |
| Probability-aware optimization | [Probability model](docs/PROBABILITY_MODEL.md) · [Practical validation](results/PHASE_4_2_REVIEW.md) |
| Format and runtime engineering | [Phase 5](results/PHASE_5_REVIEW.md) · [Phase 5.1](results/PHASE_5_1_REVIEW.md) |

[Complete research index](research/README.md) · [Experiment protocols and data provenance](docs/EXPERIMENTS.md)

## Documentation

- [Getting started](docs/GETTING_STARTED.md) · [Rust API](docs/API_DESIGN.md) · [Architecture](docs/ARCHITECTURE.md)
- [ALP format specification](docs/FORMAT_SPECIFICATION.md) · [Reliability](docs/RELIABILITY.md) · [Known limitations](docs/LIMITATIONS.md)
- [Alpha release notes](docs/releases/v0.1.0-alpha.1.md) · [Release checklist and CI evidence](docs/RELEASE_CHECKLIST.md) · [Release review](results/ALPHA_RELEASE_REVIEW.md)

## Limitations

- ALP 0.1 and opt-in ALP 0.2 are experimental. Future versions may change format and API compatibility.
- Exact preservation covers supported normalized pixels. Original encoded bytes, arbitrary metadata (EXIF/ICC) and unsupported pixel formats are outside the current contract.
- Bounded optimization can miss the global optimum. The candidate memory pool excludes total process memory, and modeled access bytes differ from measured physical disk I/O.
- SHA-256 detects corruption. Producer authentication is outside scope. Use the alpha with trusted inputs.
- Research results are conditional on the measured workloads. See [known limitations](docs/LIMITATIONS.md) for more detail.

## Contributing and license

Contributions and reproducible measurements are welcome. See [contribution guidelines](CONTRIBUTING.md), [security reporting](SECURITY.md) and the [changelog](CHANGELOG.md).

Project code is dual-licensed under [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE). Third-party content and datasets retain their respective terms. The README illustrations and bundled demo images are original project assets.
