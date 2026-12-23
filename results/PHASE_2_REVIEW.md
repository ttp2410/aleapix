# Aleapix Phase 2 technical review

**Decision: PASS for the Phase 2 baseline experiment, with methodological and engineering limitations.**

Audit date: 2026-12-21 (UTC). The review covers the existing experimental Rust CLI, its four synthetic collections, the published [Phase 2 results](phase2-baseline/report.md), and three fresh runs of the same experiment. The production library scaffold and research scope are unchanged.

The audit confirms exact reconstruction for every tested image and reproducible byte accounting. It also identifies weaknesses in benchmark attribution, tail-latency measurement, validation, and failure reporting. The evidence supports a bounded exploratory baseline study. It is insufficient for a general image-compression performance claim or a production readiness claim.

## 1. Correctness verification

### Audit procedure and environment

The audit used the existing locked dependency versions and executable built with the release profile. The environment matched the original documented run: Apple M4 Pro (12 CPU cores, 24 GB RAM), macOS 27.2.1 (`26B131`), Rust 1.99.1 (`58cf8f9c3`), Cargo 1.99.1, arm64. The repository HEAD was `a852aac491c4325d563cff2bb1b32109b3b2f95c`, with Phase 1 and Phase 2 still in the working tree. PNG 0.18.1, Zstandard Rust binding 0.13.6 with bundled Zstandard 1.6.0, and SHA-256 implementation 0.10.9 were locked in `experiments/Cargo.lock`.

The original reports and datasets were left intact. The following commands reproduce the three sequential audit runs from the repository root. `--offline` assumes the locked dependencies are already cached.

```sh
cargo test --locked --offline --all-targets
cargo test --locked --offline --doc
cargo test --locked --offline --all-targets --manifest-path experiments/Cargo.toml
cargo test --release --locked --offline --all-targets --manifest-path experiments/Cargo.toml
cargo fmt --check
cargo fmt --check --manifest-path experiments/Cargo.toml
cargo clippy --locked --offline --all-targets -- -D warnings
cargo clippy --locked --offline --all-targets --manifest-path experiments/Cargo.toml -- -D warnings
cargo build --release --locked --offline --manifest-path experiments/Cargo.toml

audit_dir=$(mktemp -d /tmp/aleapix-phase2-audit.XXXXXX)
experiments/target/release/aleapix-experiments prepare "$audit_dir/datasets"
cmp "$audit_dir/datasets/manifest.csv" results/phase2-baseline/dataset-manifest.csv
for run in 1 2 3; do
  experiments/target/release/aleapix-experiments run "$audit_dir/datasets" "$audit_dir/run-$run"
done
```

| Verification | Result |
| --- | --- |
| Existing library unit and documentation tests | Commands passed, zero tests discovered |
| Existing experimental package tests (debug and release) | Commands passed, zero tests discovered |
| Formatting, both packages | Passed |
| Clippy, both packages, all targets and warnings denied | Passed |
| Release build | Passed |
| Fresh CLI runs | 3/3 completed, 48/48 collection/method cases successful |
| Regenerated source images | 32/32 byte-identical with original files, source and pixel SHA-256 verified |
| Repeated archive encoding in an isolated test harness | 112/112 encodings matched the corresponding archive bytes; full and single-image decoding checks passed |
| Independent archive reconstruction | 16/16 archives, 128/128 images byte-perfect |
| Original and rerun CSV arithmetic and timing summaries | 64/64 summary rows, 512/512 individual rows, 4,480 raw timings checked |
| Byte-size reproducibility | 16/16 stored sizes and associated accounting fields identical in all three fresh runs |

The isolated test harness was a temporary copy of the experimental package with two audit-only tests appended inside `codec.rs` so the private `Archive.bytes` could be inspected. One test encoded each collection/method once and seven additional times, asserted byte identity, checked both decoding paths for each repeated encoding, and exported the first archive. The second test probed malformed metadata and an out-of-range index (Section 3). Neither test was added to the project source. The independent script parsed the serialized header and offset table, decoded PNG chunks using Python standard-library `zlib`, validated PNG chunk CRCs and applied all five PNG filters, and decoded Zstandard payloads with the locally installed Zstandard CLI v1.5.7. It reconstructed deltas independently using bytewise XOR. The independent script compared reconstructed pixels with the separately decoded source PNGs and matched the reported sizes and access costs to actual archive bytes. Thus the reconstruction check does not rely exclusively on the experiment's own decoding functions.

### Dataset and fidelity equivalence

All methods operate on the same ordered eight-image collections, with dimensions 256 × 256, packed RGB8, and 196,608 decoded bytes per image. The original-file method retains the Fast-preset source PNG, the independent method re-encodes the exact decoded RGB pixels at the High preset, and the two Zstandard methods preserve the same RGB bytes. The source PNG path verifies the geometry, channel type, bit depth, and decoded length. The raw-pixel paths enforce decompressed lengths and use the fixed geometry. Color profiles, alpha, EXIF orientation, and other original-file metadata do not occur in these datasets. The fidelity target established in the proposal is exact normalized decoded pixels.

In each fresh run, `decode_all` and `decode_one` returned the expected pixels for all 128 collection/method/image combinations. Including the seven timed decode repetitions and warm-up, each run performed 2,048 image-level comparisons across those two paths. Across three runs, they performed 6,144. The independent reconstruction produced the same pixel SHA-256 values for every source and archive image. No decoded-pixel mismatch occurred for legitimate inputs.

The four datasets are reproducible from the documented seed `0x416c6561`. The generated manifest matched the recorded manifest byte for byte, and an independent script checked the source byte size, SHA-256 of each PNG, and SHA-256 of the decoded RGB data against that manifest.

### Storage accounting and metric validation

The experimental envelope is materialized in memory: six little-endian `u32` values (24 bytes) plus `N + 1` little-endian `u64` offsets for `N` payloads. It occupies 96 bytes for the eight-frame original, independent, and delta methods and 40 bytes for the single-frame collective method. Independently parsing all sixteen physical archives verified the header values, monotonically increasing offsets, last offset equal to actual archive length, and payload boundaries.

Every stored byte belongs to the envelope or a codec payload. PNG and Zstandard intrinsic headers are already included. The delta reference is frame 0, stored once, and its size is counted within the payload total. It is 88,207 bytes in each of the three related collections and 196,623 bytes in the unrelated collection. No shared dictionary, external reference file, or external data asset is used. The benchmark assumes the fixed RGB decoder conventions and does not include executable/library sizes, which are common implementation infrastructure. There is no production or standalone interoperable file specification implied by this envelope.

For each of the four reports the audit independently recomputed all storage and access aggregates and nearest-rank timing summaries from CSV. The following definitions matched the stored figures within the displayed rounding precision:

- Raw size = `8 × 256 × 256 × 3 = 1,572,864` bytes per collection.
- Compression ratio = raw pixel bytes / total stored bytes, including the envelope.
- Space savings (%) = `100 × (1 − candidate total stored bytes / baseline total stored bytes)`.
- Original packaged baseline = sum of eight original PNG file lengths + 96 bytes.
- Mean individual logical retrieval bytes = arithmetic mean of all eight individual retrieval byte counts, including metadata and needed payloads.
- Nearest-rank median and p95 = sorted sample at rank `ceil(0.5n)` and `ceil(0.95n)`, respectively.

The figures use the packaged original baseline and the packaged independent PNG baseline consistently. A negative savings value correctly represents a larger archive. No double-counted reference, omitted payload, denominator substitution, or calculation error was found in the successful runs.

## 2. Benchmark summary

### Storage and compression effectiveness

The raw size for each collection is 1,572,864 bytes. All values below are measured serialized sizes in bytes, including the experimental envelope. Savings in the last two columns are relative to independent PNG. Sizes and savings replicated exactly in the three audit runs.

| Collection | Original files (sum) | Packaged original | Independent PNG | Collective Zstd | Reference delta | Collective savings | Delta savings |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Identical | 1,099,296 | 1,099,392 | 543,256 | 92,148 | 88,485 | 83.04% | 83.71% |
| Slightly modified | 1,090,852 | 1,090,948 | 540,682 | 93,772 | 98,832 | 82.66% | 81.72% |
| Visually similar | 1,099,534 | 1,099,630 | 544,702 | 673,196 | 1,085,044 | −23.59% | −99.20% |
| Unrelated | 1,575,576 | 1,575,672 | 1,575,792 | 1,572,949 | 1,573,080 | 0.18% | 0.17% |

| Collection | Original ratio | Independent ratio | Collective ratio | Delta ratio |
| --- | ---: | ---: | ---: | ---: |
| Identical | 1.43 | 2.90 | 17.07 | 17.78 |
| Slightly modified | 1.44 | 2.91 | 16.77 | 15.91 |
| Visually similar | 1.43 | 2.89 | 2.34 | 1.45 |
| Unrelated | 0.9982 | 0.9981 | 0.99995 | 0.99986 |

The unrelated collection ratios are shown at increased precision because two-decimal rounding masks the fact that all four stored representations exceed the raw pixel byte count. Collective Zstandard is only 85 bytes larger than raw RGB and 2,843 bytes smaller than independent PNG. This is near-incompressibility, with a small difference in codec and packaging overhead.

### Encoding, full decoding, and individual decoding timings

The following are **ranges of the per-run medians** across three sequential fresh process invocations (µs). Each per-run encoding and full-decoding median uses seven measured trials. Each per-run individual median pools 56 trials, seven for each of eight indices. These ranges summarize observed run-to-run variability on the audit machine; they are not confidence intervals or absolute performance guarantees. The 1,120 measurements per invocation and all original reported percentiles were verified independently.

| Collection | Method | Encode median range (µs) | Full decode median range (µs) | Single-image median range (µs) |
| --- | --- | ---: | ---: | ---: |
| Identical | Original PNG | 32.5–38.0 | 2188.8–2221.6 | 266.3–269.1 |
| Identical | Independent PNG | 89602.7–90193.8 | 1757.1–1840.0 | 217.1–230.9 |
| Identical | Collective Zstd | 625.7–656.5 | 178.5–194.1 | 159.2–171.3 |
| Identical | Reference delta | 641.6–656.4 | 240.4–261.4 | 157.8–160.8 |
| Slightly modified | Original PNG | 28.3–30.6 | 2136.4–2230.5 | 270.0–275.5 |
| Slightly modified | Independent PNG | 86279.3–86622.9 | 1859.9–1875.8 | 227.9–235.5 |
| Slightly modified | Collective Zstd | 655.4–660.0 | 200.2–201.7 | 164.8–181.1 |
| Slightly modified | Reference delta | 712.6–737.5 | 355.0–418.7 | 161.0–167.8 |
| Visually similar | Original PNG | 29.0–35.0 | 2201.3–2232.4 | 264.3–277.7 |
| Visually similar | Independent PNG | 88957.9–89656.2 | 1859.1–1914.1 | 222.9–234.0 |
| Visually similar | Collective Zstd | 5150.3–5215.2 | 1174.7–1203.0 | 1181.0–1190.6 |
| Visually similar | Reference delta | 5362.6–5513.1 | 1387.2–1422.6 | 304.3–310.4 |
| Unrelated | Original PNG | 53.1–59.5 | 142.7–158.2 | 14.8–16.2 |
| Unrelated | Independent PNG | 19890.4–19991.4 | 643.0–656.9 | 76.7–79.8 |
| Unrelated | Collective Zstd | 163.5–179.2 | 36.2–40.7 | 19.6–21.8 |
| Unrelated | Reference delta | 219.1–227.4 | 51.1–56.5 | 10.1–10.1 |

The original-file encoding measurement is packaging pre-existing image files; its numerical value cannot be interpreted as original PNG compression speed. The independent PNG High preset performs much more expensive processing than Zstandard level 3, so the encoding speed difference reflects those specific codec configurations. The collective decoder processes eight images internally for every individual retrieval. It can nevertheless have low latency when the representation is very compressible or when Zstandard emits effectively uncompressed data. On the shifted collection, individual collective decoding is substantially slower than independent PNG in all fresh runs. Delta and collective timing ranges overlap on the identical and slightly modified collections for individual retrieval, so a universal speed ranking cannot be inferred from the medians.

### Individual decoding cost

The following average logical compressed input costs were independently verified using actual chunk lengths. They count the full envelope once per request and only the required payloads. Every target is equally represented in the mean. These are byte-accounting estimates under the benchmark access model, rather than physical bytes fetched from storage or memory.

| Collection | Original PNG (B) | Independent PNG (B) | Collective Zstd (B) | Reference delta (B) |
| --- | ---: | ---: | ---: | ---: |
| Identical | 137,508.00 | 67,991.00 | 92,148.00 | 88,325.75 |
| Slightly modified | 136,452.50 | 67,669.25 | 93,772.00 | 89,619.12 |
| Visually similar | 137,537.75 | 68,171.75 | 673,196.00 | 212,895.62 |
| Unrelated | 197,043.00 | 197,058.00 | 1,572,949.00 | 368,764.12 |

The original and independent methods decode one PNG. Collective Zstandard decodes all eight images (1,572,864 raw bytes) and copies the requested image. Reference delta decodes only its base for index 0, or the base plus one delta for other indices (393,216 raw bytes before XOR reconstruction for a non-base target). Full delta decoding shares the base reconstruction across all seven dependent images. The access-cost count for each index, reference depth of at most one, and recorded mean all match actual archive contents. The original [individual CSV](phase2-baseline/individual.csv) contains the corresponding per-index latencies and nearest-rank p95 values.

## 3. Methodology issues

The following issues were found. Severity refers to impact on interpretation or reuse of this Phase 2 experiment. Actual validated results above remain usable within their specified conditions.

| ID | Severity | Issue | Evidence and impact |
| --- | --- | --- | --- |
| A01 | High, attribution | Independent PNG vs collective Zstd confounds codec, transform, preset, and cross-image dependence. | [`codec.rs:30`](../experiments/src/codec.rs#L30): PNG High operates per image with PNG filters, Zstd level 3 operates on raw bytes. Equal pixels and geometry ensure fidelity equivalence, but differences cannot be attributed exclusively to inter-image redundancy. An independent raw RGB Zstd level-3 control, using equivalent packaging, would help isolate the collective effect. That control is absent. |
| A02 | High, generality | One collection per category, same small geometry and one shared synthetic scene. | [`dataset.rs:53`](../experiments/src/dataset.rs#L53): identical, modified and similar groups derive from one scene. Noise controls model entropy, unlike typical unrelated photographs. No statistical inference across scenes, collection sizes, shifts, or real images is possible. The regenerated datasets are reproducible yet narrow. |
| A03 | Medium, timing | Small fixed-order, warm-memory timing protocol. | [`main.rs:30`](../experiments/src/main.rs#L30), [`main.rs:186`](../experiments/src/main.rs#L186): seven measured trials after a warm-up; deterministic method and target order; independent PNG pre-encoded for baseline sizing before its timed operation. No randomized or counterbalanced method order, process isolation per method, controlled CPU frequency, explicit cache condition, or measurement of timer overhead. The previous output remains alive until the next result is assigned. Three reruns substantiate local orders of magnitude, but the small differences and tail latency are weakly characterized. |
| A04 | Medium, statistics | The per-operation p95 for seven trials is the maximum, and pooled individual p95 combines different target indices. | [`main.rs:24`](../experiments/src/main.rs#L24), [`main.rs:124`](../experiments/src/main.rs#L124): percentile computation is correct for the documented nearest-rank convention, but seven trials do not estimate a population p95 robustly. The 56-sample pooled distribution describes uniform enumeration of the targets under this protocol. It is useful descriptively, but misses workload-specific and target-level uncertainty. |
| A05 | Medium, correctness coverage | Existing CLI checks the last encoded archive, not the correctness of every archive produced during encoding timing. | [`main.rs:78`](../experiments/src/main.rs#L78): the encoding validation closure is `|_| Ok(())`; subsequent decode checks use only the final archive. This does not invalidate the reported decoding comparisons. The audit-only repeat-encode test verified seven additional encodings of every method/collection for byte identity and full and individual reconstruction. The existing repository has zero automated tests discovered by Cargo. |
| A06 | Medium, failure reporting | Preparation/load errors and baseline pre-encoding errors escape before accumulated reports are flushed; old success files may remain in a reused output directory. | [`main.rs:187`](../experiments/src/main.rs#L187), [`main.rs:231`](../experiments/src/main.rs#L231). Confirmed in a temporary copy by removing the manifest row for `identical/00` and pointing `run` at a copied previous run directory. It returned exit status 1 with `manifest mismatch for identical/00`, but the prior success `summary.csv` and `report.md` remained byte-identical. Failures during `measure` may also leave partial individual/timing rows before a failed summary row is generated. Consumers should check the process exit status and use fresh output directories. This failure path did not affect the successful Phase 2 reports. |
| A07 | Medium, archive robustness | The benchmark header's count, dimensions, channel identifier, and frame count are stored but ignored by the decoder. Bounds and malformed offsets are unchecked. | [`codec.rs:90`](../experiments/src/codec.rs#L90), [`codec.rs:134`](../experiments/src/codec.rs#L134). Audit-only test zeroed bytes 4–23 of a valid collective archive; `decode_all` still returned the expected pixels because fixed constants were used. `decode_one(8)` on an eight-image archive panicked, reproduced by catching the panic in the temporary test. Current CLI calls only valid indices on internally generated archives. The private envelope is therefore adequate for measuring the tested sizes but has no robust general loading or validation path. |
| A08 | Low, metric interpretation | Logical access bytes and warm in-memory timing do not measure physical random I/O, memory traffic, or peak allocation. | [`codec.rs:117`](../experiments/src/codec.rs#L117): the entire metadata area is charged for each target even though the decoder accesses only needed header/offset fields. This is a coherent conservative accounting convention and is documented. Full and per-target decode allocation, file-system caching, physical I/O, and peak memory have not been measured. |
| A09 | Low, manifest/output robustness | Manifest verification searches for a matching line rather than parsing unique entries and validating the complete membership; generation and export write directly to their destination. | [`dataset.rs:113`](../experiments/src/dataset.rs#L113), [`dataset.rs:136`](../experiments/src/dataset.rs#L136), [`main.rs:231`](../experiments/src/main.rs#L231). Missing or modified expected rows are rejected, but duplicate or additional rows are ignored. Reusing an existing directory can also replace source files or leave incomplete results on interruption. The valid 32-row manifest and expected source content were independently checked. |
| A10 | Low, provenance | The experiment source was uncommitted at original measurement time, and the recorded Git revision refers to the initial repository commit. | The run record discloses the working-tree state. The matching regenerated dataset and identical encoded sizes independently support reproducibility, but the revision alone does not identify the actual measured source. A committed revision or recorded source-tree digest would improve durable provenance. |

No incorrect numeric fields or false successful reconstruction result were found in the recorded baseline CSV files. The weaknesses in A01–A04 limit causal and performance claims. A05–A09 identify coverage gaps and implementation defects in the broader harness behavior rather than evidence that the legitimate input measurements are incorrect.

## 4. Findings by dataset

The audit separately quantified the average changed-pixel fraction and mean absolute channel-value difference for each of the seven non-base images relative to image 0. Channel differences use the 0–255 RGB sample scale. These are diagnostics of pixel alignment and magnitude, not perceptual similarity metrics.

| Collection | Mean changed pixels | Mean absolute channel difference |
| --- | ---: | ---: |
| Identical | 0.0000% | 0.0000 |
| Slightly modified | 1.1719% | 1.2828 |
| Visually similar | 98.2274% | 16.5823 |
| Unrelated | 100.0000% | 85.4031 |

**Identical.** Both shared methods exploit repeated information, with delta smallest at 88,485 bytes versus 92,148 bytes for collective Zstandard. Exact duplicates produce zero XOR residuals and the reference can be reused. Their storage savings are large relative to independent PNG, and collective Zstandard had lower full-decode medians in the three runs. Neither method achieves deduplication by representing each identical image as an explicit reference-only entry. A direct deduplication baseline could establish the overhead floor for this case.

**Slightly modified.** Each non-base image changes only a 24 × 32 patch (1.1719% of pixels) in the scene. Collective Zstandard was smaller by 5,060 bytes than the XOR delta method; both saved over 81% relative to independent PNG. Delta reports slightly lower average logical individual retrieval bytes (89,619 versus 93,772), and its individual median range overlaps collective. This is evidence for strong savings on aligned, sparsely modified synthetic data.

**Visually similar.** Translation and tint change most exact pixel positions (98.2274%). Independent PNG was the smallest tested representation, and both collective and XOR methods were worse by 23.59% and 99.20%. Full decoding of the collective representation was faster than independent PNG at these settings, but individual collective retrieval was about 1.18–1.19 ms versus 0.22–0.23 ms for independent PNG. The XOR reference does not compensate for spatial translation or tint. The result is consistent with the lack of alignment and illustrates why visual resemblance alone cannot guarantee savings from byte-exact deltas. Since translation and tint were changed together, this experiment cannot separate their individual effects.

**Unrelated.** The independent pseudo-random noise control has practically no exploitable byte-level redundancy. All four representations exceed the raw 1,572,864-byte collection; independent PNG is 120 bytes larger than packaged originals. Collective Zstandard and reference delta differed by only 131 bytes and saved less than 0.2% relative to independent PNG. This small advantage is compatible with codec/container overhead rather than evidence of meaningful across-image compression. Independent PNG has much lower logical access bytes than collective Zstandard, although the latter and delta were faster to decode in memory on these particular high-entropy frames. That speed observation cannot establish physical random-access performance.

Taken together, the findings are consistent with H1 for aligned redundancy and with a storage versus access-work trade-off relevant to H2. They are preliminary and do not demonstrate causal effects across realistic image sets or characterize a universal best method.

## 5. Recommended compression strategies

These are research recommendations based on the measured cases, pending separate comparison under equivalent fidelity and controlled encoding settings.

- Retain independent lossless image coding as the default fallback and size benchmark, especially for transformed or heterogeneous content. Include an independent Zstandard control with the same raw pixel representation and level as the collective and delta methods before attributing gains specifically to collection compression.
- Add duplicate detection as a comparator for exactly identical imagery. Retain identity/order for each logical image and include deduplication/index overhead when measuring the full storage cost.
- Consider bounded-reference delta coding for aligned, sparsely changed images. A single-hop reference limits additional dependency reconstruction. Compare candidate reference choices and direct encoding on total bytes, including the base and metadata.
- Consider collective Zstandard for strongly aligned image sets where storage and full-collection decoding dominate. Evaluate grouping or independently decodable blocks to characterize retrieval overhead when access is per-image.
- For shifted or otherwise transformed but visually similar imagery, investigate reversible alignment/prediction and residual coding as candidate approaches. Measure prediction parameters and exact residuals as part of the complete representation. The measured XOR result supports retaining independent fallback when residual coding expands data.
- Use measured savings and access-cost trade-offs to choose among candidate representations for heterogeneous collections. Quantify metadata and decoding dependencies of any alternative. The current results do not establish a need for a particular future binary format.

## 6. Remaining research gaps

The following gaps remain relevant to the research questions and to stronger experimental conclusions:

- Real and diverse lossless test collections with documented provenance, multiple independent groups per category, more variations of spatial and photometric changes, mixed similarity, and multiple dimensions and collection sizes.
- Controlled comparisons at matched lossless fidelity, including independent raw Zstandard, codec preset sweeps, trained shared dictionaries counted in total stored bytes, and reference selection or grouping. Additional methods require a fresh test design.
- Reliable performance studies with randomized or balanced run order, repeated process-level trials, more samples per target, sufficient sample sizes for tail latencies, and measured uncertainty across independent collections. Distinguish encoding from original-file packaging, cold/warm decoding, and whole-collection from individual access. Include peak memory and actual storage-access measurements.
- Persistent regression tests for every codec and both decoding paths, malformed metadata, invalid indices, missing/truncated inputs, failure reporting, and checking each encoded archive. Preserve immutable run artifacts alongside the precise measured source revision or source digest.
- The research proposal's shared-dictionary, randomized selection calibration, and probability-aware optimization questions remain untested. No evidence regarding selection frequencies, probability-weighted retrieval, or weighted quality allocation is available from Phase 2.

## 7. Final decision

**PASS — Phase 2 baseline experiments only.**

| Acceptance criterion | Audit decision |
| --- | --- |
| Exact normalized pixels for all tested lossless methods | Pass. Independently reconstructed all 128 cases and verified all rerun decode checks. |
| Equivalent source pixels and fidelity | Pass. All methods used equal RGB8 input and geometry, with codec/preset attribution limitations (A01). |
| Complete measured storage accounting | Pass. Independently parsed 16 actual archives, including reference data, offsets, and codec payload bytes. No dictionary was used. |
| Correct ratios, savings and timing aggregation | Pass. Recomputed the reported CSV values for the original and three fresh runs. |
| Reproducible datasets and archive sizes | Pass. Byte hashes and all 16 sizes reproduced exactly on the same locked environment. |
| Timing measurements | Pass for the documented exploratory warm-memory benchmark. Robust tail-latency, cold I/O and general speed claims remain unsupported. |
| Individual image decoding cost | Pass for logical required compressed bytes, dependencies and measured in-memory latency. Physical I/O and peak memory are unmeasured. |
| Honest reporting of regressions | Pass for the actual successful runs, including shifted-image expansion and noise overhead. Failed-run artifact handling needs correction before relying on reused output directories. |

The primary Phase 2 deliverable is a minimal empirical foundation. The fully reproduced storage results, independently verified pixel equality, and correct calculations are sufficient for that bounded purpose. A production readiness decision or a claim of general algorithm superiority would fail on the current evidence. The issues in Section 3 should be addressed or explicitly controlled before experiments are used to support stronger research claims.

No new compression features or Phase 3 implementation were undertaken during this review.
