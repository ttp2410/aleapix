# Experimental alpha checklist

The release candidate remains 0.1.0-alpha.1. Local builds, fixture decoding, tests, package contents, dependency declarations, benchmark reproduction and platform validation are required for the assessment. Project license needs explicit owner selection. Remote publication requires separate approval.

## Phase 5.1 assessment

- [x] Local macOS arm64 release build, formatting, Clippy, debug/release tests and documentation.
- [x] Versioned fixtures and standalone CLI workflow including Unicode and spaces.
- [x] Same-family regression measurements and opt-in codec evaluation.
- [x] Coverage-guided fuzz runs and retained corpus.
- [x] Package content lists, dependency license inventory, artifact hashes.
- [x] CI matrix configured for macOS, Linux, Windows.
- [x] Observed remote Linux, Windows and Intel macOS results (see final follow-up).
- [ ] Owner selects project license and grants publication approval.
- [ ] Investigate release artifact stripping toolchain warning and broader platform/runtime allocation testing before public distribution.

## Pre-release audit

- [x] Repository reviewed. Local main has one initial commit and substantial uncommitted research and engineering files.
- [ ] Resolve owner license and package registry availability.
- [ ] Complete fresh workspace validation and extended fuzzing.
- [ ] Verify local binary and smoke test; inspect package contents.
- [x] Remote CI on all three operating systems (Intel macOS retry).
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
- [x] Remote Linux, Windows and Intel macOS suites passed. ARM64 macOS is locally verified; its remote runner allocation failed.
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
- [x] Remote macOS suite passed on the Intel retry.
- [ ] Registry chain publication checks and separate owner release authorization.

### Successful retry

Validated source/workflow commit af40986102a1a16ef848937f87db7c80a6b7da50.

| Runner | [Push run](https://github.com/ttp2410/aleapix/actions/runs/51093058948) | [Draft PR run](https://github.com/ttp2410/aleapix/actions/runs/51093076470) |
|---|---|---|
| Ubuntu | PASS | PASS |
| Windows | PASS | PASS |
| macOS 15 Intel | PASS | PASS |

All six jobs completed successfully with every one of their 17 recorded steps passing, including Rust setup, version inspection, formatting, Clippy, both test profiles, documentation, release build, smoke, format package build and package listings. The terminal outcomes are preserved in [remote CI evidence](../results/alpha-release/remote-ci-intel-final.json).

The macOS arm64 hosted jobs were cancelled due to capacity before runner assignment, while the local arm64 build and smoke remain verified. The public release recommendation remains NO-GO pending the sequential registry-chain verification and separate owner release authorization. Draft PR #1 remains open and unmerged.
