# Alpha release process

Version 0.1.0-alpha.1, proposed tag v0.1.0-alpha.1. All four public-facing crates use this version and exact internal registry requirements alongside local paths. The dependency order is aleapix-format, aleapix-core, then aleapix (facade) and aleapix-cli in either order. The CLI executable is aleapix. The research and fuzz packages remain private.

**Registry publication completed for 0.1.0-alpha.1.** All four versions were published and verified from clean source commit `0df1760fbebdc7dcf1af82b79c0fcba9527b1156`. The [publication record](../results/ALPHA_RELEASE_REVIEW.md#17-owner-authorized-cratesio-publication) includes the exact checksums and independent installation results. The publication commands below describe the completed procedure. Retain the existing published versions. The owner subsequently authorized and verified the [GitHub prerelease](https://github.com/ttp2410/aleapix/releases/tag/v0.1.0-alpha.1), including the macOS ARM64 archive and [SHA256SUMS](https://github.com/ttp2410/aleapix/releases/download/v0.1.0-alpha.1/SHA256SUMS). The annotated tag points to the same exact publication source commit. These commands record the release procedure for traceability.

## Reproduce local preparation

Use Rust 1.99.1, from the repository root. Each validation output directory must be new.

```sh
python3 scripts/validate_release.py results/alpha-repeat
cargo test --release --locked -p aleapix-cli --test release_smoke -- --nocapture
cargo run --locked --example quick_start -- /tmp/aleapix-quick-start.alp
cargo install --path crates/aleapix-cli --locked
cargo package --workspace --locked --allow-dirty
cargo publish --dry-run -p aleapix-format --locked --allow-dirty
cargo package -p aleapix-core --list --locked --allow-dirty
cargo package -p aleapix-cli --list --locked --allow-dirty
cargo package -p aleapix --list --locked --allow-dirty
```

The extended target can be run with the installed cargo-fuzz and nightly:

```sh
python3 scripts/prepare_release_fuzz.py
cargo +nightly fuzz run release_archive fuzz/corpus/release -- -max_total_time=60 -max_len=65536 -rss_limit_mb=512 -timeout=5
```

A macOS arm64 staging build and artifact can be recreated with a new notice directory and output name:

```sh
cargo build --workspace --release --locked --target-dir target/alpha-release-build
python3 scripts/collect_release_notices.py /tmp/aleapix-notices
python3 scripts/build_release_artifact.py target/alpha-release-build/release/aleapix /tmp/aleapix-notices /tmp/aleapix-v0.1.0-alpha.1-macos-aarch64.tar.gz
shasum -a 256 /tmp/aleapix-v0.1.0-alpha.1-macos-aarch64.tar.gz
```

The artifact script checks the extracted executable with the release smoke test and preserves the project and dependency notices. No public registry access is needed for local workspace execution with dependencies cached.

## Owner-authorized remote validation

The reviewed implementation and research history were committed on `codex/alpha-release-validation` and [PR #1](https://github.com/ttp2410/aleapix/pull/1) was merged into main. The fully merged validation branch was subsequently deleted. The following commands record the historical validation workflow. Use main and the recorded CI runs for the published alpha.

```sh
git switch codex/alpha-release-validation
git status --short --ignored
git diff --cached --stat
git diff --cached --check
git push origin codex/alpha-release-validation
gh run list --branch codex/alpha-release-validation
```

Review the specific run with `gh run view RUN_ID` and `gh run watch RUN_ID --exit-status`. Verify all jobs on Ubuntu, Windows and macOS 15 Intel with Rust 1.99.1. Local macOS ARM64 validation is recorded separately. Recheck public name availability immediately before publication. Review historical machine-local paths and Git author metadata with the owner before making the repository public.

## Owner-authorized publication

The four runtime manifests now explicitly allow crates.io publication. Research and fuzz packages retain `publish = false`. Cargo workspace packaging builds the four archives against a temporary local registry, while actual registry installation requires the predecessor versions to become available on crates.io. Obtain separate owner authorization for merging, public distribution, publication, tagging and release creation. Once remote validation has passed and main contains the exact authorized release commit:

```sh
git switch main
git pull --ff-only origin main
git status --short
cargo test --workspace --release --locked
cargo package -p aleapix-format --locked
cargo publish --dry-run -p aleapix-format --locked
cargo publish -p aleapix-format --locked
```

Wait until the exact version resolves from crates.io, then execute each pair in order after the dependency is available.

```sh
cargo publish --dry-run -p aleapix-core --locked
cargo publish -p aleapix-core --locked
cargo publish --dry-run -p aleapix --locked
cargo publish -p aleapix --locked
cargo publish --dry-run -p aleapix-cli --locked
cargo publish -p aleapix-cli --locked
```

The published alpha was built and checked from the exact registry source commit. The following records the tag and release operation. A future distribution must be freshly built and verified with its own checksums and notices. The historical pre-release checksums in results/alpha-release are retained for research provenance. The public release has its own verified SHA256SUMS.

```sh
git tag -a v0.1.0-alpha.1 0df1760fbebdc7dcf1af82b79c0fcba9527b1156 -m "Aleapix — First Experimental Alpha"
git push origin v0.1.0-alpha.1
gh release create v0.1.0-alpha.1 VERIFIED_DIST/aleapix-v0.1.0-alpha.1-macos-aarch64.tar.gz VERIFIED_DIST/SHA256SUMS --title "Aleapix — First Experimental Alpha" --notes-file docs/releases/v0.1.0-alpha.1.md --prerelease --verify-tag
```

The actual release was prepared as a draft, both uploaded assets were verified, and the pre-release was made public. See [the final review](../results/ALPHA_RELEASE_REVIEW.md#18-first-public-experimental-github-prerelease) for the recorded download verification. Keep the published tag and version history intact.

## Recovery

If a crate publishes and a dependent package fails, keep the published version and tag history intact. Determine whether the issue is registry propagation or a package/compile problem. Retry only unpublished packages when fixes require no change to published crates. If a published crate needs changes, prepare a new alpha version with consistent dependencies and fresh validation. Yanking a defective version requires owner review and does not remove existing locks. Avoid rewriting public history. An incorrect release artifact may be withdrawn and replaced only after owner approval and documentation of the replacement checksum. Do not overwrite published crate versions.
