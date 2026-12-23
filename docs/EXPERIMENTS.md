# Experiment methodology and research log

## Status

Phase 2 completed the initial E01 and E02 comparisons on four synthetic collections. Phase 2.1 refines these comparisons with codec-matched and deduplication controls, expanded data, persistent regression tests, and repeated shuffled trials. E03–E05 remain planned. All measured runs and limitations are recorded below.

## Planned experiments

| ID | Research question | Comparison | Primary measurements |
| --- | --- | --- | --- |
| E01 | RQ1 | Independent lossless encoding vs. generic archive compression across similarity groups | Stored size, ratio, encoding time |
| E02 | RQ1–RQ2 | Independent baseline vs. reference/delta-based variants | Savings, fidelity, latency, dependency cost |
| E03 | RQ1–RQ2 | Independent baseline vs. shared-dictionary variants | Savings, dictionary overhead, fidelity, latency |
| E04 | RQ3 | Uniform, skewed, and sparse requested selection distributions | Frequencies, total variation distance, selection failures |
| E05 | RQ4 | Probability-agnostic vs. probability-aware variants across matched storage budgets | Expected decoding latency, p95 latency, fidelity |

The Phase 2 run covers the initial E01–E02 comparisons. Metric definitions and hypotheses are available in the [proposal](PROPOSAL.md).

## Dataset preparation

- Use collections with documented provenance and permission for research use. Include near-duplicate sequences, related images, unrelated controls, and collections of mixed similarity.
- Record dataset identifiers, versions, source URLs, license terms, acquisition commands, file checksums, deterministic preprocessing steps, and collection membership.
- Specify image counts, dimensions, channels, bit depth, normalized color representation, and handling of orientation and metadata. Keep the same normalized pixels for all methods in a comparison.
- Where methods train or tune on image data, use documented training, validation, and held-out evaluation splits. Group related images when splitting to prevent leakage across collections. Report how any per-collection dictionary is constructed and include its storage cost.

## Execution protocol

1. Assign a unique run ID and record the hypothesis, dataset manifest, revision, executable or command, toolchain, codec versions, configuration, and output directory before running.
2. Use release builds and matched encoding/fidelity settings where appropriate. Record hardware, operating system, thread count, and measurement tools. Specify cache conditions and warm-up policy for timing experiments.
3. Apply each method to the same source collections. Include all shared resources and metadata when measuring the stored representation. Verify reconstructed dimensions and pixels against the normalized input for every lossless candidate.
4. Measure full encoding and retrieval costs with repeated timing trials. Record failures and time each retrieval including selection and dependencies. Report both unweighted per-image latency and workload-weighted latency, along with observed workload p95. Record peak memory using the same measurement method for all candidates.
5. For randomized decoding, record the sampling algorithm, requested probability vector, pseudorandom generator and version, seeds, and number of trials. Preselect trial counts from the smallest positive probability and the desired precision; repeat across independent seeds. Check deterministic single-image and zero-probability edge cases. Report counts, frequencies, total variation distance, and confidence intervals for individual probabilities, taking multiple comparisons into account where applicable.
6. Aggregate paired results across collections and repeated runs. Report sample sizes, variability, and uncertainty, as well as adverse results or failed reconstructions. Save raw measurements separately from derived summaries so that reporting can be reproduced.

## Run record template

Copy this template for each completed or attempted run and retain the record alongside the experiment configuration and results.

```markdown
### <Run ID> — <Experiment title>

- Date (UTC):
- Status (planned / running / completed / failed):
- Research question and hypothesis:
- Git revision and working-tree changes:
- Dataset manifest and checksums:
- Commands and configuration:
- Toolchain, dependencies, and environment:
- Probability profiles, trial counts, and seeds (if applicable):
- Baselines and fidelity criteria:
- Measurements and output paths:
- Deviations, failures, and limitations:
- Interpretation and follow-up:
```

Record experiment scripts and small, shareable configurations in `experiments/`. Keep dataset inputs and generated outputs in the corresponding local directories. Preserve small research summaries and reproducibility metadata in version control when appropriate. Document any external artifact location and checksum needed to repeat or verify a run.

## Research log

| Date | Activity | Outcome |
| --- | --- | --- |
| 2026-12-21 | Phase 1 repository and documentation setup | Research foundation established. |
| 2026-12-21 | Phase 2 baseline run | 16 completed collection/method comparisons, all lossless reconstructions exact. Storage regressions recorded. |
| 2026-12-21 | Phase 2.1 baseline refinement | Six methods on ten collections, 31 measured shuffled rounds per run. All reconstructions exact. |

## Phase 2 baseline run (E01–E02)

### Run record

- Run ID: `phase2-baseline`.
- Date: 2026-12-21 (UTC).
- Status: completed.
- Research questions: RQ1 and RQ2, initial tests of H1 and H2.
- Git revision before Phase 2 implementation: `a852aac491c4325d563cff2bb1b32109b3b2f95c`. The Phase 1 and Phase 2 files were present as uncommitted working-tree changes during the run. The experimental source and package lockfile in this repository accompany the results.
- Execution environment: MacBook Pro, Apple M4 Pro (12 CPU cores, 8 performance and 4 efficiency), 24 GB RAM, macOS 27.2.1 (`26B131`), arm64.
- Compiler: Rust 1.99.1 (`58cf8f9c3`), target `aarch64-apple-darwin`, LLVM 23.1.1. Cargo 1.99.1. Release profile, default compiler settings, single-threaded codec calls.
- Dependencies: `png` 0.18.1, `zstd` 0.13.6 with bundled Zstandard 1.6.0, and `sha2` 0.10.9. Complete dependency versions and hashes are pinned in [`experiments/Cargo.lock`](../experiments/Cargo.lock).
- Outputs: [`report.md`](../results/phase2-baseline/report.md), [`summary.csv`](../results/phase2-baseline/summary.csv), [`individual.csv`](../results/phase2-baseline/individual.csv), [`timings.csv`](../results/phase2-baseline/timings.csv), and [`dataset-manifest.csv`](../results/phase2-baseline/dataset-manifest.csv).

### Historical reproduction command

These commands describe the original Phase 2 implementation and its historical results. The current CLI is the Phase 2.1 implementation, whose reproduction commands and fresh-directory requirement are documented below. From the repository root, with Cargo, Rust 2024 support, and a C compiler for the bundled Zstandard library:

```sh
cargo build --release --locked --manifest-path experiments/Cargo.toml
experiments/target/release/aleapix-experiments prepare datasets/phase2
experiments/target/release/aleapix-experiments run datasets/phase2 results/phase2-baseline
```

The run used the same commands with `--offline` during the build after dependency download. The CLI accepts a different output directory for repeat measurements, for example `results/phase2-reproduction`. Repeated measurements vary with machine state and scheduling. With the pinned dependency versions, the generated dataset content and archive sizes should be reproducible.

### Dataset and normalization

All images are generated by `experiments/src/dataset.rs` using deterministic integer operations, seed `0x416c6561`, and no external inputs. Each collection contains eight 256 × 256 images in row-major, packed, 8-bit RGB, with 196,608 decoded bytes per image and 1,572,864 per collection. There is no alpha channel, orientation transformation, or external color profile. The source files are PNGs produced using the `Fast` preset. The manifest records the filename, file size, SHA-256 of each source PNG, and SHA-256 of its decoded pixels. The run validates both the expected generator pixels and manifest hashes before compression.

| Collection | Construction |
| --- | --- |
| Identical | Eight copies of a deterministic textured geometric scene |
| Slightly modified | The same scene, with a 24 × 32 patch at different positions in seven images |
| Visually similar | The same scene shifted horizontally by five pixels per index, with incremental RGB brightness offsets |
| Unrelated | Independently seeded pseudo-random RGB samples, used as a high-entropy control |

### Baseline configuration

Each method receives the same ordered decoded pixel collection and original PNG files. The experimental storage envelope is materialized in memory and includes the method identifier, image count and dimensions, RGB8 identifier, and payload index. The envelope contributes 96 bytes to the eight-payload methods and 40 bytes to the one-payload collective method. Payload sizes include each codec's own headers and checksums where present. Indices preserve collection identity and order. No external reference or dictionary is needed. The envelope is private experimental bookkeeping for byte accounting and retrieval, with fixed input dimensions in the harness.

| Method | Encoding | Individual retrieval |
| --- | --- | --- |
| Original PNG | Preserve source PNG files and package them in the envelope | Decode requested source PNG |
| Independent PNG | Encode each decoded RGB image using `png::Compression::High` | Decode requested independent PNG |
| Collective Zstandard | Concatenate ordered RGB bytes and encode as one Zstandard frame, level 3 | Decompress full collection and extract target pixels |
| Reference delta | Zstandard level 3 on image 0, then level 3 on each bytewise XOR against image 0 | Decompress target delta and reference, XOR to reconstruct; image 0 uses only its own frame |

Full reference-delta decoding reconstructs the base once and reuses it for all deltas. Individual retrieval begins with no cached decompressed reference. The reference byte count is included in stored bytes. The source-file sum is reported separately from the size of the packaged original baseline. Savings are measured against this packaged baseline and independent PNG. Ratios use normalized uncompressed pixel bytes as the numerator. Negative savings indicate expansion.

### Measurement protocol

- Dataset loading and source PNG generation are outside timed sections. Original encoding time represents packaging already encoded PNGs. Other encoding times include codec work, allocation, and packaging from loaded normalized pixels.
- Each collection/method measures encoding, full decoding, and retrieval of every image. Each operation has one untimed warm-up and seven timed repetitions using Rust `Instant` wall-clock time. Archive and pixel buffers are in memory, and verification takes place after the timer stops.
- Full-decoding and individual-retrieval outputs are compared byte-for-byte against the original decoded RGB pixels on every repetition and warm-up. PNG dimensions, color type, and bit depth are checked while decoding. The raw methods use the fixed geometry and verify reconstructed byte length.
- Encode and full-decode medians and p95 use seven samples each. Individual summary median and p95 pool 56 samples (seven for each of the eight indices). `individual.csv` reports each index's median, p95, compressed bytes logically required, additional reference count, and number of images processed. Percentiles use the nearest-rank convention.
- Logical retrieval bytes count the full envelope metadata plus the compressed payloads needed for that request. This is an input-size measure rather than a measurement of disk reads, memory bus traffic, or random I/O. Raw repetitions are preserved in `timings.csv`.

### Findings

All 16 collection/method comparisons completed successfully. All 128 collection/method/image combinations reconstructed exactly, including the individual retrieval path. No execution or reconstruction errors were observed.

Compared with the independently compressed PNG collection, collective Zstandard and reference delta saved 83.04% and 83.71% for identical images, and 82.66% and 81.72% for the slightly modified images. Both approaches expanded the shifted visually similar collection by 23.59% and 99.20%, respectively. On unrelated pseudo-random images, their savings were only 0.18% and 0.17%. Independent PNG also slightly expanded the unrelated collection relative to the packaged originals (0.01%). These adverse cases are explicitly retained in the report.

The results support H1 for pixel-aligned redundancy in these synthetic collections. The shifted case shows that visual similarity alone is insufficient for these particular baselines. Collective retrieval processes the entire collection, whereas delta retrieval needs at most a single additional reference. The relative latency varies with the collection's compressed representation. For example, the visually similar set had a higher individual decode median for collective Zstandard than for reference delta, while independent PNG was smaller than both. These observations are preliminary evidence about the storage–access trade-off in H2 and do not establish a general dependency/latency relationship.

### Limitations

- The four collections are small deterministic synthetic controls. The unrelated set models high-entropy data and the other sets use a single geometric scene. Natural photographs, varied dimensions, image counts, metadata, and mixed collections remain to be studied.
- PNG High and Zstandard level 3 represent selected codec presets under identical lossless fidelity constraints. The presets have different computational costs and have not been tuned to match encoding time, bit rate, or decoding latency.
- XOR uses image 0 as the sole reference and performs no alignment, reference search, adaptive prediction, or dictionary training. The collective method uses one Zstandard frame, requiring full-frame decoding for individual access.
- Timing is based on a single local run with warm in-memory inputs and fresh decode operations. Seven repetitions do not characterize tail latency robustly. Disk I/O, cold-cache performance, peak process memory, energy consumption, and separate process-level variability were outside this baseline run.
- The comparisons use one collection per category, so between-collection uncertainty cannot yet be estimated. Source file metadata preservation, general-purpose input handling, probability selection, probability-aware optimization, and a production file format remain outside Phase 2.

## Phase 2.1 baseline refinement (E01–E02)

The [Phase 2 audit](../results/PHASE_2_REVIEW.md) provides the rationale. The original 16 benchmark rows, original assets/manifest, and original review are preserved. The research library remains separate from the experimental package.

### Reproduction and run identity

Both Phase 2.1 runs used an Apple M4 Pro MacBook Pro (12 cores, 24 GB RAM), macOS 27.2.1 build 26B131 (arm64), Rust 1.99.1 `58cf8f9c3`, LLVM 23.1.1, and Cargo 1.99.1, with the locked package dependencies and release profile. The relevant versions include PNG 0.18.1, Zstandard 0.13.6 (bundled Zstandard 1.6.0), image 0.25.10 and SHA-256 0.10.9. The toolchain and machine match those used in Phase 2.

The two runs are `phase2_1-baseline` and `phase2_1-replication`, on 2026-12-21 UTC. The Git HEAD was still `a852aac491c4325d563cff2bb1b32109b3b2f95c`; the working tree contains the research code. The measured binary embeds the exact contents of its experimental Rust sources, Cargo manifest and lockfile, and asset URL/hash manifest for provenance. Their individual SHA-256 digests are written to `source-digests.tsv`. The aggregate SHA-256 of this tab-separated source digest manifest is `fc59d6570788ae1241142075e85164e87941e564d7c7f7613249e8a809047719`. The executable SHA-256 is `a52b048dece2be1dfc8aec1849d2332d7fac6d0fac77ed1daf58aad93f999191`. Both are recorded in each run's `run-config.txt`.

From the repository root, in a fresh checkout with a C compiler, Python 3, Rust 2024 support, and Cargo:

```sh
python3 experiments/fetch_assets.py datasets/phase2_1-assets
cargo build --release --locked --manifest-path experiments/Cargo.toml
experiments/target/release/aleapix-experiments prepare datasets/phase2_1-fresh datasets/phase2_1-assets
experiments/target/release/aleapix-experiments run datasets/phase2_1-fresh results/phase2_1-fresh-run
```

The recorded executions used dataset directory `datasets/phase2_1`, output directories `results/phase2_1-baseline` and `results/phase2_1-replication`, and `--offline` on the build after fetching dependencies. New dataset and run directories must be absent before execution. The CLI rejects an existing result directory without modifying any previous results. A new result directory starts with `status.txt` set to `running`, changes to `failed` with `failure.txt` if an experiment or validation error occurs, and receives `success` only after all report files are written. The process exit code is also required for interpreting the current invocation. If it is interrupted, a directory without successful status is incomplete.

### Expanded dataset

The initial four synthetic groups retain byte-identical source PNGs and RGB pixels, and six additional groups bring the collection count to ten (80 images). Each collection keeps eight ordered 256 × 256 RGB8 images (1,572,864 raw bytes), ensuring the same input per method. Pinned external assets, licenses, acquisition commands, and normalization are documented in [datasets/README.md](../datasets/README.md) and [assets.tsv](../experiments/assets.tsv). A fresh preparation reproduced the complete 80-row dataset manifest byte for byte. The first 32 manifest rows are identical to the historical Phase 2 dataset manifest.

| Additional collection | Construction |
| --- | --- |
| `photos_unrelated` | Eight distinct normalized photographs (portrait, coffee, cat, launch, camera subject, wall clock, astronomical field, retina) |
| `photo_shifted` | Eight circular horizontal translations of the astronaut image in five-pixel steps |
| `photo_tinted` | Eight versions of the coffee image with brightness offsets `3 × index`, saturating at 255 |
| `screenshots` | Eight normalized pinned egui screenshot regression fixtures, including three modal states |
| `sprites` | Original generated pixel-art robot with four translated frames, each used twice |
| `photo_mixed_duplicates` | Eight ordered photos from four unique subjects using source indices `[0, 1, 0, 2, 1, 0, 3, 2]` |

The upstream photographic file sizes are excluded from compression metrics after normalization. Original file sizes refer to the generated, independently encoded Fast-preset PNG files. Alpha compositing and resizing are preprocessing, not part of the measured compression, and all methods receive precisely the same normalized RGB input. There are no external dictionaries.

### Refined methods and byte accounting

The four Phase 2 methods are preserved. Independent Zstandard applies level 3 independently to each raw RGB image, matching the representation and codec settings of Collective Zstandard. Exact deduplication shares one level-3 Zstandard payload per byte-identical image using exact slice equality and first-occurrence payload ordering. Its mapping stores one `u32` payload index per logical image. All payloads and references are within the private benchmark envelope; no final file format is specified.

The ordinary envelope uses 24 bytes plus 8 bytes per payload offset (including the end offset). Independent, original, and delta methods have eight payloads and 96 metadata bytes. Collective uses one payload and 40 metadata bytes. For deduplication with `n` unique images, metadata includes the 32-byte logical mapping, for `24 + 8 × (n + 1) + 32` bytes in total. The delta base frame is accounted as both a payload and the reported reference-byte subset. Deduplicated payloads are decoded directly by mapped index; no additional reference image must be reconstructed. A full decode decompresses each unique payload once, then copies the ordered logical images.

Archive metadata is checked before decode for the method, count, dimensions, RGB identifier, valid frame count, bounded monotonic offsets, exact final length, and deduplication map indices. Invalid image indices return an error. Regression tests exercise all methods, valid reconstruction paths, invalid indices, malformed metadata and shortened envelopes/payloads. They also check failed-run status and refusal to overwrite prior runs.

### Measurement refinement

Use 31 measured rounds plus one warm-up round. Each round shuffles all 60 collection/method cases globally with a deterministic SplitMix64/Fisher–Yates schedule seeded with `0x416c65615f323031`. The eight individual targets are shuffled within each case. Encode, full decode, and then individual decode are still ordered within a case because they operate on the freshly encoded archive. Timings use `Instant` and codec calls in a single thread. Every encoded archive (including every warm-up and measured round) is independently checked by full and individual decoded-pixel equality; storage/access accounting must remain identical across rounds. The raw CSV preserves each measured round, case order, operation order, target, and elapsed wall-clock time. No previous result is retained across repeated case operations.

Per run, this yields 60 summaries, 480 individual rows, and 18,600 timing samples. Full-decode and individual reconstruction together check 30,720 image outputs including warm-up; 29,760 belong to measured rounds. Summary p95 uses nearest rank on 31 samples for encode/full decode and 248 pooled per-image samples for individual decode. Per-index p95 uses 31 samples. Hardware state was not held constant, no cold disk I/O or RSS was measured, and the small number of separate process runs is a remaining limitation. Logical retrieval bytes remain an explicit accounting convention.

### Results and follow-up

The [Phase 2.1 review](../results/PHASE_2_1_REVIEW.md) records results, adverse cases, reproduction checks, and remaining limitations. The [primary report](../results/phase2_1-baseline/report.md) and [replication report](../results/phase2_1-replication/report.md) contain every baseline. Storage sizes for the historical four methods on the original four collections remain byte-identical to Phase 2.

## Phase 3 adaptive hybrid compression

The [Phase 3 review](../results/PHASE_3_REVIEW.md) compares method selection with the [Phase 2.1 baselines](../results/PHASE_2_1_REVIEW.md). The experiment uses the existing 80-image manifest and a separate 24-image held-out manifest. Run from the repository root on macOS or Linux with Python 3.10+, a C compiler, and the Rust toolchain described above. Use fresh preparation and output directories.

```sh
python3 experiments/fetch_assets.py datasets/phase2_1-assets
python3 experiments/fetch_assets.py datasets/phase3-assets heldout.tsv
cargo test --release --locked --manifest-path experiments/Cargo.toml
cargo build --release --locked --manifest-path experiments/Cargo.toml
experiments/target/release/aleapix-experiments prepare datasets/p3-existing datasets/phase2_1-assets
experiments/target/release/aleapix-experiments prepare-held datasets/p3-held datasets/phase3-assets
python3 experiments/phase3.py datasets/p3-existing datasets/p3-held results/p3-repeat
cmp results/phase3/existing.csv results/p3-repeat/existing.csv
cmp results/phase3/held.csv results/p3-repeat/held.csv
```

The recorded run used local input directories `datasets/phase2_1` and `datasets/phase3-held` and the output directory `results/phase3`. Use a clean locked release build immediately before invoking the runner. The runner records the SHA-256 of the executable and individual source files in the working tree. Check `status.txt` for success and require exit code zero. Timings and memory vary between executions.

### Split construction

The new test inputs use the 512 × 512 grayscale brick, grass and gravel samples from scikit-image v0.25.2. These CC0 textures were excluded from Phase 2.1. The asset list pins the upstream bytes. The CLI converts native-scale crops to RGB8 and stores Fast PNGs as in the existing suite. [Sample provenance](https://scikit-image.org/docs/0.25.x/api/skimage.data.html) and [pinned URLs and hashes](../experiments/heldout.tsv).

- `texture_crops` takes brick crops at (17i, 9i) for i from 0 through 7.
- `texture_edits` uses the top-left grass crop with one 48 × 48 colored patch at (25i, 80) for each nonzero index.
- `texture_mix` repeats the top-left gravel crop four times, then uses grass, gravel, brick and grass at x = 256 and y = 0, 64, 128 and 192 respectively.

Each input contains eight 256 × 256 images. The runner checks for overlap of pixel hashes between splits. The three held-out collections share source textures with one another. The heuristic was fixed before evaluating these collections.

### Protocol

The runner uses seed `0x414c455033` for Python case shuffling and a separate SplitMix64 stream with the same seed for per-round target shuffling in Rust. Each of 104 cases runs in a fresh process for one warm-up and 31 measured trials. Each trial encodes, fully decodes and accesses each image separately with no cached decoded references. Full and individual outputs must exactly equal all normalized RGB bytes. Every round must reproduce the same sizes and selection. Encoding includes method selection and constructing validated in-memory archives. Decode latency includes unpacking compressed data into owned pixel buffers from already indexed archives. Input loading, verification, retrieval byte accounting and CSV export occur outside timed operations.

The eight rows per trial in `timings.csv` describe individual requests in execution order. The encode and full-decode measurements repeat on those rows, so use one per trial. Summaries use nearest-rank medians over 31 encode/full trials and 248 single requests. Per-index medians and p95 use 31 samples. Each worker reads its own process high-water RSS via getrusage, in bytes on macOS and converted from KiB on Linux. The largest observed reading through the measured rounds is reported. It includes runtime, loading, encoding, decoding and verification allocations. The Python coordinator is excluded.

The `group_costs` column separates contiguous groups with vertical bars. For oracle rows, slash-separated complete inner archive costs follow PNG High, independent Zstandard, collective Zstandard, XOR delta and exact deduplication order. Other rows give the cost of the chosen method per group. `reference_bytes` is a subset of the stored bytes. The retrieval metric counts the complete partition directory, selected inner archive metadata and required frames. The experiment indexes fixed-width contiguous groups in logical input order. It makes no assumption about target popularity.

## Phase 3.1 adaptive refinement

The [plan](PHASE_3_1_PLAN.md) was written before editing the selectors. The [review](../results/PHASE_3_1_REVIEW.md) reports the measured outcomes. The earlier experiment commands remain available. Use Python 3.15.2 with Pillow 13.0.0, Rust 1.99.1, a C compiler and a clean release build. The process memory counter supports macOS and Linux. From the repository root, first prepare the Phase 3 datasets as in the previous section, using `datasets/phase2_1` and `datasets/phase3-held` as their respective destination directories. Reuse existing verified inputs if present.

```sh
python3 -m venv /tmp/aleapix31-venv
/tmp/aleapix31-venv/bin/python -m pip install Pillow==13.0.0
curl -fLsS https://storage.googleapis.com/download.tensorflow.org/example_images/flower_photos.tgz -o datasets/flower_photos.tgz
/tmp/aleapix31-venv/bin/python experiments/prepare31.py datasets/p31-repeat
cmp datasets/p31-repeat/manifest.csv results/phase3_1/manifest.csv
cargo fmt --check --manifest-path experiments/Cargo.toml
cargo clippy --manifest-path experiments/Cargo.toml --all-targets --all-features -- -D warnings
cargo test --manifest-path experiments/Cargo.toml
cargo test --release --manifest-path experiments/Cargo.toml
cargo build --release --locked --manifest-path experiments/Cargo.toml
python3 experiments/run31.py datasets/p31-repeat results/p31-repeat
python3 experiments/analyze31.py results/p31-repeat
```

The measured paths were `datasets/p31` and `results/phase3_1`. Both preparation and measurement require a fresh destination. Run the analysis on successful output only. The runner stores the manifest, source file hashes, executable digest and raw CSV. The analysis verifies the historical independent and whole-collection scores, checks the integrity of trial counts, deterministic archive hashes, index coverage and metadata, and derives `summary.csv` and `aggregates.csv`. Timing reproduction is subject to hardware variation. Raw file order records the randomized worker schedule. The analysis expects a sibling `phase3/summary.csv` in the results parent.

### Data and attribution

The downloaded [TensorFlow flower archive](https://www.tensorflow.org/tutorials/load_data/images) is pinned by SHA-256 in `prepare31.py`. It supplies photographs under [CC BY 2.0](https://creativecommons.org/licenses/by/2.0/). The [manifest](../results/phase3_1/manifest.csv) records photographer, original Flickr URL, file digest and transformations for each use. Original source bytes remain local. Each selected photo ID and JPEG hash is consumed once, then all variants stay together. A sorted source list and a Python Random stream with seed 31026 determine assignments. Procedural fixtures use recorded family keys. Their source digests identify the unmodified base or generated noise. The legacy panel uses [historical asset attribution](../datasets/README.md) and the Phase 3 texture credits. That panel remains separate from the new test.

Each new split has one group for each category and side length. Category order and the formula `[4,6,8][(category_index + resolution_index) % 3]` fix group sizes. Normalization uses RGB8 Lanczos square resizing. Local edits add a moving 10 × 8 patch near the top. Shifts circularly move rows left by two pixels per index. Brightness and color changes saturate channels. Mixed groups repeat the first photo for half the images. The unrelated control alternates different photographs and noise. The illustration fixtures draw catalog bottles with label changes, UI lists, sprites and repeated textures. Procedural shapes share generator logic across splits. Variants use separate family seeds. Resolution and category comparisons are descriptive since source content and group sizes also vary.

### Measurements

Rust handles encoding, sampling, archive parsing and every decode. The runner launches one isolated worker per group and strategy in seeded random order. It checks source identities, source hashes, RGB hashes and binary inputs before dispatch. Rust shuffles the target permutation from seed 31026 each round. An untimed warm-up precedes seven measured rounds. Every serialized archive is parsed, fully decoded and individually queried in the same round. Archive hashes must be stable across repetitions. RSS covers the worker through that round including data, verification, serialization and parsed copies. Python coordinator memory is excluded.

All latency columns are microseconds. Sampling includes layout generation and candidate screening, including inexpensive sample compression. Encoding includes that time, complete candidate encodes, winner comparisons, directory generation and serialization. Parse time is separate. Full and single request latencies start from parsed archives with no decoded reference cache. In `raw.csv`, singles are ordered entries of the form `index:latency:logical_bytes:additional_references:frames_processed`, separated by vertical bars. Logical bytes charge the entire outer directory, the selected inner metadata and the needed compressed frames. File I/O and peak memory per codec stage are outside this measurement.

For each split and stratum the analysis sums archive bytes, independently chosen PNG or Zstandard minima, and oracle bytes across collections before computing percentages. A hit equals the same minimum in bytes, including ties. Worst cases take the maximum per-collection excess relative to the named comparator. IQR and p95 use nearest ranks, with the ordinary median. Aggregated latency distributions pool measured requests or trials, so larger sets contribute more individual requests. Seven repetitions make the per-case encoding p95 the maximum. Pooled percentiles also reflect content differences. See the review for strategy definitions.

## Phase 4 probability-aware retrieval

Read the [plan](PHASE_4_PLAN.md), [model](PROBABILITY_MODEL.md) and [review](../results/PHASE_4_REVIEW.md). From the repository root use the Phase 3.1 prerequisites above including the legacy assets and pinned flower archive. Reuse verified datasets/p31 or run prepare31.py with datasets/p31 as its fresh destination. The additional dataset and result paths must also be fresh on creation. Reuse datasets/p4-confirm for repeat measurements. On the measured host the interpreter was Python 3.15.2 and Rust was 1.99.1.

```sh
python3 -m venv /tmp/aleapix4
/tmp/aleapix4/bin/python -m pip install Pillow==13.0.0 matplotlib==3.11.2 numpy==2.5.5
cmp datasets/p31/manifest.csv results/phase3_1/manifest.csv
/tmp/aleapix4/bin/python experiments/prepare4.py datasets/p4-confirm
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo test --release
cargo fmt --manifest-path experiments/Cargo.toml --check
cargo clippy --manifest-path experiments/Cargo.toml --all-targets --all-features -- -D warnings
cargo test --manifest-path experiments/Cargo.toml
cargo test --manifest-path experiments/Cargo.toml --release
cargo build --release --locked --manifest-path experiments/Cargo.toml
/tmp/aleapix4/bin/python experiments/run4.py results/p4-repeat
MPLBACKEND=Agg /tmp/aleapix4/bin/python experiments/analyze4.py results/p4-repeat
cmp results/p4-repeat/manifest.csv results/phase4/manifest.csv
```

The published destination is results/phase4. STATUS marks completion of raw measurement only. Require a successful analysis exit separately. Compare sha256.txt for the measured code, lockfile and executable. Build paths and toolchains can affect executable hashes. Analysis may be rerun directly against the published CSVs. The same [CC BY 2.0](https://creativecommons.org/licenses/by/2.0/) flower attribution rules apply to the new rows. Seed 401 shuffles sorted credited filenames. Previously consumed photo IDs and hashes are excluded. The combined manifest records transforms, authors and links. Seed 4001 shuffles sorted groups. Worker seeds begin at 41000 in that order.

To add a workload to one worker, supply integer weights or exact fractions with one shared denominator. The final argument below sets logical index 3 to 90% and index 0 to 10%. Omit it for the standard panel.

```sh
experiments/target/release/aleapix-experiments phase4 datasets/p4-confirm scale-mixed-4 4 384 results/custom4 41 1,0,0,9/10
```

Workers write headerless files. run4.py supplies headers and group keys. Join choices to plans by group and local id. A fixed choice applies to every scenario. Param denotes extra percent, lambda or frontier rank according to method. Plans encode group width, codec and swap index separated by colons. Pipes separate array values and slashes separate per-index latency samples. The frames field counts RGB images processed, including the entire collective output. Refs counts additional delta dependencies. Sampling stores actual and predicted weights and observed counts. Worker records bank timing, RSS in bytes and seed.

In metrics.csv.gz, cap is the absolute byte limit, blank for unconstrained choices. Ratio and savings use raw RGB bytes divided by size and one minus size divided by raw RGB bytes. Costs ec, avg and worst are logical bytes. et, p50, p95, parse, full and encode are microseconds. Sampling overhead is in nanoseconds. In summary.csv, eligible counts successful fits out of total comparisons. Gain is the percentage reduction for informed selection against the named row on its eligible subset. Pooled rows exclude uniform requests. The blind row uses hindsight across feasible fixed choices. See the review for timing attribution and uncertainty.

## Phase 4.1 reference and performance study

Use the [Phase 4 prerequisites](#phase-4-probability-aware-retrieval) for datasets/p31, datasets/p4-confirm and the pinned Python environment. Retain the archived Phase 4 CSVs for workload and baseline checks. The [plan](PHASE_4_1_PLAN.md), [reference model](REFERENCE_SELECTION.md), [profile](PERFORMANCE_ANALYSIS.md) and [review](../results/PHASE_4_1_REVIEW.md) describe the protocol.

Run from the repository root. Each stage requires a fresh directory. Use the existing p41 directory instead of generating it twice. Use the original dataset preparation commands on a fresh checkout. The optional freeze4 command reconstructs the prior experimental package outside this tree and checks its source hashes. Supply the original dataset paths there before running the historical scripts.

```sh
python3 experiments/freeze4.py /tmp/aleapix-frozen-phase4
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo test --release
cargo fmt --manifest-path experiments/Cargo.toml --check
cargo clippy --manifest-path experiments/Cargo.toml --all-targets --all-features -- -D warnings
cargo test --manifest-path experiments/Cargo.toml
cargo test --manifest-path experiments/Cargo.toml --release
cargo build --locked --release --manifest-path experiments/Cargo.toml
mkdir results/repeat41
python3 experiments/run41.py A results/repeat41/A
python3 experiments/run41.py B results/repeat41/B
python3 experiments/run41.py C results/repeat41/C
python3 experiments/run41.py pilot results/repeat41/pilot
/tmp/aleapix4/bin/python experiments/prepare41.py datasets/p41-assets datasets/p41
python3 experiments/run41.py D results/repeat41/D
python3 experiments/controls41.py results/repeat41/B/controls
MPLBACKEND=Agg /tmp/aleapix4/bin/python experiments/analyze41.py results/repeat41
```

To reanalyze the archived results substitute results/phase4_1 in the last command. A complete STATUS marks a successful worker sweep. Require the analysis to succeed separately. The supplied D and pilot snapshots identify the measured sources, including an absolute runner path on the measurement host. A through C were collected incrementally before the final runner digest feature. The release worker syntax is phase41 panel ROOT GROUP N SIDE MAX SEED NEW_DIRECTORY. MAX is an integer from one to eight. Profiles use pipes for vectors and slashes between index timing rows. Join on group and local id. Choices store integer cost numerators, with a blank id for infeasibility. Frontier pct holds rank. Samples supply the denominators by summing weights. The five original caps and nine Phase 4 workloads are unchanged. Historical sampling vectors are checked against the original CSV. Raw counts vary with stream position.

### Phase 4.1 source ledger

The [manifest](../results/phase4_1/D/manifest.csv) records direct URLs, hashes, transform, frame and seed for new inputs. The [source pins](../experiments/assets41.sha256) reject changed bytes even if a CDN or branch URL moves. Local downloads are excluded from Git. Source order and image transformations are deterministic. New workload seeds start at 41100. Source hashes and pixel hashes were checked against the historical panel. Stress cases reuse confirmation sources and must remain separate from independent evidence.

- Photographs and product images use the [Unsplash license](https://unsplash.com/license).
- Demo screenshots use [egui's MIT option](https://github.com/emilk/egui/blob/0.31.1/LICENSE-MIT).
- UI glyphs use [Twemoji graphics by Twitter and other contributors](https://github.com/twitter/twemoji/blob/v14.0.2/LICENSE-GRAPHICS) under CC BY 4.0. They were composited on white and resized.
- [Kenney Abstract Platformer sprites](https://github.com/godotengine/godot-demo-projects/blob/master/2d/dodge_the_creeps/README.md) are CC0.
- The [Muybridge horse sequence](https://commons.wikimedia.org/wiki/File:Muybridge_race_horse_animated.gif) supplies public-domain sequential photographs. Scaling cycles the available frames. Upscaling icons and frames adds no new source detail.

## Phase 4.2 practical validation

Read the [plan](PHASE_4_2_PLAN.md), [model](ROBUST_OPTIMIZATION.md), [fixtures and external methods](PRACTICAL_USE_CASES.md) and [review](../results/PHASE_4_2_REVIEW.md). Use the Phase 4.1 datasets and the same Python 3.15.2, Pillow 13.0.0, Matplotlib 3.11.2, NumPy 2.5.5 environment. Keep datasets/p31, datasets/p4-confirm, datasets/p41 and all previous results in place. Use Rust 1.99.1 with the experimental Cargo.lock. From the repository root, with the Python virtual environment activated, run the following. Skip preparation on a verified existing datasets/p42. The URL pins prevent silent substitution. The Python runner expects a fresh output directory per stage.

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo test --release
cargo fmt --manifest-path experiments/Cargo.toml --check
cargo clippy --manifest-path experiments/Cargo.toml --all-targets --all-features -- -D warnings
cargo test --manifest-path experiments/Cargo.toml
cargo test --release --manifest-path experiments/Cargo.toml
cargo build --release --locked --manifest-path experiments/Cargo.toml
mkdir results/repeat42
python3 experiments/run42.py pilot results/repeat42/pilot
python3 experiments/run42.py A results/repeat42/A
python3 experiments/run42.py B results/repeat42/B
python3 experiments/run42.py C results/repeat42/C
python3 experiments/prepare42.py datasets/p42-assets datasets/p42
cmp datasets/p42/manifest.csv results/phase4_2/D/manifest.csv
python3 experiments/run42.py small results/repeat42/small
python3 experiments/run42.py D results/repeat42/D
python3 experiments/bases42.py results/repeat42
MPLBACKEND=Agg python3 experiments/analyze42.py results/repeat42
```

For analysis alone use results/phase4_2 in the final command. Each worker sweep has a STATUS marker and measured hashes. The analysis exits with an error on incomplete stages or violated checks. A and B were built incrementally before subsequent CLI additions. The C/D measured code preceded the supplemental bases command. To restore the measured C/D sources, Phase 4.1 or Phase 4 in separate fresh directories, use python3 experiments/measured42.py DEST, python3 experiments/freeze41.py DEST or python3 experiments/freeze4.py DEST respectively. Each checks archived source digests. Toolchain, absolute paths and later experimental commands can change binary hashes.

### Single-bundle example

Run this after preparation with fresh destinations. The second command requires only the release executable and bundle. It prints the logical index and creates a raw RGB8 file. The index can identify one of two logical copies even when both produce identical bytes.

```sh
experiments/target/release/aleapix-experiments phase42 deploy datasets/p42 trio-mixed 3 256 42003 robust 8,1,1 demo42 pack
experiments/target/release/aleapix-experiments phase42 sample demo42/bundle 27 sample42.rgb
```

A and D store counterfactual choices, not independent timings for every cap. B runs two trials per policy and collection in shuffled order. C exercises all A deployments on development data. D runs all methods under uniform and first80 at 5% plus unrestricted external results. External feasibility is then recomputed at all five caps. A blank internal size in budgets.csv means the solver certified feasibility but the selected size was not exported at that allowance. Empty independent entries mean infeasible. B's error records contain placeholder zeros and are excluded from timing aggregates. Raw D timing totals are microseconds per open plus request sequence. The derived measurements divide cumulative request counters by the number of requests and retain open cost per session. RSS is bytes. The encoding measurement includes deployment writes without forced synchronization. Fresh child times exclude process launch. The same file may have just been accessed. Disk cache state is uncontrolled.

## Phase 5 experimental runtime

With the original Phase 4.2 normalized datasets available, run:

```sh
cargo build --release --locked -p aleapix-core --examples
python3 benchmarks/run5.py results/phase5-repeat
python3 benchmarks/rss5.py results/phase5-rss-repeat.csv
```

The first command builds the benchmark. The runner checks each pixel digest, shuffles 110 isolated workers and records two repeats per profile on eleven collections. The historical CSV is copied from Phase 4.2 measurements for first80. The RSS supplement uses isolated Python child resource counters on macOS. The published measurements use the local Apple arm64 host. Exact timing and memory depend on machine load. The golden fixture can be regenerated into a fresh path using cargo run --release -p aleapix-core --example golden -- PATH.

## Phase 5.1 matched benchmark

From the repository root, restore Phase 5 using python3 benchmarks/restore5.py /tmp/aleapix51-baseline. Export ALEAPIX_BASELINE=/tmp/aleapix51-baseline/phase5-benchmark. Build cargo build --release --locked -p aleapix-core --example benchmark51. Run python3 benchmarks/run51.py results/phase51-repeat and python3 benchmarks/summarize51.py results/phase51-repeat. The supplied matched output uses the frozen pre-change release binary. Timing depends on local load. Run cargo-fuzz with a nightly compiler using cargo fuzz run archive -- -max_total_time=30 -max_len=65536 -rss_limit_mb=512. The corpus and original fixtures remain in fuzz/. The fuzz toolchain and native dependencies may require local installation.

The supplementary atomic-path comparison uses cargo build --release --locked -p aleapix-core --example benchmark followed by python3 benchmarks/atomic51.py results/atomic51-repeat.csv. Both workers call Encoder::write_to.
