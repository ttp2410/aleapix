# Phase 3 • Adaptive hybrid image set compression

The whole-collection heuristic saved **30.66%** of total bytes on the existing split and **52.97%** on the held-out split relative to the best independent codec per collection. It exceeded the corresponding exhaustive minima by **2.84%** and **6.44%**. Grouping improved the storage minimum on two collections and reduced typical dependency costs for the collective codec.

## What the selectors measure

The [Phase 2 audit](PHASE_2_REVIEW.md) identified codec confounding, and [Phase 2.1](PHASE_2_1_REVIEW.md) found gains from different methods on duplicates, shifts and brightness changes. This evaluation compares the selectors against the smaller complete independent PNG High or independent RGB Zstandard level-3 archive for **each collection**. Choosing that independent baseline uses hindsight. Its timing is for running the winning method alone.

**Exhaustive selection** encodes all five methods per group, retains the smallest complete archive and breaks ties in candidate order. The candidates are PNG High, independent Zstandard, collective Zstandard, XOR against the first image with a stored base, and exact deduplication with an index. All Zstandard operations use level 3. A group’s choice cannot change another group’s size. Thus the sum of group minima plus the fixed directory is the exact storage minimum for that layout. The oracle covers three fixed layouts and the five existing methods. Arbitrary partitions, reorderings and reference searches are outside this comparison.

**Heuristic selection** checks exact pixel equality first and selects deduplication on any duplicate. Otherwise it samples rows 120–135 from each image and estimates compression costs using Zstandard on separate strips, concatenated strips, and XOR residuals plus the base. Collective wins if it beats separate strips by over 10% and costs at most the delta estimate. Delta requires over 10% savings and mean absolute channel difference below 35 against the first strip. For the remaining groups, a horizontal byte-difference estimate must save over 10% and the separate samples must average over 1,024 compressed bytes to predict PNG. Otherwise the method is independent Zstandard. This fixed rule encodes only one complete candidate per group. All prediction work is timed.

**Storage and access.** Each inner archive records the method, dimensions, RGB identifier, logical count, payload count and offsets. Its metadata costs 24 + 8 × (payloads + 1) bytes plus four bytes per logical image for deduplication. Delta stores its first image once, and reports those reference bytes within the total. No external dictionaries are needed. Each partition uses a one-byte width tag and four-byte end offsets per group (9 bytes for two groups of four or 17 bytes for four pairs). The whole-collection case uses its existing bare envelope. There is no additional selector cost at decode time because each archive records the chosen method.

Individual retrieval charges the outer directory and the selected group’s metadata. It accesses a single PNG or Zstandard frame, a mapped unique frame, a delta with its base as needed, or a whole collective frame of at most the selected group width. Preserving input order permits direct group lookup by index. These are logical compressed bytes. The process uses validated in-memory subarchives and a directory, with decode timings starting after indexing. The representation remains experimental.

## Reproduction and scope

The [protocol](../docs/EXPERIMENTS.md#phase-3-adaptive-hybrid-compression) covers acquisition, commands, controls and output semantics. The existing split contains the ten Phase 2.1 collections. Three held-out collections use native-scale crops of CC0 brick, grass and gravel textures from [scikit-image](https://scikit-image.org/docs/0.25.x/api/skimage.data.html). The held-out set tests overlapping crops, local edits, and a mix of duplicates and distinct textures. No normalized image hash overlaps the existing split. The three collections reuse textures and all three derive from grayscale sources. Generalization to other photograph distributions remains uncertain.

The run used macOS 27.2.1 on an Apple M4 Pro with 24 GB RAM, Rust 1.99.1 release mode and Python 3.15.2. The [source manifest](phase3/sources.sha256) has SHA-256 `9d589f717713d42301ffce2c95eae83b5da6c13475472f9613ff6efa1dfbdbc0`. The [executable digest](phase3/binary.sha256), [existing manifest](phase3/existing.csv), and [held-out manifest](phase3/held.csv) identify the run inputs. Each strategy and layout uses an isolated worker per collection, with randomized case order and target order, one warm-up and 31 measured rounds. Each round starts with encoding and full decode. Timing covers warm in-memory work. RSS is peak resident process memory through the rounds, including setup, input buffers, native codec allocations and checks. The measurement combines encoding and decoding. Short-lived differences in allocator behavior and background work can influence these measurements.

## Storage, time and memory

Bytes are summed over each split. Savings use the split total of per-collection independent winners. Gap is excess bytes relative to the same-width oracle, divided by oracle bytes. Hits count exact size matches. Times are medians across collection medians. Access averages logical bytes per uniform request. RSS is the highest worker peak in the row.

| Split | Strategy | Width | Bytes | Savings | Gap | Hits | Encode ms | Full ms | Single µs | Access KiB | Peak MiB |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| existing | independent | 8 | 7,164,546 | 0.00% | 48.31% | 2/10 | 54.70 | 2.030 | 243.3 | 87.5 | 15.8 |
| existing | oracle | 8 | 4,830,662 | 32.58% | 0.00% | 10/10 | 68.96 | 0.297 | 171.0 | 255.3 | 23.4 |
| existing | heuristic | 8 | 4,968,048 | 30.66% | 2.84% | 6/10 | 1.17 | 0.338 | 151.5 | 172.1 | 18.4 |
| existing | oracle | 4 | 5,602,346 | 21.80% | 0.00% | 10/10 | 72.11 | 0.393 | 160.4 | 168.1 | 17.8 |
| existing | heuristic | 4 | 5,758,215 | 19.63% | 2.78% | 4/10 | 4.17 | 0.568 | 160.3 | 136.3 | 15.2 |
| existing | oracle | 2 | 6,449,765 | 9.98% | 0.00% | 10/10 | 71.65 | 0.698 | 157.6 | 124.0 | 14.6 |
| existing | heuristic | 2 | 6,452,270 | 9.94% | 0.04% | 7/10 | 4.59 | 0.678 | 157.3 | 104.5 | 12.6 |
| held | independent | 8 | 1,459,991 | 0.00% | 126.32% | 0/3 | 102.70 | 2.521 | 306.8 | 59.5 | 11.4 |
| held | oracle | 8 | 645,114 | 55.81% | 0.00% | 3/3 | 121.33 | 0.389 | 335.5 | 210.0 | 19.5 |
| held | heuristic | 8 | 686,662 | 52.97% | 6.44% | 2/3 | 1.98 | 0.352 | 202.2 | 107.8 | 14.8 |
| held | oracle | 4 | 753,074 | 48.42% | 0.00% | 3/3 | 119.94 | 0.479 | 215.9 | 89.8 | 15.3 |
| held | heuristic | 4 | 802,588 | 45.03% | 6.57% | 2/3 | 2.41 | 0.465 | 215.5 | 130.6 | 14.2 |
| held | oracle | 2 | 1,143,644 | 21.67% | 0.00% | 3/3 | 121.13 | 0.751 | 171.5 | 81.3 | 13.2 |
| held | heuristic | 2 | 1,146,848 | 21.45% | 0.28% | 2/3 | 3.48 | 0.686 | 168.8 | 82.4 | 11.5 |

## Collection choices and partition minima

The two choice columns show whole-collection decisions. All sizes include the corresponding metadata. The last three rows are held out.

| Collection | Best independent B | Oracle method | Oracle B | Predicted method | Predicted B | Oracle fours B | Oracle pairs B |
|---|---:|---|---:|---|---:|---:|---:|
| identical | 543256 | deduplicated_zstd | 88279 | deduplicated_zstd | 88279 | 176535 | 353037 |
| photo_mixed_duplicates | 974411 | deduplicated_zstd | 626056 | deduplicated_zstd | 626056 | 974452 | 974524 |
| photo_shifted | 1004930 | collective_zstd | 177062 | collective_zstd | 177062 | 346190 | 685290 |
| photo_tinted | 1089436 | reference_delta | 838986 | reference_delta | 838986 | 909865 | 1071240 |
| photos_unrelated | 799900 | independent_png | 799900 | independent_png | 799900 | 799941 | 800013 |
| screenshots | 91069 | collective_zstd | 87368 | independent_zstd | 91069 | 87719 | 84762 |
| slightly_modified | 540682 | collective_zstd | 93772 | reference_delta | 98832 | 186773 | 359778 |
| sprites | 3080 | deduplicated_zstd | 1588 | deduplicated_zstd | 1588 | 3121 | 3193 |
| unrelated | 1573080 | collective_zstd | 1572949 | independent_zstd | 1573080 | 1573007 | 1573113 |
| visually_similar | 544702 | independent_png | 544702 | collective_zstd | 673196 | 544743 | 544815 |
| texture_crops | 317098 | collective_zstd | 135533 | collective_zstd | 135533 | 184498 | 286356 |
| texture_edits | 600215 | collective_zstd | 104817 | collective_zstd | 104817 | 207148 | 402731 |
| texture_mix | 542678 | collective_zstd | 404764 | deduplicated_zstd | 446312 | 361428 | 454557 |

## Findings and adverse cases

- The whole-collection prediction matched six of ten existing minima and two of three held-out minima. On the existing split the largest miss was the synthetic shifted-and-tinted scene. The strip estimate favored collective coding, costing 673,196 bytes against PNG’s 544,702. This single choice contributed 128,494 of the 137,386 excess bytes. Other misses were the screenshots, sparse edits and high-entropy noise.
- All 41,548 excess held-out bytes at width eight came from the mixed collection. A single duplicate triggers deduplication regardless of the other images. Here collective coding compressed the collection more effectively. Repeated images also occurred in the sprite and mixed photo collections, where deduplication was optimal.
- For mixed textures, four-image groups used deduplication followed by PNG for 361,428 bytes including the directory, below 404,764 for whole-collection collective compression. Screenshot pairs mixed PNG, collective and independent Zstandard for 84,762 bytes against 87,368 whole. Choosing the smallest oracle layout per collection in hindsight gives 4,828,056 bytes on existing inputs and 601,778 on held-out inputs. Layout selection itself was evaluated by a sweep. The heuristic takes the width as a parameter.
- Splitting identical images into pairs stores four copies of the same unique frame across groups, growing from 88,279 to 353,037 bytes. Even when the heuristic comes close to the pair oracle, the layout can sacrifice substantial sharing. On held-out inputs, oracle pairs reduced mean logical access from 210.0 to 81.3 KiB and median individual latency from 335.5 to 171.5 µs, while total storage rose from 645,114 to 1,143,644 bytes.
- Encoding includes all five trials per oracle group. The heuristic often skips costly PNG encoding. On the existing split the median collection encode time was 1.17 ms for the whole heuristic versus 68.96 ms for the whole oracle. The timings depend on which codec wins, and a storage optimum can be slower for individual access.

## Verification and limitations

The run completed all 104 cases. Each case compared the complete ordered output and every individual retrieval with its original normalized RGB8 bytes on each of 32 rounds including warm-up. All 53,248 image comparisons passed. The raw measurements include 3,224 encodes, 3,224 full decodes and 25,792 single requests. A separate calculation checked the latency medians, pooled single p95, mean access bytes, selected group costs and directories, and all 50 whole-collection candidate sizes against Phase 2.1. Five experimental regression tests passed in debug and release, including grouped order, index rejection, directory overhead and minimum selection. Clippy and formatting passed.

The experiment uses one worker invocation per case on one machine. Trial medians characterize that environment. There was some concurrent build activity during the run. Physical I/O, cold starts, isolated codec memory and between-machine variability remain unmeasured. A single central strip can miss spatially localized changes, and this small held-out split provides limited evidence across content domains. The experiment covers deterministic lossless retrieval and static layouts. Probability-weighted selection remains outside its scope.

[All case summaries and candidate sizes](phase3/summary.csv) · [Per-image costs and dependencies](phase3/individual.csv) · [Raw timing and randomized order](phase3/timings.csv) · [Run status](phase3/status.txt)
