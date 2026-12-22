# Phase 4 — Probability-aware image set compression

## 1. Executive summary

**Correctness passed. The pooled 10% retrieval-byte target was missed.** At a 5% storage allowance, knowing request frequencies saved 2.24% on the historical test panel and 0.27% on fresh confirmation photographs compared with the identical optimizer using uniform weights. Against the strongest feasible blind choice per workload, savings fell to 1.40% on test and **−5.95%** on confirmation. Some earlier selectors can split after three images, a boundary missing from the new family. This mattered more than weights for several mixed collections.

The clearest gain came from changing which image served as the delta base. One test case saved 30.09% against the strongest blind choice. No confirmation case reached 10% at the 5% cap. Keep storage-only and uniform policies available.

## 2. Research question and hypotheses

Can known access probabilities lower expected retrieval input while preserving every normalized pixel under a storage cap? The [plan](../docs/PHASE_4_PLAN.md) specified five hypotheses.

- **H1 supported within the family.** Nonuniform weights sometimes reduced expected bytes. The effect was small in aggregate.
- **H2 weak support.** Changing boundaries alone helped some workloads, usually very little on small collections.
- **H3 supported.** Reassigning the base reduced weighted dependency counts and expected bytes.
- **H4 conditional.** A dominant last image helped more on test than random weights. Position and content mattered.
- **H5 supported.** Uniform requests produced identical informed and uniform choices at all caps.

## 3. Related work

[HotRAP](https://www.usenix.org/conference/atc25/presentation/qiu) addresses skew in tiered storage. [Bille et al.](https://epubs.siam.org/doi/10.1137/130936889) study random access to compressed strings. [Knuth's search trees](https://users.ime.usp.br/~coelho/mac0323-2019/aulas/aula11/Knuth71.pdf) illustrate probability-weighted optimization over ordered intervals. [Huffman coding](https://encyclopediaofmath.org/wiki/Huffman_code) weights symbol lengths, whereas our weights apply to accesses to complete stored images. See the [earlier compression literature](../docs/LITERATURE.md) for image sets and priority allocation. This experiment establishes no novelty claim.

## 4. Mathematical formulation

For weights w with checked positive u64 sum W, let pᵢ = wᵢ/W. The [model](../docs/PROBABILITY_MODEL.md) defines serialized bytes S, logical bytes Cᵢ and warm decode time Tᵢ. Minimize ΣpᵢCᵢ with S ≤ floor(Smin × (100+b)/100). Break cost ties by smaller S. Smin is the smallest archive in the new candidate family for that collection. Compare S + λΣpᵢCᵢ separately. At zero use the uniform storage-minimum tie rule. Report ΣpᵢTᵢ independently.

The caller supplies weights, so they occupy zero archive bytes. For k groups the outer directory is 1+5k bytes. Each inner header costs 24 + 8(f+1) bytes for f payloads, plus four bytes per logical image for deduplication only. All payloads, including bases, count once in storage. Each access pays the directory, selected inner header and required payloads. A non-base residual needs two frames. Collective decoding processes the entire group in one frame. No external dictionary is required.

## 5. Algorithm design

The [Rust prototype](../experiments/src/probability/mod.rs) measures independent PNG High, independent and collective Zstandard level 3, XOR against a Zstandard base, and exact deduplication with Zstandard. It evaluates aligned contiguous widths 1, 2, 4 and 8 and the whole collection up to eight. Every base is tried through eight images. A stored swap preserves original indices. Weights can be zero even on the selected base. Seeded rejection sampling maps a uniform ticket to a logical index via cumulative weights.

[Prefix dynamic programming](../experiments/src/probability/search.rs) adds five directory bytes per edge both to size and to every request. Remaining local costs are weighted by the group's logical probabilities. Dominated prefix pairs cannot improve with a common suffix. Through eight images this is exact within these options. Above eight, only endpoint bases are tried and at most 32 evenly spaced nondominated states survive per prefix, retaining the smallest size. Access optimization there is approximate. Neither search establishes global optimality.

## 6. Complexity analysis

For E encoded edges, maximum group width L ≤ 8, maximum retained prefix width F and maximum incoming edge count d, candidate construction pays the sum of actual codec costs and stores all resulting bytes. Search considers at most EF extensions. Each computes up to L terms and copies a path of length up to n. Sorting adds O(EF log(dF)) time. Retained paths occupy O(n²F) indices plus temporary extensions. Exact F can grow exponentially. Enumeration is exponential. Sampling costs O(log n) after O(n) setup. Group lookup scans at most k entries before decoding.

## 7. Dataset composition

The [manifest](phase4/manifest.csv) contains 1,146 RGB8 images in 147 collections. The 806 frozen instances include 39 groups each for development, validation and historical test plus 13 legacy groups. They include natural photos, edits, duplicates, screenshots, UI fixtures, sprites, textures, noise and mixtures. Historical results were known.

Confirmation adds 12 eight-image 128² collections, three each of distinct flower photos, shifts, local edits and mixtures. Scaling adds one four-image 384² collection and one 64² collection at each of 16, 32, 64 and 128 images. Total counts at 4, 6 and 8 are 40, 39 and 64. The new [flower inputs](https://www.tensorflow.org/tutorials/load_data/images) exclude previously assigned photo IDs and hashes. Source names, source hashes and normalized hashes were checked across splits. Shared subjects and generator designs remain. No settings were tuned on confirmation.

## 8. Experimental methodology

The release [runner](../experiments/run4.py) shuffled collection order and launched one process at a time on the project's Apple M4 Pro host, 24 GB, macOS 27.2.1 arm64. Workers randomized historical baseline order and indexed trials. Each distinct serialization per collection received one warmup and five timed parses, full decodes and decodes of every index plus one random decode per round. Layout profiles were shared by SHA-256. All **831,180** image comparisons across 4,990 layouts matched, including warmups. The analysis independently rebuilt serialized totals, metadata, base sizes and dependency counts from group descriptors, access lengths and pixel identities. All matched. All 1,800 four-image workload and cap pairs agreed with exhaustive enumeration on size and cost.

Measured indexed times exclude parsing, sampling and physical I/O. Parsing copies the archive into memory. Percentiles mix each index's five samples by its actual probability. Reported panel percentiles average these per-case quantiles. Each scenario uses the same actual weights for every strategy. Pooled figures give equal weight to each collection and each of eight nonuniform scenarios. Gain is 100 × (1 − sum informed cost / sum comparator cost) over paired feasible cases. Intervals are descriptive 95% percentile intervals from 2,000 collection resamples with replacement, seed 402, keeping workloads together.

Historical encode timings include conversion to the shared envelope. For search policies the reported encode cost adds measured bank construction, frontier search and packing, including control setup where applicable. The bank and searches are reused across choices. These sums estimate standalone costs and exclude eventual frontier lookup, validation and reporting. They are not independent wall-clock repetitions.

## 9. Baseline comparisons

At 5% on historical test, eligibility is out of 312 nonuniform cases. Each gain uses the informed cost on that row's subset. The best independent baseline selects the smaller of PNG and Zstandard. Historical methods run on successive blocks of up to eight and retain their original internal selection rules before repacking. Their boundaries can differ from the new search.

| Comparator | Eligible | Mean expected bytes | Informed gain |
|---|---:|---:|---:|
| Best independent | 80 | 24,591 | 0.19% |
| Phase 3 legacy | 200 | 20,185 | 7.63% |
| Legacy adaptive | 232 | 21,978 | 6.15% |
| Refined adaptive | 280 | 30,889 | 41.88% |
| Phase 3.1 finite oracle | 280 | 30,889 | 41.88% |
| New storage minimum | 312 | 30,388 | 39.41% |
| Same-family uniform | 312 | 18,835 | 2.24% |
| Strongest feasible blind | 312 | 18,674 | 1.40% |
| Informed | 312 | 18,413 | — |

The strongest blind row takes the lowest actual expected bytes among feasible fixed alternatives, including both independent codecs and uniform ablations. This hindsight comparison is deliberately demanding. The uniform row isolates probability information. Of 96 confirmation cases only 24 fit best independent and none fit standalone independent Zstandard. [Summary](phase4/summary.csv) reports all exclusions. No caps were relaxed.

Test informed means were 62,377 archive bytes including 106 metadata bytes, versus 62,056 at minimum storage. Mean unweighted access was 19,015 bytes and mean per-case worst access 20,656. Expected warm decode was 22.42 µs versus 24.14 for uniform. Mean p50 and p95 were 21.69 and 32.62 µs. Parse averaged 1.31 µs and full decode 111.40 µs. Attributed encode averaged 15.30 ms versus 0.94 ms for legacy on its feasible subset. Median test bank construction was 7.95 ms and informed search 11.38 µs. Peak worker RSS reached 73.30 MiB across all panels.

## 10. Results by probability distribution

Percentage reduction at 5%. Hot indices are first, last or seeded. Zipf ranks use a seeded permutation and integer weights floor(10⁶/rankᵅ). Bimodal allocates 45% each to two indices. Sparse allocates 75% and 25% with all others zero. Random weights range from 1 to 100.

| Actual workload | Test vs uniform | Test vs strongest blind | Confirmation vs uniform | Confirmation vs strongest blind |
|---|---:|---:|---:|---:|
| Uniform | 0 | −0.18 | 0 | −6.81 |
| First 80% | 2.58 | 0.12 | 0.07 | −6.60 |
| Last 90% | 4.56 | 4.54 | 0.16 | −0.58 |
| Seeded 90% | 3.58 | 2.79 | 0.70 | −8.49 |
| Zipf 1 | 0.99 | 0.49 | 0.05 | −7.19 |
| Zipf 2 | 2.29 | 1.60 | 0.11 | −7.87 |
| Bimodal | 0.94 | 0.01 | 0.14 | −4.83 |
| Sparse | 2.58 | 1.70 | 0.89 | −6.20 |
| Random | 0.37 | −0.11 | 0.04 | −6.03 |

## 11. Storage-budget comparisons

Pooled gain in percent against strongest feasible blind at each allowance.

| Panel | 0% | 1% | 5% | 10% | 20% |
|---|---:|---:|---:|---:|---:|
| Development | 0.00 | 1.91 | 2.83 | 2.89 | 2.77 |
| Validation | −0.02 | 0.36 | 0.86 | 1.05 | 3.15 |
| Historical test | −0.03 | 0.49 | 1.40 | 1.73 | 2.44 |
| Legacy | 0.00 | 0.71 | 2.97 | 2.25 | 3.26 |
| Confirmation | −24.58 | −10.63 | −5.95 | −5.44 | 2.57 |
| Scaling pilot | −113.46 | −113.13 | −25.54 | −23.58 | 1.02 |

At 5% the strongest-blind intervals were [0.06, 2.92]% for test and [−14.47, 0.08]% for confirmation. Against equivalent uniform optimization they were [0.49, 4.34]% and [0.05, 0.63]%. At zero allowance, storage-only avoids needing a workload estimate and generally offers little room for within-family changes. The blind pool changes with allowance because uniform policies return a new choice for each cap.

![Expected access across budgets](phase4/budgets.png)

## 12. Pareto frontier analysis

Across historical nonuniform test cases, λ = 0, 1, 4 and 16 produced mean (storage, expected bytes) pairs of (62,056, 30,388), (62,327, 18,330), (64,232, 17,667) and (79,922, 15,782). Every zero choice matched storage-only. Weighted choices have no cap.

The confirmation group with the most Zipf 2 frontier points had 40. Moving from 48,038 to 315,185 stored bytes reduced expected input from 48,038 to 39,449 while expected warm decode rose from 39.88 to 119.25 µs. The latency and encode curves show measured minima among byte-frontier points only. Shared search cost leaves small packing differences susceptible to noise.

![Storage and measured cost frontiers](phase4/frontier.png)

## 13. Ablation experiments

At 5%, fixed uniform boundaries and base with codec changes alone gave 18,835 test bytes, effectively unchanged. Holding boundaries and codecs fixed while changing bases gave 18,413, lowering expected extra reference frames from 0.242 to 0.148. Combined selection also averaged 18,413. On confirmation, reference-only reduced dependencies from 0.328 to 0.162 and expected bytes from 43,716 to 43,674. Combined yielded 43,598.

With minimum-storage codec and base frozen per interval, changing partition weights reduced test cost from 19,099.60 to 19,099.01. The seeded hot request in test-unrelated-96 saved 11.8 bytes. This small benefit cannot explain most of the improvement over storage-only. Predicted weights shuffled across indices or rotated one place right produced 19,162 and 19,385 test bytes respectively versus 18,413 with correct weights. On confirmation these controls gave 43,749 and 43,678. Correct assignments helped, but substantially less than switching the objective away from storage alone.

## 14. Statistical sampling validation

[Counts](phase4/sampling.csv) cover 1,323 workloads with 100,000 seeded draws each. Under the independent-draw model, Hoeffding's inequality and a union bound over 10,314 bins give a simultaneous 95% absolute error radius of 0.008041. Maximum observed deviation was 0.004702 and maximum total variation 0.014408. No zero-weight index was sampled. Median sampling loop cost including counting was 2.677 ns per draw. These [checks](phase4/calibration.csv) assess sampling separately from retrieval gains. They cannot establish RNG independence.

## 15. Failure cases

At 5%, 17 of 312 test comparisons reached 10% against strongest blind. On test-brightness-96 with last90, changing the base from index 4 to 5 lowered expected bytes from 32,836 to 22,957. On confirmation-mixed-2 with rotated90, a historical 3+1+2+2 partition needed 39,682 bytes versus 79,086 for informed 4+2+2. The 384² scale pilot with last90 needed 745,023 versus 305,420 for a 3+1 historical layout. Large absolute inputs dominate ratios of sums. The pilot cannot isolate a resolution effect.

## 16. Limitations

Synthetic request patterns omit real temporal locality. Shuffling can preserve some weights. The confirmation sample is small and shares a source corpus with prior work. Source disjointness does not ensure visual independence. Aligned widths exclude useful partitions. The large-collection beam may discard useful states. Timings are warm, in-memory observations with five indexed trials and single construction measurements in one process per collection. RSS includes every strategy and the whole bank. There are no physical I/O or cold-cache measurements. Confidence intervals describe collection variability within these panels, without adjustment for multiple exploratory comparisons.

## 17. Reproduction instructions

Follow the [protocol](../docs/EXPERIMENTS.md#phase-4-probability-aware-retrieval). Both packages passed formatting, Clippy with warnings denied, debug and release tests. The experiment package ran 13 unit tests and one integration test per profile. Check [measured hashes](phase4/sha256.txt) and [completion](phase4/STATUS). The [worker data](phase4/worker.csv), [choices](phase4/choices.csv), [indexed profiles](phase4/plans.csv) and sampling counts feed the [analysis](../experiments/analyze4.py). [Per-case metrics](phase4/metrics.csv.gz) include RGB ratios, savings, cap compliance and timings.

## 18. Recommendation for Phase 4.1

Prioritize candidate construction and memory measurement. Profile repeated codec work before changing search. Retain the original content boundaries as candidates in a separately labeled comparison for both uniform and informed policies. Keep the present search frozen as a control. Repeat in isolated processes with larger independent collections, measured physical reads and changing request traces. Keep the experimental envelope private.
