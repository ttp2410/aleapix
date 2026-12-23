# Experiments

The experimental CLI is a separate Rust package with its own lockfile. The [Phase 3 procedure](../docs/EXPERIMENTS.md#phase-3-adaptive-hybrid-compression) covers the Rust selection engine, the isolated process runner and held-out fixtures. The following commands reproduce the earlier baseline workflow.

From the repository root, with Rust 2024 support, a C compiler, and Python 3:

```sh
python3 experiments/fetch_assets.py datasets/phase2_1-assets
cargo build --release --locked --manifest-path experiments/Cargo.toml
experiments/target/release/aleapix-experiments prepare datasets/phase2_1 datasets/phase2_1-assets
experiments/target/release/aleapix-experiments run datasets/phase2_1 results/phase2_1-reproduction
```

Use fresh dataset and result directory names for each preparation or benchmark. `prepare <new-dataset-dir>` without an asset directory produces only the four original synthetic controls. The complete two-argument preparation produces ten collections. A successful run has `status.txt` containing `success` and a zero process exit code; an existing results directory is explicitly refused. The raw timings record the shuffled case and operation orders. The stored compile-time source manifest and executable digest identify the measured implementation.

See [the experiment protocol](../docs/EXPERIMENTS.md), [asset provenance](../datasets/README.md) and the [Phase 2.1 review](../results/PHASE_2_1_REVIEW.md).
