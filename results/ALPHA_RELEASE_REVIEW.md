# Aleapix alpha release review

## 1. Executive summary

Aleapix 0.1.0-alpha.1 passed the local pre-release suite on macOS arm64 and a local distribution candidate was built, extracted and smoke-tested. The repository owner explicitly selected MIT OR Apache-2.0. License texts are installed at the root and in each intended public crate. The extended fuzz campaign completed 3,160,942 executions in 61 seconds without a reported crash or timeout. The remote retry passed Linux, Windows and Intel macOS (section 15). The subsequent public repository approval, registry publication and independent verification are recorded in section 17. The owner subsequently authorized the [first public GitHub prerelease](https://github.com/ttp2410/aleapix/releases/tag/v0.1.0-alpha.1), with verified artifact details in section 18.

## 2. Version and format

All four runtime workspace packages use 0.1.0-alpha.1, Rust edition 2024, and rust-version 1.99.1 as the conservative locally verified minimum. Earlier compiler versions were not tested. ALP 0.1 supports methods 1–5, while ALP 0.2 enables independent lossless WebP as method 6 with feature flags 1. The reader recognizes both supported versions. Golden source fixtures remain unchanged. See [the specification](../docs/FORMAT_SPECIFICATION.md).

## 3. Completed checks

The audit found no AGENTS.md in the repository or its immediate parent, and the initial audit took place before project files were committed on the validation branch. Prior research files remain available. The manifest review fixed path-only dependencies by pinning the exact version alongside each path, added repository/documentation URLs, metadata and explicit root-anchored package include rules. The local CLI and Rust API smoke examples passed. The registry documentation URL refers to the intended repository docs after upload.

## 4. Local validation

All six final workspace commands exited zero. The current suite has 12 tests per debug and release profile, including the added release smoke. Evidence is in [final validation](alpha-release/final/validation.tsv) and the corresponding logs. The release smoke test generates heterogeneous RGB8, RGBA8 and grayscale8 PNGs with hidden RGB under zero alpha, checks metadata and embedded weights, deletes the input directory and manifest, verifies, extracts by index, samples twice with the same seed, unpacks and compares every pixel. Both ALP fixture versions are verified. Existing-output writes, invalid index and corrupted payloads fail as expected. The restored original files are compared before refusal. See [the extracted artifact test log](alpha-release/artifact-smoke.log). Core tests cover malformed and repaired-digest metadata, limits, zero/overflowing weights, sampling and all compression profiles. Local install and example execution are in [install log](alpha-release/local-install.log) and [example log](alpha-release/example.log).

## 5. Cross-platform CI

macOS arm64 is locally verified on macOS 27.2.1 (26B131), Rust 1.99.1 and Cargo 1.99.1. The CI matrix covers macOS, Linux and Windows, requests Rust 1.99.1, runs the full supported test suite, smoke test, independent format package build and package listings. The owner subsequently authorized the validation branch and draft PR. The remote ARM64 macOS jobs were cancelled before runner allocation. The Intel macOS runner retry and Linux/Windows jobs passed every required check, including Rust 1.99.1 installation. No distribution binaries for those additional platforms have been prepared. See section 15.

## 6. Extended fuzzing

The original Phase 5.1 fuzz target and corpus are preserved. A separate release harness uses valid golden, delta, dedup and truncated seeds. It fuzzes full opening, all indexed decodes, expected bytes and verification with strict image, byte and group limits. For a second execution path it repairs in-bounds frame hashes and the metadata table digest so changed payloads can reach codec parsing. Cargo-fuzz 0.13.1, Rust nightly 1.103.0-nightly and libFuzzer ran for 61 seconds with max_len 65,536, RSS limit 512 MB and five-second timeout.

| Metric | Result |
|---|---:|
| Executions | 3,160,942 |
| Duration | 61 s |
| Reported coverage counters | 1,357 |
| Features | 3,417 |
| Final corpus | 309 / 88 KiB |
| Reported peak RSS | 355 MB |
| Reported crashes / timeouts | 0 / 0 |

The [log](alpha-release/fuzz-release.log) and generated corpus remain available. The campaign is bounded testing, with no claim of comprehensive security. Phase 5.1's earlier 3,825,318 executions remain separate.

## 7. Package validation

The registry API returned HTTP 404 for aleapix, aleapix-core, aleapix-format and aleapix-cli during this check. These exact names were absent at query time, with reservation and ownership still subject to registry rules. The [package status](alpha-release/package-status.tsv) records all results. Package listings of all four passed after anchoring include patterns to the crate root. Historical data, benchmarks, release archives, generated notices outside the crate and fuzz artifacts are excluded. Licenses and fixtures are included. An initial root include pattern picked up nested license notices; the final anchored allowlist fixed this.

aleapix-format packaged and compiled from its packaged source successfully. aleapix-core, aleapix-cli and aleapix package validation fails because their exact registry-pinned predecessor packages do not exist yet. This is an unpublished dependency resolution failure, not a local compilation failure. A workspace package attempt also stopped on the missing predecessor. No dependency override masked the issue. Standalone cargo package is the equivalent packaging check for format. Publication dry run is deferred until publication settings are enabled with authorization. The dependency order is format, core, then facade and CLI. At that stage all packages used `publish = false`. See section 16 for the subsequent preparation and successful workspace package build.

## 8. Distribution artifact

A fresh release compilation with normal Cargo invocation produced the Mach-O arm64 binary (2,862,880 bytes) without the old libLLVM stripping warning. The earlier warning involved the rust-objcopy runtime lookup of libLLVM.dylib. The stable toolchain now has the library installed and the fresh workspace build completed successfully. No manual stripping or unsupported compiler modification was used. Runtime dynamic dependencies are macOS libiconv and libSystem; image-webp and the Zstandard native backend are compiled into the binary. Actual build details are recorded in [build-info](alpha-release/build-info.txt).

The sole prepared distribution is aleapix-v0.1.0-alpha.1-macos-aarch64.tar.gz (1,236,668 bytes). It contains the CLI, release notes, both project licenses and upstream dependency notices, with no research assets. The binary was extracted from the tarball, compared by SHA-256 to the fresh build, checked using codesign --verify and passed the full CLI smoke test. The local artifact is downloadable from the workspace, with checksum in [SHA256SUMS](alpha-release/SHA256SUMS). It is ignored by Git pending explicit distribution authorization. No artifacts for unverified platforms were produced.

## 9. Documentation

The [README](../README.md) includes local installation, complete CLI and Rust quick starts, profile descriptions, limitations, license and verified benchmark results. The 41.18% instrumented encoding gain and the stricter 34.79% atomic comparison are paired. The Phase 5.1 WebP aggregate reduction is 12.21% across 11 collections. No external baseline was freshly re-benchmarked for this packaging phase. Release notes, contribution and security guidance, issue/PR templates, research index and release process are prepared. Security guidance requests a private channel without inventing an owner address.

## 10. License status

Owner decision: MIT OR Apache-2.0. The approved dual license applies to project code. The root and crate copies contain the two license texts. The [decision comparison](../docs/LICENSE_DECISION.md) explains the alternatives and source links. The [dependency inventory](alpha-release/dependency-licenses.tsv) covers 90 non-workspace package declarations from the workspace snapshot. The collected notice inventory records 90 entries including platform variants. The distribution copies upstream license and author notices, including Unicode notices and native Zstandard licenses. Permissive compatible alternatives exist in the recorded declarations. r-efi offers LGPL as an alternative and is absent from the macOS target graph. Its cached package contains authors and a license declaration, but no standalone license text. Reassess all dependency notices for additional targets. Dataset and original asset licenses remain independent.

## 11. Known limitations

The archive and API remain experimental. Supported normalized pixels are preserved. Original encoded bytes, unsupported sample types and arbitrary metadata remain outside the contract. Candidate cache memory controls retained payload and scratch rather than total RSS. Checksums detect corruption without authenticating a producer. Fuzz testing cannot establish unrestricted hostile-input security. Independent codecs remain competitive and probability-aware improvements are conditional.

## 12. Remaining blockers

Remote Linux, Windows and Intel macOS checks passed. Hosted ARM64 macOS runner checks were cancelled for capacity, but local ARM64 validation passed. Explicit release authorization is still absent. Live registry installation and sequential publication checks require each predecessor version to become available on crates.io. Section 16 records the subsequent full workspace package verification. All local supported correctness checks passed. A project license is now approved. Release documentation and proposed commands are ready for owner review.

## 13. Exact publication steps

Follow [RELEASE_PROCESS.md](../docs/RELEASE_PROCESS.md). The plan provides local validation, approved Git staging and CI branch commands, registry dry runs in dependency order, tag and prerelease commands, artifact checks and recovery for partial publication. The authorized validation commits, branch push and draft PR were performed. No merge, tag, crate publication or GitHub Release was performed.

## 14. Recommendation

GO for the verified local experimental macOS arm64 alpha candidate. NO-GO for public release pending sequential package verification and explicit owner authorization. The local artifact and its checksum are prepared for review.

## 15. Owner-authorized remote validation follow-up

The owner authorized creating, committing and pushing codex/alpha-release-validation and opening a draft PR only. [Draft PR #1](https://github.com/ttp2410/aleapix/pull/1) is against main. Validation source commit 17a27ff822fc98515b4cf1af18654f3457627e71. The repository remains private.

Reviewed all 932 candidate files and hashed their contents, including the historical restoration tar and compressed metrics. No matching credential-pattern or private-key markers were found. The [audit inventory](alpha-release/git-file-audit.tsv) records paths, sizes and hashes. The staged 933 files include that inventory, source, research evidence, small generated fixtures and upstream license notices. Raw source datasets, local release archive and executables, build directories and temporary configuration were excluded. Historical patch context and TSV empty fields produce whitespace warnings in git diff --cached --check, retained to avoid changing historical evidence. The four runtime crates declare MIT OR Apache-2.0, and project license copies match.

| Runner | [Push workflow](https://github.com/ttp2410/aleapix/actions/runs/51089208585) | [PR workflow](https://github.com/ttp2410/aleapix/actions/runs/51089264809) |
|---|---|---|
| Ubuntu | PASS | PASS |
| Windows | PASS | PASS |
| macOS ARM64 | Cancelled before runner assignment | Cancelled before runner assignment |

The completed Linux and Windows jobs installed and executed Rust 1.99.1 and passed formatting, strict Clippy, debug and release tests, docs, release build, CLI smoke, format package verification and package listings. Both macOS ARM64 jobs were cancelled after 15 minutes without runner allocation. GitHub check annotations report that the hosted runner did not acquire the job after multiple attempts and cite macOS ARM64 capacity constraints. A retry changes only the CI matrix runner label to macos-15-intel, a documented standard private-repository runner. The local arm64 result remains separate. Local macOS arm64 validation remains verified. No reproducible CI failure has been observed. The initial remote suite ended in failure solely because the two macOS ARM64 jobs were cancelled before any build steps ran.

### Successful alternate-runner validation

Source/workflow commit af40986102a1a16ef848937f87db7c80a6b7da50 was validated by the following completed runs.

| Platform | [Push workflow](https://github.com/ttp2410/aleapix/actions/runs/51093058948) | [Draft PR workflow](https://github.com/ttp2410/aleapix/actions/runs/51093076470) |
|---|---|---|
| Ubuntu Linux | PASS | PASS |
| Windows | PASS | PASS |
| macOS 15 Intel | PASS | PASS |

Both workflow conclusions were success. Each of the six jobs had all 17 recorded steps complete successfully. This verifies the Rust 1.99.1 runner setup and all configured required checks for the tested platforms. The [initial ARM64 cancellation annotations](alpha-release/remote-ci-arm64-final.json) and [successful retry evidence](alpha-release/remote-ci-intel-final.json) are retained. The adjustment changed only the CI runner label. There were no runtime or architectural changes.

The remote validation gate is met on the three requested operating systems, with the macOS architecture distinction noted. Hosted ARM64 macOS remains unverified; the macOS ARM64 artifact passed the local smoke. The draft PR remains open and unmerged. The recommendation remains NO-GO for public release because registry-chain verification and separate owner release authorization still apply.

## 16. Final alpha preparation

The owner subsequently authorized updates to the existing validation branch and enabling publication settings for the four runtime crates. PR #1 was inspected at dc13ff4712150abaf4c49dec57ff076639d1b9d7 and remained open, draft, unmerged, targeting main, with the previously successful CI runs. The repository remains private.

The tracked tree audit covered 936 files (42,615,007 bytes), including the contents of the compressed source snapshot and compressed metrics. No matching private-key, common token or credential-assignment patterns or native executable signatures were found. The only tracked dataset entry is its provenance README. Generated ALP fixtures, fuzz corpus, research tables and dependency notices are retained. Historical local paths occur in 30 files, predominantly logs and checksum manifests, and Git commits contain author identity metadata. These are preserved as historical evidence. Owner review of this information is a visibility-change gate. The current publication scope contains only the root-anchored crate allowlists, not historical research logs or external raw dataset assets.

All runtime crates now declare `publish = ["crates-io"]`, version 0.1.0-alpha.1, Rust 1.99.1 and MIT OR Apache-2.0. Exact internal version pins and Cargo.lock are unchanged. The experimental and fuzz crates still disable publication. The API and sparse index both returned HTTP 404 for all four package names using an identified HTTP user agent, after an initial anonymous API attempt returned HTTP 403. This is a point-in-time absence check and does not reserve names.

| Package | API / sparse index | Packaged files | Compressed size | Verification |
|---|---|---:|---:|---|
| aleapix-format | 404 / 404 | 8 | 9.6 KiB | PASS |
| aleapix-core | 404 / 404 | 14 | 19.0 KiB | PASS |
| aleapix | 404 / 404 | 10 | 12.4 KiB | PASS |
| aleapix-cli | 404 / 404 | 12 | 16.1 KiB | PASS |

`cargo package --workspace --locked --allow-dirty` now succeeds with publication enabled, packaging the complete dependency chain and compiling each archive against Cargo's temporary local registry. All four locked package listings passed and include the dual licenses. The omitted core research-only benchmark examples produce expected Cargo packaging warnings. `cargo publish --dry-run -p aleapix-format --locked --allow-dirty` passed with Cargo explicitly aborting upload due to dry run. This removes the prior local package-chain build gap. Live crates.io propagation and sequential registry dry runs still require separate explicit publication authorization and the predecessor crate releases. The CI matrix now packages the whole workspace with locked dependencies. The full push and draft PR matrix passed at preparation commit `5fce1efdd6e6677aae595fea9901aeb687f36566`.

### Final preparation CI

| Runner | [Push run](https://github.com/ttp2410/aleapix/actions/runs/51223414074) | [Draft PR run](https://github.com/ttp2410/aleapix/actions/runs/51223419764) |
|---|---|---|
| Ubuntu Linux | PASS | PASS |
| Windows | PASS | PASS |
| macOS 15 Intel | PASS | PASS |

All six jobs completed successfully, with all 17 recorded steps succeeding in each job. The CI now validates all four packaged sources using the locked dependency chain and the temporary workspace registry. Rust 1.99.1 setup, version inspection, formatting, strict Clippy, debug and release tests, documentation, release build, CLI smoke and package listings all passed. The local macOS ARM64 suite also exited successfully, including 12 tests per profile, but the release-test output repeated the earlier `rust-objcopy` missing-libLLVM stripping warning. The fresh distribution build and extracted binary smoke must be repeated from the ultimately authorized release commit, with target-specific notices and checksums.

GO for final alpha preparation on the tested platforms. NO-GO for public release until owner authorization, historical metadata review, sequential live registry verification and final-commit distribution artifact checks are complete. The hosted macOS ARM64 matrix has still not been validated. No merge, upload, tag, release or visibility change was made.

## 17. Owner-authorized crates.io publication

On 2026-12-23 UTC, the owner authorized sequential publication of Aleapix 0.1.0-alpha.1 to crates.io. The exact publication source commit was `0df1760fbebdc7dcf1af82b79c0fcba9527b1156` on public `main`. Local and remote main matched and the working tree was clean. [Main CI run 51242316693](https://github.com/ttp2410/aleapix/actions/runs/51242316693) succeeded with all 17 recorded steps on Ubuntu, Windows and macOS 15 Intel. Local `cargo test --workspace --release --locked` passed all 12 tests.

### Package validation and publication sequence

The four crate names returned HTTP 404 from both the registry API and sparse index before publication. All four declared version 0.1.0-alpha.1, Rust 1.99.1 and MIT OR Apache-2.0, with exact internal version requirements. Locked workspace packaging built all four archives. Inspection checked the root-anchored package include lists, matching license texts, normalized manifest requirements, locked Aleapix dependency versions, clean source SHA in `.cargo_vcs_info.json`, and confirmed no matching credential patterns, private paths, datasets, local binaries or research artifacts. The included ALP fixtures are synthetic tests. The intentionally omitted core benchmark examples generated expected Cargo packaging warnings.

For each crate, `cargo package -p NAME --locked`, `cargo publish --dry-run --locked -p NAME`, and `cargo publish --locked -p NAME` succeeded sequentially using Cargo's existing authentication, without `--no-verify` or `--allow-dirty`. The dry runs explicitly aborted upload. Each upload completed, Cargo waited for availability, the exact registry entry was verified as unyanked in the API and sparse index, the downloaded archive was checked against the local SHA-256 and published checksum, and an independent `cargo info --registry crates-io NAME@0.1.0-alpha.1` resolved that version before continuing.

| Published package | UTC publication time | Archive bytes | Files | SHA-256 |
|---|---|---:|---:|---|
| [aleapix-format 0.1.0-alpha.1](https://crates.io/crates/aleapix-format/0.1.0-alpha.1) | 2026-12-23T04:13:36.075768Z | 9,782 | 8 | `be5d05ec955740cd28691546d5953f1376e85c4c5b1ddf18f386d9a909efc177` |
| [aleapix-core 0.1.0-alpha.1](https://crates.io/crates/aleapix-core/0.1.0-alpha.1) | 2026-12-23T04:14:32.737673Z | 19,471 | 14 | `e6b48ada460a38a4253e0745432079963286606616101402f4dcedf44982736a` |
| [aleapix 0.1.0-alpha.1](https://crates.io/crates/aleapix/0.1.0-alpha.1) | 2026-12-23T04:14:52.455487Z | 14,301 | 10 | `0eba8ce44eae16522418d36fed8348ec06215f62597b0dc82cfa174b4484f8d0` |
| [aleapix-cli 0.1.0-alpha.1](https://crates.io/crates/aleapix-cli/0.1.0-alpha.1) | 2026-12-23T04:15:13.545936Z | 16,498 | 12 | `cf0544fb267eae04e0c9ee47ab3a148bf31e090350400aad1a32cb0a7759985c` |

All four downloaded archives contain the original clean source commit `0df1760fbebdc7dcf1af82b79c0fcba9527b1156`. The verified registry dependency chain is `aleapix-core` → `aleapix-format`, and `aleapix` and `aleapix-cli` → `aleapix-core`, each pinned to `=0.1.0-alpha.1`. No source version has been changed or republished.

### Independent registry consumer and CLI installation

A temporary Cargo project outside the Aleapix repository used only this dependency declaration.

```toml
[dependencies]
aleapix = "=0.1.0-alpha.1"
```

`cargo generate-lockfile`, `cargo metadata --format-version 1 --locked` and `cargo run --locked` succeeded. The lockfile and metadata confirmed all three Aleapix library crates resolved from `registry+https://github.com/rust-lang/crates.io-index` at 0.1.0-alpha.1 with the published checksums. The program created a three-image RGB archive with weights 80, 15 and 5, then checked all decoded images, verified the weights, performed a random draw and verified the archive. Exact reconstruction passed for all three images. The consumer lockfile selected compatible newer transitive versions independently from the release workspace.

The registry CLI was installed in an isolated temporary prefix using `cargo install --registry crates-io --locked --version 0.1.0-alpha.1 --root TEMP_PREFIX aleapix-cli`. The executable reported `aleapix-cli 0.1.0-alpha.1`. `--help` listed pack, inspect, extract, random, unpack and verify. `ALEAPIX_SMOKE_BINARY=TEMP_PREFIX/bin/aleapix cargo test --release --locked -p aleapix-cli --test release_smoke -- --nocapture` passed against the installed registry binary on macOS ARM64. The test checked exact RGB8, RGBA8 (including hidden RGB at zero alpha) and grayscale8 reconstruction, zero-weight exclusion, repeatable seeded retrieval, unpack, decoding of ALP 0.1 and 0.2 fixtures, and expected refusal of existing output paths, an invalid index and a corrupted payload. The installed CLI also verified the archive created by the independent Rust program. These registry-install results are from macOS ARM64. Remote CI covers Linux, Windows and Intel macOS as documented above.

**Publication result: GO / 4 of 4 packages published and verified.** The published packages preserve the source and package contents from the validated pre-publication commit, including their pre-publication README wording. Repository documentation was subsequently updated to report actual registry availability. Final distribution artifact verification and separately authorized Git tagging and GitHub prerelease creation remain pending. No tag or GitHub Release has been created. No crates were yanked or republished.

## 18. First public experimental GitHub prerelease

The owner authorized the GitHub prerelease `v0.1.0-alpha.1` after all four crates were published. The crates.io API and downloaded archives were independently rechecked. All four remained at the exact version and checksums listed in section 17, and their clean VCS metadata identified `0df1760fbebdc7dcf1af82b79c0fcba9527b1156`. The Rust API consumer was recompiled in a temporary project outside the workspace with only the published registry dependencies. The published CLI was reinstalled from the registry using its locked dependencies and the release smoke passed.

The source snapshot was exported from the exact commit and all 959 tracked files were compared to their Git blob IDs before the fresh `cargo build --workspace --release --locked --offline`. Rust 1.99.1 and Cargo 1.99.1 built the binary on macOS ARM64. `file` identified Mach-O 64-bit executable arm64, `otool -L` reported macOS libiconv and libSystem, `codesign --verify --strict` passed, and the executable reported version 0.1.0-alpha.1. The release smoke passed on both the fresh binary and registry-installed CLI.

The existing release artifact recipe collected 90 registry package declarations, preserved both project licenses and 195 dependency notice/inventory files, and verified notice coverage for every one of the 74 macOS target packages. The final archive ownership metadata was normalized and the bundled release notes updated to reflect actual registry availability. The extracted binary matched the fresh build byte for byte, retained executable permissions, passed signature verification, and passed the release smoke suite. The original local pre-release artifacts and historical checksums remain preserved.

| Verified object | Bytes | SHA-256 |
|---|---:|---|
| ARM64 CLI executable | 2,862,880 | `b82d7f3f790c7446d2f22a43be8883c7a73d7f4d17f1dde8719024d34d6bcfe0` |
| [aleapix-v0.1.0-alpha.1-macos-aarch64.tar.gz](https://github.com/ttp2410/aleapix/releases/download/v0.1.0-alpha.1/aleapix-v0.1.0-alpha.1-macos-aarch64.tar.gz) | 1,222,224 | `09044f870cf16f81eb4ff42c2fdb51eeed5bcb43245995164ea1e04775caa84f` |
| [SHA256SUMS](https://github.com/ttp2410/aleapix/releases/download/v0.1.0-alpha.1/SHA256SUMS) | 110 | `3fa0f8bef93b3c1b6bbf27c244d33d1a02a2c88ac50e25f060f70107c7956cb8` |

The annotated Git tag points to `0df1760fbebdc7dcf1af82b79c0fcba9527b1156`, matching the source SHA of all four published packages. The exact source passed [main CI 51242316693](https://github.com/ttp2410/aleapix/actions/runs/51242316693) on Ubuntu, Windows and Intel macOS. At the final pre-publication check of the [tag-triggered CI rerun 51271674973](https://github.com/ttp2410/aleapix/actions/runs/51271674973), Linux and Windows had passed and Intel macOS was awaiting runner allocation. The separate local ARM64 verification and attached binary passed all required checks.

The release titled **Aleapix — First Experimental Alpha** was published as a pre-release on 2026-12-23T07:07:54Z at [GitHub Releases](https://github.com/ttp2410/aleapix/releases/tag/v0.1.0-alpha.1). Both assets were verified byte for byte in the draft prior to publishing. Anonymous public downloads subsequently returned HTTP 200, matched the local archives and SHA-256 values, and `shasum -a 256 -c SHA256SUMS` passed. The executable extracted from the actual public download passed `codesign --verify --strict`, reported the correct version and passed the full CLI smoke test. Only the verified ARM64 macOS binary and its checksum file were uploaded. No additional crate versions or unverified platform binaries were published.

**GO — experimental alpha v0.1.0-alpha.1 published and verified on crates.io and GitHub.** The experimental format, existing API and documented limitations remain in effect.
