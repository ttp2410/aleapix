# Experimental alpha checklist

The release candidate remains 0.1.0-alpha.1. Local builds, fixture decoding, tests, package contents, dependency declarations, benchmark reproduction and platform validation are required for the assessment. Project license needs explicit owner selection. Remote publication requires separate approval.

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
- [ ] Owner review of historical local paths and Git author metadata before public repository visibility.
- [ ] Separate owner authorization for merge, publication, tagging, release creation and any visibility change.
- [ ] Sequential registry dry runs and availability checks immediately before actual publication, in dependency order.
- [ ] Reproduce and smoke-test the distribution artifact from the final authorized release commit; verify checksum and notices.

Public release remains NO-GO pending owner authorization, historical metadata review, live registry checks and final artifact verification. Historical results below are retained for traceability.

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
- [ ] Registry chain publication checks and separate owner release authorization.

### Successful retry

Validated source/workflow commit af40986102a1a16ef848937f87db7c80a6b7da50.

| Runner | [Push run](https://github.com/ttp2410/aleapix/actions/runs/51093058948) | [Draft PR run](https://github.com/ttp2410/aleapix/actions/runs/51093076470) |
|---|---|---|
| Ubuntu | PASS | PASS |
| Windows | PASS | PASS |
| macOS 15 Intel | PASS | PASS |

All six jobs completed successfully with every one of their 17 recorded steps passing, including Rust setup, version inspection, formatting, Clippy, both test profiles, documentation, release build, smoke, format package build and package listings. The terminal outcomes are preserved in [remote CI evidence](../results/alpha-release/remote-ci-intel-final.json).

The macOS arm64 hosted jobs were cancelled due to capacity before runner assignment, while the local arm64 build and smoke remain verified. At that validation stage, sequential registry checks and separate release authorization remained pending. Draft PR #1 remains open and unmerged.
