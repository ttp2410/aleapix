# Phase 4.1 — Probability-aware refinement and performance

## 1. Executive summary

**Correctness passed and the matched encoding target was met. Evidence for a general probability advantage remains weak.** In 168 isolated runs the ratio of median encoding times fell by 80.4% under Phase 4 geometry. Median process peak fell from 8.49 to 5.51 MiB. The expanded optimizer recovered both prominent missing partitions. Uniform selection recovered them too.

At a 5% allowance, correct weights reduced expected input by 2.246% on historical test, 0.105% on historical confirmation and 0.008% on fresh sources against equivalent uniform selection. Against the strongest feasible blind choices the corresponding reductions were 1.468%, 0.101% and 0.005%. None of these pooled panels reached 10%.

## 2. Research hypotheses

| Hypothesis | Evidence |
|---|---|
| H1. Expanded coverage addresses partition failures | Supported for both named cases and 16 improved storage minima. |
| H2. Weighted references reduce expected input | Supported on selected workloads. Reference changes explain most test gains at 5%. |
| H3. Variable dependency costs amplify benefits | Conditional. The controlled XOR study shows a strong interaction with base compressibility. |
| H4. Reuse and selective encoding reduce cost | Supported for exact frame reuse. Screening saved full encodes with some misses and required a supplied cap. |
| H5. Logical gains can shorten file access | Observed on historical test. Fresh-source latency regressed. |
| H6. Weak dependencies or low skew limit value | Supported by identical uniform decisions and negligible fresh gains. |

## 3. Identified Phase 4 limitations

The [previous study](PHASE_4_REVIEW.md) restricted intervals to aligned powers of two plus some whole sets. This excluded useful changes of content after image three. Repeated PNG, base and XOR encoding dominated time. Full serialized alternatives and cloned paths increased memory pressure. Prior logical counts left the actual file path untested. Historical test and flower confirmation outcomes were known before this study.

## 4. Corrected candidate-space design

[Milestone A](phase4_1/A/oracle.csv) tested variable-length prefixes. The main family uses every contiguous interval up to configurable L, here eight, including singleton boundaries around hot images, previous similarity boundaries and the complete 3+1+2+2 path. Image order stays fixed except for the reversible base swap. The content control uses the historical sampled-distance cuts within blocks of eight. Partition-only freezes the smallest local encoding per interval with uniform access breaking size ties. Full selection chooses codecs, boundaries and bases together.

The five options are independent PNG High, independent Zstandard, collective Zstandard, single-base XOR delta and exact deduplication. All Zstandard frames use level 3. The storage reference is recomputed by scalar prefix minimization over this family. At b percent the cap is floor(minimum × (100+b)/100). Missing content choices appear as blank IDs. All principal policies fit every cap.

## 5. Reference selection mathematics

For m groups the outer directory D = 1+5m includes cumulative end offsets and swap indices. An inner header costs 24+8(f+1) bytes for f frames, plus four bytes per mapped image for deduplication. For a delta group of k images let H = 32+8k, B the compressed base and Rᵢ the compressed XOR residual with Rᵣ = 0. Add H+B+ΣRᵢ to storage and charge D+H+B+Rᵢ per request. With global probabilities pᵢ, the group contributes (H+B)Σpᵢ+ΣpᵢRᵢ to expected input excluding D. Caller-supplied weights require zero serialized bytes. See the [derivation](../docs/REFERENCE_SELECTION.md).

## 6. Algorithm and complexity analysis

Each prefix stores size, integer weighted numerator, incoming edge and predecessor index. The root costs one byte and W weighted units for total weight W. Each edge adds five bytes and 5W weighted units for its directory entry. Local costs are computed once per edge per solve. Common suffix increments preserve dominance. Nonnegative increments permit discarding prefixes over the limit. The panel shares one search up to 120% for most policies. The fixed-reference ablation uses each actual cap. Weighted products use u128 with checked u64 totals.

For n images, width L and image bytes P there are O(nL) intervals and O(nL²) edges including bases. Recipe construction and access vectors require O(nL³) entries, with additional linear scans for deduplication within a group. Retaining every distinct collective input as compressed payload can require O(nL²P) bytes. Pair and independent frame reuse reduces full encodes. The length-only variant keeps recipes and lengths plus scratch and winner bytes.

With E edges, d incoming options per endpoint at most and frontier width F, search takes O(EL + EF log(dF)) plus O(nF) per final frontier for path reconstruction. Search storage is O(nF+dF), excluding the bank and reconstructed paths. Exact F may be exponential. Up to eight images there is no thinning. The largest recorded terminal Zipf 2 frontier through 120% had 14 points. Above eight, at most 32 evenly spaced survivors retain the endpoints after dominance. Interior states can be lost. This preserves minimum size but can lose cap-specific access optima. Running the 32-state rule on small cases exposed no cap gap. Global optimality is unproven.

## 7. Performance profiling methodology

The host was an Apple M4 Pro, 24 GB, macOS 27.2.1 arm64, Rust 1.99.1 and Python 3.15.2. [Milestone C](phase4_1/C/performance.csv) randomized 8 collections × 7 modes × 3 processes under the seeded 90% workload at 5%. Standalone timing covers bank construction through packing from normalized memory. The [profile](../docs/PERFORMANCE_ANALYSIS.md) details cumulative RSS, call counting, instrumentation and variability. [Milestone D](phase4_1/D/workers.csv) shares candidates across workloads. Its timings answer a different question. Neither setup controls physical disk cache state.

## 8. Dataset composition

The [manifest](phase4_1/D/manifest.csv) contains 1,462 instances in 164 collections. All 147 earlier groups remain. New confirmation consists of eight groups and 40 images with distinct-source photographs, product photographs, locally edited near-duplicates, a mixture, egui screenshots, UI icons, game sprites and a sequence of Muybridge photographs. The 23 downloaded assets were pinned by SHA-256. The [source ledger](../docs/EXPERIMENTS.md#phase-41-source-ledger) supplies licenses and transformations.

Nine stress groups add 276 images including a 1536² pilot, 16–128 image sequences at 256² and duplicate runs. Confirmation also uses 512² and 1024². The [pilot](phase4_1/pilot/workers.csv) preceded the full run. Stress and confirmation share sources. Cycled frames, edited copies and upscaled sprites cannot substitute for independent full-resolution scenes. The fixed duplicate runs vary multiplicity and content mix together. Fresh inputs were excluded from tuning.

## 9. Phase 4 versus Phase 4.1

Each pair below uses its own family minimum and 5% allowance. Values are mean bytes across collections and nonuniform workloads.

| Panel | Old minimum | New minimum | Old uniform | New uniform | Old informed | New informed |
|---|---:|---:|---:|---:|---:|---:|
| Test | 62,056 | 61,856 | 18,835 | 18,812 | 18,413 | 18,389 |
| Flower confirmation | 128,717 | 126,591 | 43,716 | 41,144 | 43,598 | 41,101 |
| Historical scale | 420,351 | 386,150 | 95,942 | 75,840 | 95,629 | 75,565 |

In confirmation-mixed-2 with rotated90, expected bytes fell from 79,086 to 39,681. For scale-mixed-4 with last90 they fell from 745,023 to 305,418. Expanded uniform matched informed in both. These are coverage gains. They explain why the previous negative flower result largely disappeared.

## 10. Same-family probability-aware versus uniform comparison

The deployable blind policy optimizes for equal access. The separate hindsight lower envelope evaluates feasible storage, uniform, partition-uniform and content choices plus available historical independent and adaptive baselines, old uniform and storage choices under the new absolute cap. Historical choices remain as originally encoded. New sources have no archived alternatives. The comparator therefore varies by panel. [Paired data](phase4_1/paired.csv) identify each winner. Only the new equivalent family isolates the probability effect.

| Panel at 5% | Gain vs uniform | Gain vs hindsight blind | Cases reaching 10% vs blind |
|---|---:|---:|---:|
| Development | 4.399% | 3.102% | 30/312 |
| Validation | 5.781% | 2.521% | 21/312 |
| Test | 2.246% | 1.468% | 17/312 |
| Legacy | 4.928% | 0.713% | 2/104 |
| Flower confirmation | 0.105% | 0.101% | 0/96 |
| Fresh | 0.008% | 0.005% | 0/64 |
| Historical scale | 0.362% | 0.355% | 6/40 |
| New stress | 0.021% | 0.021% | 0/72 |

## 11. Reference selection experiments

[Milestone B](phase4_1/B/reference.csv) compares 143 whole groups with 14 distributions each, including five sweeps of index-zero mass. It forces delta coding and caps storage at 105% of the minimum delta size. The oracle measures every base and request. Index matches include the deterministic tie rule. Overheads compare sums against the oracle on each row's eligible cases.

| Base rule | Eligible / 2,002 | Oracle matches | Excess expected bytes | Storage difference |
|---|---:|---:|---:|---:|
| First | 1,722 | 970 | 9.20% | +0.38% |
| Last | 1,302 | 192 | 26.01% | +0.91% |
| Hottest | 1,617 | 1,432 | 0.26% | +0.18% |
| Smallest | 2,002 | 976 | 12.58% | −0.91% |
| Sample medoid | 1,722 | 591 | 16.85% | −0.60% |
| Uniform | 2,002 | 1,016 | 12.69% | −0.81% |
| Weighted | 2,002 | 2,002 | 0% | 0% |
| Screened | 2,002 | 1,860 | 0.040% | +0.002% |

A zero-weight base won 45 times, including index zero in development-mixed-64 under sparse requests. A hot base was infeasible 385 times. On eight-image groups screening matched 818 of 896 selections. It evaluated 4,329 of 12,684 full candidates overall, rejecting 65.9%. For independent per-workload scoring that implies 27,610 versus 85,960 full frame operations plus the sampled calls. Median estimated screening time was 428 µs versus 752 µs for a full sweep. The full sweep is reusable across workloads. This comparison grants the screen a precomputed cap and excludes the cost of finding it. Screening remains separate from the exact panel.

The [factorial follow-up](phase4_1/B/controls/measurements.csv) varied group size, flat versus random bases and changed byte fractions. With random eight-image bases and a seeded hot index, gain rose from 0.036% on identical inputs to 44.56% with completely changed successors. Edited flat-base cases showed zero gain. In the historical forced-delta sweep increasing index-zero mass from 25% to 100% increased pooled gains from 1.30% to 20.07%. Independent codecs can avoid the expensive dependencies entirely.

## 12. Storage-budget experiments

Percentage reduction versus expanded uniform, from the [summary](phase4_1/summary.csv).

| Panel | 0% | 1% | 5% | 10% | 20% |
|---|---:|---:|---:|---:|---:|
| Test | 0.009 | 0.912 | 2.246 | 4.018 | 3.024 |
| Flower confirmation | 0 | 0.017 | 0.105 | 0.105 | 1.581 |
| Fresh | 0 | 0.008 | 0.008 | 0.008 | 0.008 |

The fixed content partitions failed 1,854 of 7,380 cases including uniform requests. At 5% they failed 72 of 312 nonuniform test pairs. These failures remain in the raw choices. At 5% informed test storage averaged 62,155 bytes, including 102 metadata bytes. Expected input fell 39.44% relative to storage-only. Most of that reduction was available without weights.

![Observed storage, file latency, timing and memory frontiers](phase4_1/frontiers.png)

The upper panels use the longest fresh Zipf 2 byte frontier within 120%. Warm latency rose as input shrank. The lower panels compare observed isolated modes at their respective 5% allowances. Steps connect observed minima. Latency, memory and encoding curves cover measured choices only.

## 13. File-backed retrieval results

The [file reader](../experiments/src/probability/refinement/file.rs) parses metadata without reading payloads. It seeks directly to independent, mapped or collective frames and reads a base plus residual when needed. Each profile had one warmup and three measured rounds in shuffled index order. Means below use 5% informed choices. Quantiles average per-case weighted sample quantiles.

| Panel | Logical B | Warm API B | Reads | Open µs | Memory µs | Warm file µs | File p50 / p95 µs |
|---|---:|---:|---:|---:|---:|---:|---:|
| Test | 18,389 | 18,321 | 1.15 | 32.84 | 21.98 | 23.38 | 23.02 / 32.90 |
| Flower confirmation | 41,101 | 41,032 | 1.12 | 40.47 | 57.21 | 58.40 | 56.87 / 73.60 |
| Fresh | 291,632 | 291,572 | 1.04 | 128.24 | 651.97 | 660.33 | 650.82 / 731.27 |

Warm seeks averaged 0.32, 0.37 and 0.50 µs respectively. Uniform file means were 25.06, 59.85 and 655.86 µs. Fresh-process medians for one seeded hot request including index open were 51.83 versus 54.17 µs on test and 371.37 versus 415.44 µs on fresh, informed versus uniform. [Fresh-process observations](phase4_1/D/cold.csv) exclude launch. The cache was uncontrolled after writing the file. Physical device reads remain unknown.

Amortizing one index open over 1 versus 1,000 accesses gives estimated informed test costs of 56.22 versus 23.42 µs per request. See the [frequency table](phase4_1/frequency.csv). Sampling is separate.

## 14. Probability mismatch results

Every strategy was scored using actual weights. Mismatch optimization used a one-position rotation or seeded shuffle alone. Correct assignments saved 5.05% against rotated predictions and 7.03% against shuffled predictions on test at 5%. Fresh savings were 0.009% and 0.015%. A shuffle may preserve the hot index. Test gains against uniform were 0% with uniform requests, 0.37% with random weights, 1.00% and 2.30% with Zipf 1 and 2, 0.95% bimodal, 2.58% sparse, 2.59% first80, 4.57% last90 and 3.59% rotated90. Position matters.

## 15. Ablation experiments

At 5% on test, changing only bases saved 2.239% against uniform. Weighting only boundaries saved 0.006% against the matching fixed-codec control. Combined savings were 2.246%. At 10% the partition-only gain rose to 2.089%. The effects need not add.

Matched original versus aligned-cached median encoding was 28.42 versus 5.58 ms. Recomputing winners took 7.56 ms and reduced median peak to 4.32 MiB. With expanded options, uncached encoding took 117.97 ms versus 10.15 ms retained and 12.57 ms recomputed. Archived [performance summaries](phase4_1/performance.csv) distinguish matching hashes from changes induced by the beam and storage pruning.

## 16. Statistical uncertainty and correctness

The ratio of summed expected costs weights each collection and nonuniform scenario once. Resampling whole collections 2,000 times with replacement, seed 4105, yielded descriptive 95% intervals for gain versus uniform of [0.496, 4.391]% on test, [0.023, 0.201]% on flower confirmation and [0.001, 0.011]% on fresh. The small panels, shared sources, synthetic workloads and unadjusted exploratory comparisons limit generalization. These intervals do not measure timing uncertainty.

All 435,844 full, indexed, file and random image checks in 2,050 panel profiles passed, plus 328 fresh-process hash checks. Every selected cost was reweighted from decoded layout accounting. The 1,885 A frontier comparisons and 2,115 four-image workload-cap checks in D agreed with enumeration. No incorrect indices or principal cap violations were observed.

The [sampling data](phase4_1/D/samples.csv) cover 147.6 million draws. Maximum absolute frequency error was 0.004712 versus a simultaneous 95% Hoeffding radius of 0.008116 over 13,158 bins under the independent-draw model. Zero-weight indices received zero draws. Median draw-and-count time was 2.05 ns. This checks calibration, without proving independence.

## 17. Negative results and regressions

The 10% target failed on all pooled panels. Fresh warm retrieval slowed by 0.68%. In six of 40 historical scale cases at 5% the approximate informed choice was worse than uniform. The worst was scale-mixed-32 with random weights, 1.22% more bytes. The expanded retained bank's median peak was 8.73 MiB versus 8.49 MiB original. Peak D worker memory reached 254.08 MiB on fresh-large. Duplicate runs with one, two, four or eight copies of the first photograph showed no last90 gain at 5%. No evidence supports deploying weighted selection indiscriminately.

## 18. Related work and novelty limitations

The [literature review](../docs/LITERATURE.md) covers image-set compression. [HotRAP](https://www.usenix.org/conference/atc25/presentation/qiu) considers access skew across storage tiers. [Bille et al.](https://epubs.siam.org/doi/10.1137/130936889) study random access in compressed strings. [Knuth's optimal search trees](https://users.ime.usp.br/~coelho/mac0323-2019/aulas/aula11/Knuth71.pdf) illustrate expected-cost optimization over ordered intervals. This study combines established ideas in a bounded experimental representation. It establishes no scientific novelty.

## 19. Reproduction instructions

Follow the [commands and source ledger](../docs/EXPERIMENTS.md#phase-41-reference-and-performance-study). Check the [D source hashes](phase4_1/D/sha256.txt), stage completion markers and [per-case metrics](phase4_1/metrics.csv.gz). Both packages passed formatting, strict Clippy and debug and release tests. The experimental package ran 16 unit tests and two integration tests per profile. The recovered frozen package passed its 13 unit tests and integration test in release. A through C predate the final source snapshot and can be repeated with the final runner.

## 20. Readiness for Phase 5

**Proceed only as exploratory research.** Keep the expanded uniform policy as a default control. Use informed references when validation demonstrates costly dependencies and stable skew. Retain a uniform fallback for large approximate searches. Before any format decision, repeat on independent high-resolution collections with real request histories, measure bounded memory and validate physical I/O under controlled cache states.
