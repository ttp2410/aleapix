# Alpha release process

Version 0.1.0-alpha.1, proposed tag v0.1.0-alpha.1. All four public-facing crates use this version and exact internal registry requirements alongside local paths. The dependency order is aleapix-format, aleapix-core, then aleapix (facade) and aleapix-cli in either order. The CLI executable is aleapix. The research and fuzz packages remain private.

## Reproduce local preparation

Use Rust 1.99.1, from the repository root. Each validation output directory must be new.

```sh
python3 scripts/validate_release.py results/alpha-repeat
cargo test --release --locked -p aleapix-cli --test release_smoke -- --nocapture
cargo run --locked --example quick_start -- /tmp/aleapix-quick-start.alp
cargo install --path crates/aleapix-cli --locked
cargo package -p aleapix-format --allow-dirty
cargo package -p aleapix-core --list --allow-dirty
cargo package -p aleapix-cli --list --allow-dirty
cargo package -p aleapix --list --allow-dirty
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

The implementation and research history are currently uncommitted on main. Review the staged-file inventory before any Git operation. The raw datasets are ignored. Preserve history and do not force push. After owner approval to create a validation branch and push code, the following commands provide the proposed route:

```sh
git switch -c codex/alpha-release-validation
git status --short --ignored
git add .github .gitignore Cargo.toml Cargo.lock README.md CHANGELOG.md CONTRIBUTING.md SECURITY.md LICENSE-APACHE LICENSE-MIT crates src examples scripts docs benchmarks experiments research results datasets/README.md fuzz/Cargo.toml fuzz/Cargo.lock fuzz/fuzz_targets fuzz/corpus
git diff --cached --stat
git diff --cached --check
git commit -m "Prepare experimental Aleapix alpha"
git push -u origin codex/alpha-release-validation
gh pr create --draft --base main --head codex/alpha-release-validation --title "Prepare experimental alpha" --body "Run the release validation matrix and review release gates."
gh run list --branch codex/alpha-release-validation
```

Review the specific run with gh run view RUN_ID and gh run watch RUN_ID --exit-status. Check each macOS, Linux and Windows job. Resolve failures before claiming platform support. CI is currently configured with 1.99.1 but actual runner toolchain availability remains to be demonstrated. The documentation URL points at the intended main branch after approved upload. Recheck public name availability immediately before publication.

## Owner-authorized publication

After review, approve and merge the validation changes. Obtain separate authorization for release/publication. Change only the four workspace crates' publish settings from false to the explicit crates-io registry, verify the license metadata and re-run the full checks. Review and commit those manifest changes on the final approved release branch. Once remote validation has passed and main contains the exact release commit:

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

After the corresponding crates are published and the validated artifact is reproduced from the final commit, create the tag and GitHub release only with authorization:

```sh
git tag -a v0.1.0-alpha.1 -m "Aleapix first experimental alpha"
git push origin v0.1.0-alpha.1
gh release create v0.1.0-alpha.1 results/alpha-release/aleapix-v0.1.0-alpha.1-macos-aarch64.tar.gz results/alpha-release/SHA256SUMS --title "Aleapix v0.1.0-alpha.1 — First Experimental Alpha" --notes-file docs/releases/v0.1.0-alpha.1.md --prerelease --verify-tag
```

Upload only artifacts built and smoke-tested for the final source, with matching checksums. Publish announcements only after confirming registry and artifact availability.

## Recovery

If a crate publishes and a dependent package fails, keep the published version and tag history intact. Determine whether the issue is registry propagation or a package/compile problem. Retry only unpublished packages when fixes require no change to published crates. If a published crate needs changes, prepare a new alpha version with consistent dependencies and fresh validation. Yanking a defective version requires owner review and does not remove existing locks. Avoid rewriting public history. An incorrect release artifact may be withdrawn and replaced only after owner approval and documentation of the replacement checksum. Do not overwrite published crate versions.
