# Benchmark Report: benchmark results

## Scope

- Snapshot date: 2026-12-29
- Run ID: 536213a4-268e-4414-ae0d-f7443155e357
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
| large-few     | cold-create      |       1024 |              32 |            adaptive |    1.293 s vs 7.138 s (5.52x faster) | 66.373 s vs 71.154 s (1.072x faster) |  52.9 s vs 58.28 s (1.102x faster) | 103 MiB vs 286 MiB (63.986% lower) |
| large-few     | unchanged-update |       1024 |              32 |            adaptive |  0.185 s vs 7.107 s (38.416x faster) | 29.069 s vs 37.277 s (1.282x faster) | 16.76 s vs 26.97 s (1.609x faster) |  20 MiB vs 286 MiB (93.007% lower) |
| large-few     | changed-update   |       1024 |              32 |            adaptive |  0.408 s vs 7.178 s (17.593x faster) | 35.543 s vs 39.915 s (1.123x faster) |  16.71 s vs 22.4 s (1.341x faster) |   24 MiB vs 262 MiB (90.84% lower) |
| large-few     | pruned-update    |       1024 |              32 |            adaptive |  0.425 s vs 6.624 s (15.586x faster) | 34.557 s vs 39.334 s (1.138x faster) | 16.85 s vs 22.06 s (1.309x faster) |  25 MiB vs 253 MiB (90.119% lower) |
| large-few     | cold-create      |       2048 |              64 |            adaptive |   0.996 s vs 3.648 s (3.663x faster) |  65.654 s vs 64.13 s (1.024x slower) | 53.14 s vs 53.05 s (1.002x slower) |     138 MiB vs 276 MiB (50% lower) |
| large-few     | unchanged-update |       2048 |              64 |            adaptive |   0.155 s vs 3.517 s (22.69x faster) |  30.266 s vs 32.94 s (1.088x faster) | 16.68 s vs 22.04 s (1.321x faster) |  20 MiB vs 285 MiB (92.982% lower) |
| large-few     | changed-update   |       2048 |              64 |            adaptive |   0.344 s vs 3.777 s (10.98x faster) | 35.501 s vs 38.617 s (1.088x faster) | 16.78 s vs 22.05 s (1.314x faster) |   26 MiB vs 282 MiB (90.78% lower) |
| large-few     | pruned-update    |       2048 |              64 |            adaptive |   0.397 s vs 3.361 s (8.466x faster) |   34.41 s vs 38.533 s (1.12x faster) |  16.86 s vs 22.08 s (1.31x faster) |    24 MiB vs 250 MiB (90.4% lower) |
| mixed         | cold-create      |       1024 |              32 |            adaptive |    0.86 s vs 5.936 s (6.902x faster) | 65.361 s vs 70.462 s (1.078x faster) |  52.9 s vs 58.01 s (1.097x faster) |  67 MiB vs 202 MiB (66.832% lower) |
| mixed         | unchanged-update |       1024 |              32 |            adaptive |   0.19 s vs 4.668 s (24.568x faster) | 28.487 s vs 35.518 s (1.247x faster) | 16.72 s vs 22.39 s (1.339x faster) |  22 MiB vs 203 MiB (89.163% lower) |
| mixed         | changed-update   |       1024 |              32 |            adaptive |   0.334 s vs 6.19 s (18.533x faster) | 33.462 s vs 37.759 s (1.128x faster) | 16.73 s vs 22.01 s (1.316x faster) |  21 MiB vs 205 MiB (89.756% lower) |
| mixed         | pruned-update    |       1024 |              32 |            adaptive |  0.419 s vs 6.393 s (15.258x faster) | 33.473 s vs 37.982 s (1.135x faster) |  16.86 s vs 22.09 s (1.31x faster) |   23 MiB vs 203 MiB (88.67% lower) |
| mixed         | cold-create      |       2048 |              64 |            adaptive |   0.646 s vs 2.841 s (4.398x faster) | 64.225 s vs 65.394 s (1.018x faster) | 52.89 s vs 52.86 s (1.001x slower) |  72 MiB vs 208 MiB (65.385% lower) |
| mixed         | unchanged-update |       2048 |              64 |            adaptive |  0.165 s vs 1.989 s (12.055x faster) | 30.862 s vs 29.282 s (1.054x slower) | 16.73 s vs 17.33 s (1.036x faster) |  20 MiB vs 217 MiB (90.783% lower) |
| mixed         | changed-update   |       2048 |              64 |            adaptive |   0.284 s vs 2.645 s (9.313x faster) | 33.514 s vs 34.498 s (1.029x faster) |   16.7 s vs 17.3 s (1.036x faster) |  22 MiB vs 216 MiB (89.815% lower) |
| mixed         | pruned-update    |       2048 |              64 |            adaptive |   0.351 s vs 3.367 s (9.593x faster) |  32.83 s vs 38.255 s (1.165x faster) |  16.82 s vs 22.04 s (1.31x faster) |   23 MiB vs 205 MiB (88.78% lower) |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive |  2.438 s vs 14.322 s (5.874x faster) | 64.193 s vs 78.256 s (1.219x faster) | 53.17 s vs 68.18 s (1.282x faster) |   26 MiB vs 207 MiB (87.44% lower) |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | 0.304 s vs 14.236 s (46.829x faster) | 28.126 s vs 44.539 s (1.584x faster) | 16.76 s vs 32.25 s (1.924x faster) |  25 MiB vs 209 MiB (88.038% lower) |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive |  0.412 s vs 13.217 s (32.08x faster) | 32.656 s vs 47.841 s (1.465x faster) |  16.74 s vs 31.97 s (1.91x faster) |  23 MiB vs 212 MiB (89.151% lower) |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive |  0.572 s vs 13.42 s (23.462x faster) |  33.01 s vs 50.787 s (1.539x faster) | 16.84 s vs 32.26 s (1.916x faster) |  24 MiB vs 204 MiB (88.235% lower) |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive |   1.345 s vs 7.275 s (5.409x faster) | 63.648 s vs 68.997 s (1.084x faster) | 53.12 s vs 58.01 s (1.092x faster) |  28 MiB vs 265 MiB (89.434% lower) |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive |  0.258 s vs 7.467 s (28.942x faster) | 27.948 s vs 37.392 s (1.338x faster) | 16.75 s vs 22.34 s (1.334x faster) |  23 MiB vs 272 MiB (91.544% lower) |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive |  0.374 s vs 6.812 s (18.214x faster) |   33.915 s vs 38.68 s (1.14x faster) |  16.74 s vs 22.4 s (1.338x faster) |  24 MiB vs 266 MiB (90.977% lower) |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive |  0.467 s vs 7.803 s (16.709x faster) | 33.474 s vs 39.481 s (1.179x faster) |  16.84 s vs 22.39 s (1.33x faster) |  25 MiB vs 263 MiB (90.494% lower) |

### large-few cold-create at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              1.293 s |              7.138 s |   +5.845 s |    5.52x |   +452.049% |
| Billed duration   |               1.33 s |               7.46 s |    +6.13 s |   5.609x |   +460.902% |
| Init duration     |              0.038 s |              0.322 s |   +0.284 s |   8.474x |   +747.368% |
| Local wall time   |             66.373 s |             71.154 s |   +4.781 s |   1.072x |     +7.203% |
| CDK deploy time   |               52.9 s |              58.28 s |    +5.38 s |   1.102x |     +10.17% |
| Max memory        |              103 MiB |              286 MiB |   +183 MiB |   2.777x |    +177.67% |

### large-few unchanged-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.185 s |              7.107 s |   +6.922 s |  38.416x |  +3741.622% |
| Billed duration   |              0.221 s |              7.437 s |   +7.216 s |  33.652x |  +3265.158% |
| Init duration     |              0.039 s |              0.329 s |    +0.29 s |   8.436x |    +743.59% |
| Local wall time   |             29.069 s |             37.277 s |   +8.208 s |   1.282x |    +28.236% |
| CDK deploy time   |              16.76 s |              26.97 s |   +10.21 s |   1.609x |    +60.919% |
| Max memory        |               20 MiB |              286 MiB |   +266 MiB |    14.3x |      +1330% |

### large-few changed-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.408 s |              7.178 s |    +6.77 s |  17.593x |  +1659.314% |
| Billed duration   |              0.447 s |              7.519 s |   +7.072 s |  16.821x |  +1582.103% |
| Init duration     |              0.037 s |              0.319 s |   +0.282 s |   8.622x |   +762.162% |
| Local wall time   |             35.543 s |             39.915 s |   +4.372 s |   1.123x |    +12.301% |
| CDK deploy time   |              16.71 s |               22.4 s |    +5.69 s |   1.341x |    +34.051% |
| Max memory        |               24 MiB |              262 MiB |   +238 MiB |  10.917x |   +991.667% |

### large-few pruned-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.425 s |              6.624 s |   +6.199 s |  15.586x |  +1458.588% |
| Billed duration   |              0.467 s |              6.929 s |   +6.462 s |  14.837x |  +1383.726% |
| Init duration     |              0.037 s |              0.307 s |    +0.27 s |   8.297x |    +729.73% |
| Local wall time   |             34.557 s |             39.334 s |   +4.777 s |   1.138x |    +13.824% |
| CDK deploy time   |              16.85 s |              22.06 s |    +5.21 s |   1.309x |     +30.92% |
| Max memory        |               25 MiB |              253 MiB |   +228 MiB |   10.12x |       +912% |

### large-few cold-create at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.996 s |              3.648 s |   +2.652 s |   3.663x |   +266.265% |
| Billed duration   |              1.035 s |              3.993 s |   +2.958 s |   3.858x |   +285.797% |
| Init duration     |              0.039 s |                0.3 s |   +0.261 s |   7.692x |   +669.231% |
| Local wall time   |             65.654 s |              64.13 s |   -1.524 s |   0.977x |     -2.321% |
| CDK deploy time   |              53.14 s |              53.05 s |    -0.09 s |   0.998x |     -0.169% |
| Max memory        |              138 MiB |              276 MiB |   +138 MiB |       2x |       +100% |

### large-few unchanged-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.155 s |              3.517 s |   +3.362 s |   22.69x |  +2169.032% |
| Billed duration   |              0.195 s |              3.823 s |   +3.628 s |  19.605x |  +1860.513% |
| Init duration     |              0.039 s |              0.305 s |   +0.266 s |   7.821x |   +682.051% |
| Local wall time   |             30.266 s |              32.94 s |   +2.674 s |   1.088x |     +8.835% |
| CDK deploy time   |              16.68 s |              22.04 s |    +5.36 s |   1.321x |    +32.134% |
| Max memory        |               20 MiB |              285 MiB |   +265 MiB |   14.25x |      +1325% |

### large-few changed-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.344 s |              3.777 s |   +3.433 s |   10.98x |   +997.965% |
| Billed duration   |              0.376 s |                4.1 s |   +3.724 s |  10.904x |   +990.426% |
| Init duration     |               0.04 s |              0.319 s |   +0.279 s |   7.975x |     +697.5% |
| Local wall time   |             35.501 s |             38.617 s |   +3.116 s |   1.088x |     +8.777% |
| CDK deploy time   |              16.78 s |              22.05 s |    +5.27 s |   1.314x |    +31.406% |
| Max memory        |               26 MiB |              282 MiB |   +256 MiB |  10.846x |   +984.615% |

### large-few pruned-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.397 s |              3.361 s |   +2.964 s |   8.466x |   +746.599% |
| Billed duration   |              0.444 s |              3.684 s |    +3.24 s |   8.297x |    +729.73% |
| Init duration     |              0.046 s |              0.312 s |   +0.266 s |   6.783x |   +578.261% |
| Local wall time   |              34.41 s |             38.533 s |   +4.123 s |    1.12x |    +11.982% |
| CDK deploy time   |              16.86 s |              22.08 s |    +5.22 s |    1.31x |    +30.961% |
| Max memory        |               24 MiB |              250 MiB |   +226 MiB |  10.417x |   +941.667% |

### mixed cold-create at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |               0.86 s |              5.936 s |   +5.076 s |   6.902x |   +590.233% |
| Billed duration   |              0.903 s |              6.265 s |   +5.362 s |   6.938x |   +593.798% |
| Init duration     |               0.04 s |              0.314 s |   +0.274 s |    7.85x |       +685% |
| Local wall time   |             65.361 s |             70.462 s |   +5.101 s |   1.078x |     +7.804% |
| CDK deploy time   |               52.9 s |              58.01 s |    +5.11 s |   1.097x |      +9.66% |
| Max memory        |               67 MiB |              202 MiB |   +135 MiB |   3.015x |   +201.493% |

### mixed unchanged-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |               0.19 s |              4.668 s |   +4.478 s |  24.568x |  +2356.842% |
| Billed duration   |              0.228 s |              4.901 s |   +4.673 s |  21.496x |  +2049.561% |
| Init duration     |              0.038 s |              0.232 s |   +0.194 s |   6.105x |   +510.526% |
| Local wall time   |             28.487 s |             35.518 s |   +7.031 s |   1.247x |    +24.681% |
| CDK deploy time   |              16.72 s |              22.39 s |    +5.67 s |   1.339x |    +33.911% |
| Max memory        |               22 MiB |              203 MiB |   +181 MiB |   9.227x |   +822.727% |

### mixed changed-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.334 s |               6.19 s |   +5.856 s |  18.533x |  +1753.293% |
| Billed duration   |              0.375 s |              6.505 s |    +6.13 s |  17.347x |  +1634.667% |
| Init duration     |              0.038 s |              0.318 s |    +0.28 s |   8.368x |   +736.842% |
| Local wall time   |             33.462 s |             37.759 s |   +4.297 s |   1.128x |    +12.841% |
| CDK deploy time   |              16.73 s |              22.01 s |    +5.28 s |   1.316x |     +31.56% |
| Max memory        |               21 MiB |              205 MiB |   +184 MiB |   9.762x |    +876.19% |

### mixed pruned-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.419 s |              6.393 s |   +5.974 s |  15.258x |  +1425.776% |
| Billed duration   |              0.468 s |              6.705 s |   +6.237 s |  14.327x |  +1332.692% |
| Init duration     |              0.041 s |              0.311 s |    +0.27 s |   7.585x |   +658.537% |
| Local wall time   |             33.473 s |             37.982 s |   +4.509 s |   1.135x |    +13.471% |
| CDK deploy time   |              16.86 s |              22.09 s |    +5.23 s |    1.31x |     +31.02% |
| Max memory        |               23 MiB |              203 MiB |   +180 MiB |   8.826x |   +782.609% |

### mixed cold-create at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.646 s |              2.841 s |   +2.195 s |   4.398x |   +339.783% |
| Billed duration   |              0.685 s |              3.148 s |   +2.463 s |   4.596x |   +359.562% |
| Init duration     |              0.039 s |              0.316 s |   +0.277 s |   8.103x |   +710.256% |
| Local wall time   |             64.225 s |             65.394 s |   +1.169 s |   1.018x |      +1.82% |
| CDK deploy time   |              52.89 s |              52.86 s |    -0.03 s |   0.999x |     -0.057% |
| Max memory        |               72 MiB |              208 MiB |   +136 MiB |   2.889x |   +188.889% |

### mixed unchanged-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.165 s |              1.989 s |   +1.824 s |  12.055x |  +1105.455% |
| Billed duration   |              0.204 s |              2.209 s |   +2.005 s |  10.828x |   +982.843% |
| Init duration     |              0.041 s |              0.231 s |    +0.19 s |   5.634x |   +463.415% |
| Local wall time   |             30.862 s |             29.282 s |    -1.58 s |   0.949x |      -5.12% |
| CDK deploy time   |              16.73 s |              17.33 s |     +0.6 s |   1.036x |     +3.586% |
| Max memory        |               20 MiB |              217 MiB |   +197 MiB |   10.85x |       +985% |

### mixed changed-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.284 s |              2.645 s |   +2.361 s |   9.313x |   +831.338% |
| Billed duration   |              0.325 s |              2.931 s |   +2.606 s |   9.018x |   +801.846% |
| Init duration     |               0.04 s |              0.285 s |   +0.245 s |   7.125x |     +612.5% |
| Local wall time   |             33.514 s |             34.498 s |   +0.984 s |   1.029x |     +2.936% |
| CDK deploy time   |               16.7 s |               17.3 s |     +0.6 s |   1.036x |     +3.593% |
| Max memory        |               22 MiB |              216 MiB |   +194 MiB |   9.818x |   +881.818% |

### mixed pruned-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.351 s |              3.367 s |   +3.016 s |   9.593x |   +859.259% |
| Billed duration   |              0.392 s |              3.672 s |    +3.28 s |   9.367x |   +836.735% |
| Init duration     |              0.041 s |              0.307 s |   +0.266 s |   7.488x |    +648.78% |
| Local wall time   |              32.83 s |             38.255 s |   +5.425 s |   1.165x |    +16.525% |
| CDK deploy time   |              16.82 s |              22.04 s |    +5.22 s |    1.31x |    +31.034% |
| Max memory        |               23 MiB |              205 MiB |   +182 MiB |   8.913x |   +791.304% |

### tiny-many cold-create at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              2.438 s |             14.322 s |  +11.884 s |   5.874x |   +487.449% |
| Billed duration   |              2.485 s |             14.736 s |  +12.251 s |    5.93x |   +492.998% |
| Init duration     |               0.04 s |              0.395 s |   +0.355 s |   9.875x |     +887.5% |
| Local wall time   |             64.193 s |             78.256 s |  +14.063 s |   1.219x |    +21.907% |
| CDK deploy time   |              53.17 s |              68.18 s |   +15.01 s |   1.282x |     +28.23% |
| Max memory        |               26 MiB |              207 MiB |   +181 MiB |   7.962x |   +696.154% |

### tiny-many unchanged-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.304 s |             14.236 s |  +13.932 s |  46.829x |  +4582.895% |
| Billed duration   |              0.344 s |             14.542 s |  +14.198 s |  42.273x |  +4127.326% |
| Init duration     |              0.039 s |              0.311 s |   +0.272 s |   7.974x |   +697.436% |
| Local wall time   |             28.126 s |             44.539 s |  +16.413 s |   1.584x |    +58.355% |
| CDK deploy time   |              16.76 s |              32.25 s |   +15.49 s |   1.924x |    +92.422% |
| Max memory        |               25 MiB |              209 MiB |   +184 MiB |    8.36x |       +736% |

### tiny-many changed-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.412 s |             13.217 s |  +12.805 s |   32.08x |   +3108.01% |
| Billed duration   |              0.445 s |             13.529 s |  +13.084 s |  30.402x |  +2940.225% |
| Init duration     |              0.039 s |              0.311 s |   +0.272 s |   7.974x |   +697.436% |
| Local wall time   |             32.656 s |             47.841 s |  +15.185 s |   1.465x |      +46.5% |
| CDK deploy time   |              16.74 s |              31.97 s |   +15.23 s |    1.91x |     +90.98% |
| Max memory        |               23 MiB |              212 MiB |   +189 MiB |   9.217x |   +821.739% |

### tiny-many pruned-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.572 s |              13.42 s |  +12.848 s |  23.462x |  +2246.154% |
| Billed duration   |              0.604 s |             13.726 s |  +13.122 s |  22.725x |  +2172.517% |
| Init duration     |              0.039 s |              0.306 s |   +0.267 s |   7.846x |   +684.615% |
| Local wall time   |              33.01 s |             50.787 s |  +17.777 s |   1.539x |    +53.853% |
| CDK deploy time   |              16.84 s |              32.26 s |   +15.42 s |   1.916x |    +91.568% |
| Max memory        |               24 MiB |              204 MiB |   +180 MiB |     8.5x |       +750% |

### tiny-many cold-create at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              1.345 s |              7.275 s |    +5.93 s |   5.409x |   +440.892% |
| Billed duration   |              1.384 s |              7.596 s |   +6.212 s |   5.488x |   +448.844% |
| Init duration     |              0.039 s |              0.319 s |    +0.28 s |   8.179x |   +717.949% |
| Local wall time   |             63.648 s |             68.997 s |   +5.349 s |   1.084x |     +8.404% |
| CDK deploy time   |              53.12 s |              58.01 s |    +4.89 s |   1.092x |     +9.206% |
| Max memory        |               28 MiB |              265 MiB |   +237 MiB |   9.464x |   +846.429% |

### tiny-many unchanged-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.258 s |              7.467 s |   +7.209 s |  28.942x |  +2794.186% |
| Billed duration   |              0.298 s |              7.762 s |   +7.464 s |  26.047x |  +2504.698% |
| Init duration     |              0.037 s |              0.309 s |   +0.272 s |   8.351x |   +735.135% |
| Local wall time   |             27.948 s |             37.392 s |   +9.444 s |   1.338x |    +33.791% |
| CDK deploy time   |              16.75 s |              22.34 s |    +5.59 s |   1.334x |    +33.373% |
| Max memory        |               23 MiB |              272 MiB |   +249 MiB |  11.826x |  +1082.609% |

### tiny-many changed-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.374 s |              6.812 s |   +6.438 s |  18.214x |   +1721.39% |
| Billed duration   |              0.413 s |              7.113 s |     +6.7 s |  17.223x |  +1622.276% |
| Init duration     |              0.039 s |                0.3 s |   +0.261 s |   7.692x |   +669.231% |
| Local wall time   |             33.915 s |              38.68 s |   +4.765 s |    1.14x |     +14.05% |
| CDK deploy time   |              16.74 s |               22.4 s |    +5.66 s |   1.338x |    +33.811% |
| Max memory        |               24 MiB |              266 MiB |   +242 MiB |  11.083x |  +1008.333% |

### tiny-many pruned-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.467 s |              7.803 s |   +7.336 s |  16.709x |  +1570.878% |
| Billed duration   |              0.509 s |              8.122 s |   +7.613 s |  15.957x |  +1495.678% |
| Init duration     |              0.041 s |              0.319 s |   +0.278 s |    7.78x |   +678.049% |
| Local wall time   |             33.474 s |             39.481 s |   +6.007 s |   1.179x |    +17.945% |
| CDK deploy time   |              16.84 s |              22.39 s |    +5.55 s |    1.33x |    +32.957% |
| Max memory        |               25 MiB |              263 MiB |   +238 MiB |   10.52x |       +952% |

## Metric Tables

### Provider duration

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      7.138 |  7.058 |  8.228 |    1.17 |   6.833 |   8.246 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      7.107 |  7.104 |  7.981 |   0.877 |   4.862 |   8.274 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      7.178 |  6.956 |  7.261 |   0.305 |    6.76 |   7.361 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      6.624 |  6.587 |  7.591 |   1.004 |   5.017 |   7.724 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      1.293 |  1.183 |  1.294 |   0.111 |   1.161 |   1.609 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.185 |  0.182 |   0.19 |   0.008 |   0.163 |   0.207 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.408 |  0.399 |  0.413 |   0.014 |   0.353 |   0.485 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.425 |  0.423 |  0.439 |   0.016 |   0.361 |   0.472 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      3.648 |  3.607 |  3.691 |   0.084 |   3.506 |   4.115 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      3.517 |  3.167 |  3.609 |   0.442 |   2.782 |    3.63 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      3.777 |  3.752 |  4.449 |   0.697 |   3.417 |   4.523 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      3.361 |  3.277 |  3.676 |   0.399 |   3.267 |   3.713 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.996 |  0.967 |  1.017 |    0.05 |   0.869 |   1.457 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.155 |  0.155 |  0.158 |   0.003 |   0.151 |   0.167 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.344 |  0.322 |  0.386 |   0.064 |   0.317 |   0.393 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.397 |  0.391 |  0.404 |   0.013 |   0.358 |   0.525 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      5.936 |  5.835 |  5.964 |   0.129 |   5.681 |   6.404 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      4.668 |  4.318 |  6.541 |   2.223 |   4.214 |   7.066 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |       6.19 |  6.186 |  6.859 |   0.673 |   4.622 |   6.947 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      6.393 |  6.278 |  6.943 |   0.665 |   4.936 |   6.947 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |       0.86 |  0.855 |  0.969 |   0.114 |   0.827 |   1.043 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |       0.19 |  0.184 |  0.197 |   0.013 |   0.171 |   0.211 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.334 |  0.328 |  0.342 |   0.014 |    0.32 |   0.504 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.419 |  0.419 |  0.427 |   0.008 |   0.365 |   0.498 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      2.841 |  2.829 |  2.853 |   0.024 |   2.779 |   3.271 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      1.989 |  1.976 |  2.867 |   0.891 |   1.844 |   2.896 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      2.645 |   2.24 |  2.821 |   0.581 |   2.044 |   3.149 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      3.367 |  3.243 |  3.652 |   0.409 |   3.039 |   4.014 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.646 |  0.646 |  0.648 |   0.002 |   0.634 |   0.749 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.165 |  0.163 |  0.172 |   0.009 |    0.15 |   0.189 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.284 |  0.281 |  0.308 |   0.027 |   0.272 |   0.409 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.351 |  0.347 |  0.383 |   0.036 |   0.339 |   0.387 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     14.322 | 14.029 | 14.353 |   0.324 |  13.289 |  14.659 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     14.236 | 14.163 | 14.601 |   0.438 |  13.706 |  14.663 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     13.217 |  9.846 | 13.823 |   3.977 |   9.701 |  15.213 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      13.42 |   9.99 | 13.641 |   3.651 |   9.596 |  15.139 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      2.438 |  2.332 |  2.515 |   0.183 |   2.322 |   2.528 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.304 |  0.296 |  0.304 |   0.008 |   0.295 |    0.34 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.412 |  0.392 |  0.435 |   0.043 |   0.366 |   0.482 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.572 |  0.535 |  0.577 |   0.042 |   0.514 |   0.652 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      7.275 |  7.238 |  7.282 |   0.044 |   4.587 |   7.295 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      7.467 |  7.156 |  7.675 |   0.519 |   7.153 |   7.686 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      6.812 |  5.342 |  7.353 |   2.011 |   5.014 |   7.453 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      7.803 |   7.71 |  7.805 |   0.095 |   5.753 |    8.12 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      1.345 |  1.288 |   1.36 |   0.072 |   1.265 |   1.378 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.258 |  0.254 |  0.269 |   0.015 |   0.251 |   0.275 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.374 |  0.367 |  0.374 |   0.007 |   0.341 |   0.401 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.467 |  0.456 |  0.474 |   0.018 |   0.454 |   0.489 |

```text
large-few cold-create 1024//adaptive aws         | ############### 7.138 s
large-few unchanged-update 1024//adaptive aws    | ############### 7.107 s
large-few changed-update 1024//adaptive aws      | ############### 7.178 s
large-few pruned-update 1024//adaptive aws       | ############## 6.624 s
large-few cold-create 1024/32/adaptive shin      | ### 1.293 s
large-few unchanged-update 1024/32/adaptive shin | # 0.185 s
large-few changed-update 1024/32/adaptive shin   | # 0.408 s
large-few pruned-update 1024/32/adaptive shin    | # 0.425 s
large-few cold-create 2048//adaptive aws         | ######## 3.648 s
large-few unchanged-update 2048//adaptive aws    | ####### 3.517 s
large-few changed-update 2048//adaptive aws      | ######## 3.777 s
large-few pruned-update 2048//adaptive aws       | ####### 3.361 s
large-few cold-create 2048/64/adaptive shin      | ## 0.996 s
large-few unchanged-update 2048/64/adaptive shin | # 0.155 s
large-few changed-update 2048/64/adaptive shin   | # 0.344 s
large-few pruned-update 2048/64/adaptive shin    | # 0.397 s
mixed cold-create 1024//adaptive aws             | ############ 5.936 s
mixed unchanged-update 1024//adaptive aws        | ########## 4.668 s
mixed changed-update 1024//adaptive aws          | ############# 6.19 s
mixed pruned-update 1024//adaptive aws           | ############# 6.393 s
mixed cold-create 1024/32/adaptive shin          | ## 0.86 s
mixed unchanged-update 1024/32/adaptive shin     | # 0.19 s
mixed changed-update 1024/32/adaptive shin       | # 0.334 s
mixed pruned-update 1024/32/adaptive shin        | # 0.419 s
mixed cold-create 2048//adaptive aws             | ###### 2.841 s
mixed unchanged-update 2048//adaptive aws        | #### 1.989 s
mixed changed-update 2048//adaptive aws          | ###### 2.645 s
mixed pruned-update 2048//adaptive aws           | ####### 3.367 s
mixed cold-create 2048/64/adaptive shin          | # 0.646 s
mixed unchanged-update 2048/64/adaptive shin     | # 0.165 s
mixed changed-update 2048/64/adaptive shin       | # 0.284 s
mixed pruned-update 2048/64/adaptive shin        | # 0.351 s
tiny-many cold-create 1024//adaptive aws         | ############################## 14.322 s
tiny-many unchanged-update 1024//adaptive aws    | ############################## 14.236 s
tiny-many changed-update 1024//adaptive aws      | ############################ 13.217 s
tiny-many pruned-update 1024//adaptive aws       | ############################ 13.42 s
tiny-many cold-create 1024/32/adaptive shin      | ##### 2.438 s
tiny-many unchanged-update 1024/32/adaptive shin | # 0.304 s
tiny-many changed-update 1024/32/adaptive shin   | # 0.412 s
tiny-many pruned-update 1024/32/adaptive shin    | # 0.572 s
tiny-many cold-create 2048//adaptive aws         | ############### 7.275 s
tiny-many unchanged-update 2048//adaptive aws    | ################ 7.467 s
tiny-many changed-update 2048//adaptive aws      | ############## 6.812 s
tiny-many pruned-update 2048//adaptive aws       | ################ 7.803 s
tiny-many cold-create 2048/64/adaptive shin      | ### 1.345 s
tiny-many unchanged-update 2048/64/adaptive shin | # 0.258 s
tiny-many changed-update 2048/64/adaptive shin   | # 0.374 s
tiny-many pruned-update 2048/64/adaptive shin    | # 0.467 s
```

### Billed duration

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |       7.46 |  7.359 |  8.633 |   1.274 |   7.153 |   8.687 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      7.437 |  7.415 |  8.395 |    0.98 |   5.091 |   8.695 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      7.519 |  7.252 |  7.581 |   0.329 |   7.069 |   7.681 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      6.929 |  6.895 |  7.984 |   1.089 |   5.269 |   8.133 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |       1.33 |  1.221 |  1.332 |   0.111 |   1.194 |   1.657 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.221 |  0.217 |  0.232 |   0.015 |   0.194 |   0.251 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.447 |  0.447 |  0.452 |   0.005 |    0.39 |   0.517 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.467 |   0.46 |  0.485 |   0.025 |   0.393 |    0.51 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      3.993 |  3.892 |  4.012 |    0.12 |   3.805 |   4.416 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      3.823 |  3.402 |  3.915 |   0.513 |   3.012 |   3.941 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |        4.1 |  4.066 |   4.81 |   0.744 |   3.736 |   4.813 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      3.684 |  3.589 |  3.997 |   0.408 |    3.58 |   4.015 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      1.035 |  1.007 |   1.06 |   0.053 |   0.903 |   1.505 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.195 |  0.189 |  0.197 |   0.008 |   0.182 |   0.213 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.376 |  0.362 |  0.429 |   0.067 |   0.358 |   0.432 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.444 |   0.43 |  0.451 |   0.021 |     0.4 |   0.572 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      6.265 |  6.149 |   6.27 |   0.121 |   5.978 |   6.828 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      4.901 |  4.545 |  6.864 |   2.319 |    4.44 |   7.489 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      6.505 |  6.492 |  7.259 |   0.767 |   4.863 |   7.363 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      6.705 |  6.581 |  7.343 |   0.762 |    5.16 |   7.357 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      0.903 |  0.895 |  1.008 |   0.113 |   0.864 |   1.091 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.228 |  0.216 |   0.24 |   0.024 |   0.202 |   0.252 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.375 |  0.366 |   0.38 |   0.014 |   0.353 |   0.544 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.468 |   0.46 |  0.475 |   0.015 |   0.397 |   0.537 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      3.148 |  3.143 |  3.169 |   0.026 |   3.083 |   3.642 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      2.209 |  2.207 |  3.156 |   0.949 |   2.061 |   3.235 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      2.931 |  2.472 |  3.133 |   0.661 |   2.265 |   3.468 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      3.672 |   3.55 |  3.998 |   0.448 |   3.271 |   4.385 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.685 |  0.684 |  0.689 |   0.005 |   0.673 |   0.795 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.204 |  0.202 |  0.213 |   0.011 |   0.192 |   0.236 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.325 |  0.314 |  0.356 |   0.042 |   0.305 |   0.458 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.392 |   0.39 |  0.422 |   0.032 |    0.38 |   0.428 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     14.736 |  14.35 | 14.748 |   0.398 |  13.606 |  15.067 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     14.542 | 14.474 | 14.924 |    0.45 |  14.004 |  14.993 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     13.529 | 10.078 | 14.152 |   4.074 |   9.935 |  15.609 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |     13.726 | 10.233 | 13.952 |   3.719 |   9.834 |  15.552 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      2.485 |  2.371 |  2.555 |   0.184 |   2.363 |   2.574 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.344 |  0.336 |  0.346 |    0.01 |   0.329 |   0.378 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.445 |  0.431 |  0.483 |   0.052 |   0.405 |   0.528 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.604 |  0.574 |  0.623 |   0.049 |   0.554 |   0.694 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      7.596 |  7.557 |  7.602 |   0.045 |   4.819 |   7.655 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      7.762 |  7.462 |  8.028 |   0.566 |    7.46 |   8.054 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      7.113 |  5.575 |  7.659 |   2.084 |   5.251 |   7.764 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      8.122 |  8.029 |  8.173 |   0.144 |   5.993 |   8.437 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      1.384 |  1.327 |  1.402 |   0.075 |   1.305 |   1.426 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.298 |  0.292 |  0.303 |   0.011 |   0.285 |   0.316 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.413 |  0.407 |  0.413 |   0.006 |   0.379 |   0.449 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.509 |  0.495 |  0.519 |   0.024 |   0.493 |   0.527 |

```text
large-few cold-create 1024//adaptive aws         | ############### 7.46 s
large-few unchanged-update 1024//adaptive aws    | ############### 7.437 s
large-few changed-update 1024//adaptive aws      | ############### 7.519 s
large-few pruned-update 1024//adaptive aws       | ############## 6.929 s
large-few cold-create 1024/32/adaptive shin      | ### 1.33 s
large-few unchanged-update 1024/32/adaptive shin | # 0.221 s
large-few changed-update 1024/32/adaptive shin   | # 0.447 s
large-few pruned-update 1024/32/adaptive shin    | # 0.467 s
large-few cold-create 2048//adaptive aws         | ######## 3.993 s
large-few unchanged-update 2048//adaptive aws    | ######## 3.823 s
large-few changed-update 2048//adaptive aws      | ######## 4.1 s
large-few pruned-update 2048//adaptive aws       | ######## 3.684 s
large-few cold-create 2048/64/adaptive shin      | ## 1.035 s
large-few unchanged-update 2048/64/adaptive shin | # 0.195 s
large-few changed-update 2048/64/adaptive shin   | # 0.376 s
large-few pruned-update 2048/64/adaptive shin    | # 0.444 s
mixed cold-create 1024//adaptive aws             | ############# 6.265 s
mixed unchanged-update 1024//adaptive aws        | ########## 4.901 s
mixed changed-update 1024//adaptive aws          | ############# 6.505 s
mixed pruned-update 1024//adaptive aws           | ############## 6.705 s
mixed cold-create 1024/32/adaptive shin          | ## 0.903 s
mixed unchanged-update 1024/32/adaptive shin     | # 0.228 s
mixed changed-update 1024/32/adaptive shin       | # 0.375 s
mixed pruned-update 1024/32/adaptive shin        | # 0.468 s
mixed cold-create 2048//adaptive aws             | ###### 3.148 s
mixed unchanged-update 2048//adaptive aws        | #### 2.209 s
mixed changed-update 2048//adaptive aws          | ###### 2.931 s
mixed pruned-update 2048//adaptive aws           | ####### 3.672 s
mixed cold-create 2048/64/adaptive shin          | # 0.685 s
mixed unchanged-update 2048/64/adaptive shin     | # 0.204 s
mixed changed-update 2048/64/adaptive shin       | # 0.325 s
mixed pruned-update 2048/64/adaptive shin        | # 0.392 s
tiny-many cold-create 1024//adaptive aws         | ############################## 14.736 s
tiny-many unchanged-update 1024//adaptive aws    | ############################## 14.542 s
tiny-many changed-update 1024//adaptive aws      | ############################ 13.529 s
tiny-many pruned-update 1024//adaptive aws       | ############################ 13.726 s
tiny-many cold-create 1024/32/adaptive shin      | ##### 2.485 s
tiny-many unchanged-update 1024/32/adaptive shin | # 0.344 s
tiny-many changed-update 1024/32/adaptive shin   | # 0.445 s
tiny-many pruned-update 1024/32/adaptive shin    | # 0.604 s
tiny-many cold-create 2048//adaptive aws         | ############### 7.596 s
tiny-many unchanged-update 2048//adaptive aws    | ################ 7.762 s
tiny-many changed-update 2048//adaptive aws      | ############## 7.113 s
tiny-many pruned-update 2048//adaptive aws       | ################# 8.122 s
tiny-many cold-create 2048/64/adaptive shin      | ### 1.384 s
tiny-many unchanged-update 2048/64/adaptive shin | # 0.298 s
tiny-many changed-update 2048/64/adaptive shin   | # 0.413 s
tiny-many pruned-update 2048/64/adaptive shin    | # 0.509 s
```

### Init duration

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      0.322 |  0.319 |  0.405 |   0.086 |     0.3 |    0.44 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      0.329 |   0.31 |  0.414 |   0.104 |   0.229 |   0.421 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      0.319 |  0.308 |  0.319 |   0.011 |   0.296 |    0.34 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      0.307 |  0.304 |  0.392 |   0.088 |   0.252 |   0.409 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.036 |  0.038 |   0.002 |   0.032 |   0.048 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.039 |  0.032 |  0.042 |    0.01 |   0.031 |   0.044 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.037 |  0.034 |  0.043 |   0.009 |   0.031 |   0.048 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.037 |  0.037 |  0.041 |   0.004 |   0.031 |   0.046 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |        0.3 |  0.298 |  0.321 |   0.023 |   0.285 |   0.344 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      0.305 |  0.235 |  0.306 |   0.071 |    0.23 |    0.31 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      0.319 |  0.314 |  0.323 |   0.009 |    0.29 |    0.36 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      0.312 |  0.312 |   0.32 |   0.008 |   0.301 |   0.323 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.039 |  0.043 |   0.004 |   0.033 |   0.047 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.033 |  0.039 |   0.006 |   0.031 |   0.046 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |       0.04 |  0.038 |   0.04 |   0.002 |   0.032 |   0.042 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.046 |  0.042 |  0.046 |   0.004 |   0.038 |   0.047 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      0.314 |    0.3 |  0.333 |   0.033 |   0.297 |   0.423 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      0.232 |  0.226 |  0.323 |   0.097 |   0.225 |   0.422 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      0.318 |  0.302 |  0.399 |   0.097 |    0.24 |   0.416 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      0.311 |  0.303 |    0.4 |   0.097 |   0.224 |    0.41 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |       0.04 |  0.039 |  0.042 |   0.003 |   0.036 |   0.047 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.032 |  0.041 |   0.009 |   0.031 |   0.042 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.038 |  0.039 |   0.001 |   0.033 |   0.041 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.041 |  0.038 |  0.048 |    0.01 |   0.032 |   0.049 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      0.316 |  0.303 |  0.319 |   0.016 |   0.302 |   0.371 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      0.231 |  0.219 |  0.288 |   0.069 |   0.216 |   0.338 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      0.285 |  0.232 |  0.312 |    0.08 |   0.221 |   0.319 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      0.307 |  0.305 |  0.346 |   0.041 |   0.232 |    0.37 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.039 |   0.04 |   0.001 |   0.038 |   0.046 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.041 |  0.039 |  0.042 |   0.003 |   0.038 |   0.047 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |       0.04 |  0.032 |  0.047 |   0.015 |   0.032 |   0.048 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.041 |   0.04 |  0.041 |   0.001 |   0.038 |   0.042 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      0.395 |   0.32 |  0.407 |   0.087 |   0.317 |   0.413 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      0.311 |  0.305 |  0.322 |   0.017 |   0.298 |    0.33 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      0.311 |  0.234 |  0.328 |   0.094 |   0.232 |   0.395 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      0.306 |  0.242 |  0.311 |   0.069 |   0.237 |   0.412 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |       0.04 |  0.039 |  0.046 |   0.007 |   0.038 |   0.046 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.039 |  0.038 |  0.041 |   0.003 |   0.032 |   0.041 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.039 |  0.038 |  0.046 |   0.008 |   0.032 |   0.048 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.039 |  0.039 |  0.041 |   0.002 |   0.031 |   0.045 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      0.319 |  0.319 |   0.32 |   0.001 |   0.231 |    0.36 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      0.309 |  0.304 |  0.352 |   0.048 |   0.295 |   0.368 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |        0.3 |  0.236 |  0.305 |   0.069 |   0.233 |   0.311 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      0.319 |  0.317 |  0.319 |   0.002 |    0.24 |   0.368 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.038 |  0.042 |   0.004 |   0.038 |   0.047 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.037 |  0.034 |   0.04 |   0.006 |   0.033 |   0.041 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.038 |   0.04 |   0.002 |   0.038 |   0.048 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.041 |  0.038 |  0.042 |   0.004 |   0.036 |   0.044 |

```text
large-few cold-create 1024//adaptive aws         | ######################## 0.322 s
large-few unchanged-update 1024//adaptive aws    | ######################### 0.329 s
large-few changed-update 1024//adaptive aws      | ######################## 0.319 s
large-few pruned-update 1024//adaptive aws       | ####################### 0.307 s
large-few cold-create 1024/32/adaptive shin      | ### 0.038 s
large-few unchanged-update 1024/32/adaptive shin | ### 0.039 s
large-few changed-update 1024/32/adaptive shin   | ### 0.037 s
large-few pruned-update 1024/32/adaptive shin    | ### 0.037 s
large-few cold-create 2048//adaptive aws         | ####################### 0.3 s
large-few unchanged-update 2048//adaptive aws    | ####################### 0.305 s
large-few changed-update 2048//adaptive aws      | ######################## 0.319 s
large-few pruned-update 2048//adaptive aws       | ######################## 0.312 s
large-few cold-create 2048/64/adaptive shin      | ### 0.039 s
large-few unchanged-update 2048/64/adaptive shin | ### 0.039 s
large-few changed-update 2048/64/adaptive shin   | ### 0.04 s
large-few pruned-update 2048/64/adaptive shin    | ### 0.046 s
mixed cold-create 1024//adaptive aws             | ######################## 0.314 s
mixed unchanged-update 1024//adaptive aws        | ################## 0.232 s
mixed changed-update 1024//adaptive aws          | ######################## 0.318 s
mixed pruned-update 1024//adaptive aws           | ######################## 0.311 s
mixed cold-create 1024/32/adaptive shin          | ### 0.04 s
mixed unchanged-update 1024/32/adaptive shin     | ### 0.038 s
mixed changed-update 1024/32/adaptive shin       | ### 0.038 s
mixed pruned-update 1024/32/adaptive shin        | ### 0.041 s
mixed cold-create 2048//adaptive aws             | ######################## 0.316 s
mixed unchanged-update 2048//adaptive aws        | ################## 0.231 s
mixed changed-update 2048//adaptive aws          | ###################### 0.285 s
mixed pruned-update 2048//adaptive aws           | ####################### 0.307 s
mixed cold-create 2048/64/adaptive shin          | ### 0.039 s
mixed unchanged-update 2048/64/adaptive shin     | ### 0.041 s
mixed changed-update 2048/64/adaptive shin       | ### 0.04 s
mixed pruned-update 2048/64/adaptive shin        | ### 0.041 s
tiny-many cold-create 1024//adaptive aws         | ############################## 0.395 s
tiny-many unchanged-update 1024//adaptive aws    | ######################## 0.311 s
tiny-many changed-update 1024//adaptive aws      | ######################## 0.311 s
tiny-many pruned-update 1024//adaptive aws       | ####################### 0.306 s
tiny-many cold-create 1024/32/adaptive shin      | ### 0.04 s
tiny-many unchanged-update 1024/32/adaptive shin | ### 0.039 s
tiny-many changed-update 1024/32/adaptive shin   | ### 0.039 s
tiny-many pruned-update 1024/32/adaptive shin    | ### 0.039 s
tiny-many cold-create 2048//adaptive aws         | ######################## 0.319 s
tiny-many unchanged-update 2048//adaptive aws    | ####################### 0.309 s
tiny-many changed-update 2048//adaptive aws      | ####################### 0.3 s
tiny-many pruned-update 2048//adaptive aws       | ######################## 0.319 s
tiny-many cold-create 2048/64/adaptive shin      | ### 0.039 s
tiny-many unchanged-update 2048/64/adaptive shin | ### 0.037 s
tiny-many changed-update 2048/64/adaptive shin   | ### 0.039 s
tiny-many pruned-update 2048/64/adaptive shin    | ### 0.041 s
```

### Local wall time

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     71.154 | 70.767 | 71.288 |   0.521 |  69.294 |  71.499 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     37.277 |   34.5 | 39.372 |   4.872 |  32.901 |  39.637 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     39.915 | 39.879 | 39.955 |   0.076 |  38.351 |  42.974 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |     39.334 | 38.691 | 40.184 |   1.493 |  37.917 |  45.001 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |     66.373 | 64.779 | 68.249 |    3.47 |  63.834 |  84.597 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |     29.069 | 28.839 | 30.037 |   1.198 |  28.039 |  30.378 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |     35.543 | 33.776 |  35.76 |   1.984 |  33.436 |  36.598 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |     34.557 |  33.85 | 35.517 |   1.667 |  33.301 |  35.781 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      64.13 | 63.622 |  65.02 |   1.398 |   63.58 |  65.238 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      32.94 | 32.584 | 34.056 |   1.472 |  32.483 |  34.532 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |     38.617 | 38.191 | 39.682 |   1.491 |  38.107 |  39.728 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |     38.533 | 38.035 | 39.634 |   1.599 |  32.886 |  39.649 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |     65.654 | 64.977 | 66.335 |   1.358 |  64.114 |  70.909 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |     30.266 | 28.139 | 34.025 |   5.886 |  27.957 |  34.315 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |     35.501 | 34.709 | 35.746 |   1.037 |   33.49 |  36.232 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      34.41 | 33.574 |   35.7 |   2.126 |   33.41 |  35.726 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     70.462 | 70.186 | 71.109 |   0.923 |  68.717 |    71.9 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     35.518 | 33.065 | 37.596 |   4.531 |  32.895 |  40.448 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     37.759 | 37.586 | 38.148 |   0.562 |  35.871 |  45.002 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |     37.982 | 37.507 | 38.429 |   0.922 |   34.64 |  39.414 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |     65.361 |  64.91 |  66.31 |     1.4 |  63.963 |  66.507 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |     28.487 | 27.952 | 29.665 |   1.713 |  27.809 |  30.169 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |     33.462 | 32.831 |  34.79 |   1.959 |  27.963 |  35.189 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |     33.473 | 33.429 | 34.675 |   1.246 |  32.945 |  35.166 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |     65.394 | 64.407 | 65.886 |   1.479 |  62.988 |  73.645 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |     29.282 | 28.894 |  45.04 |  16.146 |   27.23 |  45.354 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |     34.498 | 34.246 | 37.744 |   3.498 |   32.94 |  37.882 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |     38.255 | 38.023 | 39.425 |   1.402 |  37.724 |  39.932 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |     64.225 | 63.899 | 65.857 |   1.958 |  63.505 |  66.721 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |     30.862 | 29.488 | 32.507 |   3.019 |  27.588 |  33.245 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |     33.514 | 32.883 | 34.904 |   2.021 |  32.498 |  35.595 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      32.83 | 32.597 | 33.766 |   1.169 |  29.577 |  34.921 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     78.256 | 75.596 | 78.603 |   3.007 |  74.139 |  80.366 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     44.539 | 43.247 | 44.895 |   1.648 |  42.282 |  48.261 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     47.841 | 46.944 | 50.094 |    3.15 |  45.192 |  65.132 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |     50.787 | 48.646 | 55.987 |   7.341 |  43.576 |  61.653 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |     64.193 | 63.956 | 65.265 |   1.309 |  63.295 |  65.974 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |     28.126 | 27.712 | 29.507 |   1.795 |  27.109 |  34.823 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |     32.656 | 32.477 | 33.118 |   0.641 |  30.003 |  34.915 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      33.01 | 32.907 | 35.136 |   2.229 |  32.439 |   35.28 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |     68.997 | 68.006 | 69.942 |   1.936 |  63.399 |  70.535 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |     37.392 | 33.902 | 37.713 |   3.811 |  32.849 |  39.757 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      38.68 | 37.808 | 39.852 |   2.044 |  37.358 |  39.908 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |     39.481 | 37.895 |  42.59 |   4.695 |  33.308 |  45.179 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |     63.648 |   63.6 | 64.993 |   1.393 |  63.071 |  65.938 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |     27.948 | 27.743 | 29.365 |   1.622 |    27.1 |   29.68 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |     33.915 | 32.954 | 34.791 |   1.837 |  27.192 |  34.978 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |     33.474 | 33.072 | 34.688 |   1.616 |  32.501 |   34.87 |

```text
large-few cold-create 1024//adaptive aws         | ########################### 71.154 s
large-few unchanged-update 1024//adaptive aws    | ############## 37.277 s
large-few changed-update 1024//adaptive aws      | ############### 39.915 s
large-few pruned-update 1024//adaptive aws       | ############### 39.334 s
large-few cold-create 1024/32/adaptive shin      | ######################### 66.373 s
large-few unchanged-update 1024/32/adaptive shin | ########### 29.069 s
large-few changed-update 1024/32/adaptive shin   | ############## 35.543 s
large-few pruned-update 1024/32/adaptive shin    | ############# 34.557 s
large-few cold-create 2048//adaptive aws         | ######################### 64.13 s
large-few unchanged-update 2048//adaptive aws    | ############# 32.94 s
large-few changed-update 2048//adaptive aws      | ############### 38.617 s
large-few pruned-update 2048//adaptive aws       | ############### 38.533 s
large-few cold-create 2048/64/adaptive shin      | ######################### 65.654 s
large-few unchanged-update 2048/64/adaptive shin | ############ 30.266 s
large-few changed-update 2048/64/adaptive shin   | ############## 35.501 s
large-few pruned-update 2048/64/adaptive shin    | ############# 34.41 s
mixed cold-create 1024//adaptive aws             | ########################### 70.462 s
mixed unchanged-update 1024//adaptive aws        | ############## 35.518 s
mixed changed-update 1024//adaptive aws          | ############## 37.759 s
mixed pruned-update 1024//adaptive aws           | ############### 37.982 s
mixed cold-create 1024/32/adaptive shin          | ######################### 65.361 s
mixed unchanged-update 1024/32/adaptive shin     | ########### 28.487 s
mixed changed-update 1024/32/adaptive shin       | ############# 33.462 s
mixed pruned-update 1024/32/adaptive shin        | ############# 33.473 s
mixed cold-create 2048//adaptive aws             | ######################### 65.394 s
mixed unchanged-update 2048//adaptive aws        | ########### 29.282 s
mixed changed-update 2048//adaptive aws          | ############# 34.498 s
mixed pruned-update 2048//adaptive aws           | ############### 38.255 s
mixed cold-create 2048/64/adaptive shin          | ######################### 64.225 s
mixed unchanged-update 2048/64/adaptive shin     | ############ 30.862 s
mixed changed-update 2048/64/adaptive shin       | ############# 33.514 s
mixed pruned-update 2048/64/adaptive shin        | ############# 32.83 s
tiny-many cold-create 1024//adaptive aws         | ############################## 78.256 s
tiny-many unchanged-update 1024//adaptive aws    | ################# 44.539 s
tiny-many changed-update 1024//adaptive aws      | ################## 47.841 s
tiny-many pruned-update 1024//adaptive aws       | ################### 50.787 s
tiny-many cold-create 1024/32/adaptive shin      | ######################### 64.193 s
tiny-many unchanged-update 1024/32/adaptive shin | ########### 28.126 s
tiny-many changed-update 1024/32/adaptive shin   | ############# 32.656 s
tiny-many pruned-update 1024/32/adaptive shin    | ############# 33.01 s
tiny-many cold-create 2048//adaptive aws         | ########################## 68.997 s
tiny-many unchanged-update 2048//adaptive aws    | ############## 37.392 s
tiny-many changed-update 2048//adaptive aws      | ############### 38.68 s
tiny-many pruned-update 2048//adaptive aws       | ############### 39.481 s
tiny-many cold-create 2048/64/adaptive shin      | ######################## 63.648 s
tiny-many unchanged-update 2048/64/adaptive shin | ########### 27.948 s
tiny-many changed-update 2048/64/adaptive shin   | ############# 33.915 s
tiny-many pruned-update 2048/64/adaptive shin    | ############# 33.474 s
```

### CDK deploy time

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      58.28 |  57.95 |  58.45 |     0.5 |   57.92 |   58.64 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      26.97 |  22.01 |  27.65 |    5.64 |   21.89 |   27.72 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |       22.4 |     22 |  27.02 |    5.02 |   21.98 |   27.69 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      22.06 |     22 |  22.41 |    0.41 |      22 |   22.49 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |       52.9 |  52.88 |  53.61 |    0.73 |   52.77 |    53.8 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      16.76 |  16.68 |  17.24 |    0.56 |   16.65 |   17.34 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      16.71 |  16.71 |  17.23 |    0.52 |   16.66 |   17.36 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      16.85 |   16.8 |  17.22 |    0.42 |   16.79 |   17.34 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      53.05 |  52.82 |  53.31 |    0.49 |    52.8 |   53.48 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      22.04 |  22.01 |  22.44 |    0.43 |   22.01 |   22.52 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      22.05 |  22.02 |  22.41 |    0.39 |   21.99 |   22.45 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      22.08 |  22.02 |  22.35 |    0.33 |   21.96 |   22.49 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      53.14 |  52.85 |  53.55 |     0.7 |   52.83 |   53.62 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      16.68 |  16.67 |  17.24 |    0.57 |   16.64 |   17.34 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      16.78 |  16.71 |  17.29 |    0.58 |    16.7 |   17.34 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      16.86 |  16.81 |  17.27 |    0.46 |   16.77 |   17.35 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      58.01 |     58 |  58.53 |    0.53 |   57.84 |   58.57 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      22.39 |     22 |  22.48 |    0.48 |   21.99 |   27.07 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      22.01 |     22 |  22.38 |    0.38 |   21.99 |   27.68 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      22.09 |  22.01 |  22.37 |    0.36 |   21.99 |    22.5 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |       52.9 |   52.9 |  53.27 |    0.37 |   52.89 |   53.75 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      16.72 |  16.65 |  17.19 |    0.54 |   16.64 |   17.36 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      16.73 |  16.69 |  17.22 |    0.53 |   16.65 |   17.42 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      16.86 |  16.81 |  17.28 |    0.47 |   16.78 |   17.38 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      52.86 |  52.84 |  53.56 |    0.72 |   52.84 |   53.63 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      17.33 |  17.23 |     22 |    4.77 |   16.68 |   22.01 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |       17.3 |  17.21 |  21.99 |    4.78 |   16.69 |   22.01 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      22.04 |  22.02 |  22.39 |    0.37 |   22.02 |   22.48 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      52.89 |  52.85 |  53.54 |    0.69 |   52.84 |   53.63 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      16.73 |  16.67 |  17.21 |    0.54 |   16.64 |   17.35 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |       16.7 |  16.68 |  17.23 |    0.55 |   16.64 |   17.42 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      16.82 |  16.77 |  17.29 |    0.52 |   16.77 |   17.29 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      68.18 |  63.82 |  68.19 |    4.37 |    63.1 |   68.59 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      32.25 |  32.21 |  32.73 |    0.52 |   32.19 |   32.84 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      31.97 |  27.65 |  32.24 |    4.59 |   26.96 |   32.72 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      32.26 |  27.15 |  32.75 |     5.6 |    27.1 |   32.81 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      53.17 |   52.9 |  53.58 |    0.68 |   52.84 |    53.8 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      16.76 |  16.71 |  17.22 |    0.51 |   16.63 |   17.35 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      16.74 |  16.73 |  17.27 |    0.54 |   16.67 |   17.36 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      16.84 |  16.78 |  17.26 |    0.48 |   16.73 |   17.38 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      58.01 |  57.91 |  58.44 |    0.53 |   52.77 |   58.78 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      22.34 |  22.01 |  27.07 |    5.06 |      22 |   27.72 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |       22.4 |  22.01 |  22.49 |    0.48 |   21.98 |   27.04 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      22.39 |  22.08 |  27.07 |    4.99 |   22.04 |    27.7 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      53.12 |  52.83 |  53.56 |    0.73 |   52.81 |   53.79 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      16.75 |  16.72 |   17.3 |    0.58 |   16.69 |   17.34 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      16.74 |  16.72 |  17.29 |    0.57 |   16.67 |   17.32 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      16.84 |  16.78 |  17.26 |    0.48 |   16.76 |   17.35 |

```text
large-few cold-create 1024//adaptive aws         | ########################## 58.28 s
large-few unchanged-update 1024//adaptive aws    | ############ 26.97 s
large-few changed-update 1024//adaptive aws      | ########## 22.4 s
large-few pruned-update 1024//adaptive aws       | ########## 22.06 s
large-few cold-create 1024/32/adaptive shin      | ####################### 52.9 s
large-few unchanged-update 1024/32/adaptive shin | ####### 16.76 s
large-few changed-update 1024/32/adaptive shin   | ####### 16.71 s
large-few pruned-update 1024/32/adaptive shin    | ####### 16.85 s
large-few cold-create 2048//adaptive aws         | ####################### 53.05 s
large-few unchanged-update 2048//adaptive aws    | ########## 22.04 s
large-few changed-update 2048//adaptive aws      | ########## 22.05 s
large-few pruned-update 2048//adaptive aws       | ########## 22.08 s
large-few cold-create 2048/64/adaptive shin      | ####################### 53.14 s
large-few unchanged-update 2048/64/adaptive shin | ####### 16.68 s
large-few changed-update 2048/64/adaptive shin   | ####### 16.78 s
large-few pruned-update 2048/64/adaptive shin    | ####### 16.86 s
mixed cold-create 1024//adaptive aws             | ########################## 58.01 s
mixed unchanged-update 1024//adaptive aws        | ########## 22.39 s
mixed changed-update 1024//adaptive aws          | ########## 22.01 s
mixed pruned-update 1024//adaptive aws           | ########## 22.09 s
mixed cold-create 1024/32/adaptive shin          | ####################### 52.9 s
mixed unchanged-update 1024/32/adaptive shin     | ####### 16.72 s
mixed changed-update 1024/32/adaptive shin       | ####### 16.73 s
mixed pruned-update 1024/32/adaptive shin        | ####### 16.86 s
mixed cold-create 2048//adaptive aws             | ####################### 52.86 s
mixed unchanged-update 2048//adaptive aws        | ######## 17.33 s
mixed changed-update 2048//adaptive aws          | ######## 17.3 s
mixed pruned-update 2048//adaptive aws           | ########## 22.04 s
mixed cold-create 2048/64/adaptive shin          | ####################### 52.89 s
mixed unchanged-update 2048/64/adaptive shin     | ####### 16.73 s
mixed changed-update 2048/64/adaptive shin       | ####### 16.7 s
mixed pruned-update 2048/64/adaptive shin        | ####### 16.82 s
tiny-many cold-create 1024//adaptive aws         | ############################## 68.18 s
tiny-many unchanged-update 1024//adaptive aws    | ############## 32.25 s
tiny-many changed-update 1024//adaptive aws      | ############## 31.97 s
tiny-many pruned-update 1024//adaptive aws       | ############## 32.26 s
tiny-many cold-create 1024/32/adaptive shin      | ####################### 53.17 s
tiny-many unchanged-update 1024/32/adaptive shin | ####### 16.76 s
tiny-many changed-update 1024/32/adaptive shin   | ####### 16.74 s
tiny-many pruned-update 1024/32/adaptive shin    | ####### 16.84 s
tiny-many cold-create 2048//adaptive aws         | ########################## 58.01 s
tiny-many unchanged-update 2048//adaptive aws    | ########## 22.34 s
tiny-many changed-update 2048//adaptive aws      | ########## 22.4 s
tiny-many pruned-update 2048//adaptive aws       | ########## 22.39 s
tiny-many cold-create 2048/64/adaptive shin      | ####################### 53.12 s
tiny-many unchanged-update 2048/64/adaptive shin | ####### 16.75 s
tiny-many changed-update 2048/64/adaptive shin   | ####### 16.74 s
tiny-many pruned-update 2048/64/adaptive shin    | ####### 16.84 s
```

### Max memory

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (MiB) | Q1 (MiB) | Q3 (MiB) | IQR (MiB) | min (MiB) | max (MiB) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | -----------: | -------: | -------: | --------: | --------: | --------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |          286 |      282 |      287 |         5 |       265 |       288 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |          286 |      271 |      293 |        22 |       266 |       297 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |          262 |      261 |      262 |         1 |       258 |       270 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |          253 |      249 |      256 |         7 |       239 |       257 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |          103 |      100 |      105 |         5 |        76 |       109 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |           20 |       19 |       21 |         2 |        19 |        21 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |           24 |       23 |       25 |         2 |        23 |        27 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |           25 |       25 |       26 |         1 |        25 |        26 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |          276 |      266 |      289 |        23 |       259 |       291 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |          285 |      260 |      287 |        27 |       259 |       289 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |          282 |      277 |      290 |        13 |       266 |       292 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |          250 |      248 |      256 |         8 |       242 |       267 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |          138 |      132 |      140 |         8 |       121 |       142 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |           20 |       20 |       20 |         0 |        20 |        20 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |           26 |       24 |       26 |         2 |        24 |        28 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |           24 |       24 |       26 |         2 |        23 |        28 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |          202 |      202 |      204 |         2 |       200 |       208 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |          203 |      202 |      208 |         6 |       200 |       209 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |          205 |      204 |      207 |         3 |       199 |       211 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |          203 |      200 |      204 |         4 |       197 |       205 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |           67 |       66 |       72 |         6 |        60 |        74 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |           22 |       20 |       22 |         2 |        20 |        22 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |           21 |       21 |       21 |         0 |        21 |        21 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |           23 |       21 |       23 |         2 |        21 |        24 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |          208 |      207 |      209 |         2 |       204 |       210 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |          217 |      211 |      217 |         6 |       209 |       224 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |          216 |      207 |      216 |         9 |       207 |       220 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |          205 |      203 |      208 |         5 |       199 |       210 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |           72 |       70 |       72 |         2 |        65 |        83 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |           20 |       20 |       20 |         0 |        20 |        20 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |           22 |       22 |       22 |         0 |        21 |        22 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |           23 |       23 |       25 |         2 |        22 |        25 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |          207 |      204 |      209 |         5 |       202 |       211 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |          209 |      206 |      209 |         3 |       205 |       211 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |          212 |      210 |      215 |         5 |       208 |       228 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |          204 |      204 |      205 |         1 |       203 |       209 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |           26 |       25 |       27 |         2 |        25 |        27 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |           25 |       25 |       25 |         0 |        23 |        25 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |           23 |       23 |       25 |         2 |        23 |        25 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |           24 |       24 |       26 |         2 |        24 |        26 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |          265 |      263 |      266 |         3 |       259 |       270 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |          272 |      265 |      272 |         7 |       263 |       274 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |          266 |      265 |      270 |         5 |       261 |       270 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |          263 |      263 |      264 |         1 |       259 |       275 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |           28 |       28 |       28 |         0 |        28 |        29 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |           23 |       23 |       24 |         1 |        23 |        24 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |           24 |       23 |       24 |         1 |        23 |        26 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |           25 |       24 |       25 |         1 |        24 |        25 |

```text
large-few cold-create 1024//adaptive aws         | ############################## 286 MiB
large-few unchanged-update 1024//adaptive aws    | ############################## 286 MiB
large-few changed-update 1024//adaptive aws      | ########################### 262 MiB
large-few pruned-update 1024//adaptive aws       | ########################### 253 MiB
large-few cold-create 1024/32/adaptive shin      | ########### 103 MiB
large-few unchanged-update 1024/32/adaptive shin | ## 20 MiB
large-few changed-update 1024/32/adaptive shin   | ### 24 MiB
large-few pruned-update 1024/32/adaptive shin    | ### 25 MiB
large-few cold-create 2048//adaptive aws         | ############################# 276 MiB
large-few unchanged-update 2048//adaptive aws    | ############################## 285 MiB
large-few changed-update 2048//adaptive aws      | ############################## 282 MiB
large-few pruned-update 2048//adaptive aws       | ########################## 250 MiB
large-few cold-create 2048/64/adaptive shin      | ############## 138 MiB
large-few unchanged-update 2048/64/adaptive shin | ## 20 MiB
large-few changed-update 2048/64/adaptive shin   | ### 26 MiB
large-few pruned-update 2048/64/adaptive shin    | ### 24 MiB
mixed cold-create 1024//adaptive aws             | ##################### 202 MiB
mixed unchanged-update 1024//adaptive aws        | ##################### 203 MiB
mixed changed-update 1024//adaptive aws          | ###################### 205 MiB
mixed pruned-update 1024//adaptive aws           | ##################### 203 MiB
mixed cold-create 1024/32/adaptive shin          | ####### 67 MiB
mixed unchanged-update 1024/32/adaptive shin     | ## 22 MiB
mixed changed-update 1024/32/adaptive shin       | ## 21 MiB
mixed pruned-update 1024/32/adaptive shin        | ## 23 MiB
mixed cold-create 2048//adaptive aws             | ###################### 208 MiB
mixed unchanged-update 2048//adaptive aws        | ####################### 217 MiB
mixed changed-update 2048//adaptive aws          | ####################### 216 MiB
mixed pruned-update 2048//adaptive aws           | ###################### 205 MiB
mixed cold-create 2048/64/adaptive shin          | ######## 72 MiB
mixed unchanged-update 2048/64/adaptive shin     | ## 20 MiB
mixed changed-update 2048/64/adaptive shin       | ## 22 MiB
mixed pruned-update 2048/64/adaptive shin        | ## 23 MiB
tiny-many cold-create 1024//adaptive aws         | ###################### 207 MiB
tiny-many unchanged-update 1024//adaptive aws    | ###################### 209 MiB
tiny-many changed-update 1024//adaptive aws      | ###################### 212 MiB
tiny-many pruned-update 1024//adaptive aws       | ##################### 204 MiB
tiny-many cold-create 1024/32/adaptive shin      | ### 26 MiB
tiny-many unchanged-update 1024/32/adaptive shin | ### 25 MiB
tiny-many changed-update 1024/32/adaptive shin   | ## 23 MiB
tiny-many pruned-update 1024/32/adaptive shin    | ### 24 MiB
tiny-many cold-create 2048//adaptive aws         | ############################ 265 MiB
tiny-many unchanged-update 2048//adaptive aws    | ############################# 272 MiB
tiny-many changed-update 2048//adaptive aws      | ############################ 266 MiB
tiny-many pruned-update 2048//adaptive aws       | ############################ 263 MiB
tiny-many cold-create 2048/64/adaptive shin      | ### 28 MiB
tiny-many unchanged-update 2048/64/adaptive shin | ## 23 MiB
tiny-many changed-update 2048/64/adaptive shin   | ### 24 MiB
tiny-many pruned-update 2048/64/adaptive shin    | ### 25 MiB
```
