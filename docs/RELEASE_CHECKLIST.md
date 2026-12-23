# Experimental alpha checklist

The registry alpha is 0.1.0-alpha.1. Local builds, fixture decoding, tests, package contents, dependency declarations, benchmark reproduction and platform validation are required for the assessment. The owner approved MIT OR Apache-2.0, public repository visibility and registry publication. The owner subsequently authorized Git tagging and GitHub prerelease creation. The public prerelease verification is recorded below.

## Completed preparation

- [x] Owner selected MIT OR Apache-2.0. Root and crate license files match.
- [x] Local macOS ARM64 formatting, strict Clippy, debug/release tests, documentation and release build passed.
- [x] Versioned fixtures, heterogeneous pixel smoke tests, CLI installation and facade example passed.
- [x] Extended fuzzing completed, with retained corpus and no reported crash or timeout.
- [x] Local macOS ARM64 artifact built, extracted, checksum and smoke verified. Fresh build had no earlier stripping warning.
- [x] Dependency declarations, license inventory, research evidence and package contents reviewed.
- [x] Validation branch committed and pushed with owner authorization. Draft PR #1 opened against main.
- [x] Previous remote Ubuntu, Windows and Intel macOS matrices passed. Hosted ARM64 macOS allocation remains unverified.

## Final alpha preparation

- [x] Re-reviewed draft PR #1 and all tracked repository files. Raw datasets, local binaries and build directories remain excluded.
- [x] Four runtime crates explicitly allow crates.io publication; experiments and fuzz stay private.
- [x] Confirmed `0.1.0-alpha.1`, exact internal version pins, Rust 1.99.1 and MIT OR Apache-2.0 metadata.
- [x] Rechecked all four crate names via API and sparse index. All returned HTTP 404 at query time.
- [x] All four packages built from packaged source with Cargo's temporary workspace registry and locked dependencies.
- [x] Format crate publication dry run passed without uploading.
- [x] Full CI matrix on preparation commit `5fce1efdd6e6677aae595fea9901aeb687f36566`. All six jobs and 17 steps per job passed (see section 16 of the release review).
- [x] Owner approved the historical privacy findings. Public repository visibility was authorized and verified.
- [x] Separate owner authorization for merging PR #1 into main received and executed.
- [x] Separate owner authorization for crates.io publication received and executed.
- [x] Separate owner authorization for Git tagging and GitHub prerelease creation received and executed.
- [x] Sequential locked package verification, publication dry runs, uploads and exact registry availability checks completed in dependency order.
- [x] Reproduced and smoke-tested the distribution artifact from the published source commit. Verified checksum, notices and public download.

Registry publication, independent installation verification and the [public GitHub prerelease](https://github.com/ttp2410/aleapix/releases/tag/v0.1.0-alpha.1) are complete. Historical results below are retained for traceability.

## Remote alpha validation branch

Initial owner authorization covered creation of the validation branch and draft PR. [Draft PR #1](https://github.com/ttp2410/aleapix/pull/1) targets main. Source commit 17a27ff822fc98515b4cf1af18654f3457627e71.

| Runner | Push run | PR run |
|---|---|---|
| Ubuntu | PASS | PASS |
| Windows | PASS | PASS |
| macOS ARM64 | Cancelled before runner assignment | Cancelled before runner assignment |

Both completed Linux and Windows jobs installed Rust 1.99.1 and passed all configured steps, including the compatibility smoke and format package verification. GitHub cancelled both macOS ARM64 jobs before runner assignment after 15 minutes, with a capacity-constraint annotation. The retry uses the documented standard macos-15-intel runner pool.

- [x] Reviewed staged path inventory and credential-pattern scan. Raw datasets, local distribution binary and build directories remain excluded.
- [x] Created and pushed the authorized validation branch and opened draft PR #1.
- [x] Remote Linux and Windows suites passed.
- [x] Remote macOS suite passed on the Intel retry.
- [x] Registry chain publication checks and separate owner publication authorization (subsequently completed).

### Successful retry

Validated source/workflow commit af40986102a1a16ef848937f87db7c80a6b7da50.

| Runner | [Push run](https://github.com/ttp2410/aleapix/actions/runs/51093058948) | [Draft PR run](https://github.com/ttp2410/aleapix/actions/runs/51093076470) |
|---|---|---|
| Ubuntu | PASS | PASS |
| Windows | PASS | PASS |
| macOS 15 Intel | PASS | PASS |

All six jobs completed successfully with every one of their 17 recorded steps passing, including Rust setup, version inspection, formatting, Clippy, both test profiles, documentation, release build, smoke, format package build and package listings. The terminal outcomes are preserved in [remote CI evidence](../results/alpha-release/remote-ci-intel-final.json).

The macOS arm64 hosted jobs were cancelled due to capacity before runner assignment, while the local arm64 build and smoke remain verified. At that validation stage, sequential registry checks and separate release authorization remained pending. Draft PR #1 was still open and unmerged at that validation stage.


## Owner-authorized merge into main

- [x] Confirmed PR #1 targeted `main`, with head `9968f2735846f79ff1954cc12b7df1877f1a369c`. Both final [push CI](https://github.com/ttp2410/aleapix/actions/runs/51224590920) and [PR CI](https://github.com/ttp2410/aleapix/actions/runs/51224597639) succeeded, with all six jobs and all 17 steps per job passing.
- [x] Verified all four public crates at `0.1.0-alpha.1`, MIT OR Apache-2.0, and explicit crates.io publication settings. Root and crate license files match.
- [x] Re-scanned all 936 tracked files, including compressed evidence. No matching credential or private-key patterns or native executables found. Raw external datasets, private configuration and local build artifacts remain excluded.
- [x] GitHub reported a clean merge, zero review comments or review threads, and no required review decision. Automatic branch deletion was disabled.
- [x] Marked [PR #1](https://github.com/ttp2410/aleapix/pull/1) ready for review and merged with both parents preserved. Merge commit `662fe445217f82c64b9e954085bad9f51ea6f0c0` has the exact tree of the validated PR head. Local main was synchronized with remote main. The validation branch was retained and repository visibility remains private.
- [x] [Main CI run 51235059518](https://github.com/ttp2410/aleapix/actions/runs/51235059518) completed successfully at the merge commit.

| Runner | Main CI result | Required steps passed |
|---|---|---:|
| Ubuntu Linux | PASS | 17/17 |
| Windows | PASS | 17/17 |
| macOS 15 Intel | PASS | 17/17 |

The successful main run included Rust 1.99.1 setup and inspection, formatting, strict Clippy, debug and release tests, documentation, release build, CLI smoke, locked workspace package verification and package listings. Hosted macOS ARM64 remains unverified; local ARM64 testing passed. The merge and main validation gate is complete. GO for proceeding to the next owner-authorized release preparation step. Public release remains NO-GO pending the separate owner authorizations, registry checks, historical metadata review before changing visibility, and final release artifact verification listed above.

No registry publication, tag, GitHub Release, visibility change or validation branch deletion occurred.

## Crates.io publication and independent verification

Publication source commit `0df1760fbebdc7dcf1af82b79c0fcba9527b1156` was clean and synchronized with public `main`. [CI run 51242316693](https://github.com/ttp2410/aleapix/actions/runs/51242316693) passed all 17 steps on Ubuntu, Windows and macOS 15 Intel. The owner explicitly authorized publishing all four crates.

- [x] Rechecked all four names against the API and sparse index before publication (all returned HTTP 404).
- [x] Local release workspace tests passed. Locked workspace packaging succeeded and the four archive allowlists, exact internal registry pins, dual-license texts, clean VCS source metadata and credential-pattern scans were verified.
- [x] Published in the authorized order using `cargo package --locked`, `cargo publish --dry-run --locked` and `cargo publish --locked` for each package. Each predecessor was available before its dependent package was published.
- [x] Verified each unyanked version through the crates.io API, sparse index, downloaded archive checksum and `cargo info --registry crates-io`. Cargo used its existing authenticated session.
- [x] An independent Rust project with `aleapix = "=0.1.0-alpha.1"` resolved the facade, core and format from crates.io. Indexed and random retrieval and verification reconstructed all three test images exactly.
- [x] `cargo install --registry crates-io --locked --version 0.1.0-alpha.1 aleapix-cli` installed the registry CLI in an isolated prefix. The CLI reported 0.1.0-alpha.1 and the existing release smoke test passed using the installed executable, including all expected rejection cases. The published CLI also verified the independent Rust project's archive.

| Package | Version | Publication result |
|---|---|---|
| [aleapix-format](https://crates.io/crates/aleapix-format/0.1.0-alpha.1) | `0.1.0-alpha.1` | PASS |
| [aleapix-core](https://crates.io/crates/aleapix-core/0.1.0-alpha.1) | `0.1.0-alpha.1` | PASS |
| [aleapix](https://crates.io/crates/aleapix/0.1.0-alpha.1) | `0.1.0-alpha.1` | PASS |
| [aleapix-cli](https://crates.io/crates/aleapix-cli/0.1.0-alpha.1) | `0.1.0-alpha.1` | PASS |

See section 17 of the [alpha release review](../results/ALPHA_RELEASE_REVIEW.md) for the registry checksums, timestamps and verification details. Crates.io publication is complete. At that stage, final distribution artifact reproduction and GitHub prerelease authorization were pending. The subsequent public release is recorded below.

## First public experimental GitHub prerelease

- [x] Owner authorized `v0.1.0-alpha.1`. Re-downloaded all four crates.io packages and verified the registry checksums, non-yanked status and identical source commit `0df1760fbebdc7dcf1af82b79c0fcba9527b1156`.
- [x] Reinstalled the published CLI and compiled the independent registry-only API project. Exact pixel reconstruction, embedded weights and CLI smoke passed.
- [x] Fresh locked release build from a file-for-file verified Git snapshot of the published source commit completed using Rust 1.99.1 on macOS ARM64. Verified Mach-O architecture, code signature, executable version and CLI smoke.
- [x] Packaged the executable, both project licenses, updated release notes and 195 dependency notice/inventory files. Notice coverage was verified for all 74 macOS target dependency packages. Normalized archive ownership metadata and verified the final extracted executable.
- [x] Created and pushed annotated tag `v0.1.0-alpha.1` pointing at `0df1760fbebdc7dcf1af82b79c0fcba9527b1156`. The published packages and tag refer to the same source. The [full source CI run 51242316693](https://github.com/ttp2410/aleapix/actions/runs/51242316693) passed all 17 checks on Linux, Windows and Intel macOS. The [tag-triggered rerun](https://github.com/ttp2410/aleapix/actions/runs/51271674973) was initiated.
- [x] Uploaded the macOS ARM64 archive and `SHA256SUMS` to a draft, verified the downloaded asset bytes, and published the first public [GitHub pre-release](https://github.com/ttp2410/aleapix/releases/tag/v0.1.0-alpha.1) on 2026-12-23T07:07:54Z.
- [x] Both public downloads returned HTTP 200 without authentication. Verified the actual downloaded checksum file, archive bytes, executable code signature and full CLI smoke test.

| Attached asset | Bytes | SHA-256 |
|---|---:|---|
| [aleapix-v0.1.0-alpha.1-macos-aarch64.tar.gz](https://github.com/ttp2410/aleapix/releases/download/v0.1.0-alpha.1/aleapix-v0.1.0-alpha.1-macos-aarch64.tar.gz) | 1,222,224 | `09044f870cf16f81eb4ff42c2fdb51eeed5bcb43245995164ea1e04775caa84f` |
| [SHA256SUMS](https://github.com/ttp2410/aleapix/releases/download/v0.1.0-alpha.1/SHA256SUMS) | 110 | `3fa0f8bef93b3c1b6bbf27c244d33d1a02a2c88ac50e25f060f70107c7956cb8` |

The first experimental alpha is publicly released on crates.io and GitHub. Only the locally built and smoke-tested macOS ARM64 distribution is attached. No additional crate versions or platform binaries were published.
