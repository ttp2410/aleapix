# Phase 2.1 baseline refinement

31 measured rounds plus one warm-up, shuffled case and target order (seed `0x416c65615f323031`). All reconstruction checks passed. Timings use in-memory wall-clock microseconds. Savings use Independent Zstandard unless stated otherwise. Original encoding measures packaging source PNGs.

| Collection | Method | Stored bytes | Metadata bytes | Ratio | Savings vs Independent Zstd | Encode median (µs) | Full decode median (µs) | Single decode median (µs) | Single p95 (µs) | Mean retrieval bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| identical | original_png | 1099392 | 96 | 1.431 | -55.78% | 36.0 | 2313.6 | 287.5 | 306.1 | 137508 |
| identical | independent_png | 543256 | 96 | 2.895 | 23.02% | 90839.3 | 1902.3 | 233.7 | 244.4 | 67991 |
| identical | collective_zstd | 92148 | 40 | 17.069 | 86.94% | 745.2 | 198.4 | 175.4 | 183.2 | 92148 |
| identical | reference_delta | 88485 | 96 | 17.775 | 87.46% | 734.7 | 279.1 | 163.8 | 173.3 | 88326 |
| identical | independent_zstd | 705752 | 96 | 2.229 | 0.00% | 4584.9 | 1191.8 | 149.3 | 155.2 | 88303 |
| identical | deduplicated_zstd | 88279 | 72 | 17.817 | 87.49% | 921.7 | 167.2 | 149.1 | 152.7 | 88279 |
| slightly_modified | original_png | 1090948 | 96 | 1.442 | -55.26% | 35.4 | 2309.4 | 286.3 | 297.2 | 136452 |
| slightly_modified | independent_png | 540682 | 96 | 2.909 | 23.05% | 88214.4 | 1945.7 | 235.8 | 247.9 | 67669 |
| slightly_modified | collective_zstd | 93772 | 40 | 16.773 | 86.65% | 778.2 | 201.8 | 181.6 | 187.4 | 93772 |
| slightly_modified | reference_delta | 98832 | 96 | 15.915 | 85.93% | 822.7 | 427.8 | 167.8 | 184.1 | 89619 |
| slightly_modified | independent_zstd | 702646 | 96 | 2.238 | 0.00% | 4643.3 | 1178.9 | 147.8 | 153.2 | 87915 |
| slightly_modified | deduplicated_zstd | 702678 | 128 | 2.238 | -0.00% | 5462.1 | 1198.5 | 148.5 | 156.8 | 87947 |
| visually_similar | original_png | 1099630 | 96 | 1.430 | -55.77% | 37.2 | 2312.5 | 284.8 | 303.5 | 137538 |
| visually_similar | independent_png | 544702 | 96 | 2.888 | 22.84% | 90725.6 | 1946.8 | 236.3 | 247.4 | 68172 |
| visually_similar | collective_zstd | 673196 | 40 | 2.336 | 4.64% | 5423.2 | 1237.4 | 1206.5 | 1272.3 | 673196 |
| visually_similar | reference_delta | 1085044 | 96 | 1.450 | -53.70% | 5590.7 | 1462.3 | 330.2 | 348.1 | 212896 |
| visually_similar | independent_zstd | 705935 | 96 | 2.228 | 0.00% | 4911.5 | 1211.9 | 150.5 | 155.7 | 88326 |
| visually_similar | deduplicated_zstd | 705967 | 128 | 2.228 | -0.00% | 5732.7 | 1216.8 | 150.5 | 161.0 | 88358 |
| unrelated | original_png | 1575672 | 96 | 0.998 | -0.16% | 55.6 | 163.1 | 16.7 | 17.8 | 197043 |
| unrelated | independent_png | 1575792 | 96 | 0.998 | -0.17% | 20652.9 | 677.9 | 82.3 | 93.4 | 197058 |
| unrelated | collective_zstd | 1572949 | 40 | 1.000 | 0.01% | 185.7 | 39.5 | 21.6 | 22.4 | 1572949 |
| unrelated | reference_delta | 1573080 | 96 | 1.000 | 0.00% | 234.1 | 55.9 | 10.3 | 10.5 | 368764 |
| unrelated | independent_zstd | 1573080 | 96 | 1.000 | 0.00% | 214.0 | 20.7 | 3.1 | 3.3 | 196719 |
| unrelated | deduplicated_zstd | 1573112 | 128 | 1.000 | -0.00% | 1034.6 | 40.8 | 3.2 | 3.4 | 196751 |
| photos_unrelated | original_png | 926289 | 96 | 1.698 | 7.76% | 30.8 | 2472.1 | 292.4 | 377.4 | 115870 |
| photos_unrelated | independent_png | 799900 | 96 | 1.966 | 20.35% | 86694.1 | 3029.5 | 371.7 | 513.5 | 100072 |
| photos_unrelated | collective_zstd | 1017616 | 40 | 1.546 | -1.33% | 4191.9 | 1102.5 | 1013.4 | 1073.3 | 1017616 |
| photos_unrelated | reference_delta | 1509489 | 96 | 1.042 | -50.32% | 1959.4 | 291.5 | 112.5 | 147.7 | 335362 |
| photos_unrelated | independent_zstd | 1004213 | 96 | 1.566 | 0.00% | 4537.0 | 1117.0 | 137.8 | 187.8 | 125611 |
| photos_unrelated | deduplicated_zstd | 1004245 | 128 | 1.566 | -0.00% | 5325.8 | 1127.2 | 134.8 | 188.4 | 125643 |
| photo_shifted | original_png | 1008308 | 96 | 1.560 | 24.78% | 33.6 | 2993.7 | 368.4 | 390.6 | 126122 |
| photo_shifted | independent_png | 1004930 | 96 | 1.565 | 25.03% | 42895.8 | 4072.3 | 491.7 | 513.8 | 125700 |
| photo_shifted | collective_zstd | 177062 | 40 | 8.883 | 86.79% | 558.6 | 174.4 | 148.5 | 160.0 | 177062 |
| photo_shifted | reference_delta | 1435571 | 96 | 1.096 | -7.09% | 2515.7 | 536.0 | 113.5 | 232.1 | 326122 |
| photo_shifted | independent_zstd | 1340467 | 96 | 1.173 | 0.00% | 3852.6 | 815.9 | 98.4 | 102.8 | 167642 |
| photo_shifted | deduplicated_zstd | 1340499 | 128 | 1.173 | -0.00% | 4692.8 | 831.7 | 96.2 | 101.1 | 167674 |
| photo_tinted | original_png | 1106012 | 96 | 1.422 | 22.05% | 34.2 | 2193.7 | 272.5 | 287.2 | 138336 |
| photo_tinted | independent_png | 1089436 | 96 | 1.444 | 23.22% | 42976.4 | 3204.6 | 383.6 | 404.0 | 136264 |
| photo_tinted | collective_zstd | 1443428 | 40 | 1.090 | -1.73% | 4575.5 | 1092.1 | 1005.8 | 1059.8 | 1443428 |
| photo_tinted | reference_delta | 838986 | 96 | 1.875 | 40.87% | 6580.3 | 1566.3 | 290.0 | 311.1 | 261930 |
| photo_tinted | independent_zstd | 1418943 | 96 | 1.108 | 0.00% | 4336.8 | 891.8 | 83.9 | 150.4 | 177452 |
| photo_tinted | deduplicated_zstd | 1418975 | 128 | 1.108 | -0.00% | 5200.0 | 911.7 | 84.1 | 151.8 | 177484 |
| screenshots | original_png | 178147 | 96 | 8.829 | -95.62% | 12.6 | 1027.3 | 115.1 | 177.1 | 22352 |
| screenshots | independent_png | 98763 | 96 | 15.926 | -8.45% | 16498.2 | 946.9 | 110.5 | 147.8 | 12429 |
| screenshots | collective_zstd | 87368 | 40 | 18.003 | 4.06% | 885.9 | 358.8 | 284.8 | 324.5 | 87368 |
| screenshots | reference_delta | 246080 | 96 | 6.392 | -170.21% | 1923.9 | 713.6 | 140.0 | 161.0 | 50534 |
| screenshots | independent_zstd | 91069 | 96 | 17.271 | 0.00% | 748.8 | 307.2 | 33.0 | 71.1 | 11468 |
| screenshots | deduplicated_zstd | 91101 | 128 | 17.265 | -0.04% | 1572.8 | 323.7 | 32.7 | 71.8 | 11500 |
| sprites | original_png | 13874 | 96 | 113.368 | -350.45% | 4.2 | 237.6 | 28.3 | 29.7 | 1818 |
| sprites | independent_png | 5802 | 96 | 271.090 | -88.38% | 3861.1 | 233.0 | 27.9 | 28.3 | 809 |
| sprites | collective_zstd | 5565 | 40 | 282.635 | -80.68% | 196.6 | 84.1 | 63.4 | 64.9 | 5565 |
| sprites | reference_delta | 7105 | 96 | 221.374 | -130.68% | 182.7 | 172.7 | 29.9 | 42.6 | 1298 |
| sprites | independent_zstd | 3080 | 96 | 510.670 | 0.00% | 111.6 | 95.4 | 11.5 | 12.1 | 469 |
| sprites | deduplicated_zstd | 1588 | 96 | 990.469 | 48.44% | 534.0 | 62.0 | 11.6 | 11.9 | 469 |
| photo_mixed_duplicates | original_png | 1002219 | 96 | 1.569 | 23.49% | 32.7 | 2672.9 | 346.1 | 387.2 | 125361 |
| photo_mixed_duplicates | independent_png | 974411 | 96 | 1.614 | 25.62% | 59031.5 | 3606.5 | 473.1 | 500.4 | 121885 |
| photo_mixed_duplicates | collective_zstd | 636959 | 40 | 2.469 | 51.38% | 2093.1 | 572.7 | 500.3 | 540.1 | 636959 |
| photo_mixed_duplicates | reference_delta | 1145635 | 96 | 1.373 | 12.55% | 1178.8 | 232.6 | 105.9 | 130.6 | 289880 |
| photo_mixed_duplicates | independent_zstd | 1309990 | 96 | 1.201 | 0.00% | 4178.7 | 941.9 | 98.8 | 152.7 | 163833 |
| photo_mixed_duplicates | deduplicated_zstd | 626056 | 96 | 2.512 | 52.21% | 2614.2 | 523.4 | 101.2 | 151.8 | 163833 |

All negative savings and larger-than-raw representations are retained above and in the CSV. See `source-digests.tsv`, `run-config.txt`, `dataset-manifest.csv`, `assets.tsv`, `individual.csv` and `timings.csv` for provenance and raw measurements.
