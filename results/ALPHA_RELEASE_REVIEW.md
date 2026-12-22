# Aleapix alpha release review

## 1. Executive summary

Aleapix 0.1.0-alpha.1 passed the local pre-release suite on macOS arm64 and a local distribution candidate was built, extracted and smoke-tested. The repository owner explicitly selected MIT OR Apache-2.0. License texts are installed at the root and in each intended public crate. The extended fuzz campaign completed 3,160,942 executions in 61 seconds without a reported crash or timeout. Public release is **NO-GO** pending registry-chain validation and explicit release authorization. The remote retry passed Linux, Windows and Intel macOS (section 15).

## 2. Version and format

All four runtime workspace packages use 0.1.0-alpha.1, Rust edition 2024, and rust-version 1.99.1 as the conservative locally verified minimum. Earlier compiler versions were not tested. ALP 0.1 supports methods 1–5, while ALP 0.2 enables independent lossless WebP as method 6 with feature flags 1. The reader recognizes both supported versions. Golden source fixtures remain unchanged. See [the specification](../docs/FORMAT_SPECIFICATION.md).

## 3. Completed checks

The audit found no AGENTS.md in the repository or its immediate parent, and the current Git main branch has only the initial commit with substantial uncommitted project files. Prior research files remain available. The manifest review fixed path-only dependencies by pinning the exact version alongside each path, added repository/documentation URLs, metadata and explicit root-anchored package include rules. The local CLI and Rust API smoke examples passed. The registry documentation URL refers to the intended repository docs after upload.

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

aleapix-format packaged and compiled from its packaged source successfully. aleapix-core, aleapix-cli and aleapix package validation fails because their exact registry-pinned predecessor packages do not exist yet. This is an unpublished dependency resolution failure, not a local compilation failure. A workspace package attempt also stopped on the missing predecessor. No dependency override masked the issue. Standalone cargo package is the equivalent packaging check for format. Publication dry run is deferred until publication settings are enabled with authorization. The dependency order is format, core, then facade and CLI. All packages remain publish=false.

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

Remote Linux, Windows and Intel macOS checks passed. Hosted ARM64 macOS runner checks were cancelled for capacity, but local ARM64 validation passed. Explicit release authorization is still absent. The full source package publication chain can only be verified once each predecessor version is available on the registry. All local supported correctness checks passed. A project license is now approved. Release documentation and proposed commands are ready for owner review.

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
