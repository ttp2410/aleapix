# Phase 2.1 baseline refinement

31 measured rounds plus one warm-up, shuffled case and target order (seed `0x416c65615f323031`). All reconstruction checks passed. Timings use in-memory wall-clock microseconds. Savings use Independent Zstandard unless stated otherwise. Original encoding measures packaging source PNGs.

| Collection | Method | Stored bytes | Metadata bytes | Ratio | Savings vs Independent Zstd | Encode median (µs) | Full decode median (µs) | Single decode median (µs) | Single p95 (µs) | Mean retrieval bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| identical | original_png | 1099392 | 96 | 1.431 | -55.78% | 34.9 | 2282.5 | 283.0 | 307.7 | 137508 |
| identical | independent_png | 543256 | 96 | 2.895 | 23.02% | 90578.4 | 1890.5 | 229.7 | 250.5 | 67991 |
| identical | collective_zstd | 92148 | 40 | 17.069 | 86.94% | 745.0 | 196.5 | 174.2 | 186.7 | 92148 |
| identical | reference_delta | 88485 | 96 | 17.775 | 87.46% | 725.5 | 261.7 | 160.2 | 183.3 | 88326 |
| identical | independent_zstd | 705752 | 96 | 2.229 | 0.00% | 4549.8 | 1181.4 | 147.6 | 158.3 | 88303 |
| identical | deduplicated_zstd | 88279 | 72 | 17.817 | 87.49% | 903.5 | 162.7 | 148.1 | 154.5 | 88279 |
| slightly_modified | original_png | 1090948 | 96 | 1.442 | -55.26% | 33.7 | 2255.7 | 280.8 | 305.8 | 136452 |
| slightly_modified | independent_png | 540682 | 96 | 2.909 | 23.05% | 87395.0 | 1913.2 | 234.7 | 261.6 | 67669 |
| slightly_modified | collective_zstd | 93772 | 40 | 16.773 | 86.65% | 758.8 | 203.5 | 178.2 | 191.0 | 93772 |
| slightly_modified | reference_delta | 98832 | 96 | 15.915 | 85.93% | 811.9 | 423.2 | 166.0 | 181.2 | 89619 |
| slightly_modified | independent_zstd | 702646 | 96 | 2.238 | 0.00% | 4629.9 | 1174.1 | 146.9 | 158.0 | 87915 |
| slightly_modified | deduplicated_zstd | 702678 | 128 | 2.238 | -0.00% | 5438.5 | 1177.4 | 146.3 | 160.4 | 87947 |
| visually_similar | original_png | 1099630 | 96 | 1.430 | -55.77% | 35.1 | 2284.1 | 282.3 | 309.2 | 137538 |
| visually_similar | independent_png | 544702 | 96 | 2.888 | 22.84% | 90584.9 | 1908.8 | 231.0 | 267.8 | 68172 |
| visually_similar | collective_zstd | 673196 | 40 | 2.336 | 4.64% | 5357.9 | 1233.0 | 1199.5 | 1259.5 | 673196 |
| visually_similar | reference_delta | 1085044 | 96 | 1.450 | -53.70% | 5528.3 | 1448.4 | 326.4 | 347.1 | 212896 |
| visually_similar | independent_zstd | 705935 | 96 | 2.228 | 0.00% | 4890.0 | 1192.5 | 150.1 | 164.1 | 88326 |
| visually_similar | deduplicated_zstd | 705967 | 128 | 2.228 | -0.00% | 5680.0 | 1214.6 | 149.3 | 160.8 | 88358 |
| unrelated | original_png | 1575672 | 96 | 0.998 | -0.16% | 47.4 | 163.2 | 16.7 | 17.7 | 197043 |
| unrelated | independent_png | 1575792 | 96 | 0.998 | -0.17% | 20470.1 | 674.9 | 81.3 | 92.5 | 197058 |
| unrelated | collective_zstd | 1572949 | 40 | 1.000 | 0.01% | 188.0 | 39.7 | 21.5 | 22.5 | 1572949 |
| unrelated | reference_delta | 1573080 | 96 | 1.000 | 0.00% | 230.4 | 56.0 | 10.2 | 12.8 | 368764 |
| unrelated | independent_zstd | 1573080 | 96 | 1.000 | 0.00% | 216.8 | 20.3 | 3.1 | 3.3 | 196719 |
| unrelated | deduplicated_zstd | 1573112 | 128 | 1.000 | -0.00% | 1026.2 | 40.2 | 3.1 | 3.5 | 196751 |
| photos_unrelated | original_png | 926289 | 96 | 1.698 | 7.76% | 30.5 | 2427.1 | 289.7 | 376.0 | 115870 |
| photos_unrelated | independent_png | 799900 | 96 | 1.966 | 20.35% | 86089.2 | 2936.9 | 370.1 | 509.6 | 100072 |
| photos_unrelated | collective_zstd | 1017616 | 40 | 1.546 | -1.33% | 4140.5 | 1091.9 | 994.6 | 1087.8 | 1017616 |
| photos_unrelated | reference_delta | 1509489 | 96 | 1.042 | -50.32% | 1926.9 | 286.0 | 109.9 | 147.8 | 335362 |
| photos_unrelated | independent_zstd | 1004213 | 96 | 1.566 | 0.00% | 4479.3 | 1107.3 | 136.0 | 191.6 | 125611 |
| photos_unrelated | deduplicated_zstd | 1004245 | 128 | 1.566 | -0.00% | 5264.3 | 1118.2 | 135.0 | 190.9 | 125643 |
| photo_shifted | original_png | 1008308 | 96 | 1.560 | 24.78% | 33.6 | 2943.5 | 361.8 | 396.8 | 126122 |
| photo_shifted | independent_png | 1004930 | 96 | 1.565 | 25.03% | 42830.3 | 4022.6 | 489.3 | 542.3 | 125700 |
| photo_shifted | collective_zstd | 177062 | 40 | 8.883 | 86.79% | 559.1 | 170.7 | 144.7 | 171.0 | 177062 |
| photo_shifted | reference_delta | 1435571 | 96 | 1.096 | -7.09% | 2499.2 | 525.1 | 113.4 | 232.6 | 326122 |
| photo_shifted | independent_zstd | 1340467 | 96 | 1.173 | 0.00% | 3824.6 | 799.7 | 96.5 | 106.0 | 167642 |
| photo_shifted | deduplicated_zstd | 1340499 | 128 | 1.173 | -0.00% | 4659.8 | 817.5 | 93.3 | 118.8 | 167674 |
| photo_tinted | original_png | 1106012 | 96 | 1.422 | 22.05% | 33.0 | 2184.2 | 267.0 | 285.0 | 138336 |
| photo_tinted | independent_png | 1089436 | 96 | 1.444 | 23.22% | 42915.8 | 3173.1 | 379.9 | 416.4 | 136264 |
| photo_tinted | collective_zstd | 1443428 | 40 | 1.090 | -1.73% | 4541.0 | 1067.4 | 987.5 | 1133.1 | 1443428 |
| photo_tinted | reference_delta | 838986 | 96 | 1.875 | 40.87% | 6519.9 | 1559.5 | 285.6 | 317.2 | 261930 |
| photo_tinted | independent_zstd | 1418943 | 96 | 1.108 | 0.00% | 4291.0 | 880.8 | 82.6 | 151.8 | 177452 |
| photo_tinted | deduplicated_zstd | 1418975 | 128 | 1.108 | -0.00% | 5161.0 | 890.8 | 83.8 | 151.1 | 177484 |
| screenshots | original_png | 178147 | 96 | 8.829 | -95.62% | 11.6 | 1018.3 | 113.6 | 171.9 | 22352 |
| screenshots | independent_png | 98763 | 96 | 15.926 | -8.45% | 16393.1 | 941.8 | 108.3 | 151.0 | 12429 |
| screenshots | collective_zstd | 87368 | 40 | 18.003 | 4.06% | 878.8 | 358.9 | 282.8 | 330.2 | 87368 |
| screenshots | reference_delta | 246080 | 96 | 6.392 | -170.21% | 1905.8 | 713.1 | 139.5 | 161.2 | 50534 |
| screenshots | independent_zstd | 91069 | 96 | 17.271 | 0.00% | 737.2 | 306.9 | 32.9 | 71.8 | 11468 |
| screenshots | deduplicated_zstd | 91101 | 128 | 17.265 | -0.04% | 1564.9 | 314.0 | 32.5 | 70.5 | 11500 |
| sprites | original_png | 13874 | 96 | 113.368 | -350.45% | 4.2 | 238.3 | 28.3 | 28.9 | 1818 |
| sprites | independent_png | 5802 | 96 | 271.090 | -88.38% | 3809.2 | 237.0 | 27.2 | 29.2 | 809 |
| sprites | collective_zstd | 5565 | 40 | 282.635 | -80.68% | 195.8 | 81.9 | 61.8 | 67.2 | 5565 |
| sprites | reference_delta | 7105 | 96 | 221.374 | -130.68% | 187.1 | 177.4 | 29.7 | 40.2 | 1298 |
| sprites | independent_zstd | 3080 | 96 | 510.670 | 0.00% | 111.0 | 94.5 | 10.8 | 12.0 | 469 |
| sprites | deduplicated_zstd | 1588 | 96 | 990.469 | 48.44% | 526.6 | 61.5 | 11.5 | 11.9 | 469 |
| photo_mixed_duplicates | original_png | 1002219 | 96 | 1.569 | 23.49% | 34.1 | 2639.1 | 345.0 | 381.1 | 125361 |
| photo_mixed_duplicates | independent_png | 974411 | 96 | 1.614 | 25.62% | 58962.0 | 3570.3 | 463.1 | 529.9 | 121885 |
| photo_mixed_duplicates | collective_zstd | 636959 | 40 | 2.469 | 51.38% | 2072.9 | 564.1 | 499.0 | 539.7 | 636959 |
| photo_mixed_duplicates | reference_delta | 1145635 | 96 | 1.373 | 12.55% | 1171.8 | 224.7 | 105.6 | 138.3 | 289880 |
| photo_mixed_duplicates | independent_zstd | 1309990 | 96 | 1.201 | 0.00% | 4181.0 | 929.6 | 97.8 | 147.0 | 163833 |
| photo_mixed_duplicates | deduplicated_zstd | 626056 | 96 | 2.512 | 52.21% | 2609.1 | 521.5 | 100.5 | 152.5 | 163833 |

All negative savings and larger-than-raw representations are retained above and in the CSV. See `source-digests.tsv`, `run-config.txt`, `dataset-manifest.csv`, `assets.tsv`, `individual.csv` and `timings.csv` for provenance and raw measurements.
