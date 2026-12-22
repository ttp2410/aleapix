# Aleapix Phase 2.1 baseline refinement review

**Decision: PASS for baseline refinement.**

Date: 2026-12-21 (UTC). Two complete release-mode benchmark invocations finished successfully on the Apple M4 Pro. The refinement addresses the Phase 2 audit by introducing codec-matched controls, exact deduplication, broader image categories, persistent regression coverage, a reproducible shuffled schedule, immutable fresh-run result directories, and measured-source provenance. The historical [Phase 2 report](phase2-baseline/report.md) and [technical audit](PHASE_2_REVIEW.md) are preserved.

## 1. Implementation and verification

| Audit finding | Phase 2.1 response |
| --- | --- |
| A01 — confounded codec comparison | Added Independent Zstandard (raw RGB, level 3, one frame per image), enabling a matched codec comparison against Collective Zstandard (same level, one collection frame). |
| A02 — narrow synthetic data | Retained the original four controls, added eight distinct photographs, separate shifted and tinted photo controls, actual GUI screenshots, generated sprite animation, and a mixed photo duplicate collection. |
| A03/A04 — timing order and sample size | Increased measured repetitions from 7 to 31 with one warm-up. Shuffled all collection/method cases each round and the eight target indices within each case. Recorded raw schedules and repeated the entire benchmark in a separate process. |
| A05 — no persistent tests and unverified timed encodes | Added automated regression tests and verify full and individual decoding of every archive produced during every benchmark round. Validate invariant size/access accounting between rounds. |
| A06 — stale reports | Refuse any existing output directory, create a fresh directory with `running` status, publish `success` only after all data and reports are written. A handled error produces `failed` and `failure.txt`. |
| A07 — malformed input and index panic | Validate experimental header, frame count, offsets, deduplication mapping, decoded sizes, and requested image index. Validate the PNG end of stream. |
| A08 — access metric interpretation | Retain documented logical compressed input accounting and explicitly label timing as warm in-memory wall-clock. Physical I/O and peak memory remain unmeasured. |
| A09 — incomplete manifest validation | Require canonical expected manifest rows and exact collection membership/count. Verify each source PNG and decoded RGB SHA-256. Preparation refuses an existing dataset directory. |
| A10 — missing source provenance | Write compile-time source digests, locked dependency manifest, asset source manifest, executable SHA-256 and benchmark configuration for each run. |

Persistent tests in the experimental package passed in debug and release profiles:

- `codec::tests::lossless_round_trip_and_invalid_indices`: all six methods full and single-image round trip, indices at count and `usize::MAX`, deduplication payload count and mapping cost.
- `codec::tests::malformed_metadata_and_truncated_envelopes`: invalid fields, offsets, mapping, shortened header/metadata/envelope and shortened compressed payload even with an adjusted final offset.
- `tests::failed_run_and_existing_report_are_not_success`: invalid dataset generates a failed status, no success summary, and a reused result path is refused with existing artifacts intact.
- `tests::shuffle_reproducible_and_permutation`: equal seeds produce equal nontrivial permutations containing every case exactly once.

Formatting and Clippy (`-D warnings`) passed. The production library builds and its existing test command passes (zero library tests, since it remains a scaffold).

## 2. Dataset and reproducibility

The dataset has 10 collections × 8 images, each 256 × 256 RGB8 (1,572,864 raw bytes per collection). The first 32 normalized PNGs and manifest entries match Phase 2 exactly. The other 48 inputs combine the eight public-domain/CC0 scikit-image photographs, separately shifted and tinted versions, eight actual egui GUI screenshot fixtures, four original generated pixel-art robot frames repeated twice, and one mixed photo group with four unique photos and eight logical entries. External assets are pinned by URL and SHA-256; retrieval and normalization are documented in the [dataset readme](../datasets/README.md) and [asset list](../experiments/assets.tsv). A fresh independent preparation reproduced all 80 normalized source/pixel checksum entries byte for byte.

Each collection uses the same geometry, image order and exact decoded source pixels for all six methods. Photo sources may have been originally encoded in JPEG; PNG normalization establishes the lossless target for subsequent experimental encoding. Original PNG baseline means the prepared Fast-preset PNG files and their envelope, rather than the upstream source file sizes. All data required for decode is included in measured stored bytes.

The measured experimental implementation is identified by the exact compile-time SHA-256 manifest digest:

`fc59d6570788ae1241142075e85164e87941e564d7c7f7613249e8a809047719`

Measured executable SHA-256:

`a52b048dece2be1dfc8aec1849d2332d7fac6d0fac77ed1daf58aad93f999191`

The recorded source digests match the current experimental source, manifest, lockfile and asset list. Both invocations record identical executable and source digests. The Git base was `a852aac491c4325d563cff2bb1b32109b3b2f95c` with experimental code in the working tree; the digest identifies the measured content rather than relying on that earlier commit. The [source manifest](phase2_1-baseline/source-digests.tsv), [run configuration](phase2_1-baseline/run-config.txt), locked dependency versions, hardware/software information, and reproduction commands are retained in the result directory and [experiment protocol](../docs/EXPERIMENTS.md#phase-21-baseline-refinement-e01e02).

Both fresh invocations passed all 60 collection/method cases, producing 480 individual access rows and 18,600 timed measurements each. Across the two invocations, there were 37,200 measured timings and 61,440 successful image-level equality checks including warm-up (full decode and individual retrieval). The CSV ratio, savings, metadata overhead, access aggregate and nearest-rank percentile fields were independently recomputed. Every reported size and storage accounting field agreed across the two invocations, and all 16 historical Phase 2 method/collection sizes reproduced exactly in the refined experiment. Both success status files and full raw artifacts are retained.

## 3. Measured storage results

The primary and replication storage sizes are identical. The table below gives complete self-contained stored bytes, including metadata and reference information. The original Fast PNG source-file sum is available separately in both summary CSV files. The experimental envelope still has 96 bytes for eight payloads or 40 bytes for a collective frame. Exact deduplication stores a 32-byte image-to-payload mapping and an offset table for the number of unique payloads. The mapping is included even for collections without duplicates.

| Collection | Packaged original PNG | Independent PNG | Independent Zstd | Collective Zstd | Reference delta | Exact dedup Zstd |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| identical | 1,099,392 | 543,256 | 705,752 | 92,148 | 88,485 | 88,279 |
| slightly_modified | 1,090,948 | 540,682 | 702,646 | 93,772 | 98,832 | 702,678 |
| visually_similar | 1,099,630 | 544,702 | 705,935 | 673,196 | 1,085,044 | 705,967 |
| unrelated | 1,575,672 | 1,575,792 | 1,573,080 | 1,572,949 | 1,573,080 | 1,573,112 |
| photos_unrelated | 926,289 | 799,900 | 1,004,213 | 1,017,616 | 1,509,489 | 1,004,245 |
| photo_shifted | 1,008,308 | 1,004,930 | 1,340,467 | 177,062 | 1,435,571 | 1,340,499 |
| photo_tinted | 1,106,012 | 1,089,436 | 1,418,943 | 1,443,428 | 838,986 | 1,418,975 |
| screenshots | 178,147 | 98,763 | 91,069 | 87,368 | 246,080 | 91,101 |
| sprites | 13,874 | 5,802 | 3,080 | 5,565 | 7,105 | 1,588 |
| photo_mixed_duplicates | 1,002,219 | 974,411 | 1,309,990 | 636,959 | 1,145,635 | 626,056 |

Savings relative to **independent Zstandard** isolate the codec/representation comparison more clearly than the original independent-PNG control. Negative savings denote expansion.

| Collection | Collective | Delta | Exact dedup | Dedup unique payloads |
| --- | ---: | ---: | ---: | ---: |
| identical | 86.943% | 87.462% | 87.492% | 1 |
| slightly_modified | 86.654% | 85.934% | -0.005% | 8 |
| visually_similar | 4.638% | -53.703% | -0.004% | 8 |
| unrelated | 0.008% | 0.000% | -0.002% | 8 |
| photos_unrelated | -1.335% | -50.316% | -0.003% | 8 |
| photo_shifted | 86.791% | -7.095% | -0.002% | 8 |
| photo_tinted | -1.726% | 40.873% | -0.002% | 8 |
| screenshots | 4.064% | -170.213% | -0.035% | 8 |
| sprites | -80.682% | -130.682% | 48.442% | 4 |
| photo_mixed_duplicates | 51.377% | 12.546% | 52.209% | 4 |

### Findings

- **Identical:** exact dedup stores one shared frame and eight mapping entries, achieving 87.49% savings relative to Independent Zstandard, or 83.75% relative to Independent PNG. Its 88,279 bytes slightly improve on reference delta (88,485 bytes) and collective (92,148 bytes). The output still represents eight logical images.
- **Slightly modified:** collective saves 86.65%, and first-image XOR delta saves 85.93% against the matched Zstandard baseline. Exact dedup finds no identical images and adds 32 bytes of mapping overhead.
- **Original visually similar synthetic scene:** collective is 4.64% smaller than the matched Zstandard baseline, although it remains 23.59% larger than Independent PNG. In contrast, XOR delta is 53.70% larger than Independent Zstandard. This resolves the codec/representation attribution ambiguity in Phase 2 while retaining its adverse PNG comparison.
- **Independent noise:** raw Zstandard frames provide effectively no meaningful compression, irrespective of collection encoding. Collective saves only 131 bytes (0.0083%) over independent Zstandard. Delta equals its baseline and exact dedup adds mapping overhead.
- **Unrelated photographs:** collective expands by 1.33% and XOR expands by 50.32% relative to the matched codec. Independent PNG was the smallest tested representation at 799,900 bytes. Cross-image compression is not necessarily beneficial for different photo subjects.
- **Shifted photograph:** collective saves 86.79%, demonstrating that repeated byte substrings can survive the specific cyclic horizontal translation despite spatial position changes. XOR delta expands by 7.09%. This is one photograph and one synthetic transformation sequence; it does not establish invariance to arbitrary translation or geometric transformations.
- **Tinted photograph:** collective expands by 1.73% because the brightness change alters many literal byte matches. XOR delta saves 40.87% relative to Independent Zstandard. This contrast with the shifted photograph demonstrates the importance of measuring different transformation types independently.
- **Screenshots:** collective saves 4.06% against independent Zstandard, whereas aligned XOR with the first screenshot expands by 170.21%. The screenshots include multiple distinct GUI scenes, with no exact duplicates after normalization.
- **Sprites:** individual RGB Zstandard is exceptionally compact on the blocky palette images. Collective and delta expand relative to it by 80.68% and 130.68%. Deduplication retains four unique logical frames and saves 48.44%, producing 1,588 bytes. The mapping overhead is a substantial fraction of an individual tiny frame, so measured metadata matters.
- **Mixed duplicate photos:** exact deduplication shares four unique payloads and saves 52.21%; collective saves 51.38%; delta saves 12.55%. This tests exact sharing in the presence of nonduplicates, whereas the all-identical synthetic group tests the simplest savings case.

These comparisons give stronger evidence for inter-image redundancy under a matched raw RGB and Zstandard configuration. Different payload counts also affect headers and metadata, which are included in the measured savings. Independent PNG remains a useful practical comparison with a different transform and preset.

## 4. Timing and individual access

The measured schedule uses 31 rounds, each containing all 60 cases in a new deterministic permutation, plus one unmeasured warm-up. Within each round the individual indices are also shuffled. All 31 measured permutations were distinct and complete. The operation order and trial/target identifiers were validated against the recorded raw timing CSV in both runs. No correctness checks or dataset loading occur inside the measured operation time. An encoding is always followed by full and single-image verification on that archive. The same seeded schedule is used for both separate processes.

Primary/replication median ranges for individual retrieval are reported below for the four Zstandard-based methods on the expanded real/transformed/deduplicable datasets (microseconds). These are observed two-run ranges of the pooled single-image medians, not statistical confidence intervals. For encode and full-decode medians/p95, all methods and individual-index measurements, consult the complete reports and CSVs.

| Collection | Independent Zstd | Collective Zstd | Reference delta | Exact dedup Zstd |
| --- | ---: | ---: | ---: | ---: |
| photos_unrelated | 136.0–137.8 | 994.6–1013.4 | 109.9–112.5 | 134.8–135.0 |
| photo_shifted | 96.5–98.4 | 144.7–148.5 | 113.4–113.5 | 93.3–96.2 |
| photo_tinted | 82.6–83.9 | 987.5–1005.8 | 285.6–290.0 | 83.8–84.1 |
| screenshots | 32.9–33.0 | 282.8–284.8 | 139.5–140.0 | 32.5–32.7 |
| sprites | 10.8–11.5 | 61.8–63.4 | 29.7–29.9 | 11.5–11.6 |
| photo_mixed_duplicates | 97.8–98.8 | 499.0–500.3 | 105.6–105.9 | 100.5–101.2 |

Mean logical retrieval bytes (complete experimental metadata plus required compressed payload, no cached decompressed reference) are identical across runs.

| Collection | Independent Zstd | Collective Zstd | Reference delta | Exact dedup Zstd |
| --- | ---: | ---: | ---: | ---: |
| photos_unrelated | 125,610.62 | 1,017,616.00 | 335,361.50 | 125,642.62 |
| photo_shifted | 167,642.38 | 177,062.00 | 326,121.75 | 167,674.38 |
| photo_tinted | 177,451.88 | 1,443,428.00 | 261,930.50 | 177,483.88 |
| screenshots | 11,467.62 | 87,368.00 | 50,534.12 | 11,499.62 |
| sprites | 469.00 | 5,565.00 | 1,298.50 | 469.00 |
| photo_mixed_duplicates | 163,832.75 | 636,959.00 | 289,879.75 | 163,832.75 |

Collective decompresses the whole collection for each individual request, while independent and deduplicated methods decode a single compressed frame. XOR needs one base plus a residual for a non-base target. A small packed collective payload (shifted photographs, for example) may still incur greater single-image latency than its independent counterpart. In mixed duplicate photos, exact dedup reduces archive size substantially with the same average logical input bytes per retrieval as independent Zstandard and comparable measured per-image latency. Deduplication incurs hash/equality and mapping work on encoding, and it avoids re-encoding exact duplicates. In the sprite collection, where independent frames are tiny, dedup encoding was slower than independent encoding (approximately 527–534 µs versus 111–112 µs), despite saving storage.

There was no decode or encode failure in either successful run. Storage expansions are intentionally retained. The failed-run regression is a separate, deliberately invalid input test and confirms failure reporting. Run status is authoritative: a failed or interrupted new run is incomplete; an existing successful directory can only refer to its earlier completed invocation, because reuse is explicitly rejected with a nonzero exit code.

## 5. Limitations and research implications

- The expanded suite has real subject diversity and actual software screenshots, but one normalized collection per category and one image per transformation experiment. Derived groups reuse the same eight photos and are not statistically independent. Nearest-neighbor square resizing and RGB8 compositing intentionally standardize inputs and can affect compressibility. The results concern these normalized images.
- The codec-matched control improves attribution, but the frame granularity and index overhead still differ and contribute to the measured collection benefit. Results apply to Zstandard level 3, not the entire range of codec settings. The PNG control retains the High preset, so PNG encoding speed is not preset- or compute-budget-matched.
- Thirty-one rounds and two fresh processes improve timing evidence, but thermal/load variability, cache state and allocation affect wall-clock measurements. Full decode and individual decode follow encoding, with no storage read or cold-cache measurement. Pooled p95 is descriptive of uniform enumeration, with 31 measurements per target and 248 per collection/method. Robust workload tail estimates and physical resource usage require a separate study.
- The private envelope validates geometry, count, payload indices, offsets, and truncation. It does not define a production format, authenticated data, external dictionaries, arbitrary dimensions, or a hardened untrusted-file interface. Additional validation and adversarial cases remain appropriate if the scope later expands.
- Byte-perfect reconstruction compares normalized pixels, not original external file bytes or metadata. Original Fast-preset PNG packaging preserves its source PNG byte sequence, but all methods are evaluated against the normalized lossless target.

The evidence now favors direct deduplication for exact duplicates, collective coding when byte-level sharing is strong and full collection reconstruction is acceptable, and reference deltas when residuals are sparse/compressible. Independently coded images remain useful for unrelated sets and per-image access. The transformed cases demonstrate that no single tested method dominates across content and transformations. These are conditional observations rather than general compression guarantees. Shared dictionary experiments and probability-related research remain outside the refinement.

## 6. Deliverables and decision

- [Primary measured report](phase2_1-baseline/report.md) and [replication report](phase2_1-replication/report.md)
- [Primary summary](phase2_1-baseline/summary.csv) and [replication summary](phase2_1-replication/summary.csv)
- [Primary individual retrieval CSV](phase2_1-baseline/individual.csv) and [replication individual retrieval CSV](phase2_1-replication/individual.csv)
- [Primary raw timings and randomized order](phase2_1-baseline/timings.csv) and [replication raw timings](phase2_1-replication/timings.csv)
- [Dataset checksums](phase2_1-baseline/dataset-manifest.csv), [upstream asset hashes](phase2_1-baseline/assets.tsv), [measured source hashes](phase2_1-baseline/source-digests.tsv), and [run configuration](phase2_1-baseline/run-config.txt)

**PASS — Phase 2.1 complete.** All requested refinement work is implemented in the experimental package; the regression suite, full measurements, identical replicated size accounting, and checksum verification support this limited research milestone. No final Aleapix binary format or probability-aware algorithm has been implemented.
