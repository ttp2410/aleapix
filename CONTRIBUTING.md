# Contributing

Aleapix is an experimental engineering and research project. Start with a focused issue describing the bug, practical workload, format question or proposed experiment. Include the ALP version, Rust version, operating system and reproduction command. Avoid posting private images or unlicensed datasets.

Run the release checks locally with Rust 1.99.1:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --release --locked
cargo doc --workspace --no-deps --locked
```

Compression and format changes should include exact pixel and compatibility tests. Describe any resource implications and keep scientific claims tied to measurements. Use fresh result directories, fixed manifests, seeded workloads and explicit comparisons. Preserve adverse cases. The historical protocols are in docs/EXPERIMENTS.md and the research index.

Format proposals should state the version/feature compatibility impact, metadata costs, malformed structure handling and fixture strategy. Reports of practical use should include original source type, normalized pixel geometry, codec settings, storage and retrieval conditions. Contributions to project code are submitted under the project's MIT OR Apache-2.0 terms unless agreed otherwise.
