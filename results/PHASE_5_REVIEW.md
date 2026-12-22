# Phase 5 — ALP experimental alpha

## 1. Executive summary

The local Rust workspace implements ALP 0.1 and a functional CLI. Weighted sampling, indexed frame access, metadata checksums, frame checksums and lossless reconstruction worked on the tested inputs. The public alpha has significant encoding regressions compared with the cached historical implementation. Its format and public API remain experimental.

## 2. Architecture

The root aleapix package reexports aleapix-core. The aleapix-format crate contains wire parsing, checksums and resource checks. The CLI depends on core and handles image files, sorting and safe output creation. Experiments retain their own Cargo package, lockfile and readers.

## 3. Format

The versioned 48-byte header, 32-byte entries and 48-byte frame records are defined in [the specification](../docs/FORMAT_SPECIFICATION.md). Payload ranges are contiguous and absolute. Metadata validation checks counts, geometry, references, frame sharing and offsets.

## 4. Public API

Archive owns a seekable reader and exposes metadata, counts, weights, indexed decode, sample_index, decode_random, decode_random_with, decode_with_weights and verify. Encoder accepts validated Image values and writes a new file. Operations return typed Result values. See the [example](../docs/GETTING_STARTED.md).

## 5. CLI

Pack, inspect (including JSON), extract, random with optional seed, unpack and verify execute locally. The integration test packs three PNGs, removes the source directory, opens the archive, decodes, samples and verifies. It detects deliberately corrupted payloads and rejects existing output paths. Unpack creates a new directory and may leave extracted members on failure.

## 6. Representation

RGB8, RGBA8 and grayscale8 preserve exact bytes, dimensions and order, including mixed dimensions. The CLI accepts static PNG and JPEG decoded samples. Unsupported representations, including grayscale-alpha and high bit depth, are rejected. EXIF, ICC, original encoded bytes and animation are outside the contract.

## 7. Profiles

Fast uses singleton Zstandard. Balanced minimizes uniform-access bytes within 5% of the candidate minimum. Compact chooses the minimum. Probability-aware applies embedded weights to selection. Robust rescoring retains the uniform alternative and compares integer retrieval costs followed by size. The 32-state frontier and contiguous width-eight family are bounded. Compression settings reuse PNG High, Zstandard level 3, XOR and exact deduplication. Candidate evaluation is length-only with recompression of winners, without the Phase 4.2 frame cache.

## 8. Probability metadata

Every image entry includes a checked u64 weight. Rejection sampling avoids modulo bias. Zero weights remain individually retrievable. Runtime overrides affect draws without modifying physical layout. The probability table costs eight bytes per logical image as part of the entry.

## 9. Integrity and limits

Metadata and accessed compressed frames are validated by SHA-256. Full verification decodes every logical image. Output length, dimensions and reference depth are checked. Default limits are in the specification. The candidate limit gates raw group scratch and does not measure every allocation. Codec internals, input, output and runtime memory remain outside it. Checksums do not provide authenticated archives.

## 10. Correctness

The workspace tests passed in debug and release, covering profiles, alpha, grayscale, mixed dimensions, zero and overflowing weights, seeded frequencies, malformed metadata with repaired digest, byte corruption, truncation, singleton and 128-image archives, golden fixture, and CLI workflow. Random malformed-input testing exercised 1,024 deterministic buffers. No coverage-guided fuzz campaign was run. Formatting, strict Clippy and Rust documentation builds passed locally.

## 11. Performance

The [raw run](phase5/run/raw.csv) completed 110 isolated workers on eleven frozen Phase 4.2 groups, five policies and two repeats. Each worker verified every index three times, twenty seeded random requests and a full verify. Encoding includes write time. In-memory source bytes are identical to Phase 4.2 normalized inputs. Values are medians over workers (microseconds converted to milliseconds for encoding).

| Profile | Archive B | Metadata B | Encode ms | Open µs | Indexed µs | Random µs | Full verify µs |
|---|---:|---:|---:|---:|---:|---:|---:|
| Fast | 300,161 | 368 | 2.39 | 54.58 | 99.68 | 94.92 | 734.19 |
| Balanced | 101,810 | 368 | 42.94 | 100.77 | 91.02 | 86.64 | 803.75 |
| Compact | 101,810 | 352 | 43.91 | 71.19 | 206.71 | 206.07 | 1,088.83 |
| Probability-aware | 101,810 | 368 | 42.94 | 76.15 | 88.57 | 87.63 | 813.44 |
| Robust | 101,810 | 368 | 43.17 | 67.31 | 103.65 | 89.02 | 792.25 |

Archived Phase 4.2 first80 comparators over those same groups had median size bytes and encode milliseconds of 101,609 / 25.24 robust, 164,756 / 26.56 PNG, 171,143 / 1.36 WebP, 165,012 / 26.75 ZIP, and 299,910 / 1.33 RGB Zstandard. The [joined historical rows](phase5/run/historical.csv) come from the previous run rather than fresh matched processes. Timing comparisons are descriptive. Phase 5 indexed measurements exclude opening; historical one-shot measurements include it. Metadata is larger and the cache-free encoder is slower than the prior robust implementation. Some layout choices differ because the new frame index and weights change the storage objective. 

The [RSS supplement](phase5/peak-rss.csv) measured fifteen workers via macOS child resource counters. Robust peak reached 22.64 MB on burst-exposure and 18.12 MB on scale-128. This includes source images, codec, search and verification. The first time utility attempt was blocked by kern.clockrate access; the empty CSV is a failed measurement, and the child counters provide the successful supplement. Requested payload bytes are exposed in the raw table. Full verify times include both checksums and decoding; checksum-only overhead and physical I/O were not separately isolated. Cache state was uncontrolled.

## 12. Compatibility

The golden ALP 0.1 fixture is committed to the core tests, with a generator example. Unknown version and flags fail. Research archives must be regenerated from preserved fixtures. No permanent compatibility promise is made.

## 13. Known limitations

The representation lacks arbitrary names, color metadata, authenticated integrity and production security testing. The CLI rejects unsupported input modes. The optimizer evaluates each candidate afresh and retains lengths. It lacks the Phase 4.2 bounded payload cache and exact small-instance oracle tests for the new metadata objective. No cross-platform CI run has been observed yet. See [limitations](../docs/LIMITATIONS.md).

## 14. Research preservation

Prior experiments, results, source manifests, historical negative findings and restoration scripts remain present. The new runtime does not establish a novel compression algorithm or general storage advantage.

## 15. Reproduction

Use the commands in [experiment protocol](../docs/EXPERIMENTS.md#phase-5-experimental-runtime). The benchmark used Apple arm64, Rust 1.99.1 and frozen practical image hashes. The source snapshot is in [run hashes](phase5/run/sha256.txt); subsequent changes added tests and package inclusion rules. Cargo package listings were checked for the facade and three crates, and explicit include rules exclude datasets. Project license selection is pending owner authorization, since there was no existing LICENSE. Dependency metadata are in [license inventory](phase5/dependency-licenses.txt). Local install is documented. No crate publication or release was made.

## 16. Readiness for Phase 5.1

The local experimental alpha is usable for the supported pixel contract. A production release should wait for cache reuse, stronger resource and malformed-input testing, more fixture coverage, performance isolation and license selection. Continue engineering with the frozen studies as controls.
