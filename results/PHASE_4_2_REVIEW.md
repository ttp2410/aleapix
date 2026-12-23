# Phase 4.2 — Practical validation and robust optimization

## 1. Executive summary

**Proceed to Phase 5 as a limited experimental library. Defer a stable archive specification.** The prototype can store integer weights and lossless normalized images together, choose a logical index and read the required frames. Robust selection prevented all nine historical regressions against the supplied uniform candidate. It met the stated logical objective across 8,370 historical and practical workload-cap cases.

The strongest practical case for Aleapix is compact packaging of repeated or locally edited content. It was smaller than every tested external alternative on 14 of 44 normalized collection-workload pairs, but minimized modeled retrieval bytes against those alternatives on only one. Independent WebP was smaller on average. Independent RGB Zstandard gave the fastest mean single-request time.

At a 5% storage allowance, known probabilities reduced expected input by 5.057% against uniform selection on 22 practical collections. Removing one simulated exposure series in a sensitivity check reduced the estimate to **0.176%**. The full result includes that series. Probability awareness remains a conditional benefit.

## 2. Research questions and hypotheses

| Hypothesis | Assessment |
|---|---|
| H1. Retaining uniform prevents regressions | Supported by construction and measurement under the specified weights and cap. |
| H2. Conditional search avoids wasted work | Partly supported. It skipped many searches and missed useful improvements. No consistent wall-time win was established. |
| H3. Bounded evaluation saves memory without decision loss | Supported for the defined pool. Successful cache modes agreed byte for byte. Recompression sometimes cost substantial time. |
| H4. Some practical sets benefit | Supported for selected variants and duplicate sets. The whole panel favored other methods on several metrics. |
| H5. Weighted references matter under variable costs | Conditional. Base changes alone explained little of the main practical result at 5%. |
| H6. Embedded sampling is practical | Functional with 1+8n bytes. Ease of integration was demonstrated by a standalone command, with no user study. |
| H7. Independent storage can be preferable | Supported for unrelated, weakly correlated and efficiently encoded collections. |

The [plan](../docs/PHASE_4_2_PLAN.md) fixed the screening rule and evidence criteria before practical measurement.

## 3. Phase 4.1 limitations

[Phase 4](PHASE_4_REVIEW.md) missed useful boundaries. [Phase 4.1](PHASE_4_1_REVIEW.md) corrected those cases but its approximate search sometimes discarded a stronger uniform path. Its retained bank could reach 254 MiB process peak, weights were external, and it lacked matched comparisons against WebP and ordinary containers. The earlier 2.246% historical test gain and 0.008% fresh gain were different panels. Both are retained here.

## 4. Robust optimizer design

[The selector](../experiments/src/probability/refinement/practical/mod.rs) retains all contiguous widths through eight, every allowed XOR base, independent PNG and Zstandard, collective Zstandard and mapped exact duplicates. It uses exact prefix dominance up to eight images and at most 32 evenly spaced survivors per prefix for larger inputs. All policies use the same family minimum and absolute cap.

Rank the feasible uniform, informed, minimum-size and minimum-size independent candidates by weighted bytes, then archive size, then that fixed priority. The independent option allows mixed PNG and RGB Zstandard groups. It was infeasible in 5,436 of the 7,380 historical comparisons. Storage and independent alternatives never won outright in that sweep. Uniform won 4,800 times including ties and informed won 2,580 times.

## 5. Fallback guarantees and limitations

For total W and weights wᵢ, the score is the u128 sum of wᵢ times logical access bytes, including the constant probability record if present. The exact same feasible uniform layout is one candidate. The minimum therefore cannot exceed its score. The proof needs neither a perfect beam nor a calibrated popularity forecast.

The [historical audit](phase4_2/A/audit.csv) exactly reproduced Phase 4.1 storage, uniform and informed costs. It prevented one strict loss at 1%, six at 5% and two at 10%. There were no strict losses on the [new practical panel](phase4_2/D/embedded-audit.csv). A tie awarded to uniform does not count as a rescued regression. The guarantee excludes changed probabilities, physical I/O, elapsed time, process memory and global optimality.

## 6. Memory-budget implementation

The [cache](../experiments/src/probability/refinement/cache.rs) reserves reusable RGB scratch and limits the sum of scratch and retained compressed vector capacities. FIFO eviction preserves exact length records. Oversized frames bypass retention. Only missing selected frames are recompressed. Input RGB, transient codec allocations, maps, recipes, DP states, output buffers and allocator overhead remain outside the configured pool.

[Milestone B](phase4_2/B/memory.csv) randomized 90 isolated invocations across five cases with two repetitions. All 88 successful invocations passed reconstruction. The 16 MiB pool rejected the 1536² four-image workload twice before encoding because scratch required 27 MiB. All successful dual modes agreed on the archive hash for each input. The maximum measured pool occupancy at 64 MiB was 65,563,998 bytes. Process peak at that setting reached 176.97 MiB for dual selection.

| Pool on the historical 128-image sequence | Mean encode ms | Mean process peak MiB | Evictions | Recompressed frames |
|---|---:|---:|---:|---:|
| Retain all | 716 | 149.87 | 0 | 0 |
| 128 MiB | 718 | 97.77 | 0 | 0 |
| 64 MiB | 714 | 98.07 | 0 | 0 |
| 32 MiB | 2,263 | 86.16 | 87 | 80 |
| 16 MiB | 3,273 | 68.95 | 178 | 128 |
| Length only | 3,231 | 52.64 | 0 | 128 |

Capacity trimming alone helped even without eviction. The 64 MiB mode is a useful starting point for these fixtures. Hard process limits and incremental output writing remain open.

## 7. Self-contained probability metadata

[The private bundle](../experiments/src/probability/refinement/practical/deploy.rs) appends little-endian u64 weights and a final count byte to the existing indexed layout. Three entries cost 25 bytes and 128 entries cost 1,025 bytes. The indexed reader validates count, checked total, bounds, geometry, offsets and mappings. Duplicate images retain distinct weights. Zero probability prevents random selection while indexed access remains possible.

Embedded and binary sidecar records have identical total serialized cost. The embedded mode removes one deployment file and reads the count and vector separately. Caller mode omits both. A regression test deletes the source images before sampling a zero-heavy distribution from the bundle alone. The record lacks a version scheme and integrity protection. It remains a research representation.

## 8. External baseline configurations

Task A compares normalized RGB8 only. Standalone files use png 0.18.1 High, image-webp 0.2.4 lossless RGB8 or zstd 0.13.3 level 3 with the square side. ZIP 7.4.0 stores individual PNG members indexed by decimal name. TAR 0.4.46 packs RGB members in one Zstandard 1.6.0 frame. The TAR implementation reads the entire compressed stream on each request and inflates through the requested entry. ZIP uses indexed lookup. Different container capabilities are part of this comparison. Each external deployment includes the same weight sidecar. Application binaries and filesystem block rounding are excluded.

Task B returns exact fixture bytes without decoding to pixels. Mean deployment sizes including weights were 643,281 bytes for original files, 644,537 for stored ZIP and 587,955 for TAR+Zstandard. Mean single-request times were 26.49, 56.98 and 67.02 µs respectively. **Aleapix, PNG/WebP transcodes and RGB compression are unsupported for original-file preservation.** For generated variants the original is the generated PNG fixture. See the [protocol](../docs/PRACTICAL_USE_CASES.md).

## 9. Dataset composition

The frozen historical panel contains 1,462 image instances in 164 collections. The [new manifest](phase4_2/D/manifest.csv) adds 342 in 22 groups at sides 64–1024, with group sizes 3, 4, 6, 8, 16, 32, 64 and 128. A separate memory trial reused the historical 1536² stress case. Preparation checked source and normalized hashes against the previous panel. The four trio groups received three timing trials per deployment. Other practical groups received one.

Inputs include Kenney sprites, generated skins, expression glyphs, procedural pixel tiles, sequential buffalo photographs, simulated exposure and movement, turntable product views, color variants, distinct products, egui screenshots, icons, theme changes, unrelated photographs and random noise. Some practical groups share upstream assets. There are no production request traces. Source rights and transformations are documented in the [ledger](../docs/PRACTICAL_USE_CASES.md#frozen-inputs). The COIL-20 source has no identified open redistribution license. Original media remain local.

## 10. Practical use-case results

The next table averages one observation per collection and scenario after taking trial medians. Uniform requests and 80% first-image requests give 44 pairs. Internal deployments use 5% allowance. External alternatives are unrestricted here. Sizes use decimal kB. Logical bytes charge the entire relevant wrapper as described in the protocol. API bytes are observed for the seeded draw.

| Method | Deployment kB | Expected kB | One-shot API kB | Open through return µs | Encode + write ms |
|---|---:|---:|---:|---:|---:|
| PNG directory | 520.10 | 105.64 | 101.81 | 575 | 141.89 |
| WebP lossless directory | 432.20 | 88.08 | 84.46 | 928 | 4.04 |
| RGB Zstandard directory | 823.22 | 170.94 | 164.45 | 229 | 5.38 |
| ZIP with PNG | 521.35 | 106.89 | 104.66 | 621 | 143.07 |
| TAR with Zstandard | 784.49 | 784.49 | 784.49 | 622 | 4.75 |
| Aleapix uniform | 508.61 | 119.87 | 118.12 | 535 | 247.55 |
| Aleapix informed | 508.64 | 117.29 | 114.71 | 549 | 248.32 |
| Aleapix robust | 508.64 | 117.29 | 114.71 | 584 | 255.94 |
| Aleapix selective | 508.64 | 117.30 | 114.71 | 547 | 247.32 |

Against the smallest external option for first80, robust saved 45.64% on simulated product colors, 42.39% on character skins and 36.72% on theme variants. It used 11.81% more on unrelated photos, 36.65% more on turntable views and 0.04% more on noise. Storage wins can coexist with more retrieval input. Robust beat the fastest external one-shot time in 10 of 44 pairs. See [all winners and losses](phase4_2/winners.csv). Timing rankings are observational.

## 11. Original three-image use case

Each deployment selects one logical image. These first80 figures use paired seeds and the median of three fresh worker trials per method. The PNG and ZIP columns include the same 25-byte record. The final column is the measured robust one-shot API input and elapsed time.

| Trio | PNG + manifest B | ZIP B | WebP + manifest B | Robust B | Read B / µs |
|---|---:|---:|---:|---:|---:|
| Unrelated | 259,882 | 260,138 | 230,263 | 259,981 | 125,698 / 535 |
| Similar views | 25,933 | 26,189 | 19,819 | 26,032 | 8,498 / 76 |
| Near duplicates | 164,756 | 165,012 | 171,143 | 101,609 | 100,000 / 180 |
| Duplicate pair + unrelated | 251,851 | 252,107 | 257,761 | 199,597 | 164,017 / 188 |

Under uniform requests the respective robust sizes were 260,018, 26,069, 101,609 and 199,597 bytes. PNG with sampling code only saves 25 bytes relative to the manifest column. Robust process RSS on first80 ranged from 4.47 to 7.78 MiB. On near duplicates it saved 3.65% against the best external storage choice, TAR, but read substantially more than the PNG directory's 54,923 bytes. Similar views alone did not suffice. For a duplicate pair, packaging plus redundancy reduction saved 6.67% versus TAR. Full metadata, RAM and both request distributions are in [measurements](phase4_2/measurements.csv).

## 12. Same-family probability comparisons

The nine-distribution sweep includes uniform, three dominant positions, bimodal, Zipf 1 and 2, sparse and seeded random. The following ratios pool eight nonuniform scenarios per group. The absolute cap includes the complete probability record for both policies. Positive values save logical bytes versus uniform. The shifted column evaluates the same encoded choice after rotating request probabilities without re-encoding.

| Allowance | Robust gain | Reference-only gain | Selective gain | Shifted gain |
|---|---:|---:|---:|---:|
| 0% | 0.002% | 0.002% | 0.002% | −0.008% |
| 1% | 1.773% | 1.768% | 1.767% | −1.488% |
| 5% | 5.057% | 0.069% | 4.849% | 1.136% |
| 10% | 0.084% | 0.078% | 0.078% | −0.656% |
| 20% | 0.127% | 0.118% | 0.121% | −0.684% |

At 5%, uniform requests yielded zero advantage. First80 yielded 4.215%, rotated90 8.122%, random 1.651%, Zipf 2 6.505% and sparse 8.338%. Gains need not grow with the allowance because both policies change layouts. These scenarios differ from the two-distribution deployment table.

## 13. Storage and performance trade-offs

For each external method the counts below show how many of 44 deployment pairs fit the same absolute cap as the internal optimizer. The optimizer's reference is the minimum within its own candidate family. An external representation may be smaller than this minimum.

| External feasible | 0% | 1% | 5% | 10% | 20% |
|---|---:|---:|---:|---:|---:|
| PNG | 20 | 24 | 24 | 28 | 28 |
| WebP | 24 | 26 | 28 | 28 | 30 |
| RGB Zstandard | 0 | 2 | 4 | 4 | 8 |
| ZIP | 0 | 18 | 24 | 26 | 28 |
| TAR+Zstandard | 0 | 4 | 12 | 20 | 22 |

[Per-case caps](phase4_2/budgets.csv) retain failures. All principal internal policies fit. No allowances were relaxed.

![Practical deployment trade-offs](phase4_2/frontiers.png)

Each step shows the nondominated observed mean points for the two displayed metrics only. Several internal byte results overlap. The chart cannot establish a universal winner or an unobserved frontier.

## 14. End-to-end file retrieval measurements

[Milestone D](phase4_2/D/deploy.csv) ran 900 deployment workers and 162,900 measured requests across both tasks and caller controls. All 130,320 normalized requests and 32,580 original-file requests returned exactly the expected data. Every logical index was also checked before timing. All 60 robust single draws fetched fewer API bytes than the deployed file size. The [60 fresh child processes](phase4_2/D/fresh.csv) matched the sampled indices and pixel hashes. Median open-through-return time was 228.71 µs versus 156.85 µs in warm parent trials on the same mix. The OS cache was uncontrolled. Neither figure is a cold-disk measurement.

Means for robust trios follow. Open is per session. All other timing columns are per request in microseconds. Total includes amortized open. Reads include parsing and each indexed read issued a seek. Lookup values near the clock resolution are descriptive.

| Access pattern | Open | Sample | Lookup | Decode estimate | Total | API B | Reads / seeks |
|---|---:|---:|---:|---:|---:|---:|---:|
| One | 19.97 | 0.135 | 0.005 | 220.47 | 244.40 | 79,424 | 9.00 |
| Ten | 22.50 | 0.017 | 0.014 | 211.67 | 217.66 | 84,794 | 1.86 |
| Hundred | 22.61 | 0.016 | 0.015 | 198.24 | 202.27 | 85,285 | 1.20 |
| Ten repeats per draw | 36.58 | 0.016 | 0.015 | 205.26 | 209.41 | 84,782 | 1.14 |
| Rotate after 50 | 34.00 | 0.019 | 0.015 | 194.83 | 199.09 | 83,918 | 1.23 |

Internal decode is the nonnegative remainder after measured lookup and range I/O. The timer includes returned buffer creation. The end-to-end number sums open and measured requests, excluding assertions. An individual distribution does not ensure the same empirical mix at different request counts.

## 15. Ablation results

- **Dual versus informed.** Historical median rank cost was 0.125 µs. At 64 MiB the isolated median search was 28.88 µs dual, 18.27 informed, 15.96 uniform and 26.25 selective. Dual and informed median encode times were 714.07 and 713.94 ms and median peak RSS was 67.67 and 67.50 MiB. Two repeats per case are insufficient to resolve a small overhead.
- **Screen.** The gate requires maximum mass at least 0.40 and a nontrivial delta or collective dependency in the uniform choice. It skipped 4,296 of 7,380 historical case searches. Against a 1% useful-improvement threshold it made 2,425 false positives and missed 118 of 777 useful cases. It retained three regressions. At 5% it skipped 121 of 176 nonuniform practical searches and missed 15 of 38 useful cases. Retain uniform when a strict guarantee matters.
- **Bases.** [Holding uniform boundaries and codecs fixed](phase4_2/bases/raw.csv) explained 0.069 percentage points at 5%. The exposure series gained 23.13% jointly and zero from changing only its bases. Character skins gained 6.38% from base choice alone. The [effects table](phase4_2/effects.csv) shows the interaction with budget.
- **Storage versus integration.** Embedded and sidecar mean deployment sizes were identical. The mean robust one-shot latency was 584 µs embedded versus 565 µs sidecar and 559 µs caller. Caller mode also changes the minimum and cap slightly. These differences cannot isolate a pure parsing penalty.
- **Memory and access.** Eviction preserved decisions and sometimes caused substantial winner recomputation. Indexed file reads avoid unrelated payloads, but collective dependencies still incur full group expansion. Phase 4.1 remains the separate in-memory control.

## 16. Statistical uncertainty

The gain is one minus the ratio of sums of expected bytes, with equal representation of collection-workload pairs. Larger byte costs have more influence. A descriptive percentile bootstrap resampled whole collections with replacement 2,000 times, seed 4202, preserving workloads. At 5% the practical 95% interval was **0.055% to 15.901%**. Historical test was 2.246% [0.483%, 4.467%], earlier flower confirmation 0.105% [0.023%, 0.201%] and previous fresh sources 0.008% [0.002%, 0.011%]. Shared sources reduce effective independence. These are exploratory intervals without multiple-testing adjustment.

Timing trials reuse seeds for pairing. Warm retrieval excludes validation, while encoding includes filesystem writes without forced synchronization. RSS is cumulative across stages in one process. Method-specific API read counts are high-level operations. The historical sampler calibration and seeded tests concern sampling correctness independently of compression efficacy.

## 17. Negative results and failure cases

WebP held a substantial mean storage advantage. Aleapix often cost more to build and used more memory. Near-duplicates sometimes reduced storage while increasing per-request input. Removing the single exposure series reduced the pooled practical gain from 5.057% to 0.176%. The screen missed useful opportunities. A change in popularity made robust worse than uniform on 1,897 historical comparisons. Even a correct selector cannot guarantee latency or future benefits. Two memory trials were explicitly infeasible. The 64 MiB frame pool does not enforce a 64 MiB process ceiling.

Practical category counts are small. Some product colors, game skins and interface changes were simulated, and the burst sequence includes historical sequential photography. The separate source task covers fixture bytes only. Codec build choices, shared subjects, warm caches and single timing trials outside the trios limit generalization.

## 18. Supported and unsupported novelty claims

[Gergel et al. (2006)](https://www.cs.uleth.ca/~cheng/papers/ipcv2006.pdf) studied graph-based image-set prediction. [Bhattacherjee et al. (2015)](https://www.vldb.org/pvldb/vol8/p1346-bhattacherjee.pdf) explicitly evaluated access-frequency-weighted recreation under a storage budget against uniform access. The [related-work review](../docs/LITERATURE.md#phase-42--access-and-representation) also covers indexed compression, standardized containers, adaptive compression and hot-record management. The evidence supports an engineering implementation and bounded benchmark findings. The fallback is an elementary minimum operation. No new codec, priority claim or general superiority is established.

## 19. Reproduction instructions

Use the [reproduction protocol](../docs/EXPERIMENTS.md#phase-42-practical-validation) and [standalone example](../docs/EXPERIMENTS.md#single-bundle-example). The measured host was Apple M4 Pro, 24 GB, macOS 27.2.1 arm64, Rust 1.99.1 and Python 3.15.2. Both Cargo packages passed formatting, strict Clippy, debug and release tests. The experiment package ran 19 unit tests and three integrations in each profile. Stage directories contain raw observations, completion markers and measured digests. The original Phase 4 and Phase 4.1 measurement sources can be restored separately. See the [analysis](../experiments/analyze42.py), [policy summaries](phase4_2/policies.csv) and [deployment summaries](phase4_2/summary.csv).

## 20. Readiness for Phase 5

**Go for an explicitly experimental, versioned library prototype. Hold stable format and production commitments.** Prioritize a small indexed API, documented resource limits, predictable errors, integrity checks and compatibility fixtures. Use independent storage as a practical option for unrelated assets and a uniform policy when frequencies are unknown. Offer robust selection for supplied weights with a narrowly stated logical-byte guarantee. Keep the heuristic screen opt-in. Require separate evidence for untrusted files, true process ceilings, physical I/O and generalization to real usage traces before broad deployment.
