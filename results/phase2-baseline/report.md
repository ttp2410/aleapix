# Phase 2 baseline experiment

Synthetic RGB8 collections, 8 images each, 256 × 256 pixels, seed `0x416c6561`. Zstandard level 3. Seven measured repetitions after one warm-up for each operation. Original encoding measures packaging pre-existing PNG bytes. Timings are in-memory wall-clock microseconds (µs).

| Collection | Method | Original files (B) | Stored (B) | Ratio | Savings vs independent | Encode median (µs) | Decode all median (µs) | Individual median (µs) | Individual p95 (µs) | Exact images |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| identical | original_png | 1099296 | 1099392 | 1.43 | -102.37% | 70.5 | 2392.4 | 280.6 | 323.6 | 8/8 |
| identical | independent_png | 1099296 | 543256 | 2.90 | 0.00% | 90817.0 | 1857.5 | 232.0 | 244.8 | 8/8 |
| identical | collective_zstd | 1099296 | 92148 | 17.07 | 83.04% | 659.9 | 196.7 | 176.0 | 179.8 | 8/8 |
| identical | reference_delta | 1099296 | 88485 | 17.78 | 83.71% | 663.8 | 256.0 | 155.0 | 192.5 | 8/8 |
| slightly_modified | original_png | 1090852 | 1090948 | 1.44 | -101.77% | 30.8 | 2280.4 | 282.8 | 296.1 | 8/8 |
| slightly_modified | independent_png | 1090852 | 540682 | 2.91 | 0.00% | 90644.4 | 1811.5 | 245.9 | 263.0 | 8/8 |
| slightly_modified | collective_zstd | 1090852 | 93772 | 16.77 | 82.66% | 634.1 | 187.0 | 173.4 | 189.9 | 8/8 |
| slightly_modified | reference_delta | 1090852 | 98832 | 15.91 | 81.72% | 741.2 | 405.8 | 168.9 | 193.4 | 8/8 |
| visually_similar | original_png | 1099534 | 1099630 | 1.43 | -101.88% | 33.9 | 2267.1 | 275.4 | 314.3 | 8/8 |
| visually_similar | independent_png | 1099534 | 544702 | 2.89 | 0.00% | 90646.5 | 1861.0 | 232.0 | 248.0 | 8/8 |
| visually_similar | collective_zstd | 1099534 | 673196 | 2.34 | -23.59% | 5314.2 | 1225.5 | 1204.0 | 1330.7 | 8/8 |
| visually_similar | reference_delta | 1099534 | 1085044 | 1.45 | -99.20% | 5441.9 | 1421.1 | 325.8 | 352.1 | 8/8 |
| unrelated | original_png | 1575576 | 1575672 | 1.00 | 0.01% | 49.0 | 145.5 | 16.1 | 16.7 | 8/8 |
| unrelated | independent_png | 1575576 | 1575792 | 1.00 | 0.00% | 20650.0 | 624.9 | 80.7 | 90.7 | 8/8 |
| unrelated | collective_zstd | 1575576 | 1572949 | 1.00 | 0.18% | 184.4 | 39.7 | 21.6 | 21.9 | 8/8 |
| unrelated | reference_delta | 1575576 | 1573080 | 1.00 | 0.17% | 229.2 | 56.3 | 10.1 | 10.2 | 8/8 |

## Metadata and individual access cost

The reference column is included in stored bytes. Mean retrieval bytes include all metadata and the required compressed payloads, with no cached reference.

| Collection | Method | Metadata (B) | Reference (B) | Savings vs packaged original | Mean retrieval (B) | Max additional references |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| identical | original_png | 96 | 0 | 0.00% | 137508 | 0 |
| identical | independent_png | 96 | 0 | 50.59% | 67991 | 0 |
| identical | collective_zstd | 40 | 0 | 91.62% | 92148 | 0 |
| identical | reference_delta | 96 | 88207 | 91.95% | 88326 | 1 |
| slightly_modified | original_png | 96 | 0 | 0.00% | 136452 | 0 |
| slightly_modified | independent_png | 96 | 0 | 50.44% | 67669 | 0 |
| slightly_modified | collective_zstd | 40 | 0 | 91.40% | 93772 | 0 |
| slightly_modified | reference_delta | 96 | 88207 | 90.94% | 89619 | 1 |
| visually_similar | original_png | 96 | 0 | 0.00% | 137538 | 0 |
| visually_similar | independent_png | 96 | 0 | 50.46% | 68172 | 0 |
| visually_similar | collective_zstd | 40 | 0 | 38.78% | 673196 | 0 |
| visually_similar | reference_delta | 96 | 88207 | 1.33% | 212896 | 1 |
| unrelated | original_png | 96 | 0 | 0.00% | 197043 | 0 |
| unrelated | independent_png | 96 | 0 | -0.01% | 197058 | 0 |
| unrelated | collective_zstd | 40 | 0 | 0.17% | 1572949 | 0 |
| unrelated | reference_delta | 96 | 196623 | 0.16% | 368764 | 1 |

## Storage regressions

Cases larger than packaged originals, or collective/delta cases larger than independent PNG.

- visually_similar / collective_zstd: 38.78% savings vs packaged originals; -23.59% vs independent PNG.

- visually_similar / reference_delta: 1.33% savings vs packaged originals; -99.20% vs independent PNG.

- unrelated / independent_png: -0.01% savings vs packaged originals; 0.00% vs independent PNG.


## Execution and reconstruction failures

None. Every reported collection and individual retrieval matched the original decoded pixels on every trial.

See `summary.csv` for metadata, reference bytes, ratios and timings; `individual.csv` for per-image access costs; `timings.csv` for raw repetitions; and the research protocol in `docs/EXPERIMENTS.md` for conditions and limitations.
