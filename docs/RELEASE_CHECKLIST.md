# Experimental alpha checklist

The release candidate remains 0.1.0-alpha.1. Local builds, fixture decoding, tests, package contents, dependency declarations, benchmark reproduction and platform validation are required for the assessment. Project license needs explicit owner selection. Remote publication requires separate approval.

## Phase 5.1 assessment

- [x] Local macOS arm64 release build, formatting, Clippy, debug/release tests and documentation.
- [x] Versioned fixtures and standalone CLI workflow including Unicode and spaces.
- [x] Same-family regression measurements and opt-in codec evaluation.
- [x] Coverage-guided fuzz runs and retained corpus.
- [x] Package content lists, dependency license inventory, artifact hashes.
- [x] CI matrix configured for macOS, Linux, Windows.
- [ ] Observe actual remote CI results.
- [ ] Owner selects project license and grants publication approval.
- [ ] Investigate release artifact stripping toolchain warning and broader platform/runtime allocation testing before public distribution.

## Pre-release audit

- [x] Repository reviewed. Local main has one initial commit and substantial uncommitted research and engineering files.
- [ ] Resolve owner license and package registry availability.
- [ ] Complete fresh workspace validation and extended fuzzing.
- [ ] Verify local binary and smoke test; inspect package contents.
- [ ] Remote CI on all three runners.
- [ ] Obtain explicit authorization before staging the final release commit, push, tag or publication.

### Final pre-release gates

- [x] Owner approved MIT OR Apache-2.0, project license files and package metadata applied.
- [x] Confirmed version consistency and exact internal dependency requirements.
- [x] Checked crates.io API for all four names. HTTP 404 at the time of checking.
- [x] Fresh local formatting, strict Clippy, debug/release tests, documentation and release build pass.
- [x] Generated RGB8/RGBA8/grayscale8 fixture smoke test passes against fresh and extracted distribution binary.
- [x] Extended coverage-guided fuzzing completed without a reported crash or timeout.
- [x] Fresh macOS arm64 build has no previous stripping warning.
- [x] Local installation and Rust facade example executed successfully.
- [x] All package listings reviewed. Independently distributable aleapix-format packaged and built successfully.
- [x] macOS arm64 artifact created, extracted, signed-code check and CLI smoke test passed. SHA-256 recorded.
- [x] Documentation, community files, release notes and research index prepared.
- [ ] Remote CI execution and advertised additional platforms.
- [ ] Registry-dependent packages must be validated after predecessor packages become available. Publish settings remain disabled.
- [ ] Explicit authorization for release commit, remote push, tag, publication and GitHub release.

Public release decision remains NO-GO until mandatory gates are satisfied. Local experimental release candidate is verified.

## Remote alpha validation branch

Owner authorization received for the validation branch and draft PR only. [Draft PR #1](https://github.com/ttp2410/aleapix/pull/1) targets main. Source commit 17a27ff822fc98515b4cf1af18654f3457627e71.

| Runner | Push run | PR run |
|---|---|---|
| Ubuntu | PASS | PASS |
| Windows | PASS | PASS |
| macOS ARM64 | Cancelled before runner assignment | Cancelled before runner assignment |

Both completed Linux and Windows jobs installed Rust 1.99.1 and passed all configured steps, including the compatibility smoke and format package verification. GitHub cancelled both macOS ARM64 jobs before runner assignment after 15 minutes, with a capacity-constraint annotation. The retry uses the documented standard macos-15-intel runner pool.

- [x] Reviewed staged path inventory and credential-pattern scan. Raw datasets, local distribution binary and build directories remain excluded.
- [x] Created and pushed the authorized validation branch and opened draft PR #1.
- [x] Remote Linux and Windows suites passed.
- [ ] Remote macOS suite completes.
- [ ] Registry chain publication checks and separate owner release authorization.

The public release recommendation remains NO-GO until the remaining gates pass.
