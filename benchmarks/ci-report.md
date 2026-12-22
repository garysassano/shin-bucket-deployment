# Benchmark Report: benchmark results

## Scope

- Snapshot date: 2026-12-22
- Run ID: 448771d6-71de-4cca-a29c-f9351839a366
- Sample completeness: complete (n=5 per provider-duration cell)
- Implementations: aws, shin
- Asset profiles: large-few, mixed, tiny-many
- Memory MiB: 1024, 2048
- Max concurrency: 32, 64
- Source window bytes: adaptive
- Phases: cold-create, unchanged-update, changed-update, pruned-update

## ShinBucketDeployment vs AWS BucketDeployment

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes |                    Provider duration |                      Local wall time |                    CDK deploy time |                         Max memory |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -----------------------------------: | -----------------------------------: | ---------------------------------: | ---------------------------------: |
| large-few     | cold-create      |       1024 |              32 |            adaptive |    1.187 s vs 6.979 s (5.88x faster) |  71.405 s vs 77.87 s (1.091x faster) | 52.56 s vs 62.31 s (1.186x faster) |     108 MiB vs 450 MiB (76% lower) |
| large-few     | unchanged-update |       1024 |              32 |            adaptive |  0.187 s vs 9.272 s (49.583x faster) | 37.728 s vs 46.002 s (1.219x faster) |    19.18 s vs 30 s (1.564x faster) |  19 MiB vs 450 MiB (95.778% lower) |
| large-few     | changed-update   |       1024 |              32 |            adaptive |  0.381 s vs 8.838 s (23.197x faster) | 37.632 s vs 46.762 s (1.243x faster) |    19.32 s vs 30 s (1.553x faster) |  25 MiB vs 450 MiB (94.444% lower) |
| large-few     | pruned-update    |       1024 |              32 |            adaptive |  0.397 s vs 8.532 s (21.491x faster) | 36.595 s vs 46.718 s (1.277x faster) |  19.43 s vs 30.2 s (1.554x faster) |  25 MiB vs 420 MiB (94.048% lower) |
| large-few     | cold-create      |       2048 |              64 |            adaptive |    0.98 s vs 3.818 s (3.896x faster) | 69.188 s vs 72.263 s (1.044x faster) | 52.56 s vs 57.06 s (1.086x faster) | 134 MiB vs 450 MiB (70.222% lower) |
| large-few     | unchanged-update |       2048 |              64 |            adaptive |  0.158 s vs 4.907 s (31.057x faster) | 37.321 s vs 40.125 s (1.075x faster) | 19.22 s vs 24.64 s (1.282x faster) |  20 MiB vs 450 MiB (95.556% lower) |
| large-few     | changed-update   |       2048 |              64 |            adaptive |  0.347 s vs 5.008 s (14.432x faster) | 37.726 s vs 40.956 s (1.086x faster) | 19.29 s vs 24.66 s (1.278x faster) |  25 MiB vs 450 MiB (94.444% lower) |
| large-few     | pruned-update    |       2048 |              64 |            adaptive |  0.383 s vs 5.049 s (13.183x faster) | 36.846 s vs 40.971 s (1.112x faster) | 19.42 s vs 24.79 s (1.277x faster) |  25 MiB vs 420 MiB (94.048% lower) |
| mixed         | cold-create      |       1024 |              32 |            adaptive | 0.879 s vs 10.241 s (11.651x faster) | 68.681 s vs 78.212 s (1.139x faster) | 51.59 s vs 62.37 s (1.209x faster) |  71 MiB vs 287 MiB (75.261% lower) |
| mixed         | unchanged-update |       1024 |              32 |            adaptive |  0.209 s vs 9.587 s (45.871x faster) |  35.411 s vs 45.39 s (1.282x faster) | 19.17 s vs 29.87 s (1.558x faster) |  20 MiB vs 285 MiB (92.982% lower) |
| mixed         | changed-update   |       1024 |              32 |            adaptive | 0.336 s vs 10.684 s (31.798x faster) |  36.19 s vs 46.379 s (1.282x faster) | 19.31 s vs 30.03 s (1.555x faster) |  23 MiB vs 284 MiB (91.901% lower) |
| mixed         | pruned-update    |       1024 |              32 |            adaptive |  0.44 s vs 10.235 s (23.261x faster) |   36.619 s vs 47.589 s (1.3x faster) | 19.48 s vs 30.17 s (1.549x faster) |  22 MiB vs 277 MiB (92.058% lower) |
| mixed         | cold-create      |       2048 |              64 |            adaptive |   0.617 s vs 5.495 s (8.906x faster) | 67.696 s vs 71.808 s (1.061x faster) | 51.51 s vs 57.09 s (1.108x faster) |  73 MiB vs 286 MiB (74.476% lower) |
| mixed         | unchanged-update |       2048 |              64 |            adaptive |        0.17 s vs 5.27 s (31x faster) | 35.779 s vs 41.626 s (1.163x faster) | 19.17 s vs 24.52 s (1.279x faster) |  20 MiB vs 286 MiB (93.007% lower) |
| mixed         | changed-update   |       2048 |              64 |            adaptive |  0.298 s vs 5.403 s (18.131x faster) | 36.314 s vs 40.996 s (1.129x faster) | 19.32 s vs 24.67 s (1.277x faster) |  23 MiB vs 287 MiB (91.986% lower) |
| mixed         | pruned-update    |       2048 |              64 |            adaptive |  0.341 s vs 5.619 s (16.478x faster) | 35.796 s vs 40.609 s (1.134x faster) | 19.35 s vs 24.79 s (1.281x faster) |  23 MiB vs 279 MiB (91.756% lower) |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive |  2.385 s vs 27.356 s (11.47x faster) | 72.119 s vs 94.344 s (1.308x faster) | 56.96 s vs 81.82 s (1.436x faster) |  26 MiB vs 225 MiB (88.444% lower) |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | 0.315 s vs 29.219 s (92.759x faster) | 35.059 s vs 63.365 s (1.807x faster) | 19.13 s vs 50.07 s (2.617x faster) |  25 MiB vs 219 MiB (88.584% lower) |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | 0.406 s vs 29.408 s (72.433x faster) | 35.392 s vs 67.809 s (1.916x faster) | 19.28 s vs 50.09 s (2.598x faster) |  23 MiB vs 223 MiB (89.686% lower) |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive |  0.536 s vs 28.04 s (52.313x faster) | 35.996 s vs 62.883 s (1.747x faster) |  19.4 s vs 46.28 s (2.386x faster) |  24 MiB vs 220 MiB (89.091% lower) |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive |  1.34 s vs 14.211 s (10.605x faster) | 68.202 s vs 78.614 s (1.153x faster) | 52.55 s vs 65.99 s (1.256x faster) |  29 MiB vs 229 MiB (87.336% lower) |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive |  0.28 s vs 15.133 s (54.046x faster) | 35.584 s vs 47.751 s (1.342x faster) | 19.17 s vs 34.42 s (1.796x faster) |  23 MiB vs 228 MiB (89.912% lower) |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive |    0.385 s vs 15.5 s (40.26x faster) | 35.702 s vs 51.379 s (1.439x faster) | 19.29 s vs 35.45 s (1.838x faster) |  24 MiB vs 226 MiB (89.381% lower) |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | 0.497 s vs 15.091 s (30.364x faster) | 35.511 s vs 53.021 s (1.493x faster) | 19.42 s vs 35.59 s (1.833x faster) |  25 MiB vs 223 MiB (88.789% lower) |

### large-few cold-create at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              1.187 s |              6.979 s |   +5.792 s |    5.88x |   +487.953% |
| Billed duration   |              1.226 s |               7.31 s |   +6.084 s |   5.962x |   +496.248% |
| Init duration     |              0.038 s |               0.33 s |   +0.292 s |   8.684x |   +768.421% |
| Local wall time   |             71.405 s |              77.87 s |   +6.465 s |   1.091x |     +9.054% |
| CDK deploy time   |              52.56 s |              62.31 s |    +9.75 s |   1.186x |     +18.55% |
| Max memory        |              108 MiB |              450 MiB |   +342 MiB |   4.167x |   +316.667% |

### large-few unchanged-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.187 s |              9.272 s |   +9.085 s |  49.583x |  +4858.289% |
| Billed duration   |              0.226 s |              9.708 s |   +9.482 s |  42.956x |  +4195.575% |
| Init duration     |              0.038 s |              0.446 s |   +0.408 s |  11.737x |  +1073.684% |
| Local wall time   |             37.728 s |             46.002 s |   +8.274 s |   1.219x |    +21.931% |
| CDK deploy time   |              19.18 s |                 30 s |   +10.82 s |   1.564x |    +56.413% |
| Max memory        |               19 MiB |              450 MiB |   +431 MiB |  23.684x |  +2268.421% |

### large-few changed-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.381 s |              8.838 s |   +8.457 s |  23.197x |  +2219.685% |
| Billed duration   |              0.422 s |              9.281 s |   +8.859 s |  21.993x |  +2099.289% |
| Init duration     |               0.04 s |              0.444 s |   +0.404 s |    11.1x |      +1010% |
| Local wall time   |             37.632 s |             46.762 s |    +9.13 s |   1.243x |    +24.261% |
| CDK deploy time   |              19.32 s |                 30 s |   +10.68 s |   1.553x |     +55.28% |
| Max memory        |               25 MiB |              450 MiB |   +425 MiB |      18x |      +1700% |

### large-few pruned-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.397 s |              8.532 s |   +8.135 s |  21.491x |  +2049.118% |
| Billed duration   |              0.439 s |              8.966 s |   +8.527 s |  20.424x |  +1942.369% |
| Init duration     |              0.038 s |              0.433 s |   +0.395 s |  11.395x |  +1039.474% |
| Local wall time   |             36.595 s |             46.718 s |  +10.123 s |   1.277x |    +27.662% |
| CDK deploy time   |              19.43 s |               30.2 s |   +10.77 s |   1.554x |     +55.43% |
| Max memory        |               25 MiB |              420 MiB |   +395 MiB |    16.8x |      +1580% |

### large-few cold-create at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |               0.98 s |              3.818 s |   +2.838 s |   3.896x |   +289.592% |
| Billed duration   |              1.018 s |              4.153 s |   +3.135 s |    4.08x |   +307.957% |
| Init duration     |              0.038 s |              0.336 s |   +0.298 s |   8.842x |   +784.211% |
| Local wall time   |             69.188 s |             72.263 s |   +3.075 s |   1.044x |     +4.444% |
| CDK deploy time   |              52.56 s |              57.06 s |     +4.5 s |   1.086x |     +8.562% |
| Max memory        |              134 MiB |              450 MiB |   +316 MiB |   3.358x |   +235.821% |

### large-few unchanged-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.158 s |              4.907 s |   +4.749 s |  31.057x |  +3005.696% |
| Billed duration   |              0.197 s |              5.332 s |   +5.135 s |  27.066x |  +2606.599% |
| Init duration     |              0.039 s |              0.423 s |   +0.384 s |  10.846x |   +984.615% |
| Local wall time   |             37.321 s |             40.125 s |   +2.804 s |   1.075x |     +7.513% |
| CDK deploy time   |              19.22 s |              24.64 s |    +5.42 s |   1.282x |      +28.2% |
| Max memory        |               20 MiB |              450 MiB |   +430 MiB |    22.5x |      +2150% |

### large-few changed-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.347 s |              5.008 s |   +4.661 s |  14.432x |  +1343.228% |
| Billed duration   |              0.385 s |              5.448 s |   +5.063 s |  14.151x |  +1315.065% |
| Init duration     |              0.039 s |               0.44 s |   +0.401 s |  11.282x |  +1028.205% |
| Local wall time   |             37.726 s |             40.956 s |    +3.23 s |   1.086x |     +8.562% |
| CDK deploy time   |              19.29 s |              24.66 s |    +5.37 s |   1.278x |    +27.838% |
| Max memory        |               25 MiB |              450 MiB |   +425 MiB |      18x |      +1700% |

### large-few pruned-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.383 s |              5.049 s |   +4.666 s |  13.183x |  +1218.277% |
| Billed duration   |              0.423 s |              5.517 s |   +5.094 s |  13.043x |  +1204.255% |
| Init duration     |              0.039 s |              0.468 s |   +0.429 s |      12x |      +1100% |
| Local wall time   |             36.846 s |             40.971 s |   +4.125 s |   1.112x |    +11.195% |
| CDK deploy time   |              19.42 s |              24.79 s |    +5.37 s |   1.277x |    +27.652% |
| Max memory        |               25 MiB |              420 MiB |   +395 MiB |    16.8x |      +1580% |

### mixed cold-create at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.879 s |             10.241 s |   +9.362 s |  11.651x |  +1065.074% |
| Billed duration   |              0.918 s |             10.778 s |    +9.86 s |  11.741x |  +1074.074% |
| Init duration     |              0.038 s |              0.536 s |   +0.498 s |  14.105x |  +1310.526% |
| Local wall time   |             68.681 s |             78.212 s |   +9.531 s |   1.139x |    +13.877% |
| CDK deploy time   |              51.59 s |              62.37 s |   +10.78 s |   1.209x |    +20.896% |
| Max memory        |               71 MiB |              287 MiB |   +216 MiB |   4.042x |   +304.225% |

### mixed unchanged-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.209 s |              9.587 s |   +9.378 s |  45.871x |  +4487.081% |
| Billed duration   |              0.248 s |             10.004 s |   +9.756 s |  40.339x |  +3933.871% |
| Init duration     |              0.038 s |              0.416 s |   +0.378 s |  10.947x |   +994.737% |
| Local wall time   |             35.411 s |              45.39 s |   +9.979 s |   1.282x |    +28.181% |
| CDK deploy time   |              19.17 s |              29.87 s |    +10.7 s |   1.558x |    +55.816% |
| Max memory        |               20 MiB |              285 MiB |   +265 MiB |   14.25x |      +1325% |

### mixed changed-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.336 s |             10.684 s |  +10.348 s |  31.798x |  +3079.762% |
| Billed duration   |              0.377 s |             11.142 s |  +10.765 s |  29.554x |  +2855.438% |
| Init duration     |               0.04 s |              0.458 s |   +0.418 s |   11.45x |      +1045% |
| Local wall time   |              36.19 s |             46.379 s |  +10.189 s |   1.282x |    +28.154% |
| CDK deploy time   |              19.31 s |              30.03 s |   +10.72 s |   1.555x |    +55.515% |
| Max memory        |               23 MiB |              284 MiB |   +261 MiB |  12.348x |  +1134.783% |

### mixed pruned-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |               0.44 s |             10.235 s |   +9.795 s |  23.261x |  +2226.136% |
| Billed duration   |              0.485 s |              10.68 s |  +10.195 s |  22.021x |  +2102.062% |
| Init duration     |              0.045 s |              0.436 s |   +0.391 s |   9.689x |   +868.889% |
| Local wall time   |             36.619 s |             47.589 s |   +10.97 s |     1.3x |    +29.957% |
| CDK deploy time   |              19.48 s |              30.17 s |   +10.69 s |   1.549x |    +54.877% |
| Max memory        |               22 MiB |              277 MiB |   +255 MiB |  12.591x |  +1159.091% |

### mixed cold-create at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.617 s |              5.495 s |   +4.878 s |   8.906x |     +790.6% |
| Billed duration   |              0.656 s |              5.925 s |   +5.269 s |   9.032x |   +803.201% |
| Init duration     |              0.039 s |               0.43 s |   +0.391 s |  11.026x |  +1002.564% |
| Local wall time   |             67.696 s |             71.808 s |   +4.112 s |   1.061x |     +6.074% |
| CDK deploy time   |              51.51 s |              57.09 s |    +5.58 s |   1.108x |    +10.833% |
| Max memory        |               73 MiB |              286 MiB |   +213 MiB |   3.918x |   +291.781% |

### mixed unchanged-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |               0.17 s |               5.27 s |     +5.1 s |      31x |      +3000% |
| Billed duration   |              0.204 s |              5.683 s |   +5.479 s |  27.858x |  +2685.784% |
| Init duration     |              0.038 s |              0.413 s |   +0.375 s |  10.868x |   +986.842% |
| Local wall time   |             35.779 s |             41.626 s |   +5.847 s |   1.163x |    +16.342% |
| CDK deploy time   |              19.17 s |              24.52 s |    +5.35 s |   1.279x |    +27.908% |
| Max memory        |               20 MiB |              286 MiB |   +266 MiB |    14.3x |      +1330% |

### mixed changed-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.298 s |              5.403 s |   +5.105 s |  18.131x |  +1713.087% |
| Billed duration   |              0.332 s |              5.819 s |   +5.487 s |  17.527x |  +1652.711% |
| Init duration     |              0.038 s |              0.415 s |   +0.377 s |  10.921x |   +992.105% |
| Local wall time   |             36.314 s |             40.996 s |   +4.682 s |   1.129x |    +12.893% |
| CDK deploy time   |              19.32 s |              24.67 s |    +5.35 s |   1.277x |    +27.692% |
| Max memory        |               23 MiB |              287 MiB |   +264 MiB |  12.478x |  +1147.826% |

### mixed pruned-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.341 s |              5.619 s |   +5.278 s |  16.478x |  +1547.801% |
| Billed duration   |              0.382 s |              6.143 s |   +5.761 s |  16.081x |  +1508.115% |
| Init duration     |               0.04 s |              0.524 s |   +0.484 s |    13.1x |      +1210% |
| Local wall time   |             35.796 s |             40.609 s |   +4.813 s |   1.134x |    +13.446% |
| CDK deploy time   |              19.35 s |              24.79 s |    +5.44 s |   1.281x |    +28.114% |
| Max memory        |               23 MiB |              279 MiB |   +256 MiB |   12.13x |  +1113.043% |

### tiny-many cold-create at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              2.385 s |             27.356 s |  +24.971 s |   11.47x |  +1047.002% |
| Billed duration   |              2.424 s |              27.78 s |  +25.356 s |   11.46x |   +1046.04% |
| Init duration     |              0.042 s |              0.449 s |   +0.407 s |   10.69x |   +969.048% |
| Local wall time   |             72.119 s |             94.344 s |  +22.225 s |   1.308x |    +30.817% |
| CDK deploy time   |              56.96 s |              81.82 s |   +24.86 s |   1.436x |    +43.645% |
| Max memory        |               26 MiB |              225 MiB |   +199 MiB |   8.654x |   +765.385% |

### tiny-many unchanged-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.315 s |             29.219 s |  +28.904 s |  92.759x |  +9175.873% |
| Billed duration   |              0.353 s |             29.659 s |  +29.306 s |   84.02x |  +8301.983% |
| Init duration     |              0.038 s |               0.44 s |   +0.402 s |  11.579x |  +1057.895% |
| Local wall time   |             35.059 s |             63.365 s |  +28.306 s |   1.807x |    +80.738% |
| CDK deploy time   |              19.13 s |              50.07 s |   +30.94 s |   2.617x |   +161.735% |
| Max memory        |               25 MiB |              219 MiB |   +194 MiB |    8.76x |       +776% |

### tiny-many changed-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.406 s |             29.408 s |  +29.002 s |  72.433x |   +7143.35% |
| Billed duration   |              0.447 s |             29.851 s |  +29.404 s |  66.781x |  +6578.076% |
| Init duration     |              0.039 s |              0.457 s |   +0.418 s |  11.718x |  +1071.795% |
| Local wall time   |             35.392 s |             67.809 s |  +32.417 s |   1.916x |    +91.594% |
| CDK deploy time   |              19.28 s |              50.09 s |   +30.81 s |   2.598x |   +159.803% |
| Max memory        |               23 MiB |              223 MiB |   +200 MiB |   9.696x |   +869.565% |

### tiny-many pruned-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.536 s |              28.04 s |  +27.504 s |  52.313x |  +5131.343% |
| Billed duration   |              0.584 s |             28.485 s |  +27.901 s |  48.776x |  +4777.568% |
| Init duration     |              0.038 s |              0.445 s |   +0.407 s |  11.711x |  +1071.053% |
| Local wall time   |             35.996 s |             62.883 s |  +26.887 s |   1.747x |    +74.694% |
| CDK deploy time   |               19.4 s |              46.28 s |   +26.88 s |   2.386x |   +138.557% |
| Max memory        |               24 MiB |              220 MiB |   +196 MiB |   9.167x |   +816.667% |

### tiny-many cold-create at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |               1.34 s |             14.211 s |  +12.871 s |  10.605x |   +960.522% |
| Billed duration   |              1.383 s |             14.684 s |  +13.301 s |  10.617x |    +961.75% |
| Init duration     |              0.041 s |              0.448 s |   +0.407 s |  10.927x |   +992.683% |
| Local wall time   |             68.202 s |             78.614 s |  +10.412 s |   1.153x |    +15.266% |
| CDK deploy time   |              52.55 s |              65.99 s |   +13.44 s |   1.256x |    +25.576% |
| Max memory        |               29 MiB |              229 MiB |   +200 MiB |   7.897x |   +689.655% |

### tiny-many unchanged-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |               0.28 s |             15.133 s |  +14.853 s |  54.046x |  +5304.643% |
| Billed duration   |              0.321 s |             15.553 s |  +15.232 s |  48.452x |  +4745.171% |
| Init duration     |               0.04 s |              0.419 s |   +0.379 s |  10.475x |     +947.5% |
| Local wall time   |             35.584 s |             47.751 s |  +12.167 s |   1.342x |    +34.192% |
| CDK deploy time   |              19.17 s |              34.42 s |   +15.25 s |   1.796x |    +79.551% |
| Max memory        |               23 MiB |              228 MiB |   +205 MiB |   9.913x |   +891.304% |

### tiny-many changed-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.385 s |               15.5 s |  +15.115 s |   40.26x |  +3925.974% |
| Billed duration   |              0.432 s |             15.951 s |  +15.519 s |  36.924x |  +3592.361% |
| Init duration     |              0.047 s |              0.436 s |   +0.389 s |   9.277x |    +827.66% |
| Local wall time   |             35.702 s |             51.379 s |  +15.677 s |   1.439x |    +43.911% |
| CDK deploy time   |              19.29 s |              35.45 s |   +16.16 s |   1.838x |    +83.774% |
| Max memory        |               24 MiB |              226 MiB |   +202 MiB |   9.417x |   +841.667% |

### tiny-many pruned-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.497 s |             15.091 s |  +14.594 s |  30.364x |  +2936.419% |
| Billed duration   |              0.536 s |             15.525 s |  +14.989 s |  28.965x |  +2796.455% |
| Init duration     |              0.039 s |               0.44 s |   +0.401 s |  11.282x |  +1028.205% |
| Local wall time   |             35.511 s |             53.021 s |   +17.51 s |   1.493x |    +49.309% |
| CDK deploy time   |              19.42 s |              35.59 s |   +16.17 s |   1.833x |    +83.265% |
| Max memory        |               25 MiB |              223 MiB |   +198 MiB |    8.92x |       +792% |

## Metric Tables

### Provider duration

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      6.979 |  6.755 |   8.97 |   2.215 |    6.64 |  10.078 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      9.272 |  9.205 |  9.283 |   0.078 |   8.974 |  10.153 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      8.838 |  8.837 |  9.112 |   0.275 |   6.904 |  10.585 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      8.532 |  8.027 |  8.813 |   0.786 |     6.5 |   8.947 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      1.187 |  1.015 |  1.251 |   0.236 |   1.009 |   1.281 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.187 |  0.181 |  0.188 |   0.007 |   0.179 |   0.188 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.381 |  0.368 |  0.419 |   0.051 |   0.351 |   0.438 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.397 |  0.393 |   0.43 |   0.037 |   0.382 |   0.469 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      3.818 |  3.794 |  5.052 |   1.258 |   3.762 |   5.074 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      4.907 |   3.91 |      5 |    1.09 |   3.843 |   5.121 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      5.008 |   4.96 |  5.856 |   0.896 |   4.869 |    5.91 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      5.049 |  4.758 |  5.742 |   0.984 |   4.648 |   5.801 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |       0.98 |  0.962 |   1.13 |   0.168 |   0.846 |   1.341 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.158 |  0.147 |  0.161 |   0.014 |   0.139 |   0.164 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.347 |  0.325 |  0.371 |   0.046 |   0.307 |   0.494 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.383 |  0.355 |  0.393 |   0.038 |    0.34 |   0.486 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     10.241 |  9.915 | 10.353 |   0.438 |   9.442 |  10.362 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      9.587 |  9.197 | 10.128 |   0.931 |   7.394 |  10.856 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     10.684 | 10.554 | 11.389 |   0.835 |  10.174 |  11.425 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |     10.235 |  9.876 | 10.315 |   0.439 |   9.625 |  10.801 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      0.879 |  0.868 |  0.906 |   0.038 |   0.783 |   0.984 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.209 |  0.195 |   0.22 |   0.025 |   0.192 |   0.222 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.336 |  0.332 |  0.358 |   0.026 |   0.322 |   0.503 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |       0.44 |  0.426 |  0.444 |   0.018 |   0.391 |   0.532 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      5.495 |  4.882 |   5.55 |   0.668 |   4.273 |   6.213 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |       5.27 |  5.161 |  5.333 |   0.172 |   4.378 |   6.305 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      5.403 |  4.462 |  5.529 |   1.067 |   4.197 |   5.583 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      5.619 |  5.545 |  6.074 |   0.529 |   5.517 |   6.097 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.617 |  0.617 |  0.657 |    0.04 |   0.543 |   0.787 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |       0.17 |  0.164 |  0.173 |   0.009 |   0.155 |   0.193 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.298 |  0.297 |   0.31 |   0.013 |   0.285 |    0.35 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.341 |  0.335 |  0.381 |   0.046 |   0.317 |   0.383 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     27.356 |   26.9 | 27.977 |   1.077 |  17.339 |  28.811 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     29.219 | 27.769 | 30.844 |   3.075 |  17.157 |  31.254 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     29.408 | 28.332 | 29.639 |   1.307 |  27.827 |  29.938 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      28.04 |  27.24 | 28.198 |   0.958 |  19.978 |  28.832 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      2.385 |   2.34 |   2.39 |    0.05 |    2.32 |   2.472 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.315 |  0.313 |  0.318 |   0.005 |   0.299 |   0.318 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.406 |    0.4 |  0.413 |   0.013 |   0.384 |   0.477 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.536 |  0.513 |  0.555 |   0.042 |   0.512 |   0.564 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |     14.211 | 13.599 | 14.489 |    0.89 |  11.484 |  15.035 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |     15.133 | 12.019 | 15.239 |    3.22 |  11.641 |  15.517 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |       15.5 | 15.253 | 15.599 |   0.346 |  14.633 |  15.701 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |     15.091 | 14.798 | 15.118 |    0.32 |  14.405 |  16.129 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |       1.34 |  1.306 |  1.367 |   0.061 |   1.219 |   1.376 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |       0.28 |  0.258 |  0.281 |   0.023 |   0.252 |   0.287 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.385 |  0.365 |  0.393 |   0.028 |   0.348 |   0.403 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.497 |  0.486 |  0.543 |   0.057 |   0.447 |   0.563 |

```text
large-few cold-create 1024//adaptive aws         | ####### 6.979 s
large-few unchanged-update 1024//adaptive aws    | ######### 9.272 s
large-few changed-update 1024//adaptive aws      | ######### 8.838 s
large-few pruned-update 1024//adaptive aws       | ######### 8.532 s
large-few cold-create 1024/32/adaptive shin      | # 1.187 s
large-few unchanged-update 1024/32/adaptive shin | # 0.187 s
large-few changed-update 1024/32/adaptive shin   | # 0.381 s
large-few pruned-update 1024/32/adaptive shin    | # 0.397 s
large-few cold-create 2048//adaptive aws         | #### 3.818 s
large-few unchanged-update 2048//adaptive aws    | ##### 4.907 s
large-few changed-update 2048//adaptive aws      | ##### 5.008 s
large-few pruned-update 2048//adaptive aws       | ##### 5.049 s
large-few cold-create 2048/64/adaptive shin      | # 0.98 s
large-few unchanged-update 2048/64/adaptive shin | # 0.158 s
large-few changed-update 2048/64/adaptive shin   | # 0.347 s
large-few pruned-update 2048/64/adaptive shin    | # 0.383 s
mixed cold-create 1024//adaptive aws             | ########## 10.241 s
mixed unchanged-update 1024//adaptive aws        | ########## 9.587 s
mixed changed-update 1024//adaptive aws          | ########### 10.684 s
mixed pruned-update 1024//adaptive aws           | ########## 10.235 s
mixed cold-create 1024/32/adaptive shin          | # 0.879 s
mixed unchanged-update 1024/32/adaptive shin     | # 0.209 s
mixed changed-update 1024/32/adaptive shin       | # 0.336 s
mixed pruned-update 1024/32/adaptive shin        | # 0.44 s
mixed cold-create 2048//adaptive aws             | ###### 5.495 s
mixed unchanged-update 2048//adaptive aws        | ##### 5.27 s
mixed changed-update 2048//adaptive aws          | ###### 5.403 s
mixed pruned-update 2048//adaptive aws           | ###### 5.619 s
mixed cold-create 2048/64/adaptive shin          | # 0.617 s
mixed unchanged-update 2048/64/adaptive shin     | # 0.17 s
mixed changed-update 2048/64/adaptive shin       | # 0.298 s
mixed pruned-update 2048/64/adaptive shin        | # 0.341 s
tiny-many cold-create 1024//adaptive aws         | ############################ 27.356 s
tiny-many unchanged-update 1024//adaptive aws    | ############################## 29.219 s
tiny-many changed-update 1024//adaptive aws      | ############################## 29.408 s
tiny-many pruned-update 1024//adaptive aws       | ############################# 28.04 s
tiny-many cold-create 1024/32/adaptive shin      | ## 2.385 s
tiny-many unchanged-update 1024/32/adaptive shin | # 0.315 s
tiny-many changed-update 1024/32/adaptive shin   | # 0.406 s
tiny-many pruned-update 1024/32/adaptive shin    | # 0.536 s
tiny-many cold-create 2048//adaptive aws         | ############## 14.211 s
tiny-many unchanged-update 2048//adaptive aws    | ############### 15.133 s
tiny-many changed-update 2048//adaptive aws      | ################ 15.5 s
tiny-many pruned-update 2048//adaptive aws       | ############### 15.091 s
tiny-many cold-create 2048/64/adaptive shin      | # 1.34 s
tiny-many unchanged-update 2048/64/adaptive shin | # 0.28 s
tiny-many changed-update 2048/64/adaptive shin   | # 0.385 s
tiny-many pruned-update 2048/64/adaptive shin    | # 0.497 s
```

### Billed duration

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |       7.31 |  7.062 |  9.397 |   2.335 |   6.939 |  10.636 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      9.708 |  9.662 |  9.728 |   0.066 |    9.42 |  10.744 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      9.281 |  9.277 |  9.571 |   0.294 |   7.225 |  11.177 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      8.966 |  8.433 |  9.272 |   0.839 |   6.812 |   9.418 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      1.226 |  1.048 |  1.289 |   0.241 |   1.042 |   1.321 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.226 |  0.217 |  0.226 |   0.009 |   0.216 |   0.228 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.422 |  0.408 |   0.47 |   0.062 |   0.387 |   0.475 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.439 |  0.424 |  0.466 |   0.042 |    0.42 |   0.516 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      4.153 |  4.131 |  5.489 |   1.358 |   4.079 |   5.524 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      5.332 |  4.249 |  5.423 |   1.174 |   4.174 |   5.551 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      5.448 |  5.377 |   6.41 |   1.033 |   5.289 |   6.462 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      5.517 |  5.196 |   6.31 |   1.114 |   5.072 |   6.387 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      1.018 |  1.001 |  1.169 |   0.168 |   0.878 |   1.391 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.197 |  0.187 |  0.203 |   0.016 |   0.178 |   0.203 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.385 |  0.364 |   0.42 |   0.056 |   0.345 |   0.534 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.423 |  0.395 |  0.433 |   0.038 |   0.378 |   0.526 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     10.778 | 10.388 | 10.927 |   0.539 |   9.826 |  10.943 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     10.004 |  9.581 |  10.57 |   0.989 |   7.702 |   11.44 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     11.142 | 10.994 | 11.966 |   0.972 |  10.609 |  12.164 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      10.68 |  10.31 | 10.751 |   0.441 |  10.046 |  11.386 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      0.918 |  0.907 |  0.938 |   0.031 |   0.815 |   1.027 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.248 |   0.24 |  0.257 |   0.017 |   0.225 |   0.269 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.377 |  0.372 |  0.407 |   0.035 |    0.36 |   0.536 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.485 |  0.469 |  0.492 |   0.023 |   0.435 |   0.578 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      5.925 |  5.273 |  6.015 |   0.742 |   4.608 |   6.784 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      5.683 |  5.562 |  5.752 |    0.19 |   4.707 |   6.875 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      5.819 |  4.781 |  6.007 |   1.226 |   4.505 |   6.029 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      6.143 |   6.02 |   6.64 |    0.62 |   5.956 |   6.677 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.656 |  0.652 |  0.696 |   0.044 |   0.576 |   0.836 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.204 |  0.198 |  0.212 |   0.014 |   0.194 |   0.241 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.332 |  0.329 |  0.359 |    0.03 |   0.323 |   0.393 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.382 |  0.367 |  0.428 |   0.061 |    0.35 |   0.434 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      27.78 | 27.349 | 28.446 |   1.097 |  17.661 |  29.384 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     29.659 | 28.171 | 31.443 |   3.272 |  17.444 |  31.875 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     29.851 | 28.757 | 30.349 |   1.592 |  28.526 |  30.395 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |     28.485 | 27.763 | 28.638 |   0.875 |   20.29 |  29.341 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      2.424 |  2.383 |   2.44 |   0.057 |   2.364 |   2.513 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.353 |   0.35 |  0.357 |   0.007 |   0.338 |   0.362 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.447 |   0.44 |   0.45 |    0.01 |   0.423 |   0.514 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.584 |  0.552 |  0.594 |   0.042 |   0.551 |   0.602 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |     14.684 | 13.994 | 14.938 |   0.944 |  11.799 |  15.485 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |     15.553 |  12.36 | 15.693 |   3.333 |  11.966 |  15.959 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |     15.951 | 15.697 | 16.035 |   0.338 |   15.02 |  16.137 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |     15.525 | 15.238 | 15.566 |   0.328 |  14.806 |  16.676 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      1.383 |  1.348 |  1.416 |   0.068 |   1.251 |   1.418 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.321 |  0.297 |  0.328 |   0.031 |   0.295 |   0.328 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.432 |  0.397 |  0.443 |   0.046 |   0.387 |   0.452 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.536 |  0.519 |  0.589 |    0.07 |   0.486 |   0.594 |

```text
large-few cold-create 1024//adaptive aws         | ####### 7.31 s
large-few unchanged-update 1024//adaptive aws    | ########## 9.708 s
large-few changed-update 1024//adaptive aws      | ######### 9.281 s
large-few pruned-update 1024//adaptive aws       | ######### 8.966 s
large-few cold-create 1024/32/adaptive shin      | # 1.226 s
large-few unchanged-update 1024/32/adaptive shin | # 0.226 s
large-few changed-update 1024/32/adaptive shin   | # 0.422 s
large-few pruned-update 1024/32/adaptive shin    | # 0.439 s
large-few cold-create 2048//adaptive aws         | #### 4.153 s
large-few unchanged-update 2048//adaptive aws    | ##### 5.332 s
large-few changed-update 2048//adaptive aws      | ##### 5.448 s
large-few pruned-update 2048//adaptive aws       | ###### 5.517 s
large-few cold-create 2048/64/adaptive shin      | # 1.018 s
large-few unchanged-update 2048/64/adaptive shin | # 0.197 s
large-few changed-update 2048/64/adaptive shin   | # 0.385 s
large-few pruned-update 2048/64/adaptive shin    | # 0.423 s
mixed cold-create 1024//adaptive aws             | ########### 10.778 s
mixed unchanged-update 1024//adaptive aws        | ########## 10.004 s
mixed changed-update 1024//adaptive aws          | ########### 11.142 s
mixed pruned-update 1024//adaptive aws           | ########### 10.68 s
mixed cold-create 1024/32/adaptive shin          | # 0.918 s
mixed unchanged-update 1024/32/adaptive shin     | # 0.248 s
mixed changed-update 1024/32/adaptive shin       | # 0.377 s
mixed pruned-update 1024/32/adaptive shin        | # 0.485 s
mixed cold-create 2048//adaptive aws             | ###### 5.925 s
mixed unchanged-update 2048//adaptive aws        | ###### 5.683 s
mixed changed-update 2048//adaptive aws          | ###### 5.819 s
mixed pruned-update 2048//adaptive aws           | ###### 6.143 s
mixed cold-create 2048/64/adaptive shin          | # 0.656 s
mixed unchanged-update 2048/64/adaptive shin     | # 0.204 s
mixed changed-update 2048/64/adaptive shin       | # 0.332 s
mixed pruned-update 2048/64/adaptive shin        | # 0.382 s
tiny-many cold-create 1024//adaptive aws         | ############################ 27.78 s
tiny-many unchanged-update 1024//adaptive aws    | ############################## 29.659 s
tiny-many changed-update 1024//adaptive aws      | ############################## 29.851 s
tiny-many pruned-update 1024//adaptive aws       | ############################# 28.485 s
tiny-many cold-create 1024/32/adaptive shin      | ## 2.424 s
tiny-many unchanged-update 1024/32/adaptive shin | # 0.353 s
tiny-many changed-update 1024/32/adaptive shin   | # 0.447 s
tiny-many pruned-update 1024/32/adaptive shin    | # 0.584 s
tiny-many cold-create 2048//adaptive aws         | ############### 14.684 s
tiny-many unchanged-update 2048//adaptive aws    | ################ 15.553 s
tiny-many changed-update 2048//adaptive aws      | ################ 15.951 s
tiny-many pruned-update 2048//adaptive aws       | ################ 15.525 s
tiny-many cold-create 2048/64/adaptive shin      | # 1.383 s
tiny-many unchanged-update 2048/64/adaptive shin | # 0.321 s
tiny-many changed-update 2048/64/adaptive shin   | # 0.432 s
tiny-many pruned-update 2048/64/adaptive shin    | # 0.536 s
```

### Init duration

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |       0.33 |  0.307 |  0.427 |    0.12 |   0.299 |   0.558 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      0.446 |  0.444 |  0.456 |   0.012 |   0.435 |   0.591 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      0.444 |  0.439 |  0.458 |   0.019 |    0.32 |   0.591 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      0.433 |  0.406 |  0.459 |   0.053 |   0.311 |   0.471 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.033 |  0.038 |   0.005 |   0.032 |   0.039 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.038 |  0.038 |       0 |   0.035 |    0.04 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |       0.04 |  0.036 |   0.04 |   0.004 |   0.031 |   0.056 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.036 |  0.041 |   0.005 |   0.031 |   0.046 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      0.336 |  0.335 |  0.436 |   0.101 |   0.317 |    0.45 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      0.423 |  0.339 |  0.425 |   0.086 |   0.331 |    0.43 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |       0.44 |   0.42 |  0.552 |   0.132 |   0.417 |   0.554 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      0.468 |  0.438 |  0.567 |   0.129 |   0.424 |   0.585 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.038 |  0.037 |  0.039 |   0.002 |   0.032 |   0.049 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.039 |  0.039 |       0 |   0.038 |   0.042 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.038 |   0.04 |   0.002 |   0.037 |   0.048 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.039 |   0.04 |   0.001 |   0.038 |    0.04 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      0.536 |  0.472 |  0.573 |   0.101 |   0.383 |    0.58 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      0.416 |  0.383 |  0.442 |   0.059 |   0.308 |   0.583 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      0.458 |  0.439 |  0.577 |   0.138 |   0.434 |   0.738 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      0.436 |  0.434 |  0.445 |   0.011 |   0.421 |   0.585 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.032 |  0.039 |   0.007 |   0.031 |   0.043 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.037 |  0.045 |   0.008 |   0.032 |   0.046 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |       0.04 |  0.038 |   0.04 |   0.002 |   0.032 |   0.048 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.045 |  0.044 |  0.045 |   0.001 |   0.042 |   0.047 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |       0.43 |   0.39 |  0.465 |   0.075 |   0.335 |   0.571 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      0.413 |    0.4 |  0.419 |   0.019 |   0.328 |   0.569 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      0.415 |  0.318 |  0.424 |   0.106 |   0.307 |     0.5 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      0.524 |  0.475 |  0.565 |    0.09 |   0.439 |   0.579 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.034 |  0.039 |   0.005 |   0.032 |   0.048 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.038 |  0.034 |  0.039 |   0.005 |   0.034 |   0.048 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.038 |  0.034 |  0.043 |   0.009 |    0.03 |   0.048 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |       0.04 |  0.033 |  0.047 |   0.014 |   0.032 |    0.05 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      0.449 |  0.423 |  0.469 |   0.046 |   0.322 |   0.573 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |       0.44 |  0.402 |  0.598 |   0.196 |   0.286 |    0.62 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      0.457 |  0.442 |  0.699 |   0.257 |   0.425 |    0.71 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      0.445 |  0.439 |  0.508 |   0.069 |   0.312 |   0.522 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      0.042 |  0.041 |  0.044 |   0.003 |   0.039 |   0.049 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.037 |  0.039 |   0.002 |   0.037 |   0.044 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.039 |  0.037 |  0.039 |   0.002 |   0.037 |   0.041 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.038 |  0.039 |   0.001 |   0.038 |   0.047 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      0.448 |  0.394 |   0.45 |   0.056 |   0.315 |   0.472 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      0.419 |  0.341 |  0.441 |     0.1 |   0.324 |   0.453 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      0.436 |  0.436 |  0.444 |   0.008 |   0.387 |   0.451 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |       0.44 |  0.434 |  0.447 |   0.013 |     0.4 |   0.546 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.041 |  0.041 |  0.042 |   0.001 |   0.032 |   0.048 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |       0.04 |   0.04 |  0.042 |   0.002 |   0.038 |   0.047 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.047 |  0.038 |  0.049 |   0.011 |   0.032 |   0.049 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.033 |  0.039 |   0.006 |   0.031 |   0.046 |

```text
large-few cold-create 1024//adaptive aws         | ################## 0.33 s
large-few unchanged-update 1024//adaptive aws    | ######################### 0.446 s
large-few changed-update 1024//adaptive aws      | ######################### 0.444 s
large-few pruned-update 1024//adaptive aws       | ######################## 0.433 s
large-few cold-create 1024/32/adaptive shin      | ## 0.038 s
large-few unchanged-update 1024/32/adaptive shin | ## 0.038 s
large-few changed-update 1024/32/adaptive shin   | ## 0.04 s
large-few pruned-update 1024/32/adaptive shin    | ## 0.038 s
large-few cold-create 2048//adaptive aws         | ################### 0.336 s
large-few unchanged-update 2048//adaptive aws    | ######################## 0.423 s
large-few changed-update 2048//adaptive aws      | ######################### 0.44 s
large-few pruned-update 2048//adaptive aws       | ########################## 0.468 s
large-few cold-create 2048/64/adaptive shin      | ## 0.038 s
large-few unchanged-update 2048/64/adaptive shin | ## 0.039 s
large-few changed-update 2048/64/adaptive shin   | ## 0.039 s
large-few pruned-update 2048/64/adaptive shin    | ## 0.039 s
mixed cold-create 1024//adaptive aws             | ############################## 0.536 s
mixed unchanged-update 1024//adaptive aws        | ####################### 0.416 s
mixed changed-update 1024//adaptive aws          | ########################## 0.458 s
mixed pruned-update 1024//adaptive aws           | ######################## 0.436 s
mixed cold-create 1024/32/adaptive shin          | ## 0.038 s
mixed unchanged-update 1024/32/adaptive shin     | ## 0.038 s
mixed changed-update 1024/32/adaptive shin       | ## 0.04 s
mixed pruned-update 1024/32/adaptive shin        | ### 0.045 s
mixed cold-create 2048//adaptive aws             | ######################## 0.43 s
mixed unchanged-update 2048//adaptive aws        | ####################### 0.413 s
mixed changed-update 2048//adaptive aws          | ####################### 0.415 s
mixed pruned-update 2048//adaptive aws           | ############################# 0.524 s
mixed cold-create 2048/64/adaptive shin          | ## 0.039 s
mixed unchanged-update 2048/64/adaptive shin     | ## 0.038 s
mixed changed-update 2048/64/adaptive shin       | ## 0.038 s
mixed pruned-update 2048/64/adaptive shin        | ## 0.04 s
tiny-many cold-create 1024//adaptive aws         | ######################### 0.449 s
tiny-many unchanged-update 1024//adaptive aws    | ######################### 0.44 s
tiny-many changed-update 1024//adaptive aws      | ########################## 0.457 s
tiny-many pruned-update 1024//adaptive aws       | ######################### 0.445 s
tiny-many cold-create 1024/32/adaptive shin      | ## 0.042 s
tiny-many unchanged-update 1024/32/adaptive shin | ## 0.038 s
tiny-many changed-update 1024/32/adaptive shin   | ## 0.039 s
tiny-many pruned-update 1024/32/adaptive shin    | ## 0.038 s
tiny-many cold-create 2048//adaptive aws         | ######################### 0.448 s
tiny-many unchanged-update 2048//adaptive aws    | ####################### 0.419 s
tiny-many changed-update 2048//adaptive aws      | ######################## 0.436 s
tiny-many pruned-update 2048//adaptive aws       | ######################### 0.44 s
tiny-many cold-create 2048/64/adaptive shin      | ## 0.041 s
tiny-many unchanged-update 2048/64/adaptive shin | ## 0.04 s
tiny-many changed-update 2048/64/adaptive shin   | ### 0.047 s
tiny-many pruned-update 2048/64/adaptive shin    | ## 0.039 s
```

### Local wall time

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      77.87 | 77.101 | 78.344 |   1.243 |  76.196 |  78.813 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     46.002 | 45.657 | 46.845 |   1.188 |  42.204 |  47.089 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     46.762 | 42.783 | 48.656 |   5.873 |  40.867 |  60.671 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |     46.718 | 42.532 | 47.034 |   4.502 |  41.051 |  47.534 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |     71.405 | 68.196 | 75.404 |   7.208 |  67.475 |  76.086 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |     37.728 | 37.234 |  38.42 |   1.186 |  36.046 |   41.66 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |     37.632 | 37.036 | 37.683 |   0.647 |  36.716 |  37.957 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |     36.595 | 36.272 | 37.687 |   1.415 |  32.867 |  37.718 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |     72.263 | 72.211 | 72.795 |   0.584 |  67.847 |  73.066 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |     40.125 |  40.12 | 40.703 |   0.583 |  36.865 |  41.656 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |     40.956 | 40.952 | 41.472 |    0.52 |  36.925 |  41.778 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |     40.971 | 40.742 | 41.653 |   0.911 |  37.048 |  41.834 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |     69.188 |  68.07 | 69.405 |   1.335 |  67.737 |  75.551 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |     37.321 |  36.26 | 37.632 |   1.372 |  33.119 |  39.558 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |     37.726 | 36.931 | 39.578 |   2.647 |  32.835 |  40.583 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |     36.846 | 36.393 |  37.49 |   1.097 |  32.892 |  37.582 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     78.212 | 77.459 | 79.225 |   1.766 |  77.433 |  80.614 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      45.39 | 42.053 | 45.406 |   3.353 |  42.003 |  47.189 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     46.379 | 45.863 | 47.472 |   1.609 |  45.635 |  47.694 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |     47.589 | 45.986 | 61.724 |  15.738 |  42.308 |  73.664 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |     68.681 | 67.523 | 73.253 |    5.73 |  63.979 |  75.184 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |     35.411 | 35.224 | 36.434 |    1.21 |  32.273 |  36.781 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      36.19 | 35.554 | 36.516 |   0.962 |   32.28 |  37.035 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |     36.619 | 35.692 | 37.209 |   1.517 |  35.666 |  37.755 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |     71.808 | 71.806 | 73.432 |   1.626 |  67.836 |  77.894 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |     41.626 | 40.211 | 43.419 |   3.208 |  40.086 |  44.116 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |     40.996 | 40.688 | 41.677 |   0.989 |  40.673 |  42.514 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |     40.609 | 40.577 | 41.282 |   0.705 |  37.071 |  41.898 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |     67.696 | 66.488 | 68.263 |   1.775 |  63.129 |  71.943 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |     35.779 | 35.552 | 38.292 |    2.74 |  32.247 |  38.313 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |     36.314 | 35.807 | 37.403 |   1.596 |   35.42 |  37.546 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |     35.796 | 35.527 | 36.431 |   0.904 |  32.275 |  37.477 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     94.344 | 93.121 |  99.51 |   6.389 |  87.846 | 100.612 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     63.365 | 61.744 | 67.006 |   5.262 |  53.157 |  69.175 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     67.809 | 66.595 |  69.23 |   2.635 |  62.293 |  73.353 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |     62.883 | 62.848 | 64.396 |   1.548 |   53.04 |  68.286 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |     72.119 | 71.697 |  72.94 |   1.243 |  68.464 |  73.661 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |     35.059 | 34.886 | 36.217 |   1.331 |  32.196 |  36.484 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |     35.392 | 35.117 | 35.923 |   0.806 |  32.559 |  36.754 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |     35.996 | 35.215 | 37.774 |   2.559 |  35.151 |  37.839 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |     78.614 | 77.602 | 82.666 |   5.064 |  77.049 |  84.111 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |     47.751 | 47.175 | 50.873 |   3.698 |  45.646 |  51.464 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |     51.379 | 51.181 | 52.015 |   0.834 |  47.951 |  52.855 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |     53.021 | 51.897 | 53.214 |   1.317 |  51.326 |  56.825 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |     68.202 | 66.904 | 68.379 |   1.475 |  66.331 |  71.875 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |     35.584 | 35.291 | 35.607 |   0.316 |  32.098 |  36.467 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |     35.702 | 35.334 |  36.31 |   0.976 |  32.082 |  36.839 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |     35.511 | 35.463 | 36.426 |   0.963 |  32.115 |  36.965 |

```text
large-few cold-create 1024//adaptive aws         | ######################### 77.87 s
large-few unchanged-update 1024//adaptive aws    | ############### 46.002 s
large-few changed-update 1024//adaptive aws      | ############### 46.762 s
large-few pruned-update 1024//adaptive aws       | ############### 46.718 s
large-few cold-create 1024/32/adaptive shin      | ####################### 71.405 s
large-few unchanged-update 1024/32/adaptive shin | ############ 37.728 s
large-few changed-update 1024/32/adaptive shin   | ############ 37.632 s
large-few pruned-update 1024/32/adaptive shin    | ############ 36.595 s
large-few cold-create 2048//adaptive aws         | ####################### 72.263 s
large-few unchanged-update 2048//adaptive aws    | ############# 40.125 s
large-few changed-update 2048//adaptive aws      | ############# 40.956 s
large-few pruned-update 2048//adaptive aws       | ############# 40.971 s
large-few cold-create 2048/64/adaptive shin      | ###################### 69.188 s
large-few unchanged-update 2048/64/adaptive shin | ############ 37.321 s
large-few changed-update 2048/64/adaptive shin   | ############ 37.726 s
large-few pruned-update 2048/64/adaptive shin    | ############ 36.846 s
mixed cold-create 1024//adaptive aws             | ######################### 78.212 s
mixed unchanged-update 1024//adaptive aws        | ############## 45.39 s
mixed changed-update 1024//adaptive aws          | ############### 46.379 s
mixed pruned-update 1024//adaptive aws           | ############### 47.589 s
mixed cold-create 1024/32/adaptive shin          | ###################### 68.681 s
mixed unchanged-update 1024/32/adaptive shin     | ########### 35.411 s
mixed changed-update 1024/32/adaptive shin       | ############ 36.19 s
mixed pruned-update 1024/32/adaptive shin        | ############ 36.619 s
mixed cold-create 2048//adaptive aws             | ####################### 71.808 s
mixed unchanged-update 2048//adaptive aws        | ############# 41.626 s
mixed changed-update 2048//adaptive aws          | ############# 40.996 s
mixed pruned-update 2048//adaptive aws           | ############# 40.609 s
mixed cold-create 2048/64/adaptive shin          | ###################### 67.696 s
mixed unchanged-update 2048/64/adaptive shin     | ########### 35.779 s
mixed changed-update 2048/64/adaptive shin       | ############ 36.314 s
mixed pruned-update 2048/64/adaptive shin        | ########### 35.796 s
tiny-many cold-create 1024//adaptive aws         | ############################## 94.344 s
tiny-many unchanged-update 1024//adaptive aws    | #################### 63.365 s
tiny-many changed-update 1024//adaptive aws      | ###################### 67.809 s
tiny-many pruned-update 1024//adaptive aws       | #################### 62.883 s
tiny-many cold-create 1024/32/adaptive shin      | ####################### 72.119 s
tiny-many unchanged-update 1024/32/adaptive shin | ########### 35.059 s
tiny-many changed-update 1024/32/adaptive shin   | ########### 35.392 s
tiny-many pruned-update 1024/32/adaptive shin    | ########### 35.996 s
tiny-many cold-create 2048//adaptive aws         | ######################### 78.614 s
tiny-many unchanged-update 2048//adaptive aws    | ############### 47.751 s
tiny-many changed-update 2048//adaptive aws      | ################ 51.379 s
tiny-many pruned-update 2048//adaptive aws       | ################# 53.021 s
tiny-many cold-create 2048/64/adaptive shin      | ###################### 68.202 s
tiny-many unchanged-update 2048/64/adaptive shin | ########### 35.584 s
tiny-many changed-update 2048/64/adaptive shin   | ########### 35.702 s
tiny-many pruned-update 2048/64/adaptive shin    | ########### 35.511 s
```

### CDK deploy time

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      62.31 |  60.86 |  62.39 |    1.53 |   58.07 |   62.54 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |         30 |  29.98 |  30.07 |    0.09 |   28.91 |   30.78 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |         30 |  28.88 |  30.09 |    1.21 |   24.42 |   30.81 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |       30.2 |  28.96 |  30.23 |    1.27 |    24.7 |   30.97 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      52.56 |  51.49 |  55.56 |    4.07 |   51.43 |   56.92 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      19.18 |  19.18 |  19.23 |    0.05 |   18.35 |   19.85 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      19.32 |  19.24 |  19.48 |    0.24 |   18.33 |   19.99 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      19.43 |  19.31 |  19.52 |    0.21 |   18.45 |   20.11 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      57.06 |  56.95 |  57.08 |    0.13 |   55.41 |      58 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      24.64 |  24.59 |  24.67 |    0.08 |   23.57 |   25.27 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      24.66 |  24.62 |  24.67 |    0.05 |    23.6 |   25.29 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      24.79 |  24.64 |  24.82 |    0.18 |    23.7 |   25.42 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      52.56 |  51.46 |   55.5 |    4.04 |   51.43 |   56.88 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      19.22 |  19.14 |  19.26 |    0.12 |   18.32 |    19.8 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      19.29 |  19.24 |  19.42 |    0.18 |   18.34 |   19.96 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      19.42 |  19.31 |  19.42 |    0.11 |   18.53 |   20.14 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      62.37 |  62.34 |  63.48 |    1.14 |   62.33 |   65.97 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      29.87 |  28.85 |  29.97 |    1.12 |   24.57 |   30.79 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      30.03 |  29.88 |  30.05 |    0.17 |   28.91 |    30.8 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      30.17 |     30 |  30.27 |    0.27 |      29 |   30.92 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      51.59 |  51.53 |  56.96 |    5.43 |   50.33 |   58.05 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      19.17 |  19.12 |  19.27 |    0.15 |   18.25 |   19.83 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      19.31 |   19.3 |   19.6 |     0.3 |   18.39 |   19.96 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      19.48 |  19.44 |  19.49 |    0.05 |   18.47 |   20.15 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      57.09 |  57.02 |  57.98 |    0.96 |   55.34 |   62.32 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      24.52 |  24.52 |  24.61 |    0.09 |   23.61 |   25.28 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      24.67 |  24.66 |  24.69 |    0.03 |    23.6 |   25.26 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      24.79 |  24.78 |  24.86 |    0.08 |   23.69 |   25.42 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      51.51 |  51.46 |   52.6 |    1.14 |   50.13 |   56.85 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      19.17 |  19.14 |  19.21 |    0.07 |   18.31 |   20.86 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      19.32 |  19.16 |  19.32 |    0.16 |   18.34 |   19.95 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      19.35 |  19.33 |  19.48 |    0.15 |   18.48 |   20.11 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      81.82 |  78.37 |  83.96 |    5.59 |   73.02 |   85.35 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      50.07 |   46.2 |  51.47 |    5.27 |   36.17 |    51.5 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      50.09 |  46.45 |  51.65 |     5.2 |   46.12 |   52.62 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      46.28 |  46.18 |  46.34 |    0.16 |   39.67 |   47.42 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      56.96 |  56.85 |  56.98 |    0.13 |   55.57 |   58.03 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      19.13 |  19.11 |  19.27 |    0.16 |   18.27 |   19.85 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      19.28 |  19.13 |  19.33 |     0.2 |   18.41 |   20.01 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |       19.4 |  19.31 |  19.44 |    0.13 |   18.45 |   20.11 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      65.99 |  62.38 |  67.74 |    5.36 |   62.29 |   68.99 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      34.42 |  30.73 |  35.34 |    4.61 |   29.98 |   35.37 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      35.45 |  35.31 |  35.52 |    0.21 |   34.42 |   36.25 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      35.59 |  35.56 |   36.5 |    0.94 |   35.54 |   39.74 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      52.55 |  51.56 |  55.59 |    4.03 |   51.45 |   56.88 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      19.17 |  19.16 |  19.22 |    0.06 |   18.27 |   19.85 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      19.29 |  19.29 |  19.46 |    0.17 |   18.37 |   20.01 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      19.42 |  19.38 |  19.57 |    0.19 |   18.47 |   20.15 |

```text
large-few cold-create 1024//adaptive aws         | ####################### 62.31 s
large-few unchanged-update 1024//adaptive aws    | ########### 30 s
large-few changed-update 1024//adaptive aws      | ########### 30 s
large-few pruned-update 1024//adaptive aws       | ########### 30.2 s
large-few cold-create 1024/32/adaptive shin      | ################### 52.56 s
large-few unchanged-update 1024/32/adaptive shin | ####### 19.18 s
large-few changed-update 1024/32/adaptive shin   | ####### 19.32 s
large-few pruned-update 1024/32/adaptive shin    | ####### 19.43 s
large-few cold-create 2048//adaptive aws         | ##################### 57.06 s
large-few unchanged-update 2048//adaptive aws    | ######### 24.64 s
large-few changed-update 2048//adaptive aws      | ######### 24.66 s
large-few pruned-update 2048//adaptive aws       | ######### 24.79 s
large-few cold-create 2048/64/adaptive shin      | ################### 52.56 s
large-few unchanged-update 2048/64/adaptive shin | ####### 19.22 s
large-few changed-update 2048/64/adaptive shin   | ####### 19.29 s
large-few pruned-update 2048/64/adaptive shin    | ####### 19.42 s
mixed cold-create 1024//adaptive aws             | ####################### 62.37 s
mixed unchanged-update 1024//adaptive aws        | ########### 29.87 s
mixed changed-update 1024//adaptive aws          | ########### 30.03 s
mixed pruned-update 1024//adaptive aws           | ########### 30.17 s
mixed cold-create 1024/32/adaptive shin          | ################### 51.59 s
mixed unchanged-update 1024/32/adaptive shin     | ####### 19.17 s
mixed changed-update 1024/32/adaptive shin       | ####### 19.31 s
mixed pruned-update 1024/32/adaptive shin        | ####### 19.48 s
mixed cold-create 2048//adaptive aws             | ##################### 57.09 s
mixed unchanged-update 2048//adaptive aws        | ######### 24.52 s
mixed changed-update 2048//adaptive aws          | ######### 24.67 s
mixed pruned-update 2048//adaptive aws           | ######### 24.79 s
mixed cold-create 2048/64/adaptive shin          | ################### 51.51 s
mixed unchanged-update 2048/64/adaptive shin     | ####### 19.17 s
mixed changed-update 2048/64/adaptive shin       | ####### 19.32 s
mixed pruned-update 2048/64/adaptive shin        | ####### 19.35 s
tiny-many cold-create 1024//adaptive aws         | ############################## 81.82 s
tiny-many unchanged-update 1024//adaptive aws    | ################## 50.07 s
tiny-many changed-update 1024//adaptive aws      | ################## 50.09 s
tiny-many pruned-update 1024//adaptive aws       | ################# 46.28 s
tiny-many cold-create 1024/32/adaptive shin      | ##################### 56.96 s
tiny-many unchanged-update 1024/32/adaptive shin | ####### 19.13 s
tiny-many changed-update 1024/32/adaptive shin   | ####### 19.28 s
tiny-many pruned-update 1024/32/adaptive shin    | ####### 19.4 s
tiny-many cold-create 2048//adaptive aws         | ######################## 65.99 s
tiny-many unchanged-update 2048//adaptive aws    | ############# 34.42 s
tiny-many changed-update 2048//adaptive aws      | ############# 35.45 s
tiny-many pruned-update 2048//adaptive aws       | ############# 35.59 s
tiny-many cold-create 2048/64/adaptive shin      | ################### 52.55 s
tiny-many unchanged-update 2048/64/adaptive shin | ####### 19.17 s
tiny-many changed-update 2048/64/adaptive shin   | ####### 19.29 s
tiny-many pruned-update 2048/64/adaptive shin    | ####### 19.42 s
```

### Max memory

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (MiB) | Q1 (MiB) | Q3 (MiB) | IQR (MiB) | min (MiB) | max (MiB) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | -----------: | -------: | -------: | --------: | --------: | --------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |          450 |      450 |      450 |         0 |       449 |       452 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |          450 |      450 |      450 |         0 |       449 |       450 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |          450 |      450 |      450 |         0 |       449 |       452 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |          420 |      419 |      420 |         1 |       419 |       422 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |          108 |       99 |      112 |        13 |        98 |       117 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |           19 |       19 |       20 |         1 |        19 |        21 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |           25 |       25 |       28 |         3 |        23 |        28 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |           25 |       25 |       26 |         1 |        25 |        28 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |          450 |      450 |      450 |         0 |       448 |       450 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |          450 |      450 |      450 |         0 |       450 |       452 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |          450 |      450 |      450 |         0 |       449 |       450 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |          420 |      420 |      420 |         0 |       419 |       422 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |          134 |      127 |      140 |        13 |       126 |       155 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |           20 |       20 |       20 |         0 |        19 |        20 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |           25 |       24 |       25 |         1 |        23 |        28 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |           25 |       24 |       25 |         1 |        24 |        26 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |          287 |      286 |      288 |         2 |       286 |       288 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |          285 |      285 |      285 |         0 |       285 |       286 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |          284 |      284 |      285 |         1 |       284 |       286 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |          277 |      277 |      278 |         1 |       277 |       278 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |           71 |       69 |       75 |         6 |        68 |        76 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |           20 |       20 |       20 |         0 |        19 |        22 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |           23 |       21 |       23 |         2 |        21 |        23 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |           22 |       21 |       24 |         3 |        21 |        24 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |          286 |      286 |      287 |         1 |       284 |       287 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |          286 |      286 |      286 |         0 |       286 |       287 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |          287 |      285 |      288 |         3 |       285 |       288 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |          279 |      279 |      279 |         0 |       278 |       281 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |           73 |       71 |       74 |         3 |        68 |        75 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |           20 |       20 |       22 |         2 |        20 |        22 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |           23 |       22 |       23 |         1 |        22 |        24 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |           23 |       23 |       23 |         0 |        23 |        25 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |          225 |      224 |      227 |         3 |       224 |       229 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |          219 |      218 |      221 |         3 |       214 |       226 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |          223 |      220 |      226 |         6 |       218 |       226 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |          220 |      216 |      221 |         5 |       216 |       222 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |           26 |       26 |       29 |         3 |        26 |        29 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |           25 |       23 |       25 |         2 |        23 |        25 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |           23 |       23 |       23 |         0 |        23 |        23 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |           24 |       24 |       26 |         2 |        24 |        26 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |          229 |      228 |      230 |         2 |       227 |       230 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |          228 |      228 |      230 |         2 |       225 |       230 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |          226 |      225 |      226 |         1 |       225 |       227 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |          223 |      223 |      223 |         0 |       222 |       224 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |           29 |       29 |       29 |         0 |        28 |        31 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |           23 |       23 |       23 |         0 |        23 |        26 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |           24 |       24 |       24 |         0 |        23 |        25 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |           25 |       25 |       27 |         2 |        25 |        27 |

```text
large-few cold-create 1024//adaptive aws         | ############################## 450 MiB
large-few unchanged-update 1024//adaptive aws    | ############################## 450 MiB
large-few changed-update 1024//adaptive aws      | ############################## 450 MiB
large-few pruned-update 1024//adaptive aws       | ############################ 420 MiB
large-few cold-create 1024/32/adaptive shin      | ####### 108 MiB
large-few unchanged-update 1024/32/adaptive shin | # 19 MiB
large-few changed-update 1024/32/adaptive shin   | ## 25 MiB
large-few pruned-update 1024/32/adaptive shin    | ## 25 MiB
large-few cold-create 2048//adaptive aws         | ############################## 450 MiB
large-few unchanged-update 2048//adaptive aws    | ############################## 450 MiB
large-few changed-update 2048//adaptive aws      | ############################## 450 MiB
large-few pruned-update 2048//adaptive aws       | ############################ 420 MiB
large-few cold-create 2048/64/adaptive shin      | ######### 134 MiB
large-few unchanged-update 2048/64/adaptive shin | # 20 MiB
large-few changed-update 2048/64/adaptive shin   | ## 25 MiB
large-few pruned-update 2048/64/adaptive shin    | ## 25 MiB
mixed cold-create 1024//adaptive aws             | ################### 287 MiB
mixed unchanged-update 1024//adaptive aws        | ################### 285 MiB
mixed changed-update 1024//adaptive aws          | ################### 284 MiB
mixed pruned-update 1024//adaptive aws           | ################## 277 MiB
mixed cold-create 1024/32/adaptive shin          | ##### 71 MiB
mixed unchanged-update 1024/32/adaptive shin     | # 20 MiB
mixed changed-update 1024/32/adaptive shin       | ## 23 MiB
mixed pruned-update 1024/32/adaptive shin        | # 22 MiB
mixed cold-create 2048//adaptive aws             | ################### 286 MiB
mixed unchanged-update 2048//adaptive aws        | ################### 286 MiB
mixed changed-update 2048//adaptive aws          | ################### 287 MiB
mixed pruned-update 2048//adaptive aws           | ################### 279 MiB
mixed cold-create 2048/64/adaptive shin          | ##### 73 MiB
mixed unchanged-update 2048/64/adaptive shin     | # 20 MiB
mixed changed-update 2048/64/adaptive shin       | ## 23 MiB
mixed pruned-update 2048/64/adaptive shin        | ## 23 MiB
tiny-many cold-create 1024//adaptive aws         | ############### 225 MiB
tiny-many unchanged-update 1024//adaptive aws    | ############### 219 MiB
tiny-many changed-update 1024//adaptive aws      | ############### 223 MiB
tiny-many pruned-update 1024//adaptive aws       | ############### 220 MiB
tiny-many cold-create 1024/32/adaptive shin      | ## 26 MiB
tiny-many unchanged-update 1024/32/adaptive shin | ## 25 MiB
tiny-many changed-update 1024/32/adaptive shin   | ## 23 MiB
tiny-many pruned-update 1024/32/adaptive shin    | ## 24 MiB
tiny-many cold-create 2048//adaptive aws         | ############### 229 MiB
tiny-many unchanged-update 2048//adaptive aws    | ############### 228 MiB
tiny-many changed-update 2048//adaptive aws      | ############### 226 MiB
tiny-many pruned-update 2048//adaptive aws       | ############### 223 MiB
tiny-many cold-create 2048/64/adaptive shin      | ## 29 MiB
tiny-many unchanged-update 2048/64/adaptive shin | ## 23 MiB
tiny-many changed-update 2048/64/adaptive shin   | ## 24 MiB
tiny-many pruned-update 2048/64/adaptive shin    | ## 25 MiB
```
