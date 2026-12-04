# Benchmark Report: benchmark results

## Scope

- Snapshot date: 2026-12-04
- Run ID: e71acce4-3942-4299-a7ff-abd5a5c20dfa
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
| large-few     | cold-create      |       1024 |              32 |            adaptive |   1.613 s vs 8.959 s (5.554x faster) |  70.402 s vs 76.719 s (1.09x faster) | 55.47 s vs 60.96 s (1.099x faster) | 115 MiB vs 449 MiB (74.388% lower) |
| large-few     | unchanged-update |       1024 |              32 |            adaptive |  0.186 s vs 8.745 s (47.016x faster) | 36.352 s vs 47.386 s (1.304x faster) | 18.26 s vs 28.89 s (1.582x faster) |  19 MiB vs 450 MiB (95.778% lower) |
| large-few     | changed-update   |       1024 |              32 |            adaptive |  0.397 s vs 8.539 s (21.509x faster) | 38.959 s vs 55.438 s (1.423x faster) |  18.36 s vs 28.9 s (1.574x faster) |  25 MiB vs 451 MiB (94.457% lower) |
| large-few     | pruned-update    |       1024 |              32 |            adaptive |  0.464 s vs 8.485 s (18.287x faster) |  39.595 s vs 47.85 s (1.208x faster) | 20.14 s vs 28.99 s (1.439x faster) |  25 MiB vs 419 MiB (94.033% lower) |
| large-few     | cold-create      |       2048 |              64 |            adaptive |     1.085 s vs 4.8 s (4.424x faster) | 72.215 s vs 73.342 s (1.016x faster) | 52.93 s vs 58.59 s (1.107x faster) |     126 MiB vs 450 MiB (72% lower) |
| large-few     | unchanged-update |       2048 |              64 |            adaptive |  0.154 s vs 4.862 s (31.571x faster) |  32.601 s vs 36.843 s (1.13x faster) | 18.26 s vs 23.58 s (1.291x faster) |  20 MiB vs 449 MiB (95.546% lower) |
| large-few     | changed-update   |       2048 |              64 |            adaptive |   0.334 s vs 4.92 s (14.731x faster) | 38.725 s vs 42.253 s (1.091x faster) | 18.36 s vs 23.58 s (1.284x faster) |  26 MiB vs 450 MiB (94.222% lower) |
| large-few     | pruned-update    |       2048 |              64 |            adaptive |   0.407 s vs 4.652 s (11.43x faster) | 38.438 s vs 42.366 s (1.102x faster) | 18.48 s vs 23.72 s (1.284x faster) |  26 MiB vs 419 MiB (93.795% lower) |
| mixed         | cold-create      |       1024 |              32 |            adaptive |   1.022 s vs 9.359 s (9.158x faster) | 69.847 s vs 77.466 s (1.109x faster) | 55.48 s vs 60.95 s (1.099x faster) |  72 MiB vs 286 MiB (74.825% lower) |
| mixed         | unchanged-update |       1024 |              32 |            adaptive |  0.194 s vs 9.679 s (49.892x faster) |  32.37 s vs 47.032 s (1.453x faster) | 18.24 s vs 28.84 s (1.581x faster) |  20 MiB vs 285 MiB (92.982% lower) |
| mixed         | changed-update   |       1024 |              32 |            adaptive |  0.332 s vs 9.752 s (29.373x faster) | 37.808 s vs 47.503 s (1.256x faster) |   18.41 s vs 28.9 s (1.57x faster) |   23 MiB vs 285 MiB (91.93% lower) |
| mixed         | pruned-update    |       1024 |              32 |            adaptive |   0.58 s vs 9.407 s (16.219x faster) | 38.032 s vs 47.516 s (1.249x faster) | 18.46 s vs 28.96 s (1.569x faster) |  23 MiB vs 278 MiB (91.727% lower) |
| mixed         | cold-create      |       2048 |              64 |            adaptive |   0.656 s vs 5.241 s (7.989x faster) | 68.499 s vs 73.648 s (1.075x faster) | 52.94 s vs 58.49 s (1.105x faster) |  75 MiB vs 286 MiB (73.776% lower) |
| mixed         | unchanged-update |       2048 |              64 |            adaptive |   0.165 s vs 5.42 s (32.848x faster) | 33.819 s vs 36.828 s (1.089x faster) | 18.24 s vs 23.56 s (1.292x faster) |  20 MiB vs 286 MiB (93.007% lower) |
| mixed         | changed-update   |       2048 |              64 |            adaptive |  0.293 s vs 5.501 s (18.775x faster) | 37.568 s vs 42.364 s (1.128x faster) | 18.38 s vs 23.69 s (1.289x faster) |  23 MiB vs 288 MiB (92.014% lower) |
| mixed         | pruned-update    |       2048 |              64 |            adaptive |   0.561 s vs 5.355 s (9.545x faster) | 37.068 s vs 42.464 s (1.146x faster) | 18.45 s vs 23.68 s (1.283x faster) |  23 MiB vs 278 MiB (91.727% lower) |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive |  2.388 s vs 24.09 s (10.088x faster) |   68.533 s vs 89.108 s (1.3x faster) |  55.6 s vs 76.52 s (1.376x faster) |  32 MiB vs 225 MiB (85.778% lower) |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | 0.351 s vs 26.356 s (75.088x faster) | 31.829 s vs 63.728 s (2.002x faster) | 18.28 s vs 47.91 s (2.621x faster) |  24 MiB vs 222 MiB (89.189% lower) |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | 0.424 s vs 26.403 s (62.271x faster) |   37.495 s vs 66.2 s (1.766x faster) | 18.35 s vs 47.96 s (2.614x faster) |  24 MiB vs 222 MiB (89.189% lower) |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | 0.797 s vs 25.372 s (31.834x faster) | 32.148 s vs 68.936 s (2.144x faster) | 18.45 s vs 50.11 s (2.716x faster) |   24 MiB vs 221 MiB (89.14% lower) |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | 1.318 s vs 14.296 s (10.847x faster) | 68.559 s vs 78.616 s (1.147x faster) | 55.58 s vs 66.02 s (1.188x faster) |  36 MiB vs 227 MiB (84.141% lower) |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | 0.283 s vs 14.586 s (51.541x faster) | 32.015 s vs 47.895 s (1.496x faster) |  18.27 s vs 34.53 s (1.89x faster) |  23 MiB vs 225 MiB (89.778% lower) |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | 0.418 s vs 14.886 s (35.612x faster) | 37.203 s vs 53.237 s (1.431x faster) | 18.36 s vs 34.49 s (1.879x faster) |  23 MiB vs 225 MiB (89.778% lower) |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | 0.747 s vs 14.349 s (19.209x faster) | 36.849 s vs 53.476 s (1.451x faster) | 18.44 s vs 34.84 s (1.889x faster) |  23 MiB vs 225 MiB (89.778% lower) |

### large-few cold-create at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              1.613 s |              8.959 s |   +7.346 s |   5.554x |   +455.425% |
| Billed duration   |              1.653 s |              9.391 s |   +7.738 s |   5.681x |   +468.119% |
| Init duration     |              0.039 s |              0.431 s |   +0.392 s |  11.051x |  +1005.128% |
| Local wall time   |             70.402 s |             76.719 s |   +6.317 s |    1.09x |     +8.973% |
| CDK deploy time   |              55.47 s |              60.96 s |    +5.49 s |   1.099x |     +9.897% |
| Max memory        |              115 MiB |              449 MiB |   +334 MiB |   3.904x |   +290.435% |

### large-few unchanged-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.186 s |              8.745 s |   +8.559 s |  47.016x |  +4601.613% |
| Billed duration   |              0.225 s |              9.185 s |    +8.96 s |  40.822x |  +3982.222% |
| Init duration     |              0.038 s |              0.419 s |   +0.381 s |  11.026x |  +1002.632% |
| Local wall time   |             36.352 s |             47.386 s |  +11.034 s |   1.304x |    +30.353% |
| CDK deploy time   |              18.26 s |              28.89 s |   +10.63 s |   1.582x |    +58.215% |
| Max memory        |               19 MiB |              450 MiB |   +431 MiB |  23.684x |  +2268.421% |

### large-few changed-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.397 s |              8.539 s |   +8.142 s |  21.509x |  +2050.882% |
| Billed duration   |              0.435 s |              8.937 s |   +8.502 s |  20.545x |  +1954.483% |
| Init duration     |              0.038 s |              0.405 s |   +0.367 s |  10.658x |   +965.789% |
| Local wall time   |             38.959 s |             55.438 s |  +16.479 s |   1.423x |    +42.298% |
| CDK deploy time   |              18.36 s |               28.9 s |   +10.54 s |   1.574x |    +57.407% |
| Max memory        |               25 MiB |              451 MiB |   +426 MiB |   18.04x |      +1704% |

### large-few pruned-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.464 s |              8.485 s |   +8.021 s |  18.287x |  +1728.664% |
| Billed duration   |              0.502 s |              8.914 s |   +8.412 s |  17.757x |  +1675.697% |
| Init duration     |              0.038 s |              0.428 s |    +0.39 s |  11.263x |  +1026.316% |
| Local wall time   |             39.595 s |              47.85 s |   +8.255 s |   1.208x |    +20.849% |
| CDK deploy time   |              20.14 s |              28.99 s |    +8.85 s |   1.439x |    +43.942% |
| Max memory        |               25 MiB |              419 MiB |   +394 MiB |   16.76x |      +1576% |

### large-few cold-create at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              1.085 s |                4.8 s |   +3.715 s |   4.424x |   +342.396% |
| Billed duration   |              1.122 s |              5.221 s |   +4.099 s |   4.653x |    +365.33% |
| Init duration     |              0.039 s |               0.42 s |   +0.381 s |  10.769x |   +976.923% |
| Local wall time   |             72.215 s |             73.342 s |   +1.127 s |   1.016x |     +1.561% |
| CDK deploy time   |              52.93 s |              58.59 s |    +5.66 s |   1.107x |    +10.693% |
| Max memory        |              126 MiB |              450 MiB |   +324 MiB |   3.571x |   +257.143% |

### large-few unchanged-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.154 s |              4.862 s |   +4.708 s |  31.571x |  +3057.143% |
| Billed duration   |              0.192 s |              5.284 s |   +5.092 s |  27.521x |  +2652.083% |
| Init duration     |              0.039 s |              0.411 s |   +0.372 s |  10.538x |   +953.846% |
| Local wall time   |             32.601 s |             36.843 s |   +4.242 s |    1.13x |    +13.012% |
| CDK deploy time   |              18.26 s |              23.58 s |    +5.32 s |   1.291x |    +29.135% |
| Max memory        |               20 MiB |              449 MiB |   +429 MiB |   22.45x |      +2145% |

### large-few changed-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.334 s |               4.92 s |   +4.586 s |  14.731x |  +1373.054% |
| Billed duration   |              0.375 s |              5.369 s |   +4.994 s |  14.317x |  +1331.733% |
| Init duration     |               0.04 s |              0.427 s |   +0.387 s |  10.675x |     +967.5% |
| Local wall time   |             38.725 s |             42.253 s |   +3.528 s |   1.091x |      +9.11% |
| CDK deploy time   |              18.36 s |              23.58 s |    +5.22 s |   1.284x |    +28.431% |
| Max memory        |               26 MiB |              450 MiB |   +424 MiB |  17.308x |  +1630.769% |

### large-few pruned-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.407 s |              4.652 s |   +4.245 s |   11.43x |  +1042.998% |
| Billed duration   |              0.447 s |              5.057 s |    +4.61 s |  11.313x |   +1031.32% |
| Init duration     |               0.04 s |              0.405 s |   +0.365 s |  10.125x |     +912.5% |
| Local wall time   |             38.438 s |             42.366 s |   +3.928 s |   1.102x |    +10.219% |
| CDK deploy time   |              18.48 s |              23.72 s |    +5.24 s |   1.284x |    +28.355% |
| Max memory        |               26 MiB |              419 MiB |   +393 MiB |  16.115x |  +1511.538% |

### mixed cold-create at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              1.022 s |              9.359 s |   +8.337 s |   9.158x |   +815.753% |
| Billed duration   |              1.061 s |              9.742 s |   +8.681 s |   9.182x |    +818.19% |
| Init duration     |              0.039 s |              0.398 s |   +0.359 s |  10.205x |   +920.513% |
| Local wall time   |             69.847 s |             77.466 s |   +7.619 s |   1.109x |    +10.908% |
| CDK deploy time   |              55.48 s |              60.95 s |    +5.47 s |   1.099x |     +9.859% |
| Max memory        |               72 MiB |              286 MiB |   +214 MiB |   3.972x |   +297.222% |

### mixed unchanged-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.194 s |              9.679 s |   +9.485 s |  49.892x |  +4889.175% |
| Billed duration   |              0.233 s |             10.099 s |   +9.866 s |  43.343x |  +4234.335% |
| Init duration     |              0.038 s |              0.427 s |   +0.389 s |  11.237x |  +1023.684% |
| Local wall time   |              32.37 s |             47.032 s |  +14.662 s |   1.453x |    +45.295% |
| CDK deploy time   |              18.24 s |              28.84 s |    +10.6 s |   1.581x |    +58.114% |
| Max memory        |               20 MiB |              285 MiB |   +265 MiB |   14.25x |      +1325% |

### mixed changed-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.332 s |              9.752 s |    +9.42 s |  29.373x |  +2837.349% |
| Billed duration   |              0.371 s |             10.156 s |   +9.785 s |  27.375x |  +2637.466% |
| Init duration     |              0.038 s |              0.412 s |   +0.374 s |  10.842x |   +984.211% |
| Local wall time   |             37.808 s |             47.503 s |   +9.695 s |   1.256x |    +25.643% |
| CDK deploy time   |              18.41 s |               28.9 s |   +10.49 s |    1.57x |     +56.98% |
| Max memory        |               23 MiB |              285 MiB |   +262 MiB |  12.391x |   +1139.13% |

### mixed pruned-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |               0.58 s |              9.407 s |   +8.827 s |  16.219x |  +1521.897% |
| Billed duration   |              0.619 s |              9.834 s |   +9.215 s |  15.887x |  +1488.691% |
| Init duration     |              0.038 s |              0.412 s |   +0.374 s |  10.842x |   +984.211% |
| Local wall time   |             38.032 s |             47.516 s |   +9.484 s |   1.249x |    +24.937% |
| CDK deploy time   |              18.46 s |              28.96 s |    +10.5 s |   1.569x |     +56.88% |
| Max memory        |               23 MiB |              278 MiB |   +255 MiB |  12.087x |  +1108.696% |

### mixed cold-create at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.656 s |              5.241 s |   +4.585 s |   7.989x |   +698.933% |
| Billed duration   |              0.695 s |              5.658 s |   +4.963 s |   8.141x |   +714.101% |
| Init duration     |              0.039 s |              0.427 s |   +0.388 s |  10.949x |   +994.872% |
| Local wall time   |             68.499 s |             73.648 s |   +5.149 s |   1.075x |     +7.517% |
| CDK deploy time   |              52.94 s |              58.49 s |    +5.55 s |   1.105x |    +10.484% |
| Max memory        |               75 MiB |              286 MiB |   +211 MiB |   3.813x |   +281.333% |

### mixed unchanged-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.165 s |               5.42 s |   +5.255 s |  32.848x |  +3184.848% |
| Billed duration   |              0.199 s |               5.85 s |   +5.651 s |  29.397x |  +2839.698% |
| Init duration     |               0.04 s |              0.422 s |   +0.382 s |   10.55x |       +955% |
| Local wall time   |             33.819 s |             36.828 s |   +3.009 s |   1.089x |     +8.897% |
| CDK deploy time   |              18.24 s |              23.56 s |    +5.32 s |   1.292x |    +29.167% |
| Max memory        |               20 MiB |              286 MiB |   +266 MiB |    14.3x |      +1330% |

### mixed changed-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.293 s |              5.501 s |   +5.208 s |  18.775x |  +1777.474% |
| Billed duration   |              0.333 s |              5.937 s |   +5.604 s |  17.829x |  +1682.883% |
| Init duration     |               0.04 s |              0.408 s |   +0.368 s |    10.2x |       +920% |
| Local wall time   |             37.568 s |             42.364 s |   +4.796 s |   1.128x |    +12.766% |
| CDK deploy time   |              18.38 s |              23.69 s |    +5.31 s |   1.289x |     +28.89% |
| Max memory        |               23 MiB |              288 MiB |   +265 MiB |  12.522x |  +1152.174% |

### mixed pruned-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.561 s |              5.355 s |   +4.794 s |   9.545x |   +854.545% |
| Billed duration   |                0.6 s |               5.78 s |    +5.18 s |   9.633x |   +863.333% |
| Init duration     |              0.039 s |              0.427 s |   +0.388 s |  10.949x |   +994.872% |
| Local wall time   |             37.068 s |             42.464 s |   +5.396 s |   1.146x |    +14.557% |
| CDK deploy time   |              18.45 s |              23.68 s |    +5.23 s |   1.283x |    +28.347% |
| Max memory        |               23 MiB |              278 MiB |   +255 MiB |  12.087x |  +1108.696% |

### tiny-many cold-create at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              2.388 s |              24.09 s |  +21.702 s |  10.088x |   +908.794% |
| Billed duration   |              2.427 s |             24.493 s |  +22.066 s |  10.092x |   +909.188% |
| Init duration     |              0.038 s |              0.403 s |   +0.365 s |  10.605x |   +960.526% |
| Local wall time   |             68.533 s |             89.108 s |  +20.575 s |     1.3x |    +30.022% |
| CDK deploy time   |               55.6 s |              76.52 s |   +20.92 s |   1.376x |    +37.626% |
| Max memory        |               32 MiB |              225 MiB |   +193 MiB |   7.031x |   +603.125% |

### tiny-many unchanged-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.351 s |             26.356 s |  +26.005 s |  75.088x |  +7408.832% |
| Billed duration   |              0.389 s |             26.759 s |   +26.37 s |  68.789x |   +6778.92% |
| Init duration     |              0.037 s |              0.403 s |   +0.366 s |  10.892x |   +989.189% |
| Local wall time   |             31.829 s |             63.728 s |  +31.899 s |   2.002x |    +100.22% |
| CDK deploy time   |              18.28 s |              47.91 s |   +29.63 s |   2.621x |    +162.09% |
| Max memory        |               24 MiB |              222 MiB |   +198 MiB |    9.25x |       +825% |

### tiny-many changed-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.424 s |             26.403 s |  +25.979 s |  62.271x |  +6127.123% |
| Billed duration   |              0.458 s |              26.81 s |  +26.352 s |  58.537x |  +5753.712% |
| Init duration     |              0.038 s |              0.407 s |   +0.369 s |  10.711x |   +971.053% |
| Local wall time   |             37.495 s |               66.2 s |  +28.705 s |   1.766x |    +76.557% |
| CDK deploy time   |              18.35 s |              47.96 s |   +29.61 s |   2.614x |   +161.362% |
| Max memory        |               24 MiB |              222 MiB |   +198 MiB |    9.25x |       +825% |

### tiny-many pruned-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.797 s |             25.372 s |  +24.575 s |  31.834x |  +3083.438% |
| Billed duration   |              0.836 s |              25.77 s |  +24.934 s |  30.825x |  +2982.536% |
| Init duration     |              0.038 s |              0.403 s |   +0.365 s |  10.605x |   +960.526% |
| Local wall time   |             32.148 s |             68.936 s |  +36.788 s |   2.144x |   +114.433% |
| CDK deploy time   |              18.45 s |              50.11 s |   +31.66 s |   2.716x |   +171.599% |
| Max memory        |               24 MiB |              221 MiB |   +197 MiB |   9.208x |   +820.833% |

### tiny-many cold-create at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              1.318 s |             14.296 s |  +12.978 s |  10.847x |   +984.674% |
| Billed duration   |              1.358 s |             14.732 s |  +13.374 s |  10.848x |   +984.831% |
| Init duration     |               0.04 s |              0.433 s |   +0.393 s |  10.825x |     +982.5% |
| Local wall time   |             68.559 s |             78.616 s |  +10.057 s |   1.147x |    +14.669% |
| CDK deploy time   |              55.58 s |              66.02 s |   +10.44 s |   1.188x |    +18.784% |
| Max memory        |               36 MiB |              227 MiB |   +191 MiB |   6.306x |   +530.556% |

### tiny-many unchanged-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.283 s |             14.586 s |  +14.303 s |  51.541x |  +5054.064% |
| Billed duration   |              0.323 s |             15.013 s |   +14.69 s |   46.48x |  +4547.988% |
| Init duration     |              0.039 s |              0.427 s |   +0.388 s |  10.949x |   +994.872% |
| Local wall time   |             32.015 s |             47.895 s |   +15.88 s |   1.496x |    +49.602% |
| CDK deploy time   |              18.27 s |              34.53 s |   +16.26 s |    1.89x |    +88.998% |
| Max memory        |               23 MiB |              225 MiB |   +202 MiB |   9.783x |   +878.261% |

### tiny-many changed-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.418 s |             14.886 s |  +14.468 s |  35.612x |  +3461.244% |
| Billed duration   |               0.46 s |             15.333 s |  +14.873 s |  33.333x |  +3233.261% |
| Init duration     |               0.04 s |               0.43 s |    +0.39 s |   10.75x |       +975% |
| Local wall time   |             37.203 s |             53.237 s |  +16.034 s |   1.431x |    +43.099% |
| CDK deploy time   |              18.36 s |              34.49 s |   +16.13 s |   1.879x |    +87.854% |
| Max memory        |               23 MiB |              225 MiB |   +202 MiB |   9.783x |   +878.261% |

### tiny-many pruned-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.747 s |             14.349 s |  +13.602 s |  19.209x |  +1820.884% |
| Billed duration   |              0.787 s |             14.776 s |  +13.989 s |  18.775x |   +1777.51% |
| Init duration     |               0.04 s |              0.396 s |   +0.356 s |     9.9x |       +890% |
| Local wall time   |             36.849 s |             53.476 s |  +16.627 s |   1.451x |    +45.122% |
| CDK deploy time   |              18.44 s |              34.84 s |    +16.4 s |   1.889x |    +88.937% |
| Max memory        |               23 MiB |              225 MiB |   +202 MiB |   9.783x |   +878.261% |

## Metric Tables

### Provider duration

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      8.959 |  8.779 |  8.962 |   0.183 |   8.558 |   9.034 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      8.745 |  8.485 |  8.854 |   0.369 |   8.459 |   8.959 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      8.539 |  8.435 |  8.776 |   0.341 |   8.365 |   8.842 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      8.485 |  8.453 |  8.492 |   0.039 |   8.446 |   8.673 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      1.613 |  1.585 |  1.642 |   0.057 |   1.569 |   1.796 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.186 |  0.182 |  0.188 |   0.006 |   0.178 |   0.195 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.397 |  0.395 |   0.41 |   0.015 |   0.385 |    0.42 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.464 |  0.458 |  0.476 |   0.018 |   0.449 |   0.506 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |        4.8 |  4.788 |  4.821 |   0.033 |   4.637 |   4.862 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      4.862 |  4.778 |  4.933 |   0.155 |    4.75 |    5.56 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |       4.92 |   4.89 |  4.989 |   0.099 |   4.739 |   5.031 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      4.652 |  4.581 |  4.742 |   0.161 |   4.491 |   4.909 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      1.085 |  1.074 |  1.105 |   0.031 |   1.065 |   1.154 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.154 |  0.152 |  0.155 |   0.003 |   0.151 |   0.158 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.334 |  0.321 |  0.338 |   0.017 |   0.318 |   0.487 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.407 |  0.404 |  0.427 |   0.023 |   0.397 |   0.564 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      9.359 |  9.179 |  9.502 |   0.323 |   9.083 |   9.539 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      9.679 |  9.547 |  9.697 |    0.15 |   9.515 |   9.858 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      9.752 |  9.483 |  9.823 |    0.34 |   6.956 |  10.145 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      9.407 |  9.362 |  9.681 |   0.319 |   9.038 |   9.753 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      1.022 |  1.014 |  1.089 |   0.075 |   0.994 |    1.13 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.194 |  0.193 |  0.196 |   0.003 |   0.187 |   0.217 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.332 |  0.323 |  0.336 |   0.013 |   0.316 |   0.483 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |       0.58 |   0.56 |  0.598 |   0.038 |   0.555 |   0.744 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      5.241 |  5.196 |  5.332 |   0.136 |   5.065 |   5.355 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |       5.42 |  5.269 |  5.483 |   0.214 |   5.252 |   5.621 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      5.501 |  5.426 |  5.611 |   0.185 |   5.199 |   5.636 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      5.355 |  5.314 |  5.359 |   0.045 |    5.28 |   5.366 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.656 |  0.647 |   0.67 |   0.023 |   0.631 |   0.742 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.165 |  0.159 |  0.169 |    0.01 |   0.155 |   0.219 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.293 |  0.293 |  0.304 |   0.011 |   0.289 |   0.305 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.561 |  0.539 |  0.576 |   0.037 |   0.535 |   0.603 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      24.09 |  23.57 | 24.356 |   0.786 |  23.399 |  25.386 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     26.356 |   26.1 | 27.273 |   1.173 |  23.921 |  28.209 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     26.403 | 24.935 | 27.253 |   2.318 |  16.276 |  27.676 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |     25.372 | 24.198 | 25.528 |    1.33 |  19.497 |  25.565 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      2.388 |  2.388 |    2.4 |   0.012 |   2.332 |   2.426 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.351 |  0.325 |   0.36 |   0.035 |   0.318 |   0.377 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.424 |  0.401 |  0.437 |   0.036 |    0.39 |   0.487 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.797 |  0.739 |  0.812 |   0.073 |   0.739 |   0.873 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |     14.296 | 14.066 | 14.397 |   0.331 |  13.936 |  14.837 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |     14.586 | 14.476 | 14.694 |   0.218 |  13.851 |  15.043 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |     14.886 | 14.654 | 15.058 |   0.404 |  13.788 |  15.383 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |     14.349 | 13.964 | 14.402 |   0.438 |  10.684 |  14.513 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      1.318 |  1.312 |  1.349 |   0.037 |   1.312 |   1.393 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.283 |   0.28 |   0.29 |    0.01 |   0.265 |   0.296 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.418 |  0.383 |  0.437 |   0.054 |   0.369 |   0.484 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.747 |  0.726 |  0.747 |   0.021 |   0.682 |   0.785 |

```text
large-few cold-create 1024//adaptive aws         | ########## 8.959 s
large-few unchanged-update 1024//adaptive aws    | ########## 8.745 s
large-few changed-update 1024//adaptive aws      | ########## 8.539 s
large-few pruned-update 1024//adaptive aws       | ########## 8.485 s
large-few cold-create 1024/32/adaptive shin      | ## 1.613 s
large-few unchanged-update 1024/32/adaptive shin | # 0.186 s
large-few changed-update 1024/32/adaptive shin   | # 0.397 s
large-few pruned-update 1024/32/adaptive shin    | # 0.464 s
large-few cold-create 2048//adaptive aws         | ##### 4.8 s
large-few unchanged-update 2048//adaptive aws    | ###### 4.862 s
large-few changed-update 2048//adaptive aws      | ###### 4.92 s
large-few pruned-update 2048//adaptive aws       | ##### 4.652 s
large-few cold-create 2048/64/adaptive shin      | # 1.085 s
large-few unchanged-update 2048/64/adaptive shin | # 0.154 s
large-few changed-update 2048/64/adaptive shin   | # 0.334 s
large-few pruned-update 2048/64/adaptive shin    | # 0.407 s
mixed cold-create 1024//adaptive aws             | ########### 9.359 s
mixed unchanged-update 1024//adaptive aws        | ########### 9.679 s
mixed changed-update 1024//adaptive aws          | ########### 9.752 s
mixed pruned-update 1024//adaptive aws           | ########### 9.407 s
mixed cold-create 1024/32/adaptive shin          | # 1.022 s
mixed unchanged-update 1024/32/adaptive shin     | # 0.194 s
mixed changed-update 1024/32/adaptive shin       | # 0.332 s
mixed pruned-update 1024/32/adaptive shin        | # 0.58 s
mixed cold-create 2048//adaptive aws             | ###### 5.241 s
mixed unchanged-update 2048//adaptive aws        | ###### 5.42 s
mixed changed-update 2048//adaptive aws          | ###### 5.501 s
mixed pruned-update 2048//adaptive aws           | ###### 5.355 s
mixed cold-create 2048/64/adaptive shin          | # 0.656 s
mixed unchanged-update 2048/64/adaptive shin     | # 0.165 s
mixed changed-update 2048/64/adaptive shin       | # 0.293 s
mixed pruned-update 2048/64/adaptive shin        | # 0.561 s
tiny-many cold-create 1024//adaptive aws         | ########################### 24.09 s
tiny-many unchanged-update 1024//adaptive aws    | ############################## 26.356 s
tiny-many changed-update 1024//adaptive aws      | ############################## 26.403 s
tiny-many pruned-update 1024//adaptive aws       | ############################# 25.372 s
tiny-many cold-create 1024/32/adaptive shin      | ### 2.388 s
tiny-many unchanged-update 1024/32/adaptive shin | # 0.351 s
tiny-many changed-update 1024/32/adaptive shin   | # 0.424 s
tiny-many pruned-update 1024/32/adaptive shin    | # 0.797 s
tiny-many cold-create 2048//adaptive aws         | ################ 14.296 s
tiny-many unchanged-update 2048//adaptive aws    | ################# 14.586 s
tiny-many changed-update 2048//adaptive aws      | ################# 14.886 s
tiny-many pruned-update 2048//adaptive aws       | ################ 14.349 s
tiny-many cold-create 2048/64/adaptive shin      | # 1.318 s
tiny-many unchanged-update 2048/64/adaptive shin | # 0.283 s
tiny-many changed-update 2048/64/adaptive shin   | # 0.418 s
tiny-many pruned-update 2048/64/adaptive shin    | # 0.747 s
```

### Billed duration

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      9.391 |  9.221 |  9.391 |    0.17 |   8.961 |   9.495 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      9.185 |  8.889 |  9.293 |   0.404 |   8.855 |   9.378 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      8.937 |  8.815 |  9.202 |   0.387 |    8.77 |   9.262 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      8.914 |   8.91 |  8.956 |   0.046 |   8.848 |   9.095 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      1.653 |  1.624 |  1.681 |   0.057 |   1.606 |   1.834 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.225 |   0.22 |   0.23 |    0.01 |   0.216 |   0.232 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.435 |  0.434 |  0.451 |   0.017 |   0.422 |   0.459 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.502 |  0.497 |  0.515 |   0.018 |   0.489 |   0.539 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      5.221 |  5.191 |  5.262 |   0.071 |   5.034 |   5.323 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      5.284 |   5.17 |   5.34 |    0.17 |   5.161 |    6.06 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      5.369 |  5.303 |  5.417 |   0.114 |   5.165 |   5.462 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      5.057 |  4.987 |  5.156 |   0.169 |   4.871 |   5.342 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      1.122 |  1.114 |  1.149 |   0.035 |   1.104 |   1.194 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.192 |  0.191 |  0.193 |   0.002 |    0.19 |   0.201 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.375 |  0.361 |  0.377 |   0.016 |   0.359 |   0.526 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.447 |  0.442 |  0.469 |   0.027 |   0.437 |   0.604 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      9.742 |  9.577 |  9.908 |   0.331 |   9.481 |   9.987 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     10.099 |  9.952 | 10.133 |   0.181 |   9.951 |  10.286 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     10.156 |  9.895 | 10.247 |   0.352 |   7.243 |  10.571 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      9.834 |  9.753 | 10.108 |   0.355 |   9.437 |  10.166 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      1.061 |  1.055 |  1.129 |   0.074 |   1.034 |   1.167 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.233 |  0.231 |  0.233 |   0.002 |   0.225 |   0.256 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.371 |  0.363 |  0.377 |   0.014 |   0.354 |   0.519 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.619 |    0.6 |  0.636 |   0.036 |   0.586 |    0.78 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      5.658 |  5.623 |  5.783 |    0.16 |   5.455 |   5.884 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |       5.85 |  5.692 |  5.919 |   0.227 |   5.636 |   6.029 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      5.937 |  5.835 |  6.014 |   0.179 |   5.583 |   6.062 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |       5.78 |  5.742 |  5.789 |   0.047 |   5.688 |   5.793 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.695 |  0.686 |   0.71 |   0.024 |    0.67 |   0.784 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.199 |  0.196 |   0.21 |   0.014 |   0.196 |    0.27 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.333 |  0.333 |  0.342 |   0.009 |   0.329 |   0.345 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |        0.6 |  0.577 |  0.616 |   0.039 |   0.574 |   0.643 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     24.493 | 23.983 | 24.757 |   0.774 |  23.802 |  25.802 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     26.759 | 26.624 |  27.67 |   1.046 |  24.332 |  28.613 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      26.81 | 25.318 | 27.663 |   2.345 |  16.559 |   28.09 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      25.77 | 24.601 |  25.94 |   1.339 |  19.788 |  25.996 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      2.427 |  2.426 |  2.439 |   0.013 |   2.371 |   2.465 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.389 |  0.362 |  0.398 |   0.036 |   0.356 |   0.415 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.458 |  0.439 |  0.475 |   0.036 |   0.429 |   0.525 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.836 |  0.786 |  0.854 |   0.068 |   0.775 |    0.91 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |     14.732 | 14.476 | 14.831 |   0.355 |  14.383 |  15.268 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |     15.013 | 14.908 | 15.139 |   0.231 |  14.264 |  15.451 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |     15.333 | 15.063 | 15.521 |   0.458 |  14.161 |  15.814 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |     14.776 |  14.36 | 14.812 |   0.452 |  10.969 |  14.907 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      1.358 |  1.352 |  1.394 |   0.042 |   1.351 |   1.431 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.323 |  0.318 |  0.323 |   0.005 |   0.305 |   0.335 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |       0.46 |  0.422 |  0.477 |   0.055 |    0.41 |   0.525 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.787 |  0.766 |  0.789 |   0.023 |   0.715 |   0.827 |

```text
large-few cold-create 1024//adaptive aws         | ########### 9.391 s
large-few unchanged-update 1024//adaptive aws    | ########## 9.185 s
large-few changed-update 1024//adaptive aws      | ########## 8.937 s
large-few pruned-update 1024//adaptive aws       | ########## 8.914 s
large-few cold-create 1024/32/adaptive shin      | ## 1.653 s
large-few unchanged-update 1024/32/adaptive shin | # 0.225 s
large-few changed-update 1024/32/adaptive shin   | # 0.435 s
large-few pruned-update 1024/32/adaptive shin    | # 0.502 s
large-few cold-create 2048//adaptive aws         | ###### 5.221 s
large-few unchanged-update 2048//adaptive aws    | ###### 5.284 s
large-few changed-update 2048//adaptive aws      | ###### 5.369 s
large-few pruned-update 2048//adaptive aws       | ###### 5.057 s
large-few cold-create 2048/64/adaptive shin      | # 1.122 s
large-few unchanged-update 2048/64/adaptive shin | # 0.192 s
large-few changed-update 2048/64/adaptive shin   | # 0.375 s
large-few pruned-update 2048/64/adaptive shin    | # 0.447 s
mixed cold-create 1024//adaptive aws             | ########### 9.742 s
mixed unchanged-update 1024//adaptive aws        | ########### 10.099 s
mixed changed-update 1024//adaptive aws          | ########### 10.156 s
mixed pruned-update 1024//adaptive aws           | ########### 9.834 s
mixed cold-create 1024/32/adaptive shin          | # 1.061 s
mixed unchanged-update 1024/32/adaptive shin     | # 0.233 s
mixed changed-update 1024/32/adaptive shin       | # 0.371 s
mixed pruned-update 1024/32/adaptive shin        | # 0.619 s
mixed cold-create 2048//adaptive aws             | ###### 5.658 s
mixed unchanged-update 2048//adaptive aws        | ####### 5.85 s
mixed changed-update 2048//adaptive aws          | ####### 5.937 s
mixed pruned-update 2048//adaptive aws           | ###### 5.78 s
mixed cold-create 2048/64/adaptive shin          | # 0.695 s
mixed unchanged-update 2048/64/adaptive shin     | # 0.199 s
mixed changed-update 2048/64/adaptive shin       | # 0.333 s
mixed pruned-update 2048/64/adaptive shin        | # 0.6 s
tiny-many cold-create 1024//adaptive aws         | ########################### 24.493 s
tiny-many unchanged-update 1024//adaptive aws    | ############################## 26.759 s
tiny-many changed-update 1024//adaptive aws      | ############################## 26.81 s
tiny-many pruned-update 1024//adaptive aws       | ############################# 25.77 s
tiny-many cold-create 1024/32/adaptive shin      | ### 2.427 s
tiny-many unchanged-update 1024/32/adaptive shin | # 0.389 s
tiny-many changed-update 1024/32/adaptive shin   | # 0.458 s
tiny-many pruned-update 1024/32/adaptive shin    | # 0.836 s
tiny-many cold-create 2048//adaptive aws         | ################ 14.732 s
tiny-many unchanged-update 2048//adaptive aws    | ################# 15.013 s
tiny-many changed-update 2048//adaptive aws      | ################# 15.333 s
tiny-many pruned-update 2048//adaptive aws       | ################# 14.776 s
tiny-many cold-create 2048/64/adaptive shin      | ## 1.358 s
tiny-many unchanged-update 2048/64/adaptive shin | # 0.323 s
tiny-many changed-update 2048/64/adaptive shin   | # 0.46 s
tiny-many pruned-update 2048/64/adaptive shin    | # 0.787 s
```

### Init duration

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      0.431 |  0.428 |  0.442 |   0.014 |   0.403 |    0.46 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      0.419 |  0.403 |  0.438 |   0.035 |   0.395 |    0.44 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      0.405 |  0.398 |  0.419 |   0.021 |    0.38 |   0.425 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      0.428 |  0.422 |  0.456 |   0.034 |   0.402 |   0.464 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      0.039 |  0.037 |  0.039 |   0.002 |   0.036 |   0.039 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.038 |  0.038 |       0 |   0.037 |   0.042 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.038 |  0.038 |       0 |   0.037 |   0.041 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.038 |  0.039 |   0.001 |   0.032 |    0.04 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |       0.42 |  0.403 |   0.44 |   0.037 |   0.396 |    0.46 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      0.411 |  0.406 |  0.422 |   0.016 |   0.391 |     0.5 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      0.427 |  0.425 |   0.43 |   0.005 |   0.413 |   0.449 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      0.405 |  0.404 |  0.414 |    0.01 |    0.38 |   0.432 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.039 |   0.04 |   0.001 |   0.037 |   0.044 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.038 |  0.039 |   0.001 |   0.037 |   0.043 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |       0.04 |  0.039 |   0.04 |   0.001 |   0.039 |    0.04 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |       0.04 |  0.039 |   0.04 |   0.001 |   0.038 |   0.041 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      0.398 |  0.397 |  0.405 |   0.008 |   0.383 |   0.447 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      0.427 |   0.42 |  0.435 |   0.015 |   0.404 |   0.435 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      0.412 |  0.403 |  0.424 |   0.021 |   0.287 |   0.425 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      0.412 |  0.398 |  0.426 |   0.028 |   0.391 |   0.426 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      0.039 |  0.039 |  0.039 |       0 |   0.036 |    0.04 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.038 |  0.038 |       0 |   0.036 |   0.039 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.038 |   0.04 |   0.002 |   0.036 |   0.041 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.036 |  0.039 |   0.003 |   0.031 |   0.039 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      0.427 |  0.417 |  0.427 |    0.01 |    0.39 |   0.551 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      0.422 |  0.407 |   0.43 |   0.023 |   0.383 |   0.436 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      0.408 |  0.403 |  0.425 |   0.022 |   0.383 |   0.435 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      0.427 |  0.421 |  0.427 |   0.006 |   0.407 |   0.434 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.039 |   0.04 |   0.001 |   0.038 |   0.042 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |       0.04 |   0.04 |   0.04 |       0 |   0.031 |    0.05 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |       0.04 |   0.04 |   0.04 |       0 |   0.037 |    0.04 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.039 |  0.039 |       0 |   0.037 |   0.039 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      0.403 |  0.402 |  0.413 |   0.011 |   0.401 |   0.415 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      0.403 |  0.402 |  0.411 |   0.009 |   0.397 |   0.524 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      0.407 |  0.383 |   0.41 |   0.027 |   0.282 |   0.414 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      0.403 |  0.397 |  0.411 |   0.014 |    0.29 |    0.43 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.038 |  0.038 |       0 |   0.038 |   0.039 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.037 |  0.037 |  0.037 |       0 |   0.037 |   0.038 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.037 |  0.038 |   0.001 |   0.033 |   0.038 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.038 |  0.037 |  0.042 |   0.005 |   0.036 |   0.046 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      0.433 |  0.431 |  0.436 |   0.005 |    0.41 |   0.446 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      0.427 |  0.413 |  0.432 |   0.019 |   0.407 |   0.445 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |       0.43 |  0.408 |  0.446 |   0.038 |   0.373 |   0.462 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      0.396 |  0.394 |  0.409 |   0.015 |   0.285 |   0.427 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |       0.04 |  0.039 |   0.04 |   0.001 |   0.037 |   0.045 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.038 |   0.04 |   0.002 |   0.033 |    0.04 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |       0.04 |   0.04 |  0.041 |   0.001 |   0.039 |   0.041 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |       0.04 |   0.04 |  0.041 |   0.001 |   0.033 |   0.041 |

```text
large-few cold-create 1024//adaptive aws         | ############################## 0.431 s
large-few unchanged-update 1024//adaptive aws    | ############################# 0.419 s
large-few changed-update 1024//adaptive aws      | ############################ 0.405 s
large-few pruned-update 1024//adaptive aws       | ############################## 0.428 s
large-few cold-create 1024/32/adaptive shin      | ### 0.039 s
large-few unchanged-update 1024/32/adaptive shin | ### 0.038 s
large-few changed-update 1024/32/adaptive shin   | ### 0.038 s
large-few pruned-update 1024/32/adaptive shin    | ### 0.038 s
large-few cold-create 2048//adaptive aws         | ############################# 0.42 s
large-few unchanged-update 2048//adaptive aws    | ############################ 0.411 s
large-few changed-update 2048//adaptive aws      | ############################## 0.427 s
large-few pruned-update 2048//adaptive aws       | ############################ 0.405 s
large-few cold-create 2048/64/adaptive shin      | ### 0.039 s
large-few unchanged-update 2048/64/adaptive shin | ### 0.039 s
large-few changed-update 2048/64/adaptive shin   | ### 0.04 s
large-few pruned-update 2048/64/adaptive shin    | ### 0.04 s
mixed cold-create 1024//adaptive aws             | ############################ 0.398 s
mixed unchanged-update 1024//adaptive aws        | ############################## 0.427 s
mixed changed-update 1024//adaptive aws          | ############################# 0.412 s
mixed pruned-update 1024//adaptive aws           | ############################# 0.412 s
mixed cold-create 1024/32/adaptive shin          | ### 0.039 s
mixed unchanged-update 1024/32/adaptive shin     | ### 0.038 s
mixed changed-update 1024/32/adaptive shin       | ### 0.038 s
mixed pruned-update 1024/32/adaptive shin        | ### 0.038 s
mixed cold-create 2048//adaptive aws             | ############################## 0.427 s
mixed unchanged-update 2048//adaptive aws        | ############################# 0.422 s
mixed changed-update 2048//adaptive aws          | ############################ 0.408 s
mixed pruned-update 2048//adaptive aws           | ############################## 0.427 s
mixed cold-create 2048/64/adaptive shin          | ### 0.039 s
mixed unchanged-update 2048/64/adaptive shin     | ### 0.04 s
mixed changed-update 2048/64/adaptive shin       | ### 0.04 s
mixed pruned-update 2048/64/adaptive shin        | ### 0.039 s
tiny-many cold-create 1024//adaptive aws         | ############################ 0.403 s
tiny-many unchanged-update 1024//adaptive aws    | ############################ 0.403 s
tiny-many changed-update 1024//adaptive aws      | ############################ 0.407 s
tiny-many pruned-update 1024//adaptive aws       | ############################ 0.403 s
tiny-many cold-create 1024/32/adaptive shin      | ### 0.038 s
tiny-many unchanged-update 1024/32/adaptive shin | ### 0.037 s
tiny-many changed-update 1024/32/adaptive shin   | ### 0.038 s
tiny-many pruned-update 1024/32/adaptive shin    | ### 0.038 s
tiny-many cold-create 2048//adaptive aws         | ############################## 0.433 s
tiny-many unchanged-update 2048//adaptive aws    | ############################## 0.427 s
tiny-many changed-update 2048//adaptive aws      | ############################## 0.43 s
tiny-many pruned-update 2048//adaptive aws       | ########################### 0.396 s
tiny-many cold-create 2048/64/adaptive shin      | ### 0.04 s
tiny-many unchanged-update 2048/64/adaptive shin | ### 0.039 s
tiny-many changed-update 2048/64/adaptive shin   | ### 0.04 s
tiny-many pruned-update 2048/64/adaptive shin    | ### 0.04 s
```

### Local wall time

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     76.719 | 73.867 | 78.859 |   4.992 |  73.773 |  84.426 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     47.386 | 42.339 | 48.116 |   5.777 |  42.085 |  58.651 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     55.438 |  47.89 | 55.724 |   7.834 |  47.859 |   63.63 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      47.85 | 47.828 | 47.995 |   0.167 |  47.711 |  55.146 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |     70.402 | 69.147 | 71.078 |   1.931 |  68.526 |   71.19 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |     36.352 | 32.724 | 37.713 |   4.989 |  32.681 |  38.941 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |     38.959 | 32.878 | 39.015 |   6.137 |  32.821 |  40.548 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |     39.595 | 38.104 | 46.987 |   8.883 |  32.669 |  47.449 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |     73.342 | 73.043 | 73.493 |    0.45 |  67.747 |  75.353 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |     36.843 | 36.828 | 41.507 |   4.679 |  36.717 |  42.624 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |     42.253 | 42.237 | 42.261 |   0.024 |  41.698 |  43.648 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |     42.366 | 42.344 | 42.421 |   0.077 |  41.815 |  49.669 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |     72.215 | 69.493 | 75.578 |   6.085 |  68.924 |  76.301 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |     32.601 | 32.533 | 40.404 |   7.871 |  32.425 |  44.236 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |     38.725 | 38.151 | 39.243 |   1.092 |  37.592 |  41.678 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |     38.438 | 38.162 |  43.19 |   5.028 |  37.963 |  50.678 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     77.466 | 77.412 | 80.507 |   3.095 |  75.957 |   80.56 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     47.032 | 42.064 |  47.31 |   5.246 |  42.045 |  48.698 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     47.503 | 47.133 | 47.598 |   0.465 |  42.305 |  54.484 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |     47.516 | 47.294 | 47.638 |   0.344 |  42.276 |  64.045 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |     69.847 | 69.654 | 70.444 |    0.79 |  65.924 |  74.388 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      32.37 |  32.22 | 36.815 |   4.595 |   32.09 |  38.344 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |     37.808 | 37.614 | 37.847 |   0.233 |  36.854 |  38.488 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |     38.032 | 37.736 | 38.853 |   1.117 |  32.374 |  43.045 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |     73.648 | 73.093 |  74.95 |   1.857 |  67.834 |  75.143 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |     36.828 | 36.822 | 41.702 |    4.88 |  36.685 |  43.263 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |     42.364 | 42.092 |   46.1 |   4.008 |  41.647 |  48.597 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |     42.464 | 42.217 | 44.003 |   1.786 |  36.989 |   47.36 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |     68.499 | 68.071 | 69.152 |   1.081 |  63.037 |  69.275 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |     33.819 | 32.564 | 37.199 |   4.635 |  32.466 |  39.181 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |     37.568 | 37.534 | 38.388 |   0.854 |  37.399 |  42.867 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |     37.068 | 32.294 | 37.555 |   5.261 |  32.254 |  38.363 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     89.108 | 89.081 | 94.938 |   5.857 |  89.047 | 102.572 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     63.728 | 63.422 | 64.111 |   0.689 |  58.022 |   65.39 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |       66.2 | 63.472 | 68.926 |   5.454 |  63.464 |  69.046 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |     68.936 | 60.924 | 69.512 |   8.588 |  59.343 |  72.514 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |     68.533 | 68.354 | 68.645 |   0.291 |  68.072 |   69.54 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |     31.829 | 31.736 | 36.419 |   4.683 |  31.724 |  37.773 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |     37.495 | 37.452 | 42.664 |   5.212 |  37.242 |  43.584 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |     32.148 | 32.022 | 36.938 |   4.916 |  31.994 |  43.779 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |     78.616 | 78.497 | 84.028 |   5.531 |  78.482 |  86.082 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |     47.895 | 47.736 | 52.625 |   4.889 |  47.733 |  53.874 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |     53.237 | 52.857 | 53.268 |   0.411 |  47.852 |  59.857 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |     53.476 | 53.122 | 53.565 |   0.443 |  47.638 |  54.853 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |     68.559 | 68.529 | 68.596 |   0.067 |  68.383 |  69.241 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |     32.015 | 31.784 | 36.485 |   4.701 |   31.76 |  38.196 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |     37.203 | 36.748 |  37.24 |   0.492 |   32.36 |  38.392 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |     36.849 | 32.221 | 37.419 |   5.198 |  32.135 |  38.263 |

```text
large-few cold-create 1024//adaptive aws         | ########################## 76.719 s
large-few unchanged-update 1024//adaptive aws    | ################ 47.386 s
large-few changed-update 1024//adaptive aws      | ################### 55.438 s
large-few pruned-update 1024//adaptive aws       | ################ 47.85 s
large-few cold-create 1024/32/adaptive shin      | ######################## 70.402 s
large-few unchanged-update 1024/32/adaptive shin | ############ 36.352 s
large-few changed-update 1024/32/adaptive shin   | ############# 38.959 s
large-few pruned-update 1024/32/adaptive shin    | ############# 39.595 s
large-few cold-create 2048//adaptive aws         | ######################### 73.342 s
large-few unchanged-update 2048//adaptive aws    | ############ 36.843 s
large-few changed-update 2048//adaptive aws      | ############## 42.253 s
large-few pruned-update 2048//adaptive aws       | ############## 42.366 s
large-few cold-create 2048/64/adaptive shin      | ######################## 72.215 s
large-few unchanged-update 2048/64/adaptive shin | ########### 32.601 s
large-few changed-update 2048/64/adaptive shin   | ############# 38.725 s
large-few pruned-update 2048/64/adaptive shin    | ############# 38.438 s
mixed cold-create 1024//adaptive aws             | ########################## 77.466 s
mixed unchanged-update 1024//adaptive aws        | ################ 47.032 s
mixed changed-update 1024//adaptive aws          | ################ 47.503 s
mixed pruned-update 1024//adaptive aws           | ################ 47.516 s
mixed cold-create 1024/32/adaptive shin          | ######################## 69.847 s
mixed unchanged-update 1024/32/adaptive shin     | ########### 32.37 s
mixed changed-update 1024/32/adaptive shin       | ############# 37.808 s
mixed pruned-update 1024/32/adaptive shin        | ############# 38.032 s
mixed cold-create 2048//adaptive aws             | ######################### 73.648 s
mixed unchanged-update 2048//adaptive aws        | ############ 36.828 s
mixed changed-update 2048//adaptive aws          | ############## 42.364 s
mixed pruned-update 2048//adaptive aws           | ############## 42.464 s
mixed cold-create 2048/64/adaptive shin          | ####################### 68.499 s
mixed unchanged-update 2048/64/adaptive shin     | ########### 33.819 s
mixed changed-update 2048/64/adaptive shin       | ############# 37.568 s
mixed pruned-update 2048/64/adaptive shin        | ############ 37.068 s
tiny-many cold-create 1024//adaptive aws         | ############################## 89.108 s
tiny-many unchanged-update 1024//adaptive aws    | ##################### 63.728 s
tiny-many changed-update 1024//adaptive aws      | ###################### 66.2 s
tiny-many pruned-update 1024//adaptive aws       | ####################### 68.936 s
tiny-many cold-create 1024/32/adaptive shin      | ####################### 68.533 s
tiny-many unchanged-update 1024/32/adaptive shin | ########### 31.829 s
tiny-many changed-update 1024/32/adaptive shin   | ############# 37.495 s
tiny-many pruned-update 1024/32/adaptive shin    | ########### 32.148 s
tiny-many cold-create 2048//adaptive aws         | ########################## 78.616 s
tiny-many unchanged-update 2048//adaptive aws    | ################ 47.895 s
tiny-many changed-update 2048//adaptive aws      | ################## 53.237 s
tiny-many pruned-update 2048//adaptive aws       | ################## 53.476 s
tiny-many cold-create 2048/64/adaptive shin      | ####################### 68.559 s
tiny-many unchanged-update 2048/64/adaptive shin | ########### 32.015 s
tiny-many changed-update 2048/64/adaptive shin   | ############# 37.203 s
tiny-many pruned-update 2048/64/adaptive shin    | ############ 36.849 s
```

### CDK deploy time

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      60.96 |  60.93 |  63.45 |    2.52 |   60.84 |   63.88 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      28.89 |  28.86 |  30.76 |     1.9 |   28.85 |   31.05 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |       28.9 |  28.88 |  30.76 |    1.88 |   28.87 |   31.41 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      28.99 |  28.97 |  31.02 |    2.05 |   28.94 |   31.65 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      55.47 |  52.96 |  55.58 |    2.62 |   52.51 |   55.61 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      18.26 |  18.25 |  19.86 |    1.61 |   18.24 |   20.19 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      18.36 |  18.36 |  19.93 |    1.57 |   18.31 |   20.14 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      20.14 |  18.46 |  20.57 |    2.11 |   18.43 |   23.77 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      58.59 |  57.93 |  60.83 |     2.9 |   55.35 |   61.01 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      23.58 |  23.57 |  25.26 |    1.69 |   23.55 |    25.5 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      23.58 |  23.56 |  25.25 |    1.69 |   23.55 |   25.71 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      23.72 |  23.68 |  25.43 |    1.75 |   23.67 |   26.22 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      52.93 |  52.53 |  55.28 |    2.75 |   50.06 |   55.63 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      18.26 |  18.24 |  19.83 |    1.59 |   18.23 |   20.09 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      18.36 |  18.34 |  19.96 |    1.62 |   18.32 |   20.15 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      18.48 |  18.43 |  20.07 |    1.64 |   18.41 |   20.63 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      60.95 |  60.75 |   63.5 |    2.75 |   60.72 |   63.79 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      28.84 |  28.81 |  30.72 |    1.91 |   28.81 |   31.51 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |       28.9 |  28.89 |   30.7 |    1.81 |   23.55 |   31.17 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      28.96 |  28.95 |  30.92 |    1.97 |   28.93 |   31.68 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      55.48 |  52.88 |   55.5 |    2.62 |   49.98 |      58 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      18.24 |  18.23 |  19.92 |    1.69 |   18.21 |   20.04 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      18.41 |  18.35 |  19.93 |    1.58 |   18.28 |   20.23 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      18.46 |  18.45 |  20.14 |    1.69 |   18.44 |    20.6 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      58.49 |  58.03 |  60.77 |    2.74 |   55.34 |   60.86 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      23.56 |  23.53 |   25.3 |    1.77 |   23.51 |   25.57 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      23.69 |  23.65 |  25.28 |    1.63 |   23.55 |   25.71 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      23.68 |  23.65 |   25.4 |    1.75 |   23.62 |   26.28 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      52.94 |  52.53 |  55.41 |    2.88 |   49.98 |   55.57 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      18.24 |  18.23 |  19.78 |    1.55 |   18.22 |   20.06 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      18.38 |  18.37 |  20.01 |    1.64 |   18.27 |   20.26 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      18.45 |  18.42 |  20.06 |    1.64 |   18.41 |   20.43 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      76.52 |   76.5 |  79.74 |    3.24 |   76.48 |   85.92 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      47.91 |  47.81 |  50.02 |    2.21 |   44.71 |   50.06 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      47.96 |  44.73 |  50.03 |     5.3 |   36.15 |   50.12 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      50.11 |  42.73 |  50.13 |     7.4 |   41.95 |   50.16 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |       55.6 |   52.9 |  55.62 |    2.72 |   52.49 |   55.66 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      18.28 |  18.24 |  19.82 |    1.58 |   18.23 |   20.13 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      18.35 |  18.34 |  19.94 |     1.6 |   18.32 |   20.05 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      18.45 |  18.45 |  20.11 |    1.66 |   18.43 |   20.62 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      66.02 |  65.98 |  68.94 |    2.96 |   65.94 |   69.51 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      34.53 |  34.49 |  36.16 |    1.67 |   34.44 |   36.66 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      34.49 |  34.48 |  36.23 |    1.75 |   34.46 |    36.6 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      34.84 |   34.8 |  36.49 |    1.69 |   28.95 |   37.18 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      55.58 |  53.04 |  55.62 |    2.58 |   52.52 |   55.64 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      18.27 |  18.27 |   19.8 |    1.53 |   18.25 |   20.25 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      18.36 |  18.34 |  19.91 |    1.57 |   18.32 |   20.21 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      18.44 |  18.44 |  20.13 |    1.69 |   18.43 |   20.34 |

```text
large-few cold-create 1024//adaptive aws         | ######################## 60.96 s
large-few unchanged-update 1024//adaptive aws    | ########### 28.89 s
large-few changed-update 1024//adaptive aws      | ########### 28.9 s
large-few pruned-update 1024//adaptive aws       | ########### 28.99 s
large-few cold-create 1024/32/adaptive shin      | ###################### 55.47 s
large-few unchanged-update 1024/32/adaptive shin | ####### 18.26 s
large-few changed-update 1024/32/adaptive shin   | ####### 18.36 s
large-few pruned-update 1024/32/adaptive shin    | ######## 20.14 s
large-few cold-create 2048//adaptive aws         | ####################### 58.59 s
large-few unchanged-update 2048//adaptive aws    | ######### 23.58 s
large-few changed-update 2048//adaptive aws      | ######### 23.58 s
large-few pruned-update 2048//adaptive aws       | ######### 23.72 s
large-few cold-create 2048/64/adaptive shin      | ##################### 52.93 s
large-few unchanged-update 2048/64/adaptive shin | ####### 18.26 s
large-few changed-update 2048/64/adaptive shin   | ####### 18.36 s
large-few pruned-update 2048/64/adaptive shin    | ####### 18.48 s
mixed cold-create 1024//adaptive aws             | ######################## 60.95 s
mixed unchanged-update 1024//adaptive aws        | ########### 28.84 s
mixed changed-update 1024//adaptive aws          | ########### 28.9 s
mixed pruned-update 1024//adaptive aws           | ########### 28.96 s
mixed cold-create 1024/32/adaptive shin          | ###################### 55.48 s
mixed unchanged-update 1024/32/adaptive shin     | ####### 18.24 s
mixed changed-update 1024/32/adaptive shin       | ####### 18.41 s
mixed pruned-update 1024/32/adaptive shin        | ####### 18.46 s
mixed cold-create 2048//adaptive aws             | ####################### 58.49 s
mixed unchanged-update 2048//adaptive aws        | ######### 23.56 s
mixed changed-update 2048//adaptive aws          | ######### 23.69 s
mixed pruned-update 2048//adaptive aws           | ######### 23.68 s
mixed cold-create 2048/64/adaptive shin          | ##################### 52.94 s
mixed unchanged-update 2048/64/adaptive shin     | ####### 18.24 s
mixed changed-update 2048/64/adaptive shin       | ####### 18.38 s
mixed pruned-update 2048/64/adaptive shin        | ####### 18.45 s
tiny-many cold-create 1024//adaptive aws         | ############################## 76.52 s
tiny-many unchanged-update 1024//adaptive aws    | ################### 47.91 s
tiny-many changed-update 1024//adaptive aws      | ################### 47.96 s
tiny-many pruned-update 1024//adaptive aws       | #################### 50.11 s
tiny-many cold-create 1024/32/adaptive shin      | ###################### 55.6 s
tiny-many unchanged-update 1024/32/adaptive shin | ####### 18.28 s
tiny-many changed-update 1024/32/adaptive shin   | ####### 18.35 s
tiny-many pruned-update 1024/32/adaptive shin    | ####### 18.45 s
tiny-many cold-create 2048//adaptive aws         | ########################## 66.02 s
tiny-many unchanged-update 2048//adaptive aws    | ############## 34.53 s
tiny-many changed-update 2048//adaptive aws      | ############## 34.49 s
tiny-many pruned-update 2048//adaptive aws       | ############## 34.84 s
tiny-many cold-create 2048/64/adaptive shin      | ###################### 55.58 s
tiny-many unchanged-update 2048/64/adaptive shin | ####### 18.27 s
tiny-many changed-update 2048/64/adaptive shin   | ####### 18.36 s
tiny-many pruned-update 2048/64/adaptive shin    | ####### 18.44 s
```

### Max memory

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (MiB) | Q1 (MiB) | Q3 (MiB) | IQR (MiB) | min (MiB) | max (MiB) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | -----------: | -------: | -------: | --------: | --------: | --------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |          449 |      449 |      449 |         0 |       448 |       450 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |          450 |      449 |      451 |         2 |       449 |       452 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |          451 |      450 |      451 |         1 |       448 |       451 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |          419 |      418 |      419 |         1 |       416 |       420 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |          115 |       99 |      126 |        27 |        91 |       128 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |           19 |       19 |       21 |         2 |        19 |        21 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |           25 |       25 |       26 |         1 |        23 |        26 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |           25 |       24 |       25 |         1 |        23 |        26 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |          450 |      449 |      450 |         1 |       449 |       451 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |          449 |      449 |      451 |         2 |       449 |       451 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |          450 |      449 |      450 |         1 |       448 |       452 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |          419 |      419 |      419 |         0 |       416 |       421 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |          126 |      125 |      141 |        16 |       123 |       141 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |           20 |       20 |       20 |         0 |        19 |        21 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |           26 |       26 |       26 |         0 |        25 |        26 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |           26 |       25 |       27 |         2 |        25 |        28 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |          286 |      286 |      287 |         1 |       286 |       287 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |          285 |      285 |      287 |         2 |       285 |       287 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |          285 |      285 |      287 |         2 |       284 |       287 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |          278 |      277 |      279 |         2 |       277 |       280 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |           72 |       71 |       75 |         4 |        71 |        75 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |           20 |       20 |       22 |         2 |        20 |        22 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |           23 |       22 |       24 |         2 |        22 |        25 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |           23 |       23 |       23 |         0 |        22 |        24 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |          286 |      285 |      287 |         2 |       285 |       287 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |          286 |      285 |      286 |         1 |       285 |       288 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |          288 |      286 |      288 |         2 |       286 |       288 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |          278 |      277 |      278 |         1 |       277 |       280 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |           75 |       75 |       77 |         2 |        72 |        82 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |           20 |       20 |       20 |         0 |        20 |        22 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |           23 |       23 |       23 |         0 |        23 |        25 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |           23 |       22 |       23 |         1 |        22 |        25 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |          225 |      225 |      226 |         1 |       223 |       227 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |          222 |      220 |      222 |         2 |       218 |       224 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |          222 |      222 |      227 |         5 |       221 |       231 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |          221 |      220 |      221 |         1 |       220 |       222 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |           32 |       31 |       32 |         1 |        31 |        32 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |           24 |       24 |       24 |         0 |        22 |        24 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |           24 |       24 |       24 |         0 |        22 |        24 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |           24 |       24 |       24 |         0 |        22 |        24 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |          227 |      227 |      228 |         1 |       227 |       230 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |          225 |      225 |      227 |         2 |       225 |       227 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |          225 |      225 |      227 |         2 |       225 |       227 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |          225 |      224 |      226 |         2 |       223 |       227 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |           36 |       36 |       36 |         0 |        36 |        36 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |           23 |       23 |       23 |         0 |        23 |        23 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |           23 |       23 |       23 |         0 |        23 |        25 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |           23 |       23 |       23 |         0 |        23 |        23 |

```text
large-few cold-create 1024//adaptive aws         | ############################## 449 MiB
large-few unchanged-update 1024//adaptive aws    | ############################## 450 MiB
large-few changed-update 1024//adaptive aws      | ############################## 451 MiB
large-few pruned-update 1024//adaptive aws       | ############################ 419 MiB
large-few cold-create 1024/32/adaptive shin      | ######## 115 MiB
large-few unchanged-update 1024/32/adaptive shin | # 19 MiB
large-few changed-update 1024/32/adaptive shin   | ## 25 MiB
large-few pruned-update 1024/32/adaptive shin    | ## 25 MiB
large-few cold-create 2048//adaptive aws         | ############################## 450 MiB
large-few unchanged-update 2048//adaptive aws    | ############################## 449 MiB
large-few changed-update 2048//adaptive aws      | ############################## 450 MiB
large-few pruned-update 2048//adaptive aws       | ############################ 419 MiB
large-few cold-create 2048/64/adaptive shin      | ######## 126 MiB
large-few unchanged-update 2048/64/adaptive shin | # 20 MiB
large-few changed-update 2048/64/adaptive shin   | ## 26 MiB
large-few pruned-update 2048/64/adaptive shin    | ## 26 MiB
mixed cold-create 1024//adaptive aws             | ################### 286 MiB
mixed unchanged-update 1024//adaptive aws        | ################### 285 MiB
mixed changed-update 1024//adaptive aws          | ################### 285 MiB
mixed pruned-update 1024//adaptive aws           | ################## 278 MiB
mixed cold-create 1024/32/adaptive shin          | ##### 72 MiB
mixed unchanged-update 1024/32/adaptive shin     | # 20 MiB
mixed changed-update 1024/32/adaptive shin       | ## 23 MiB
mixed pruned-update 1024/32/adaptive shin        | ## 23 MiB
mixed cold-create 2048//adaptive aws             | ################### 286 MiB
mixed unchanged-update 2048//adaptive aws        | ################### 286 MiB
mixed changed-update 2048//adaptive aws          | ################### 288 MiB
mixed pruned-update 2048//adaptive aws           | ################## 278 MiB
mixed cold-create 2048/64/adaptive shin          | ##### 75 MiB
mixed unchanged-update 2048/64/adaptive shin     | # 20 MiB
mixed changed-update 2048/64/adaptive shin       | ## 23 MiB
mixed pruned-update 2048/64/adaptive shin        | ## 23 MiB
tiny-many cold-create 1024//adaptive aws         | ############### 225 MiB
tiny-many unchanged-update 1024//adaptive aws    | ############### 222 MiB
tiny-many changed-update 1024//adaptive aws      | ############### 222 MiB
tiny-many pruned-update 1024//adaptive aws       | ############### 221 MiB
tiny-many cold-create 1024/32/adaptive shin      | ## 32 MiB
tiny-many unchanged-update 1024/32/adaptive shin | ## 24 MiB
tiny-many changed-update 1024/32/adaptive shin   | ## 24 MiB
tiny-many pruned-update 1024/32/adaptive shin    | ## 24 MiB
tiny-many cold-create 2048//adaptive aws         | ############### 227 MiB
tiny-many unchanged-update 2048//adaptive aws    | ############### 225 MiB
tiny-many changed-update 2048//adaptive aws      | ############### 225 MiB
tiny-many pruned-update 2048//adaptive aws       | ############### 225 MiB
tiny-many cold-create 2048/64/adaptive shin      | ## 36 MiB
tiny-many unchanged-update 2048/64/adaptive shin | ## 23 MiB
tiny-many changed-update 2048/64/adaptive shin   | ## 23 MiB
tiny-many pruned-update 2048/64/adaptive shin    | ## 23 MiB
```
