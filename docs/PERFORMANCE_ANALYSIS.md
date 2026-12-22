# Performance protocol

Before changing the candidate evaluator, profile construction using the archived worker timings and rerun the original Bank in isolation. The Phase 4 worker RSS spans many policies. Compare process peaks only between matched standalone invocations. Record compression calls separately from search, serialization and file reads.

## Profile and ablations

The archived 147 workers spent 8.458 s total constructing banks, median 14.82 ms. The [A sweep](../results/phase4_1/A/oracle.csv) reran original and uncached expanded construction before introducing reuse. Four-image collections grow from 40 to 60 edges. The new baseline still serializes every edge in that sweep.

Milestone C runs three independent processes per mode and collection, 168 invocations in seed-4103 order. The fixed eight cases span photographs, brightness, mixed, duplicate and UI groups including two larger sets. Use the rotated 90% workload and 5% cap. Mode original calls the unchanged Bank and prefix search. Naive expands the intervals and bases using that search. Aligned preserves the Phase 4 family with cached evaluation. Retain uses all intervals and cached payloads. Drop modes store lengths and recompress selected frames. Prune also cuts prefixes above the target cap. All medians below pool 24 processes per mode.

| Mode | Encode ms | Build ms | Search µs | Pack µs | Calls | Peak MiB |
|---|---:|---:|---:|---:|---:|---:|
| Original | 28.42 | 28.29 | 37.77 | 3.21 | 218.5 | 8.49 |
| Aligned | 5.58 | 5.50 | 17.35 | 17.60 | 29.5 | 5.51 |
| Aligned drop | 7.56 | 5.33 | 17.54 | 486.56 | 35 | 4.32 |
| Naive | 117.97 | 117.86 | 80.71 | 4.04 | 877 | 32.72 |
| Retain | 10.15 | 9.99 | 32.71 | 16.52 | 44 | 8.73 |
| Drop | 12.57 | 9.75 | 30.38 | 741.62 | 49.5 | 4.62 |
| Prune | 10.24 | 10.11 | 14.17 | 17.06 | 44 | 8.73 |

[Raw trials](../results/phase4_1/C/performance.csv) include sequential high-water RSS readings after construction, search and encoding. These are cumulative process peaks, including inputs and runtime. They cannot isolate live allocation by stage. Timing starts after loading normalized inputs and creating weights. It includes instrumentation, output materialization and cleanup of the local bank. The uncached operation count uses a traversal of payload counts. Separate medians need not sum. The old 73.30 MiB result covered a different multistrategy process.

The ratio of medians gives an 80.4% time reduction for aligned retention. Median within-collection sample coefficient of variation across three repeats was 1.63% for original, 1.44% for aligned and 2.65% for retain. Across all cases the middle half of original times was roughly 3.08–43.18 ms and aligned 0.93–9.60 ms. Case variation dominates. In the aligned and expanded retained banks, 83.52% and 95.34% of frame lookups reused previous work. Search and cache code changed together in those modes. Isolated construction times characterize the bank change. Search-only cap pruning reduced median search from 32.71 to 14.17 µs with no corresponding total-time win.

Exact RGB equality assigns canonical indices. Separate keys identify PNG, Zstandard, symmetric XOR and ordered collective input. Equal pairs use one zero residual. A single-image collective uses the same Zstandard call as independent. Reuse is scoped to one collection with fixed geometry, level 3 and PNG High. One scratch vector handles XOR and collective input. Codec output vectors are still allocated. Only selected recipes become complete envelopes. The cache has no byte-based eviction policy. Its bound derives from 128 images and width eight.

Hash comparisons passed for original versus both aligned modes and naive versus retain and drop. With a 32-state beam, pruning before thinning improved expected input from 10,654.4 to 10,653.4 bytes on the 16-image case and from 9,998.5 to 9,975.7 on the 32-image case. These are different approximate searches. Exact cases retained their decisions.

## Reading the panel

Milestone D shares a retained bank and caches measurements by selected edge path. Build, search, pack, parse, full decode, open and individual latency columns are microseconds. The shared timings cannot be summed across rows as standalone observations. The worker peak reached 254.08 MiB on the 1536² stress group. The memory reduction in the aligned experiment does not hold across every configuration.

The file index reads the directory then two metadata ranges per group. Index construction reads all group headers and no payloads. Indexed retrieval seeks to one payload or two for non-base delta. A read operation means one read_exact request. Open reads and seeks are tabulated separately. The logical model charges directory plus target header on every access. The file API pays all metadata once and then only payloads. [Frequency estimates](../results/phase4_1/frequency.csv) amortize one measured open over 1, 10, 100 or 1,000 requests. Cold rows use a new process on a just-written file with the timer inside the child. The OS cache was uncontrolled. Device traffic and process launch are unmeasured.
