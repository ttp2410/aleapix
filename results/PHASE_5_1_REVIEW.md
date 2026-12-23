# Phase 5.1 — Library performance and reliability

## 1. Executive summary

The local alpha now reuses compatible compressed candidate frames, supports a bounded FIFO payload pool, and offers opt-in WebP lossless via ALP 0.2. Across 366 workers, the matched Robust median went from 44.39 to 26.11 ms, a 41.18% reduction in the instrumented comparison. A separate 44-worker repeat using identical atomic output paths measured 42.26 to 27.56 ms (34.79%), so the 40% target is not confirmed. The original-family archive sizes and weighted modeled costs matched every corresponding Phase 5 row. WebP reduced aggregate Robust deployment bytes by 12.21% on the 11-collection panel. Three coverage-guided fuzz campaigns completed 3,825,318 executions in 53 reported seconds without a reproducible crash. These findings support local experimental use. Public release remains pending license selection and remote CI evidence.

## 2. Phase 5 limitations

The frozen implementation compressed overlapping group candidates repeatedly, including equivalent independent frames and symmetric XOR residuals. A length-only recomputation pipeline regenerated selected frames. The new format objective was missing explicit enumeration checks. ALP 0.1 had no WebP identifier. See the [Phase 5 assessment](PHASE_5_REVIEW.md).

## 3. Compression reuse

The operation-local cache uses canonical image identity (geometry, channels and exact bytes), distinct independent codec IDs, symmetric XOR pairs and ordered collective identities. Zstandard settings remain level 3 and PNG High. The cache records lengths for all evaluated candidates and defers materialization of selected frames. A reusable raw scratch vector handles XOR and collective input.

Cache modes support disabled, length-only, retained and bounded. On the 128-image Robust case, the disabled mode performed 30,440 operations, length-only 2,104, retained 1,992 and the 16 MiB bounded mode 2,030. Retained mode recorded 28,448 hits. The 16 MiB mode evicted 566 frames and recompressed 38 selected frames. These are medians of two processes. All sizes and access costs matched Phase 5 for the paired original family.

## 4. Memory optimization

The bounded mode controls scratch capacity and retained compressed payload capacities. Eviction preserves length records. Input pixels, hashing structures, metadata, search states, transient allocations, selected outputs and process allocator overhead are excluded. Retained mode explicitly has no payload budget.

| Scale-128 Robust | Encode ms | Peak RSS MiB | Retained payload peak MiB |
|---|---:|---:|---:|
| Disabled | 980.40 | 15.95 | 0 |
| Length-only | 209.08 | 16.38 | 0 |
| Retain | 181.75 | 42.73 | 21.89 |
| Bounded 16 MiB | 209.65 | 38.41 | 15.90 |
| Bounded 32 MiB | 230.80 | 42.67 | 21.89 |
| Bounded 64 MiB | 228.97 | 43.12 | 21.89 |
| Bounded 128 MiB | 173.16 | 42.24 | 21.89 |

Inputs, raw pixel count, image dimensions, metadata, archive bytes, frame and group bytes, reference depth and frontier width are configurable. Width must be at least two. Groups over the scratch eligibility limit are omitted, with an explicit error if a singleton cannot fit. The pool does not represent a process RSS limit. Retained caching raises RSS relative to lengths only.

## 5. WebP integration

Image-webp 0.2.4 default lossless RGB8/RGBA8 is evaluated as an independent candidate in non-Fast profiles when enabled. Tests confirm hidden RGB under alpha zero survives. Gray continues using the existing codec family. ALP 0.2 is emitted only if WebP is selected. The golden transparent fixture decodes exactly.

Aggregate size across the two repetitions of each of 11 Robust collections fell from 5,497,124 to 4,825,714 bytes. Unrelated trio dropped from 260,145 to 229,577 bytes, similar trio from 26,196 to 20,082 and scale-128 from 400,477 to 261,904. Near-duplicate tier, noise, skins and product variants stayed unchanged. Modeled retrieval sum dropped from 1,770,322 to 1,515,161 bytes across the paired cases. WebP can decode more slowly. Default remains original-family Balanced, while --webp is opt-in.

## 6. Optimization model

Storage is 48 + 32n + 48f plus compressed lengths. Expected per-request input charges full metadata and all selected payloads including required base frames. Actual warm indexed payload access charges metadata once per open instead. The objective uses u128 integer weighted numerators. Candidate minimum determines the relative cap, with the absolute archive limit also enforced. Robust compares the retained feasible uniform solution against the informed candidate. Exact enumeration matches the synthetic two-image and actual four-image codec banks through the five allowances in tests. Full small exact frontiers are checked against an unrestricted enumeration. The bounded beam retains storage and access endpoints and does not establish global optimality.

## 7. Decoder performance

Sampling iterates embedded weights without a temporary vector. Zstandard has a bounded window, and codec geometry and reconstructed byte counts are checked. Checksums remain mandatory. Median Robust open was 45.77 µs versus 91.65 µs in the fresh Phase 5 workers, indexed 96.60 versus 89.42 µs, random 88.20 versus 82.79 µs and verify 802.35 versus 804.02 µs. These are observational timing mixtures.

The supplemental warm read experiment measures lookup, payload range read and hash on separate reads immediately before complete decoding. Median scale-128 values were 0.042, 0.667, 4.25 and 18.56 µs for lookup/read/hash/full decode. Trio-near values were 0.083, 4.667, 168.27 and 310.17 µs. Sampling medians were 0.042 and 0.041 µs. These independent measurements cannot be subtracted to establish precise reconstruction-only time. Physical device reads and cold-cache behavior remain unmeasured.

## 8. Parser hardening

Readers reject unknown feature flags, unsupported methods, invalid geometry, overlapping or noncontiguous ranges, invalid mappings, incompatible reference bases, invalid weights, frame sharing and mismatched decoded lengths. Reference depth is at most one. Repaired-checksum test structures isolate validity checks from corruption. SHA-256 is checked on every accessed frame and detects accidental corruption. It provides no authenticated producer identity.

## 9. Fuzzing

Cargo-fuzz 0.13.1 and Rust nightly 1.103.0-nightly (2026-12-21) ran libFuzzer with strict archive/image limits and a 512 MB harness RSS limit. Both direct inputs and repaired metadata-checksum inputs passed through full opening, index resolution and decoding of every accepted index. The corpus includes golden ALP archives, truncation, corruption and generated coverage-increasing inputs.

| Campaign | Executions | Elapsed seconds | Edges reported | Crash/timeout |
|---|---:|---:|---:|---|
| Initial | 2,239,951 | 31 | 850 | 0 |
| WebP fixture follow-up | 836,763 | 11 | 850 | 0 |
| Final limits follow-up | 748,604 | 11 | 852 | 0 |

Reported peaks were 342, 304 and 330 MB including sanitizer/runtime. An attempted --offline flag was rejected by cargo-fuzz and retried with Cargo environment configuration. Logs are preserved under phase5_1. No new crashing fixture arose. The coverage measurements concern the bounded target and do not prove comprehensive parser security.

## 10. Cross-platform verification

Local macOS arm64 with Rust 1.99.1 passed formatting, strict Clippy, debug and release tests, and documentation. Unicode filename and space handling is exercised through the CLI workflow. macOS, Linux and Windows CI matrix is configured. Remote CI has not been triggered because nothing has been pushed. These platforms await actual execution. Rust 1.99.1 is the verified toolchain.

## 11. Matched benchmarks

Each profile has 22 observations per family (two per group on 11 frozen Phase 5 cases). Additional memory ablations bring the total to 366. Peak RSS uses one Python resource counter per child on macOS. Candidate construction, search, materialization plus serialization, write and decode timings are in matched/raw.csv and summary.csv.

| Profile | Phase 5 median ms | Bounded median ms | WebP median ms |
|---|---:|---:|---:|
| Fast | 2.19 | 1.64 | 1.70 |
| Balanced | 51.51 | 26.55 | 29.62 |
| Compact | 41.80 | 27.18 | 26.07 |
| Probability-aware | 49.60 | 29.68 | 26.39 |
| Robust | 44.39 | 26.11 | 26.22 |

Robust p95 was 869.25 ms before and 369.30 ms after, sample standard deviations 286.14 and 117.80 ms. Median candidate construction was 25.54 ms, search 11.71 µs, serialization with winner materialization 197.60 µs, write 188.15 µs. Median RSS increased from 7.14 to 7.72 MiB. Cache gains outweigh this observed memory increase where encoding dominates. The new measured worker directly writes within a private temporary directory while the frozen worker uses atomic persistence. This introduces a small comparison caveat, and the 40% engineering target is interpreted with that caveat. The public CLI still uses atomic non-overwriting output. The [atomic repeat](phase5_1/atomic.csv) addresses the write-path difference and measured a 34.79% reduction. The 40% goal is therefore unmet on that stricter repeat. The separate 1024² burst-shift case measured 4,073 to 2,309 ms with the same codec family and identical 4,642,089-byte output. Enabling WebP reduced it to 3,671,616 bytes at 1,897 ms encoding, with slower indexed decoding (11.82 ms versus 8.65 ms).

## 12. External alternatives

The Phase 4.2 first80 archived rows for the same 11 groups totalled 2,958,392 bytes PNG, 2,612,503 WebP, 4,097,448 RGB Zstandard, 2,972,498 ZIP and 3,521,217 TAR+Zstandard, including external probability records. Robust ALP with WebP totalled 2,412,857 bytes for one repetition, versus 2,748,562 without WebP. Archived external medians were 26.56 ms PNG, 1.36 ms WebP, 1.33 ms RGB Zstandard, 26.75 ms ZIP and 0.88 ms TAR. External timings were not freshly rerun; the external result remains a historical matched-input comparison. TAR's sequential access and indexed frame extraction differ.

## 13. Compatibility changes

ALP 0.1 and original identifiers remain supported. Only selected WebP frames require ALP 0.2, flags 1 and method 6. ALP 0.1 readers reject the new version. Static compatible fixtures provide both versions. The CLI inspect output exposes the actual minor version. Older private research archives must be regenerated.

## 14. Known limitations

Bounded search can miss the global optimum. Cache keys depend on one operation's fixed settings. API mode changes are experimental. The decoder still allocates payload and output buffers, expands collective frames, and may read a base separately on each request. No claim is made about arbitrary untrusted hostile inputs, strict allocator limits, or true disk traffic. Candidate byte accounting excludes transient compressed vectors and codec-native memory. Optional WebP is compiled into the executable even when disabled at runtime. A full LTO study and per-codec fresh external comparison remain outstanding.

## 15. Package and release status

The candidate remains 0.1.0-alpha.1. Cargo package content listings exclude datasets and raw research assets. A dependency inventory and duplicate-version listing are retained. The local CLI size was approximately 2.95 MB versus 2.54 MB before, including WebP and hardening changes. Native stripping issued a missing libLLVM.dylib warning in the local toolchain; the release executable was produced. No publication, release or tag was created. License choice requires explicit owner approval.

## 16. Reproduction

Restore Phase 5 from the [source snapshot](phase5_1/phase5-source.tar.gz) using benchmarks/restore5.py. Follow [experiment instructions](../docs/EXPERIMENTS.md#phase-51-matched-benchmark). Compare the archived raw and summary measurements. Run the workspace test suite on debug and release and use the fuzz target with the recorded nightly toolchain. Baseline source and generated benchmark digests remain separately auditable.

## 17. Remaining release blockers

Observe Linux and Windows CI results, choose the project license, and resolve release stripping and distribution verification. Expanded fuzz campaigns, tight process-memory accounting, native codec resource behavior, and isolated external timing are future reliability and performance validation. The project keeps package publication disabled.

## 18. Recommendation

GO for local experimental alpha-candidate use. Public distribution awaits the owner license choice, release authorization and remote platform testing. Engineering gains are credible within the measured candidate family and workload. These results make no new scientific novelty claim.
