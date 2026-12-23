# Phase 3.1 — Adaptive compression refinement

## 1. Executive summary

The combined strategy stored the 39 held-out collections in **2,439,322 bytes**, 144 bytes (0.0059%) above the finite layout oracle. It matched 37 minima and reduced the worst individual gap from 88.54% to 0.13%. Against 3,613,120 bytes for the best independent choices it saved **32.49%**. The raw test input was 7,022,592 bytes, giving a 2.88× compression ratio.

The principal improvement came from selective full encodes and comparing layout costs. More samples alone provided little benefit. The combined method took a median 2.19 ms to encode, versus 5.29 ms for the full layout oracle and 0.12 ms for the original rule. This substantial slowdown relative to Phase 3 matters when choosing a baseline. Individual median access latency changed little, while logical access bytes and p95 latency increased.

All 206,336 full-path and indexed image comparisons passed, including warm-ups. All eight experimental tests passed in debug and release. Formatting and strict Clippy checks passed for both packages. These results support a controlled Phase 4 research comparison with explicit latency and access baselines.

## 2. Research hypotheses

1. Distributing samples across a frame will detect local edits and improve exact method matches over the central strip.
2. Screening candidates using spatial features, then comparing actual compressed lengths, will reduce expensive mistakes on mixed duplicates, unrelated frames and near-duplicates.
3. Similarity-based partitioning can limit dependencies and improve storage when a collection mixes content types. Its benefits must pay for extra encoding work, boundaries and metadata.

## 3. Technical implementation

The [Rust implementation](../experiments/src/refine.rs) reuses the five [experimental codecs](../experiments/src/codec.rs). PNG uses High. Independent, collective, XOR and exact dedup use Zstandard level 3. The original selector remains available in the Phase 3 CLI. The new driver applies that same decision rule to proportional central strips at smaller sizes.

- **Sampling.** Center covers 1/16 of the image. Bands sample three full-width regions with height rounded down, covering 4.69–6.25% depending on resolution. Sides use two vertical edge strips totaling 1/16. The grid spaces 16 square blocks across the boundaries and interior. Random selects 16 distinct blocks of a 16 × 16 tiling using seed 31026. Both cover 1/16. Large doubles grid block width to cover 1/4. All frames share sample positions.
- **Screening.** The legacy sample rule estimates independent, joint and XOR costs, absolute differences and horizontal filtering. The refined rule also measures sample byte entropy, horizontal and vertical residual compression, exact duplicate fraction and mean reference distance at every 97th RGB byte. It always compares complete independent and collective Zstandard payloads. It includes dedup when exact repeats exist and includes XOR if distance is below 48 or the sample rule favors delta. PNG enters when entropy is below 7.96 bits, duplicate fraction is below 60%, and either the sample favors PNG, gradients cost less than 1.08 times the joint rate, or the joint rate exceeds 0.50 with distance at least 32. The smallest complete screened candidate wins. These are experimental thresholds. Sampling costs include prediction and candidate construction. Full candidate encodes are charged separately inside total encoding.
- **Layout.** Scan original index order, splitting before a frame when sampled distance to the current base exceeds 34 and adjacent distance exceeds 30, or after at least four frames if base distance exceeds 18. Adaptive mode evaluates whole and this proposed layout, choosing the smaller serialization. This bounds the number of layouts and does not enumerate arbitrary partitions. Similarity to the reference controls dependency span. There is no separate latency penalty. Each selected group supports individual access and has at most one extra XOR reference.
- **Accounting.** A bare archive carries the original 24-byte header, eight bytes per payload offset including the terminal offset and four bytes per logical index for deduplication. Multiple groups add one tagged group count and four-byte end offsets per group. The parser validates bounds, inner geometry, group totals and terminal size. Logical order follows contiguous group counts. Delta bases are counted once inside payloads. No external dictionaries are required. The benchmark reopens serialized bytes for each trial and times parsing separately.

## 4. Dataset composition

Each new split has 39 groups and 234 instances (207 distinct normalized pixel hashes), including 54 independently selected source photographs. Across the three new splits this gives 702 instances. The separate 104-image historical panel gives 806 total. There are 4, 6 or 8 images per group at 64, 96 or 128 pixels square, plus historical 256-pixel inputs. New photographs come from the [TensorFlow flower archive](https://www.tensorflow.org/tutorials/load_data/images) under [CC BY 2.0](https://creativecommons.org/licenses/by/2.0/). Each photo ID belongs to one group. The [manifest](phase3_1/manifest.csv) records credits, URLs, transformations, inputs and hashes. The rerun checked source identity, source hashes and normalized hashes across splits. An additional 256-bit horizontal difference hash check found a minimum distance of 78 bits between selected photographs in different new splits. This screen cannot establish complete visual independence.

The suite includes distinct photographs, photos interleaved with unrelated noise, duplicates, mixed groups, circular shifts, small top-edge patches, exposure and color changes, high-entropy noise, tiled textures, generated UI lists, sprites and bottle product illustrations. Real GUI screenshots, native texture crops and additional photo subjects appear in the historical panel. The new product images are illustrations. Development, validation and test share generator designs, but have separate seeds and source families. New natural-photo coverage is concentrated on flowers.

## 5. Experimental methodology

The plan and rules were fixed before the shuffled run. No thresholds were fitted on the test data. The three new splits use the same settings. Historical results are diagnostic because they informed the design. All tests used an Apple M4 Pro with 24 GB RAM, macOS 27.2.1, Rust 1.99.1 release mode and Python 3.15.2. Each worker runs one strategy on one collection, with a warm-up and seven measured rounds. Case and retrieval order use separate seeded permutations. Timing covers prediction, complete candidate processing and serialization. Full and single latency start at the parsed index. Logical retrieval bytes include the outer directory and needed inner metadata and frames. RSS covers the whole worker including verification and index construction. File access is outside timed calls.

The independent comparator uses the smaller complete PNG or independent Zstandard result per collection. The whole oracle tries all five codecs. The layout oracle additionally tries pairs, fours (allowing a shorter last group), and the proposed boundaries. Each fixed layout is separable, so selecting the smallest of all five complete candidates for each group and adding the directory gives its minimum. The overall minimum is limited to this finite family. Oracle latency includes repeated work across distinct layouts. Storage savings and oracle excess use ratios of summed bytes. Selection hits count exact byte minima including ties.

The sampling-only ablation applies the old rule to the grid. Center applies the new rule to the old region. Bands, sides, random, large and refined apply the same new screening rule with different sampling. Refined uses the smaller grid. Legacy-adaptive changes only the layout search. Refined-adaptive combines both changes and is the primary experimental strategy.

## 6. Phase 3 versus Phase 3.1

The historical panel combines both previous splits. Gap and hits refer to the minimum over the full layout family. Savings use the smaller independent PNG or Zstandard archive per group. Worst is the largest individual percentage excess over the layout oracle.

| Panel | Mode | Bytes | Saved % | Gap % | Hits | Worst % | Encode µs |
|---|---|---|---|---|---|---|---|
| legacy | legacy | 5654710 | 34.43 | 4.42 | 7/13 | 23.59 | 1310.08 |
| legacy | refined | 5475776 | 36.51 | 1.11 | 10/13 | 11.99 | 71320.88 |
| legacy | refined-adaptive | 5418280 | 37.18 | 0.05 | 11/13 | 3.07 | 107286.83 |
| legacy | oracle-all | 5415566 | 37.21 | 0.00 | 13/13 | 0.00 | 306983.75 |
| development | legacy | 2556077 | 29.45 | 4.89 | 23/39 | 100.00 | 120.21 |
| development | refined | 2505452 | 30.85 | 2.81 | 33/39 | 25.32 | 1260.71 |
| development | refined-adaptive | 2437161 | 32.73 | 0.01 | 37/39 | 0.13 | 1768.21 |
| development | oracle-all | 2437017 | 32.73 | 0.00 | 39/39 | 0.00 | 5279.67 |
| validation | legacy | 2608652 | 29.00 | 5.02 | 23/39 | 88.20 | 119.12 |
| validation | refined | 2555309 | 30.45 | 2.87 | 33/39 | 27.95 | 1013.42 |
| validation | refined-adaptive | 2484098 | 32.39 | 0.01 | 37/39 | 0.12 | 1980.33 |
| validation | oracle-all | 2483954 | 32.39 | 0.00 | 39/39 | 0.00 | 5284.50 |
| test | legacy | 2543544 | 29.60 | 4.28 | 24/39 | 88.54 | 121.21 |
| test | refined | 2487337 | 31.16 | 1.97 | 33/39 | 21.32 | 1251.04 |
| test | refined-adaptive | 2439322 | 32.49 | 0.01 | 37/39 | 0.13 | 2187.04 |
| test | oracle-all | 2439178 | 32.49 | 0.00 | 39/39 | 0.00 | 5293.33 |

## 7. Per-category test results

Each category has three source groups. Excess percentages use the summed oracle bytes for that category. The last two columns show the combined rule.

| Category | Legacy gap % | Refined gap % | Combined gap % | Saved % | Hits |
|---|---|---|---|---|---|
| brightness | 0.00 | 0.00 | 0.00 | 30.96 | 3/3 |
| color | 0.00 | 0.00 | 0.00 | 25.71 | 3/3 |
| duplicate | 0.00 | 0.00 | 0.00 | 75.21 | 3/3 |
| local | 0.00 | 0.00 | 0.00 | 78.09 | 3/3 |
| mixed | 15.49 | 15.49 | 0.05 | 31.99 | 1/3 |
| noise | 0.05 | 0.00 | 0.00 | 0.05 | 3/3 |
| photos | 2.78 | 0.00 | 0.00 | 0.00 | 3/3 |
| product | 40.71 | 0.00 | 0.00 | 52.34 | 3/3 |
| shift | 0.00 | 0.00 | 0.00 | 75.79 | 3/3 |
| sprite | 0.00 | 0.00 | 0.00 | 30.46 | 3/3 |
| texture | 0.00 | 0.00 | 0.00 | 65.83 | 3/3 |
| ui | 68.78 | 0.00 | 0.00 | 49.24 | 3/3 |
| unrelated | 10.39 | 0.19 | 0.00 | 0.19 | 3/3 |

| Factor | Value | Legacy gap % | Refined gap % | Combined gap % |
|---|---|---|---|---|
| side | 64 | 5.51 | 0.50 | 0.01 |
| side | 96 | 5.22 | 2.32 | 0.00 |
| side | 128 | 3.45 | 2.14 | 0.01 |
| count | 4 | 5.35 | 0.32 | 0.01 |
| count | 6 | 3.00 | 2.23 | 0.00 |
| count | 8 | 4.65 | 2.61 | 0.01 |

## 8. Ablations and resource costs

All rows use the same 39 test groups. Whole hits compare single-archive choices against the whole oracle. Layout hits use the best tested layout. Sampling includes all feature work. Times are pooled medians in µs.

| Mode | Whole hits | Layout hits | Gap % | Sampling | Encode | Encode p95 | Encode IQR |
|---|---|---|---|---|---|---|---|
| legacy | 27 | 24 | 4.28 | 43.12 | 121.21 | 5300.25 | 192.29 |
| sample_only | 28 | 25 | 4.26 | 50.33 | 125.96 | 5376.58 | 178.08 |
| center | 39 | 33 | 1.97 | 82.58 | 1269.42 | 9229.08 | 3936.67 |
| bands | 39 | 33 | 1.97 | 76.83 | 1239.83 | 9416.92 | 4013.79 |
| sides | 39 | 33 | 1.97 | 92.79 | 1274.08 | 9266.58 | 4040.58 |
| random | 39 | 33 | 1.97 | 106.08 | 1279.58 | 9754.17 | 4019.04 |
| large | 39 | 33 | 1.97 | 210.58 | 1402.75 | 10011.29 | 4152.12 |
| refined | 39 | 33 | 1.97 | 103.46 | 1251.04 | 9246.00 | 4213.83 |
| legacy-adaptive | — | 25 | 1.46 | 73.46 | 203.12 | 9337.54 | 490.50 |
| refined-pairs | — | 1 | 26.10 | 134.00 | 1394.50 | 9995.88 | 4309.42 |
| refined-fours | — | 12 | 8.16 | 115.50 | 1268.96 | 9490.96 | 4057.37 |
| refined-adaptive | — | 37 | 0.01 | 160.33 | 2187.04 | 17274.29 | 7694.46 |
| oracle | 39 | 33 | 1.97 | 0.17 | 1652.71 | 9805.00 | 3984.58 |
| oracle-all | — | 39 | 0.00 | 6.58 | 5293.33 | 37017.79 | 14969.58 |

Retrieval costs are mean logical bytes per image. Latency cells give median / p95 / IQR in µs. RSS is the largest worker peak. Metadata includes every directory, index and map.

| Mode | Full decode | Individual decode | Access B | MiB | Metadata B |
|---|---|---|---|---|---|
| png | 174.29 / 946.50 / 345.67 | 28.83 / 119.21 / 53.33 | 15559.33 | 5.36 | 3120 |
| zstd | 39.88 / 217.67 / 64.00 | 4.46 / 31.67 / 16.33 | 18882.84 | 5.58 | 3120 |
| legacy | 22.00 / 370.17 / 56.17 | 12.71 / 65.96 / 23.96 | 20483.71 | 5.14 | 2480 |
| refined | 32.04 / 430.96 / 109.25 | 12.79 / 78.62 / 25.92 | 30772.4 | 8.09 | 2576 |
| legacy-adaptive | 21.46 / 439.62 / 123.58 | 13.12 / 92.17 / 24.87 | 20184.18 | 6.36 | 3084 |
| refined-pairs | 39.25 / 555.50 / 130.21 | 9.46 / 109.96 / 27.46 | 20621.86 | 5.97 | 5787 |
| refined-fours | 29.67 / 511.71 / 123.67 | 11.00 / 99.96 / 26.17 | 25184.04 | 6.14 | 3602 |
| refined-adaptive | 35.58 / 514.42 / 122.21 | 12.75 / 99.29 / 27.04 | 30560.15 | 7.98 | 3434 |
| oracle | 32.00 / 422.83 / 116.92 | 12.38 / 79.29 / 26.17 | 30772.4 | 8.16 | 2576 |
| oracle-all | 33.08 / 537.96 / 127.67 | 12.62 / 102.08 / 27.54 | 30560.15 | 10.47 | 3290 |

## 9. Failure cases and regressions

| Group | Chosen | Oracle | Bytes | Minimum | Gap % |
|---|---|---|---|---|---|
| test-mixed-64 | 2:deduplicated_zstd + 1:independent_png + 1:independent_png | 2:deduplicated_zstd + 2:independent_png | 28700 | 28664 | 0.13 |
| test-mixed-128 | 4:deduplicated_zstd + 1:independent_png + 1:independent_png + 1:independent_png + 1:independent_png | 4:deduplicated_zstd + 4:independent_png | 196353 | 196245 | 0.06 |

The two test misses came from splitting the unrelated tail into individual PNG archives. Combining those PNGs saves 36 bytes per avoided boundary (32 bytes of fixed inner envelope overhead and four directory bytes). Fixed pairs or fours found these savings. The same issue cost 108 bytes on the old mixed texture set. Historical screenshots still favored fixed pairs over the combined choice by 3.07%. The old shifted-and-tinted scene now matches the minimum. The new test's worst Phase 3 gap was on the 128-pixel UI set. The largest expansion over the best independent method fell from 33.27% to zero on the new test.

Changing just the sampling geometry improved whole hits from 27 to 28. Every refined sampling geometry matched all 39 whole minima. The larger grid more than doubled screening time relative to the center rule without improving test accuracy. The localized patch test verifies the grid sees a difference the center misses, yet the original rule already achieved minimum sizes on this category. A better feature measurement does not always change the final decision.

Compared with the Phase 3 rule, the combined strategy increased median encoding time about 18×. Its peak RSS reached 7.98 MiB versus 5.14 MiB. Metadata was 3,434 bytes (0.14% of storage) versus 2,480. Mean logical input increased from 20,484 to 30,560 bytes per request. Individual p95 rose from 66 to 99 µs. These are adverse results for retrieval-sensitive workloads. The combined rule was also slower than the whole-only exhaustive baseline, which searched fewer layouts. Relative to the exhaustive layout sweep its median encoding time was approximately 59% lower.

## 10. Limitations

The oracle includes the proposed boundaries, which makes this an in-family comparison. Other contiguous partitions and physical permutations may improve on it. The refined selector sometimes encodes most candidates fully. Its hit rate reflects screening plus actual candidate comparisons. The aggregate gap is not a guarantee on unseen data.

Seven timed rounds yield a per-case p95 equal to the slowest trial. The pooled test distributions contain 273 encoding and full-decode observations and 1,638 indexed requests per strategy. They mix sizes and subjects. Each case has one process invocation. Local verification tasks overlapped some benchmarking. Load, allocator state and compilation differences may affect timings. Peak RSS combines stages. File I/O and cold decoding were excluded. Parsing the combined test archives took a median 0.67 µs and p95 3.63 µs in addition to indexed decoding.

The splits prevent direct source reuse, but shared generator designs, small square geometry, photographic subject concentration and only three test groups per category limit generalization. The unrelated control alternates photos and noise. Additional independent product photographs, real application sessions, larger high-resolution sets and repeated process-level measurements would strengthen the evidence.

## 11. Reproduction instructions

Follow the [commands and dataset protocol](../docs/EXPERIMENTS.md#phase-31-adaptive-refinement) from the repository root. The [source manifest](phase3_1/sources.sha256) has SHA-256 `cf369310fd82f7614cfb46438fa01173b5b4cbcca61ffefbbaae7cab291abe04`. Compare the [binary digest](phase3_1/binary.sha256), [input manifest](phase3_1/manifest.csv) and [completion marker](phase3_1/status.txt). The [raw trials](phase3_1/raw.csv) contain 14,560 measured encodes, full decodes and parses each, with 90,272 individual requests. The [analysis script](../experiments/analyze31.py) produces [collection metrics](phase3_1/summary.csv) and [split and category metrics](phase3_1/aggregates.csv). It checks all 52 historical whole-collection PNG, Zstandard, heuristic and exhaustive sizes against the archived Phase 3 results.

## 12. Readiness for Phase 4

**Proceed with research comparisons while retaining the Phase 3 speed baseline.** Losslessness, indexed correctness, the aggregate storage target, worst-case reduction and lower median encoding time relative to the full oracle were achieved on this test. The broader generalization target remains open. The access and latency regressions justify carrying both the fast original selector and the refined storage-oriented strategy into later experiments. Keep layout and method costs visible in any subsequent evaluation. The archive and interfaces remain experimental.
