# Benchmark Report: benchmark results

## Scope

- Snapshot date: 2026-12-29
- Run ID: 352033a2-7ddd-49d0-9043-194a1944ea60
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
| large-few     | cold-create      |       1024 |              32 |            adaptive |   1.227 s vs 7.245 s (5.905x faster) | 67.536 s vs 71.847 s (1.064x faster) | 53.19 s vs 58.54 s (1.101x faster) | 107 MiB vs 275 MiB (61.091% lower) |
| large-few     | unchanged-update |       1024 |              32 |            adaptive |  0.198 s vs 7.304 s (36.889x faster) | 30.933 s vs 40.265 s (1.302x faster) | 17.01 s vs 27.08 s (1.592x faster) |  21 MiB vs 265 MiB (92.075% lower) |
| large-few     | changed-update   |       1024 |              32 |            adaptive |  0.387 s vs 8.226 s (21.256x faster) |  34.93 s vs 40.189 s (1.151x faster) | 16.97 s vs 27.11 s (1.598x faster) |  25 MiB vs 275 MiB (90.909% lower) |
| large-few     | pruned-update    |       1024 |              32 |            adaptive |   0.425 s vs 6.58 s (15.482x faster) |   34.597 s vs 40.7 s (1.176x faster) | 17.05 s vs 22.36 s (1.311x faster) |    26 MiB vs 250 MiB (89.6% lower) |
| large-few     | cold-create      |       2048 |              64 |            adaptive |    1.028 s vs 4.06 s (3.949x faster) | 67.876 s vs 69.348 s (1.022x faster) |  53.17 s vs 57.93 s (1.09x faster) | 128 MiB vs 287 MiB (55.401% lower) |
| large-few     | unchanged-update |       2048 |              64 |            adaptive |  0.148 s vs 3.442 s (23.257x faster) | 31.316 s vs 34.671 s (1.107x faster) | 16.97 s vs 22.13 s (1.304x faster) |  19 MiB vs 288 MiB (93.403% lower) |
| large-few     | changed-update   |       2048 |              64 |            adaptive |  0.325 s vs 3.993 s (12.286x faster) |  34.545 s vs 39.044 s (1.13x faster) | 17.14 s vs 22.14 s (1.292x faster) |  25 MiB vs 284 MiB (91.197% lower) |
| large-few     | pruned-update    |       2048 |              64 |            adaptive |    0.371 s vs 3.161 s (8.52x faster) | 34.978 s vs 39.316 s (1.124x faster) | 17.16 s vs 22.24 s (1.296x faster) |  27 MiB vs 269 MiB (89.963% lower) |
| mixed         | cold-create      |       1024 |              32 |            adaptive |    0.893 s vs 6.03 s (6.753x faster) | 66.122 s vs 71.124 s (1.076x faster) | 53.21 s vs 58.21 s (1.094x faster) |    75 MiB vs 200 MiB (62.5% lower) |
| mixed         | unchanged-update |       1024 |              32 |            adaptive |   0.201 s vs 6.12 s (30.448x faster) | 29.435 s vs 34.757 s (1.181x faster) |  17.1 s vs 22.18 s (1.297x faster) |  20 MiB vs 206 MiB (90.291% lower) |
| mixed         | changed-update   |       1024 |              32 |            adaptive |   0.35 s vs 6.458 s (18.451x faster) | 34.286 s vs 38.841 s (1.133x faster) | 17.07 s vs 22.07 s (1.293x faster) |  21 MiB vs 206 MiB (89.806% lower) |
| mixed         | pruned-update    |       1024 |              32 |            adaptive |   0.407 s vs 6.32 s (15.528x faster) | 33.945 s vs 38.874 s (1.145x faster) | 17.07 s vs 22.16 s (1.298x faster) |   23 MiB vs 205 MiB (88.78% lower) |
| mixed         | cold-create      |       2048 |              64 |            adaptive |    0.73 s vs 2.813 s (3.853x faster) | 65.849 s vs 65.273 s (1.009x slower) |  53.2 s vs 53.13 s (1.001x slower) |  71 MiB vs 213 MiB (66.667% lower) |
| mixed         | unchanged-update |       2048 |              64 |            adaptive |  0.167 s vs 2.967 s (17.766x faster) |  30.238 s vs 34.763 s (1.15x faster) | 17.09 s vs 22.03 s (1.289x faster) |  20 MiB vs 210 MiB (90.476% lower) |
| mixed         | changed-update   |       2048 |              64 |            adaptive |   0.315 s vs 3.132 s (9.943x faster) |  34.14 s vs 38.255 s (1.121x faster) | 17.03 s vs 22.05 s (1.295x faster) |   22 MiB vs 214 MiB (89.72% lower) |
| mixed         | pruned-update    |       2048 |              64 |            adaptive |  0.351 s vs 3.553 s (10.123x faster) | 34.298 s vs 38.677 s (1.128x faster) | 17.18 s vs 22.09 s (1.286x faster) |  23 MiB vs 204 MiB (88.725% lower) |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive |  2.425 s vs 13.296 s (5.483x faster) | 64.598 s vs 75.944 s (1.176x faster) | 53.27 s vs 63.77 s (1.197x faster) |  28 MiB vs 202 MiB (86.139% lower) |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive |  0.31 s vs 14.468 s (46.671x faster) | 29.881 s vs 43.216 s (1.446x faster) | 16.97 s vs 32.31 s (1.904x faster) |  23 MiB vs 210 MiB (89.048% lower) |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | 0.448 s vs 14.262 s (31.835x faster) |  34.03 s vs 48.448 s (1.424x faster) | 16.98 s vs 32.07 s (1.889x faster) |  23 MiB vs 210 MiB (89.048% lower) |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | 0.551 s vs 13.783 s (25.015x faster) | 33.958 s vs 48.672 s (1.433x faster) | 17.06 s vs 32.65 s (1.914x faster) |  24 MiB vs 213 MiB (88.732% lower) |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive |   1.342 s vs 7.129 s (5.312x faster) | 64.599 s vs 69.318 s (1.073x faster) | 53.43 s vs 58.35 s (1.092x faster) |  28 MiB vs 269 MiB (89.591% lower) |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive |   0.251 s vs 7.761 s (30.92x faster) | 28.647 s vs 39.622 s (1.383x faster) | 17.06 s vs 27.14 s (1.591x faster) |  23 MiB vs 265 MiB (91.321% lower) |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive |  0.388 s vs 7.206 s (18.572x faster) | 33.379 s vs 43.431 s (1.301x faster) |    17 s vs 27.19 s (1.599x faster) |  23 MiB vs 264 MiB (91.288% lower) |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive |  0.483 s vs 7.488 s (15.503x faster) |  33.785 s vs 43.573 s (1.29x faster) | 17.15 s vs 27.18 s (1.585x faster) |  24 MiB vs 266 MiB (90.977% lower) |

### large-few cold-create at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              1.227 s |              7.245 s |   +6.018 s |   5.905x |   +490.465% |
| Billed duration   |              1.267 s |              7.552 s |   +6.285 s |   5.961x |   +496.054% |
| Init duration     |              0.037 s |               0.32 s |   +0.283 s |   8.649x |   +764.865% |
| Local wall time   |             67.536 s |             71.847 s |   +4.311 s |   1.064x |     +6.383% |
| CDK deploy time   |              53.19 s |              58.54 s |    +5.35 s |   1.101x |    +10.058% |
| Max memory        |              107 MiB |              275 MiB |   +168 MiB |    2.57x |   +157.009% |

### large-few unchanged-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.198 s |              7.304 s |   +7.106 s |  36.889x |  +3588.889% |
| Billed duration   |              0.239 s |              7.625 s |   +7.386 s |  31.904x |  +3090.377% |
| Init duration     |              0.041 s |              0.321 s |    +0.28 s |   7.829x |   +682.927% |
| Local wall time   |             30.933 s |             40.265 s |   +9.332 s |   1.302x |    +30.168% |
| CDK deploy time   |              17.01 s |              27.08 s |   +10.07 s |   1.592x |      +59.2% |
| Max memory        |               21 MiB |              265 MiB |   +244 MiB |  12.619x |  +1161.905% |

### large-few changed-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.387 s |              8.226 s |   +7.839 s |  21.256x |  +2025.581% |
| Billed duration   |              0.428 s |              8.643 s |   +8.215 s |  20.194x |  +1919.393% |
| Init duration     |              0.041 s |              0.405 s |   +0.364 s |   9.878x |   +887.805% |
| Local wall time   |              34.93 s |             40.189 s |   +5.259 s |   1.151x |    +15.056% |
| CDK deploy time   |              16.97 s |              27.11 s |   +10.14 s |   1.598x |    +59.753% |
| Max memory        |               25 MiB |              275 MiB |   +250 MiB |      11x |      +1000% |

### large-few pruned-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.425 s |               6.58 s |   +6.155 s |  15.482x |  +1448.235% |
| Billed duration   |              0.463 s |              6.882 s |   +6.419 s |  14.864x |  +1386.393% |
| Init duration     |               0.04 s |              0.302 s |   +0.262 s |    7.55x |       +655% |
| Local wall time   |             34.597 s |               40.7 s |   +6.103 s |   1.176x |     +17.64% |
| CDK deploy time   |              17.05 s |              22.36 s |    +5.31 s |   1.311x |    +31.144% |
| Max memory        |               26 MiB |              250 MiB |   +224 MiB |   9.615x |   +861.538% |

### large-few cold-create at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              1.028 s |               4.06 s |   +3.032 s |   3.949x |   +294.942% |
| Billed duration   |              1.071 s |              4.436 s |   +3.365 s |   4.142x |   +314.192% |
| Init duration     |              0.043 s |              0.376 s |   +0.333 s |   8.744x |   +774.419% |
| Local wall time   |             67.876 s |             69.348 s |   +1.472 s |   1.022x |     +2.169% |
| CDK deploy time   |              53.17 s |              57.93 s |    +4.76 s |    1.09x |     +8.952% |
| Max memory        |              128 MiB |              287 MiB |   +159 MiB |   2.242x |   +124.219% |

### large-few unchanged-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.148 s |              3.442 s |   +3.294 s |  23.257x |  +2225.676% |
| Billed duration   |               0.19 s |              3.756 s |   +3.566 s |  19.768x |  +1876.842% |
| Init duration     |              0.041 s |              0.297 s |   +0.256 s |   7.244x |    +624.39% |
| Local wall time   |             31.316 s |             34.671 s |   +3.355 s |   1.107x |    +10.713% |
| CDK deploy time   |              16.97 s |              22.13 s |    +5.16 s |   1.304x |    +30.407% |
| Max memory        |               19 MiB |              288 MiB |   +269 MiB |  15.158x |  +1415.789% |

### large-few changed-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.325 s |              3.993 s |   +3.668 s |  12.286x |  +1128.615% |
| Billed duration   |              0.364 s |               4.28 s |   +3.916 s |  11.758x |  +1075.824% |
| Init duration     |              0.039 s |              0.304 s |   +0.265 s |   7.795x |   +679.487% |
| Local wall time   |             34.545 s |             39.044 s |   +4.499 s |    1.13x |    +13.024% |
| CDK deploy time   |              17.14 s |              22.14 s |       +5 s |   1.292x |    +29.172% |
| Max memory        |               25 MiB |              284 MiB |   +259 MiB |   11.36x |      +1036% |

### large-few pruned-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.371 s |              3.161 s |    +2.79 s |    8.52x |   +752.022% |
| Billed duration   |              0.412 s |              3.433 s |   +3.021 s |   8.333x |   +733.252% |
| Init duration     |              0.041 s |              0.297 s |   +0.256 s |   7.244x |    +624.39% |
| Local wall time   |             34.978 s |             39.316 s |   +4.338 s |   1.124x |    +12.402% |
| CDK deploy time   |              17.16 s |              22.24 s |    +5.08 s |   1.296x |    +29.604% |
| Max memory        |               27 MiB |              269 MiB |   +242 MiB |   9.963x |   +896.296% |

### mixed cold-create at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.893 s |               6.03 s |   +5.137 s |   6.753x |   +575.252% |
| Billed duration   |              0.934 s |              6.359 s |   +5.425 s |   6.808x |   +580.835% |
| Init duration     |              0.041 s |              0.328 s |   +0.287 s |       8x |       +700% |
| Local wall time   |             66.122 s |             71.124 s |   +5.002 s |   1.076x |     +7.565% |
| CDK deploy time   |              53.21 s |              58.21 s |       +5 s |   1.094x |     +9.397% |
| Max memory        |               75 MiB |              200 MiB |   +125 MiB |   2.667x |   +166.667% |

### mixed unchanged-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.201 s |               6.12 s |   +5.919 s |  30.448x |  +2944.776% |
| Billed duration   |              0.239 s |              6.437 s |   +6.198 s |  26.933x |  +2593.305% |
| Init duration     |              0.037 s |              0.316 s |   +0.279 s |   8.541x |   +754.054% |
| Local wall time   |             29.435 s |             34.757 s |   +5.322 s |   1.181x |    +18.081% |
| CDK deploy time   |               17.1 s |              22.18 s |    +5.08 s |   1.297x |    +29.708% |
| Max memory        |               20 MiB |              206 MiB |   +186 MiB |    10.3x |       +930% |

### mixed changed-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |               0.35 s |              6.458 s |   +6.108 s |  18.451x |  +1745.143% |
| Billed duration   |              0.398 s |              6.785 s |   +6.387 s |  17.048x |  +1604.774% |
| Init duration     |              0.045 s |              0.369 s |   +0.324 s |     8.2x |       +720% |
| Local wall time   |             34.286 s |             38.841 s |   +4.555 s |   1.133x |    +13.285% |
| CDK deploy time   |              17.07 s |              22.07 s |       +5 s |   1.293x |    +29.291% |
| Max memory        |               21 MiB |              206 MiB |   +185 MiB |    9.81x |   +880.952% |

### mixed pruned-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.407 s |               6.32 s |   +5.913 s |  15.528x |  +1452.826% |
| Billed duration   |              0.445 s |              6.617 s |   +6.172 s |   14.87x |  +1386.966% |
| Init duration     |               0.04 s |              0.304 s |   +0.264 s |     7.6x |       +660% |
| Local wall time   |             33.945 s |             38.874 s |   +4.929 s |   1.145x |    +14.521% |
| CDK deploy time   |              17.07 s |              22.16 s |    +5.09 s |   1.298x |    +29.818% |
| Max memory        |               23 MiB |              205 MiB |   +182 MiB |   8.913x |   +791.304% |

### mixed cold-create at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |               0.73 s |              2.813 s |   +2.083 s |   3.853x |   +285.342% |
| Billed duration   |              0.777 s |              3.109 s |   +2.332 s |   4.001x |   +300.129% |
| Init duration     |              0.045 s |              0.314 s |   +0.269 s |   6.978x |   +597.778% |
| Local wall time   |             65.849 s |             65.273 s |   -0.576 s |   0.991x |     -0.875% |
| CDK deploy time   |               53.2 s |              53.13 s |    -0.07 s |   0.999x |     -0.132% |
| Max memory        |               71 MiB |              213 MiB |   +142 MiB |       3x |       +200% |

### mixed unchanged-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.167 s |              2.967 s |     +2.8 s |  17.766x |  +1676.647% |
| Billed duration   |              0.209 s |              3.278 s |   +3.069 s |  15.684x |  +1468.421% |
| Init duration     |              0.042 s |              0.311 s |   +0.269 s |   7.405x |   +640.476% |
| Local wall time   |             30.238 s |             34.763 s |   +4.525 s |    1.15x |    +14.965% |
| CDK deploy time   |              17.09 s |              22.03 s |    +4.94 s |   1.289x |    +28.906% |
| Max memory        |               20 MiB |              210 MiB |   +190 MiB |    10.5x |       +950% |

### mixed changed-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.315 s |              3.132 s |   +2.817 s |   9.943x |   +894.286% |
| Billed duration   |               0.36 s |              3.455 s |   +3.095 s |   9.597x |   +859.722% |
| Init duration     |              0.041 s |              0.323 s |   +0.282 s |   7.878x |   +687.805% |
| Local wall time   |              34.14 s |             38.255 s |   +4.115 s |   1.121x |    +12.053% |
| CDK deploy time   |              17.03 s |              22.05 s |    +5.02 s |   1.295x |    +29.477% |
| Max memory        |               22 MiB |              214 MiB |   +192 MiB |   9.727x |   +872.727% |

### mixed pruned-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.351 s |              3.553 s |   +3.202 s |  10.123x |   +912.251% |
| Billed duration   |              0.384 s |              3.878 s |   +3.494 s |  10.099x |   +909.896% |
| Init duration     |              0.041 s |              0.318 s |   +0.277 s |   7.756x |    +675.61% |
| Local wall time   |             34.298 s |             38.677 s |   +4.379 s |   1.128x |    +12.768% |
| CDK deploy time   |              17.18 s |              22.09 s |    +4.91 s |   1.286x |     +28.58% |
| Max memory        |               23 MiB |              204 MiB |   +181 MiB |    8.87x |   +786.957% |

### tiny-many cold-create at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              2.425 s |             13.296 s |  +10.871 s |   5.483x |   +448.289% |
| Billed duration   |              2.464 s |             13.605 s |  +11.141 s |   5.522x |   +452.151% |
| Init duration     |              0.039 s |              0.308 s |   +0.269 s |   7.897x |   +689.744% |
| Local wall time   |             64.598 s |             75.944 s |  +11.346 s |   1.176x |    +17.564% |
| CDK deploy time   |              53.27 s |              63.77 s |    +10.5 s |   1.197x |    +19.711% |
| Max memory        |               28 MiB |              202 MiB |   +174 MiB |   7.214x |   +621.429% |

### tiny-many unchanged-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |               0.31 s |             14.468 s |  +14.158 s |  46.671x |  +4567.097% |
| Billed duration   |              0.348 s |             14.781 s |  +14.433 s |  42.474x |  +4147.414% |
| Init duration     |               0.04 s |              0.313 s |   +0.273 s |   7.825x |     +682.5% |
| Local wall time   |             29.881 s |             43.216 s |  +13.335 s |   1.446x |    +44.627% |
| CDK deploy time   |              16.97 s |              32.31 s |   +15.34 s |   1.904x |    +90.395% |
| Max memory        |               23 MiB |              210 MiB |   +187 MiB |    9.13x |   +813.043% |

### tiny-many changed-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.448 s |             14.262 s |  +13.814 s |  31.835x |  +3083.482% |
| Billed duration   |              0.495 s |             14.593 s |  +14.098 s |  29.481x |  +2848.081% |
| Init duration     |              0.044 s |              0.331 s |   +0.287 s |   7.523x |   +652.273% |
| Local wall time   |              34.03 s |             48.448 s |  +14.418 s |   1.424x |    +42.368% |
| CDK deploy time   |              16.98 s |              32.07 s |   +15.09 s |   1.889x |    +88.869% |
| Max memory        |               23 MiB |              210 MiB |   +187 MiB |    9.13x |   +813.043% |

### tiny-many pruned-update at 1024 MiB / max concurrency 32 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.551 s |             13.783 s |  +13.232 s |  25.015x |  +2401.452% |
| Billed duration   |               0.59 s |             14.098 s |  +13.508 s |  23.895x |  +2289.492% |
| Init duration     |              0.039 s |              0.314 s |   +0.275 s |   8.051x |   +705.128% |
| Local wall time   |             33.958 s |             48.672 s |  +14.714 s |   1.433x |     +43.33% |
| CDK deploy time   |              17.06 s |              32.65 s |   +15.59 s |   1.914x |    +91.383% |
| Max memory        |               24 MiB |              213 MiB |   +189 MiB |   8.875x |     +787.5% |

### tiny-many cold-create at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              1.342 s |              7.129 s |   +5.787 s |   5.312x |   +431.222% |
| Billed duration   |              1.376 s |              7.443 s |   +6.067 s |   5.409x |   +440.916% |
| Init duration     |              0.038 s |              0.309 s |   +0.271 s |   8.132x |   +713.158% |
| Local wall time   |             64.599 s |             69.318 s |   +4.719 s |   1.073x |     +7.305% |
| CDK deploy time   |              53.43 s |              58.35 s |    +4.92 s |   1.092x |     +9.208% |
| Max memory        |               28 MiB |              269 MiB |   +241 MiB |   9.607x |   +860.714% |

### tiny-many unchanged-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.251 s |              7.761 s |    +7.51 s |   30.92x |  +2992.032% |
| Billed duration   |              0.291 s |              8.125 s |   +7.834 s |  27.921x |  +2692.096% |
| Init duration     |              0.039 s |              0.347 s |   +0.308 s |   8.897x |   +789.744% |
| Local wall time   |             28.647 s |             39.622 s |  +10.975 s |   1.383x |    +38.311% |
| CDK deploy time   |              17.06 s |              27.14 s |   +10.08 s |   1.591x |    +59.086% |
| Max memory        |               23 MiB |              265 MiB |   +242 MiB |  11.522x |  +1052.174% |

### tiny-many changed-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.388 s |              7.206 s |   +6.818 s |  18.572x |  +1757.216% |
| Billed duration   |              0.429 s |              7.519 s |    +7.09 s |  17.527x |  +1652.681% |
| Init duration     |              0.041 s |              0.307 s |   +0.266 s |   7.488x |    +648.78% |
| Local wall time   |             33.379 s |             43.431 s |  +10.052 s |   1.301x |    +30.115% |
| CDK deploy time   |                 17 s |              27.19 s |   +10.19 s |   1.599x |    +59.941% |
| Max memory        |               23 MiB |              264 MiB |   +241 MiB |  11.478x |  +1047.826% |

### tiny-many pruned-update at 2048 MiB / max concurrency 64 / source window adaptive

| Metric            | ShinBucketDeployment | AWS BucketDeployment | Difference | AWS/Shin | AWS delta % |
| ----------------- | -------------------: | -------------------: | ---------: | -------: | ----------: |
| Provider duration |              0.483 s |              7.488 s |   +7.005 s |  15.503x |  +1450.311% |
| Billed duration   |              0.526 s |               7.81 s |   +7.284 s |  14.848x |  +1384.791% |
| Init duration     |              0.039 s |              0.322 s |   +0.283 s |   8.256x |   +725.641% |
| Local wall time   |             33.785 s |             43.573 s |   +9.788 s |    1.29x |    +28.971% |
| CDK deploy time   |              17.15 s |              27.18 s |   +10.03 s |   1.585x |    +58.484% |
| Max memory        |               24 MiB |              266 MiB |   +242 MiB |  11.083x |  +1008.333% |

## Metric Tables

### Provider duration

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      7.245 |  7.152 |  7.349 |   0.197 |   6.847 |   8.096 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      7.304 |  7.172 |  8.254 |   1.082 |   7.117 |   8.303 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      8.226 |  7.427 |  8.253 |   0.826 |   5.385 |   8.648 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |       6.58 |  5.291 |  7.668 |   2.377 |   5.074 |   7.789 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      1.227 |  1.012 |  1.244 |   0.232 |   0.995 |   1.345 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.198 |  0.194 |  0.204 |    0.01 |   0.176 |   0.215 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.387 |  0.373 |  0.399 |   0.026 |   0.371 |   0.549 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.425 |  0.412 |  0.457 |   0.045 |   0.403 |   0.549 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |       4.06 |  4.035 |  4.532 |   0.497 |   2.827 |   4.839 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      3.442 |  3.418 |  3.649 |   0.231 |   2.874 |    3.81 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      3.993 |  3.928 |  4.097 |   0.169 |   3.481 |   4.242 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      3.161 |  3.141 |  3.899 |   0.758 |   3.133 |   3.916 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      1.028 |   1.02 |  1.342 |   0.322 |   0.862 |   1.344 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.148 |  0.148 |  0.152 |   0.004 |   0.148 |   0.172 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.325 |  0.321 |  0.363 |   0.042 |   0.313 |   0.376 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.371 |  0.369 |  0.386 |   0.017 |   0.364 |   0.466 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |       6.03 |  5.812 |   6.07 |   0.258 |   4.442 |   7.071 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |       6.12 |  6.058 |  6.341 |   0.283 |   4.869 |   6.863 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      6.458 |  6.324 |  7.176 |   0.852 |    6.28 |   7.214 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |       6.32 |  6.245 |  6.451 |   0.206 |   4.645 |   6.543 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      0.893 |  0.882 |  1.069 |   0.187 |   0.845 |   1.079 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.201 |  0.184 |  0.205 |   0.021 |   0.181 |   0.222 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |       0.35 |  0.346 |  0.373 |   0.027 |   0.338 |   0.547 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.407 |  0.365 |  0.434 |   0.069 |   0.355 |   0.569 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      2.813 |  2.794 |  2.937 |   0.143 |   2.785 |    2.98 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      2.967 |  2.152 |  3.377 |   1.225 |   2.113 |   3.454 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      3.132 |  2.254 |  3.459 |   1.205 |   2.217 |   3.516 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      3.553 |  3.511 |  3.574 |   0.063 |   3.508 |   4.104 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |       0.73 |   0.67 |  0.741 |   0.071 |   0.617 |   0.766 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.167 |  0.161 |  0.178 |   0.017 |   0.155 |   0.191 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.315 |  0.297 |  0.317 |    0.02 |    0.29 |    0.35 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.351 |  0.338 |  0.369 |   0.031 |   0.334 |   0.376 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     13.296 | 12.345 | 13.736 |   1.391 |   9.424 |  14.866 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     14.468 | 14.191 | 14.574 |   0.383 |   9.582 |  15.596 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     14.262 |  13.39 | 14.766 |   1.376 |   8.779 |  15.076 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |     13.783 | 13.389 |  14.11 |   0.721 |   9.591 |  14.805 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      2.425 |   2.34 |  2.453 |   0.113 |   2.294 |   2.463 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |       0.31 |  0.296 |  0.345 |   0.049 |   0.276 |   0.347 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.448 |  0.419 |   0.45 |   0.031 |   0.388 |   0.522 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.551 |  0.506 |  0.587 |   0.081 |    0.47 |   0.673 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      7.129 |  4.979 |  7.189 |    2.21 |   4.884 |    7.32 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      7.761 |  7.158 |  7.777 |   0.619 |   6.485 |   8.177 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      7.206 |  6.373 |  7.283 |    0.91 |   5.315 |   7.705 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      7.488 |  7.485 |  8.516 |   1.031 |   5.804 |   8.612 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      1.342 |  1.331 |  1.348 |   0.017 |   1.302 |   1.359 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.251 |  0.251 |  0.255 |   0.004 |    0.24 |   0.267 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.388 |  0.375 |  0.409 |   0.034 |   0.355 |   0.414 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.483 |  0.479 |  0.491 |   0.012 |   0.471 |   0.504 |

```text
large-few cold-create 1024//adaptive aws         | ############### 7.245 s
large-few unchanged-update 1024//adaptive aws    | ############### 7.304 s
large-few changed-update 1024//adaptive aws      | ################# 8.226 s
large-few pruned-update 1024//adaptive aws       | ############## 6.58 s
large-few cold-create 1024/32/adaptive shin      | ### 1.227 s
large-few unchanged-update 1024/32/adaptive shin | # 0.198 s
large-few changed-update 1024/32/adaptive shin   | # 0.387 s
large-few pruned-update 1024/32/adaptive shin    | # 0.425 s
large-few cold-create 2048//adaptive aws         | ######## 4.06 s
large-few unchanged-update 2048//adaptive aws    | ####### 3.442 s
large-few changed-update 2048//adaptive aws      | ######## 3.993 s
large-few pruned-update 2048//adaptive aws       | ####### 3.161 s
large-few cold-create 2048/64/adaptive shin      | ## 1.028 s
large-few unchanged-update 2048/64/adaptive shin | # 0.148 s
large-few changed-update 2048/64/adaptive shin   | # 0.325 s
large-few pruned-update 2048/64/adaptive shin    | # 0.371 s
mixed cold-create 1024//adaptive aws             | ############# 6.03 s
mixed unchanged-update 1024//adaptive aws        | ############# 6.12 s
mixed changed-update 1024//adaptive aws          | ############# 6.458 s
mixed pruned-update 1024//adaptive aws           | ############# 6.32 s
mixed cold-create 1024/32/adaptive shin          | ## 0.893 s
mixed unchanged-update 1024/32/adaptive shin     | # 0.201 s
mixed changed-update 1024/32/adaptive shin       | # 0.35 s
mixed pruned-update 1024/32/adaptive shin        | # 0.407 s
mixed cold-create 2048//adaptive aws             | ###### 2.813 s
mixed unchanged-update 2048//adaptive aws        | ###### 2.967 s
mixed changed-update 2048//adaptive aws          | ###### 3.132 s
mixed pruned-update 2048//adaptive aws           | ####### 3.553 s
mixed cold-create 2048/64/adaptive shin          | ## 0.73 s
mixed unchanged-update 2048/64/adaptive shin     | # 0.167 s
mixed changed-update 2048/64/adaptive shin       | # 0.315 s
mixed pruned-update 2048/64/adaptive shin        | # 0.351 s
tiny-many cold-create 1024//adaptive aws         | ############################ 13.296 s
tiny-many unchanged-update 1024//adaptive aws    | ############################## 14.468 s
tiny-many changed-update 1024//adaptive aws      | ############################## 14.262 s
tiny-many pruned-update 1024//adaptive aws       | ############################# 13.783 s
tiny-many cold-create 1024/32/adaptive shin      | ##### 2.425 s
tiny-many unchanged-update 1024/32/adaptive shin | # 0.31 s
tiny-many changed-update 1024/32/adaptive shin   | # 0.448 s
tiny-many pruned-update 1024/32/adaptive shin    | # 0.551 s
tiny-many cold-create 2048//adaptive aws         | ############### 7.129 s
tiny-many unchanged-update 2048//adaptive aws    | ################ 7.761 s
tiny-many changed-update 2048//adaptive aws      | ############### 7.206 s
tiny-many pruned-update 2048//adaptive aws       | ################ 7.488 s
tiny-many cold-create 2048/64/adaptive shin      | ### 1.342 s
tiny-many unchanged-update 2048/64/adaptive shin | # 0.251 s
tiny-many changed-update 2048/64/adaptive shin   | # 0.388 s
tiny-many pruned-update 2048/64/adaptive shin    | # 0.483 s
```

### Billed duration

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      7.552 |  7.473 |   7.76 |   0.287 |   7.156 |   8.514 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      7.625 |   7.49 |  8.699 |   1.209 |   7.437 |   8.726 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      8.643 |  7.735 |  8.658 |   0.923 |   5.631 |   9.068 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      6.882 |  5.531 |  8.096 |   2.565 |   5.306 |   8.199 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      1.267 |  1.044 |  1.282 |   0.238 |   1.029 |   1.384 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.239 |  0.233 |   0.25 |   0.017 |   0.208 |   0.266 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.428 |   0.42 |  0.446 |   0.026 |   0.414 |   0.588 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.463 |   0.46 |  0.506 |   0.046 |   0.442 |    0.59 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      4.436 |  4.351 |  4.915 |   0.564 |   3.068 |   5.225 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      3.756 |  3.721 |  3.946 |   0.225 |   3.096 |   4.105 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |       4.28 |  4.254 |  4.401 |   0.147 |   3.714 |   4.621 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      3.433 |  3.391 |  4.197 |   0.806 |   3.379 |   4.219 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      1.071 |  1.062 |   1.39 |   0.328 |   0.897 |   1.392 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |       0.19 |   0.19 |  0.193 |   0.003 |   0.189 |   0.221 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.364 |  0.359 |  0.411 |   0.052 |   0.354 |   0.416 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.412 |   0.41 |   0.43 |    0.02 |   0.405 |   0.508 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      6.359 |   6.18 |  6.374 |   0.194 |   4.679 |   7.482 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      6.437 |  6.361 |  6.663 |   0.302 |   5.104 |   7.274 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      6.785 |   6.65 |  7.601 |   0.951 |   6.635 |   7.628 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      6.617 |  6.562 |  6.755 |   0.193 |   4.877 |   6.847 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      0.934 |  0.923 |  1.116 |   0.193 |   0.877 |   1.123 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.239 |  0.217 |  0.242 |   0.025 |   0.212 |   0.267 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.398 |  0.391 |  0.418 |   0.027 |   0.377 |   0.587 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.445 |  0.405 |  0.481 |   0.076 |   0.387 |   0.617 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      3.109 |  3.108 |  3.253 |   0.145 |   3.095 |   3.298 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      3.278 |  2.397 |  3.771 |   1.374 |   2.355 |   3.852 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      3.455 |  2.467 |  3.836 |   1.369 |   2.448 |   3.894 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      3.878 |  3.816 |  3.892 |   0.076 |   3.813 |   4.488 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.777 |  0.708 |  0.787 |   0.079 |    0.65 |   0.813 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.209 |  0.204 |  0.226 |   0.022 |   0.197 |   0.239 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |       0.36 |  0.338 |  0.368 |    0.03 |   0.332 |   0.391 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.384 |  0.379 |  0.412 |   0.033 |   0.376 |   0.417 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     13.605 | 12.645 | 14.063 |   1.418 |   9.662 |  15.279 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     14.781 | 14.509 | 14.881 |   0.372 |   9.823 |      16 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     14.593 |  13.68 | 15.169 |   1.489 |   9.002 |  15.469 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |     14.098 | 13.689 |  14.44 |   0.751 |    9.84 |  15.214 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      2.464 |  2.379 |  2.502 |   0.123 |   2.334 |   2.504 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.348 |  0.336 |  0.393 |   0.057 |   0.309 |   0.393 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.495 |  0.462 |  0.497 |   0.035 |   0.429 |   0.566 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |       0.59 |  0.545 |  0.635 |    0.09 |   0.507 |   0.717 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      7.443 |  5.209 |  7.513 |   2.304 |   5.138 |    7.63 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      8.125 |  7.474 |  8.149 |   0.675 |   6.774 |   8.562 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      7.519 |  6.656 |   7.59 |   0.934 |    5.56 |   8.095 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |       7.81 |  7.807 |  8.914 |   1.107 |   6.046 |   9.026 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      1.376 |  1.373 |  1.388 |   0.015 |   1.336 |   1.397 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.291 |   0.29 |  0.296 |   0.006 |   0.275 |     0.3 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.429 |  0.409 |  0.455 |   0.046 |   0.395 |   0.457 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.526 |  0.522 |   0.53 |   0.008 |   0.504 |   0.537 |

```text
large-few cold-create 1024//adaptive aws         | ############### 7.552 s
large-few unchanged-update 1024//adaptive aws    | ############### 7.625 s
large-few changed-update 1024//adaptive aws      | ################## 8.643 s
large-few pruned-update 1024//adaptive aws       | ############## 6.882 s
large-few cold-create 1024/32/adaptive shin      | ### 1.267 s
large-few unchanged-update 1024/32/adaptive shin | # 0.239 s
large-few changed-update 1024/32/adaptive shin   | # 0.428 s
large-few pruned-update 1024/32/adaptive shin    | # 0.463 s
large-few cold-create 2048//adaptive aws         | ######### 4.436 s
large-few unchanged-update 2048//adaptive aws    | ######## 3.756 s
large-few changed-update 2048//adaptive aws      | ######### 4.28 s
large-few pruned-update 2048//adaptive aws       | ####### 3.433 s
large-few cold-create 2048/64/adaptive shin      | ## 1.071 s
large-few unchanged-update 2048/64/adaptive shin | # 0.19 s
large-few changed-update 2048/64/adaptive shin   | # 0.364 s
large-few pruned-update 2048/64/adaptive shin    | # 0.412 s
mixed cold-create 1024//adaptive aws             | ############# 6.359 s
mixed unchanged-update 1024//adaptive aws        | ############# 6.437 s
mixed changed-update 1024//adaptive aws          | ############## 6.785 s
mixed pruned-update 1024//adaptive aws           | ############# 6.617 s
mixed cold-create 1024/32/adaptive shin          | ## 0.934 s
mixed unchanged-update 1024/32/adaptive shin     | # 0.239 s
mixed changed-update 1024/32/adaptive shin       | # 0.398 s
mixed pruned-update 1024/32/adaptive shin        | # 0.445 s
mixed cold-create 2048//adaptive aws             | ###### 3.109 s
mixed unchanged-update 2048//adaptive aws        | ####### 3.278 s
mixed changed-update 2048//adaptive aws          | ####### 3.455 s
mixed pruned-update 2048//adaptive aws           | ######## 3.878 s
mixed cold-create 2048/64/adaptive shin          | ## 0.777 s
mixed unchanged-update 2048/64/adaptive shin     | # 0.209 s
mixed changed-update 2048/64/adaptive shin       | # 0.36 s
mixed pruned-update 2048/64/adaptive shin        | # 0.384 s
tiny-many cold-create 1024//adaptive aws         | ############################ 13.605 s
tiny-many unchanged-update 1024//adaptive aws    | ############################## 14.781 s
tiny-many changed-update 1024//adaptive aws      | ############################## 14.593 s
tiny-many pruned-update 1024//adaptive aws       | ############################# 14.098 s
tiny-many cold-create 1024/32/adaptive shin      | ##### 2.464 s
tiny-many unchanged-update 1024/32/adaptive shin | # 0.348 s
tiny-many changed-update 1024/32/adaptive shin   | # 0.495 s
tiny-many pruned-update 1024/32/adaptive shin    | # 0.59 s
tiny-many cold-create 2048//adaptive aws         | ############### 7.443 s
tiny-many unchanged-update 2048//adaptive aws    | ################ 8.125 s
tiny-many changed-update 2048//adaptive aws      | ############### 7.519 s
tiny-many pruned-update 2048//adaptive aws       | ################ 7.81 s
tiny-many cold-create 2048/64/adaptive shin      | ### 1.376 s
tiny-many unchanged-update 2048/64/adaptive shin | # 0.291 s
tiny-many changed-update 2048/64/adaptive shin   | # 0.429 s
tiny-many pruned-update 2048/64/adaptive shin    | # 0.526 s
```

### Init duration

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |       0.32 |  0.308 |  0.411 |   0.103 |   0.307 |   0.418 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      0.321 |   0.32 |  0.395 |   0.075 |   0.318 |   0.472 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      0.405 |  0.307 |  0.417 |    0.11 |   0.246 |    0.42 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      0.302 |   0.24 |  0.409 |   0.169 |   0.231 |   0.428 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      0.037 |  0.034 |  0.038 |   0.004 |   0.032 |   0.039 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.041 |  0.039 |  0.045 |   0.006 |   0.032 |    0.05 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.041 |   0.04 |  0.046 |   0.006 |   0.038 |   0.048 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |       0.04 |  0.039 |  0.047 |   0.008 |   0.038 |   0.048 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      0.376 |  0.315 |  0.383 |   0.068 |   0.241 |   0.385 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      0.297 |  0.294 |  0.302 |   0.008 |   0.221 |   0.314 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      0.304 |  0.286 |  0.325 |   0.039 |   0.232 |   0.378 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      0.297 |  0.238 |    0.3 |   0.062 |    0.23 |   0.302 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.043 |  0.041 |  0.048 |   0.007 |   0.035 |   0.048 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.041 |   0.04 |  0.042 |   0.002 |    0.04 |   0.049 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.039 |   0.04 |   0.001 |   0.038 |   0.047 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.041 |  0.041 |  0.042 |   0.001 |    0.04 |   0.043 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      0.328 |  0.304 |  0.368 |   0.064 |   0.237 |   0.411 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      0.316 |  0.303 |  0.321 |   0.018 |   0.235 |   0.411 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      0.369 |  0.326 |  0.413 |   0.087 |   0.311 |   0.424 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      0.304 |  0.296 |  0.304 |   0.008 |   0.232 |   0.316 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      0.041 |  0.041 |  0.044 |   0.003 |   0.032 |   0.046 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      0.037 |  0.033 |  0.037 |   0.004 |   0.031 |   0.044 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.045 |   0.04 |  0.045 |   0.005 |   0.038 |   0.047 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |       0.04 |  0.037 |  0.046 |   0.009 |   0.031 |   0.048 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      0.314 |   0.31 |  0.315 |   0.005 |   0.296 |   0.318 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      0.311 |  0.244 |  0.394 |    0.15 |   0.242 |   0.398 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      0.323 |   0.23 |  0.377 |   0.147 |   0.213 |   0.378 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      0.318 |  0.307 |  0.324 |   0.017 |   0.301 |   0.384 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.045 |  0.038 |  0.047 |   0.009 |   0.033 |   0.047 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.042 |  0.041 |  0.048 |   0.007 |   0.041 |   0.048 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.041 |  0.041 |  0.045 |   0.004 |    0.04 |    0.05 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.041 |  0.041 |  0.042 |   0.001 |   0.032 |   0.042 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      0.308 |    0.3 |  0.326 |   0.026 |   0.238 |   0.413 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      0.313 |  0.306 |  0.317 |   0.011 |   0.241 |   0.403 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      0.331 |  0.289 |  0.392 |   0.103 |   0.223 |   0.402 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      0.314 |  0.299 |  0.329 |    0.03 |   0.248 |   0.409 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      0.039 |  0.039 |  0.039 |       0 |   0.038 |   0.051 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |       0.04 |  0.037 |  0.045 |   0.008 |   0.033 |   0.048 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      0.044 |  0.042 |  0.046 |   0.004 |   0.041 |   0.047 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      0.039 |  0.038 |  0.043 |   0.005 |   0.036 |   0.047 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      0.309 |  0.253 |  0.314 |   0.061 |    0.23 |   0.323 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      0.347 |  0.315 |  0.384 |   0.069 |   0.289 |   0.388 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      0.307 |  0.282 |  0.312 |    0.03 |   0.245 |    0.39 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      0.322 |  0.321 |  0.398 |   0.077 |   0.242 |   0.413 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      0.038 |  0.034 |  0.039 |   0.005 |   0.034 |   0.041 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.035 |   0.04 |   0.005 |   0.032 |   0.041 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      0.041 |   0.04 |  0.041 |   0.001 |   0.034 |   0.048 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      0.039 |  0.032 |  0.042 |    0.01 |   0.032 |   0.043 |

```text
large-few cold-create 1024//adaptive aws         | ######################## 0.32 s
large-few unchanged-update 1024//adaptive aws    | ######################## 0.321 s
large-few changed-update 1024//adaptive aws      | ############################## 0.405 s
large-few pruned-update 1024//adaptive aws       | ###################### 0.302 s
large-few cold-create 1024/32/adaptive shin      | ### 0.037 s
large-few unchanged-update 1024/32/adaptive shin | ### 0.041 s
large-few changed-update 1024/32/adaptive shin   | ### 0.041 s
large-few pruned-update 1024/32/adaptive shin    | ### 0.04 s
large-few cold-create 2048//adaptive aws         | ############################ 0.376 s
large-few unchanged-update 2048//adaptive aws    | ###################### 0.297 s
large-few changed-update 2048//adaptive aws      | ####################### 0.304 s
large-few pruned-update 2048//adaptive aws       | ###################### 0.297 s
large-few cold-create 2048/64/adaptive shin      | ### 0.043 s
large-few unchanged-update 2048/64/adaptive shin | ### 0.041 s
large-few changed-update 2048/64/adaptive shin   | ### 0.039 s
large-few pruned-update 2048/64/adaptive shin    | ### 0.041 s
mixed cold-create 1024//adaptive aws             | ######################## 0.328 s
mixed unchanged-update 1024//adaptive aws        | ####################### 0.316 s
mixed changed-update 1024//adaptive aws          | ########################### 0.369 s
mixed pruned-update 1024//adaptive aws           | ####################### 0.304 s
mixed cold-create 1024/32/adaptive shin          | ### 0.041 s
mixed unchanged-update 1024/32/adaptive shin     | ### 0.037 s
mixed changed-update 1024/32/adaptive shin       | ### 0.045 s
mixed pruned-update 1024/32/adaptive shin        | ### 0.04 s
mixed cold-create 2048//adaptive aws             | ####################### 0.314 s
mixed unchanged-update 2048//adaptive aws        | ####################### 0.311 s
mixed changed-update 2048//adaptive aws          | ######################## 0.323 s
mixed pruned-update 2048//adaptive aws           | ######################## 0.318 s
mixed cold-create 2048/64/adaptive shin          | ### 0.045 s
mixed unchanged-update 2048/64/adaptive shin     | ### 0.042 s
mixed changed-update 2048/64/adaptive shin       | ### 0.041 s
mixed pruned-update 2048/64/adaptive shin        | ### 0.041 s
tiny-many cold-create 1024//adaptive aws         | ####################### 0.308 s
tiny-many unchanged-update 1024//adaptive aws    | ####################### 0.313 s
tiny-many changed-update 1024//adaptive aws      | ######################### 0.331 s
tiny-many pruned-update 1024//adaptive aws       | ####################### 0.314 s
tiny-many cold-create 1024/32/adaptive shin      | ### 0.039 s
tiny-many unchanged-update 1024/32/adaptive shin | ### 0.04 s
tiny-many changed-update 1024/32/adaptive shin   | ### 0.044 s
tiny-many pruned-update 1024/32/adaptive shin    | ### 0.039 s
tiny-many cold-create 2048//adaptive aws         | ####################### 0.309 s
tiny-many unchanged-update 2048//adaptive aws    | ########################## 0.347 s
tiny-many changed-update 2048//adaptive aws      | ####################### 0.307 s
tiny-many pruned-update 2048//adaptive aws       | ######################## 0.322 s
tiny-many cold-create 2048/64/adaptive shin      | ### 0.038 s
tiny-many unchanged-update 2048/64/adaptive shin | ### 0.039 s
tiny-many changed-update 2048/64/adaptive shin   | ### 0.041 s
tiny-many pruned-update 2048/64/adaptive shin    | ### 0.039 s
```

### Local wall time

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     71.847 |  71.29 | 74.564 |   3.274 |  69.737 |  76.666 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     40.265 | 38.155 | 40.521 |   2.366 |  33.087 |  40.744 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     40.189 | 39.632 | 44.292 |    4.66 |  39.029 |   45.85 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |       40.7 | 40.412 | 40.808 |   0.396 |   39.66 |   43.89 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |     67.536 | 65.779 | 67.667 |   1.888 |  65.028 |  68.891 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |     30.933 |  29.09 | 34.589 |   5.499 |  28.574 |  36.071 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      34.93 | 34.829 |  36.39 |   1.561 |  34.771 |  36.751 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |     34.597 | 34.499 | 36.133 |   1.634 |  34.414 |  38.836 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |     69.348 | 65.956 | 69.653 |   3.697 |  65.362 |  69.762 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |     34.671 | 34.593 | 37.845 |   3.252 |  33.035 |  37.948 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |     39.044 |  38.77 | 39.877 |   1.107 |  38.744 |  40.547 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |     39.316 | 38.677 | 39.913 |   1.236 |  38.543 |  40.237 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |     67.876 | 65.509 | 69.077 |   3.568 |  65.415 |  72.993 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |     31.316 | 29.645 | 31.329 |   1.684 |  28.893 |  32.147 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |     34.545 |  34.54 | 36.646 |   2.106 |  32.194 |  37.035 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |     34.978 | 34.366 | 36.615 |   2.249 |  31.147 |  39.326 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     71.124 | 70.804 |  71.31 |   0.506 |  70.793 |  71.711 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     34.757 | 33.239 | 35.076 |   1.837 |  33.197 |  39.688 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     38.841 | 38.539 | 40.159 |    1.62 |  38.456 |  45.355 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |     38.874 | 38.371 |  40.11 |   1.739 |  38.357 |  40.196 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |     66.122 | 65.583 | 67.052 |   1.469 |  64.988 |  67.114 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |     29.435 | 29.093 | 30.566 |   1.473 |  28.332 |  30.661 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |     34.286 | 34.228 | 35.578 |    1.35 |  33.849 |  35.668 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |     33.945 | 33.604 | 35.597 |   1.993 |  28.951 |  35.681 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |     65.273 |   64.1 |  65.68 |    1.58 |  63.699 |  68.575 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |     34.763 | 33.195 | 38.278 |   5.083 |   32.87 |  40.739 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |     38.255 | 34.826 | 38.321 |   3.495 |  33.924 |  39.915 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |     38.677 | 38.268 | 39.971 |   1.703 |  38.227 |  40.026 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |     65.849 | 64.844 | 66.139 |   1.295 |  64.516 |  66.522 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |     30.238 |  29.97 | 30.385 |   0.415 |   28.07 |  34.135 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      34.14 | 33.602 | 34.246 |   0.644 |   32.57 |  35.841 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |     34.298 | 33.694 | 35.375 |   1.681 |   33.68 |  35.608 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |     75.944 | 74.283 | 79.124 |   4.841 |  70.446 |  79.641 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |     43.216 | 43.072 |  45.08 |   2.008 |  38.584 |  45.469 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |     48.448 | 48.318 | 49.033 |   0.715 |  45.431 |  50.453 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |     48.672 | 47.295 | 49.367 |   2.072 |  43.697 |  61.467 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |     64.598 | 64.098 | 66.261 |   2.163 |  63.971 |  66.511 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |     29.881 | 28.329 | 29.906 |   1.577 |  27.962 |  33.527 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      34.03 | 33.686 | 35.289 |   1.603 |  33.367 |  35.479 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |     33.958 | 33.672 | 35.515 |   1.843 |  33.027 |  35.608 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |     69.318 | 69.151 | 70.615 |   1.464 |  68.947 |  70.718 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |     39.622 | 38.078 |  40.02 |   1.942 |   38.05 |  43.857 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |     43.431 | 39.889 | 44.184 |   4.295 |  38.608 |  45.193 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |     43.573 | 43.485 | 44.208 |   0.723 |  39.801 |  45.201 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |     64.599 | 63.724 | 66.305 |   2.581 |  63.642 |  66.534 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |     28.647 | 28.142 | 30.071 |   1.929 |  27.815 |  31.035 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |     33.379 | 33.286 | 33.885 |   0.599 |  30.274 |  35.396 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |     33.785 | 33.346 |  35.26 |   1.914 |  33.328 |  35.373 |

```text
large-few cold-create 1024//adaptive aws         | ############################ 71.847 s
large-few unchanged-update 1024//adaptive aws    | ################ 40.265 s
large-few changed-update 1024//adaptive aws      | ################ 40.189 s
large-few pruned-update 1024//adaptive aws       | ################ 40.7 s
large-few cold-create 1024/32/adaptive shin      | ########################### 67.536 s
large-few unchanged-update 1024/32/adaptive shin | ############ 30.933 s
large-few changed-update 1024/32/adaptive shin   | ############## 34.93 s
large-few pruned-update 1024/32/adaptive shin    | ############## 34.597 s
large-few cold-create 2048//adaptive aws         | ########################### 69.348 s
large-few unchanged-update 2048//adaptive aws    | ############## 34.671 s
large-few changed-update 2048//adaptive aws      | ############### 39.044 s
large-few pruned-update 2048//adaptive aws       | ################ 39.316 s
large-few cold-create 2048/64/adaptive shin      | ########################### 67.876 s
large-few unchanged-update 2048/64/adaptive shin | ############ 31.316 s
large-few changed-update 2048/64/adaptive shin   | ############## 34.545 s
large-few pruned-update 2048/64/adaptive shin    | ############## 34.978 s
mixed cold-create 1024//adaptive aws             | ############################ 71.124 s
mixed unchanged-update 1024//adaptive aws        | ############## 34.757 s
mixed changed-update 1024//adaptive aws          | ############### 38.841 s
mixed pruned-update 1024//adaptive aws           | ############### 38.874 s
mixed cold-create 1024/32/adaptive shin          | ########################## 66.122 s
mixed unchanged-update 1024/32/adaptive shin     | ############ 29.435 s
mixed changed-update 1024/32/adaptive shin       | ############## 34.286 s
mixed pruned-update 1024/32/adaptive shin        | ############# 33.945 s
mixed cold-create 2048//adaptive aws             | ########################## 65.273 s
mixed unchanged-update 2048//adaptive aws        | ############## 34.763 s
mixed changed-update 2048//adaptive aws          | ############### 38.255 s
mixed pruned-update 2048//adaptive aws           | ############### 38.677 s
mixed cold-create 2048/64/adaptive shin          | ########################## 65.849 s
mixed unchanged-update 2048/64/adaptive shin     | ############ 30.238 s
mixed changed-update 2048/64/adaptive shin       | ############# 34.14 s
mixed pruned-update 2048/64/adaptive shin        | ############## 34.298 s
tiny-many cold-create 1024//adaptive aws         | ############################## 75.944 s
tiny-many unchanged-update 1024//adaptive aws    | ################# 43.216 s
tiny-many changed-update 1024//adaptive aws      | ################### 48.448 s
tiny-many pruned-update 1024//adaptive aws       | ################### 48.672 s
tiny-many cold-create 1024/32/adaptive shin      | ########################## 64.598 s
tiny-many unchanged-update 1024/32/adaptive shin | ############ 29.881 s
tiny-many changed-update 1024/32/adaptive shin   | ############# 34.03 s
tiny-many pruned-update 1024/32/adaptive shin    | ############# 33.958 s
tiny-many cold-create 2048//adaptive aws         | ########################### 69.318 s
tiny-many unchanged-update 2048//adaptive aws    | ################ 39.622 s
tiny-many changed-update 2048//adaptive aws      | ################# 43.431 s
tiny-many pruned-update 2048//adaptive aws       | ################# 43.573 s
tiny-many cold-create 2048/64/adaptive shin      | ########################## 64.599 s
tiny-many unchanged-update 2048/64/adaptive shin | ########### 28.647 s
tiny-many changed-update 2048/64/adaptive shin   | ############# 33.379 s
tiny-many pruned-update 2048/64/adaptive shin    | ############# 33.785 s
```

### CDK deploy time

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (s) | Q1 (s) | Q3 (s) | IQR (s) | min (s) | max (s) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | ---------: | -----: | -----: | ------: | ------: | ------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      58.54 |  58.18 |   58.6 |    0.42 |   58.03 |   58.61 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      27.08 |  26.97 |  27.54 |    0.57 |   22.12 |   27.58 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      27.11 |  22.38 |  27.34 |    4.96 |   22.14 |   27.46 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      22.36 |  22.18 |  22.43 |    0.25 |   22.08 |   26.98 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      53.19 |  52.89 |   53.4 |    0.51 |   52.82 |   53.58 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      17.01 |  16.68 |  17.17 |    0.49 |   16.65 |   17.25 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      16.97 |  16.77 |  17.17 |     0.4 |   16.69 |   17.25 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      17.05 |   16.8 |  17.19 |    0.39 |   16.79 |   17.25 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      57.93 |  53.55 |  58.19 |    4.64 |   53.43 |   58.38 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      22.13 |  22.08 |  22.37 |    0.29 |      22 |   22.42 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      22.14 |  22.11 |  22.28 |    0.17 |   22.01 |   22.38 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      22.24 |  22.04 |  22.38 |    0.34 |   21.97 |   22.43 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      53.17 |  52.87 |   53.6 |    0.73 |   52.87 |   53.64 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      16.97 |  16.73 |  17.18 |    0.45 |   16.64 |   17.25 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      17.14 |  16.72 |  17.25 |    0.53 |   16.71 |   17.28 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      17.16 |  16.79 |  17.27 |    0.48 |   16.77 |   17.28 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      58.21 |  58.16 |  58.22 |    0.06 |   58.09 |   58.34 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      22.18 |   22.1 |  22.42 |    0.32 |   22.05 |   27.09 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      22.07 |  22.04 |  22.42 |    0.38 |   22.04 |   27.46 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      22.16 |  22.07 |  22.36 |    0.29 |   22.04 |   22.42 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      53.21 |  53.12 |  53.59 |    0.47 |   53.02 |   53.66 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |       17.1 |  16.75 |  17.23 |    0.48 |   16.65 |   17.26 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      17.07 |   16.9 |  17.13 |    0.23 |   16.78 |   17.23 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      17.07 |  16.75 |  17.26 |    0.51 |   16.75 |   17.29 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      53.13 |  53.04 |   53.2 |    0.16 |   52.82 |   53.41 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      22.03 |  22.03 |  22.38 |    0.35 |   21.99 |   22.41 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      22.05 |  22.01 |   22.1 |    0.09 |   17.26 |   22.24 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      22.09 |  22.01 |  22.23 |    0.22 |      22 |   22.43 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |       53.2 |  52.88 |  53.24 |    0.36 |   52.73 |   53.39 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      17.09 |  16.72 |  17.25 |    0.53 |   16.69 |   17.28 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |      17.03 |  16.86 |  17.21 |    0.35 |   16.68 |   17.27 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      17.18 |  16.82 |  17.23 |    0.41 |   16.79 |   17.24 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |      63.77 |  63.13 |  68.19 |    5.06 |   58.21 |   68.74 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |      32.31 |  32.26 |  32.66 |     0.4 |    27.5 |   32.92 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |      32.07 |  31.98 |  32.45 |    0.47 |   27.49 |   32.68 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |      32.65 |  31.96 |  32.77 |    0.81 |   27.02 |   32.86 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |      53.27 |  52.92 |  53.57 |    0.65 |    52.9 |   53.58 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |      16.97 |  16.77 |  17.23 |    0.46 |   16.71 |   17.26 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |      16.98 |  16.81 |  17.21 |     0.4 |    16.7 |   17.22 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |      17.06 |  16.79 |  17.26 |    0.47 |   16.76 |   17.34 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |      58.35 |  58.15 |  58.37 |    0.22 |   58.14 |   58.44 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |      27.14 |  27.14 |   27.4 |    0.26 |   22.47 |   27.53 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |      27.19 |  22.32 |   27.5 |    5.18 |   22.04 |    27.5 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |      27.18 |  27.13 |  27.53 |     0.4 |    22.3 |   27.54 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |      53.43 |  52.87 |   53.5 |    0.63 |   52.83 |   53.59 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |      17.06 |  16.68 |  17.22 |    0.54 |   16.65 |   17.26 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |         17 |  16.74 |  17.24 |     0.5 |   16.71 |    17.3 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |      17.15 |  16.82 |  17.26 |    0.44 |   16.77 |   17.31 |

```text
large-few cold-create 1024//adaptive aws         | ############################ 58.54 s
large-few unchanged-update 1024//adaptive aws    | ############# 27.08 s
large-few changed-update 1024//adaptive aws      | ############# 27.11 s
large-few pruned-update 1024//adaptive aws       | ########### 22.36 s
large-few cold-create 1024/32/adaptive shin      | ######################### 53.19 s
large-few unchanged-update 1024/32/adaptive shin | ######## 17.01 s
large-few changed-update 1024/32/adaptive shin   | ######## 16.97 s
large-few pruned-update 1024/32/adaptive shin    | ######## 17.05 s
large-few cold-create 2048//adaptive aws         | ########################### 57.93 s
large-few unchanged-update 2048//adaptive aws    | ########## 22.13 s
large-few changed-update 2048//adaptive aws      | ########## 22.14 s
large-few pruned-update 2048//adaptive aws       | ########## 22.24 s
large-few cold-create 2048/64/adaptive shin      | ######################### 53.17 s
large-few unchanged-update 2048/64/adaptive shin | ######## 16.97 s
large-few changed-update 2048/64/adaptive shin   | ######## 17.14 s
large-few pruned-update 2048/64/adaptive shin    | ######## 17.16 s
mixed cold-create 1024//adaptive aws             | ########################### 58.21 s
mixed unchanged-update 1024//adaptive aws        | ########## 22.18 s
mixed changed-update 1024//adaptive aws          | ########## 22.07 s
mixed pruned-update 1024//adaptive aws           | ########## 22.16 s
mixed cold-create 1024/32/adaptive shin          | ######################### 53.21 s
mixed unchanged-update 1024/32/adaptive shin     | ######## 17.1 s
mixed changed-update 1024/32/adaptive shin       | ######## 17.07 s
mixed pruned-update 1024/32/adaptive shin        | ######## 17.07 s
mixed cold-create 2048//adaptive aws             | ######################### 53.13 s
mixed unchanged-update 2048//adaptive aws        | ########## 22.03 s
mixed changed-update 2048//adaptive aws          | ########## 22.05 s
mixed pruned-update 2048//adaptive aws           | ########## 22.09 s
mixed cold-create 2048/64/adaptive shin          | ######################### 53.2 s
mixed unchanged-update 2048/64/adaptive shin     | ######## 17.09 s
mixed changed-update 2048/64/adaptive shin       | ######## 17.03 s
mixed pruned-update 2048/64/adaptive shin        | ######## 17.18 s
tiny-many cold-create 1024//adaptive aws         | ############################## 63.77 s
tiny-many unchanged-update 1024//adaptive aws    | ############### 32.31 s
tiny-many changed-update 1024//adaptive aws      | ############### 32.07 s
tiny-many pruned-update 1024//adaptive aws       | ############### 32.65 s
tiny-many cold-create 1024/32/adaptive shin      | ######################### 53.27 s
tiny-many unchanged-update 1024/32/adaptive shin | ######## 16.97 s
tiny-many changed-update 1024/32/adaptive shin   | ######## 16.98 s
tiny-many pruned-update 1024/32/adaptive shin    | ######## 17.06 s
tiny-many cold-create 2048//adaptive aws         | ########################### 58.35 s
tiny-many unchanged-update 2048//adaptive aws    | ############# 27.14 s
tiny-many changed-update 2048//adaptive aws      | ############# 27.19 s
tiny-many pruned-update 2048//adaptive aws       | ############# 27.18 s
tiny-many cold-create 2048/64/adaptive shin      | ######################### 53.43 s
tiny-many unchanged-update 2048/64/adaptive shin | ######## 17.06 s
tiny-many changed-update 2048/64/adaptive shin   | ######## 17 s
tiny-many pruned-update 2048/64/adaptive shin    | ######## 17.15 s
```

### Max memory

| Asset profile | Phase            | Memory MiB | Max concurrency | Source window bytes | Implementation |   n | median (MiB) | Q1 (MiB) | Q3 (MiB) | IQR (MiB) | min (MiB) | max (MiB) |
| ------------- | ---------------- | ---------: | --------------: | ------------------: | -------------- | --: | -----------: | -------: | -------: | --------: | --------: | --------: |
| large-few     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |          275 |      273 |      288 |        15 |       270 |       291 |
| large-few     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |          265 |      263 |      268 |         5 |       261 |       278 |
| large-few     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |          275 |      266 |      280 |        14 |       266 |       291 |
| large-few     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |          250 |      238 |      270 |        32 |       237 |       280 |
| large-few     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |          107 |      107 |      109 |         2 |        77 |       112 |
| large-few     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |           21 |       21 |       21 |         0 |        19 |        21 |
| large-few     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |           25 |       23 |       25 |         2 |        23 |        26 |
| large-few     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |           26 |       25 |       26 |         1 |        25 |        27 |
| large-few     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |          287 |      286 |      289 |         3 |       262 |       293 |
| large-few     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |          288 |      273 |      291 |        18 |       270 |       298 |
| large-few     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |          284 |      270 |      290 |        20 |       266 |       292 |
| large-few     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |          269 |      258 |      276 |        18 |       257 |       279 |
| large-few     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |          128 |      128 |      149 |        21 |       118 |       160 |
| large-few     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |           19 |       19 |       20 |         1 |        19 |        20 |
| large-few     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |           25 |       24 |       26 |         2 |        24 |        26 |
| large-few     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |           27 |       26 |       28 |         2 |        25 |        29 |
| mixed         | cold-create      |       1024 |                 |            adaptive | aws            |   5 |          200 |      199 |      201 |         2 |       197 |       205 |
| mixed         | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |          206 |      205 |      210 |         5 |       205 |       210 |
| mixed         | changed-update   |       1024 |                 |            adaptive | aws            |   5 |          206 |      206 |      209 |         3 |       203 |       214 |
| mixed         | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |          205 |      202 |      206 |         4 |       199 |       208 |
| mixed         | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |           75 |       71 |       77 |         6 |        67 |        78 |
| mixed         | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |           20 |       20 |       22 |         2 |        19 |        22 |
| mixed         | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |           21 |       21 |       23 |         2 |        21 |        23 |
| mixed         | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |           23 |       23 |       23 |         0 |        22 |        24 |
| mixed         | cold-create      |       2048 |                 |            adaptive | aws            |   5 |          213 |      211 |      215 |         4 |       205 |       215 |
| mixed         | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |          210 |      207 |      212 |         5 |       205 |       216 |
| mixed         | changed-update   |       2048 |                 |            adaptive | aws            |   5 |          214 |      207 |      214 |         7 |       207 |       222 |
| mixed         | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |          204 |      203 |      206 |         3 |       203 |       209 |
| mixed         | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |           71 |       70 |       71 |         1 |        69 |        84 |
| mixed         | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |           20 |       20 |       20 |         0 |        20 |        20 |
| mixed         | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |           22 |       22 |       22 |         0 |        21 |        22 |
| mixed         | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |           23 |       23 |       23 |         0 |        22 |        23 |
| tiny-many     | cold-create      |       1024 |                 |            adaptive | aws            |   5 |          202 |      201 |      206 |         5 |       199 |       209 |
| tiny-many     | unchanged-update |       1024 |                 |            adaptive | aws            |   5 |          210 |      205 |      215 |        10 |       204 |       224 |
| tiny-many     | changed-update   |       1024 |                 |            adaptive | aws            |   5 |          210 |      209 |      211 |         2 |       205 |       211 |
| tiny-many     | pruned-update    |       1024 |                 |            adaptive | aws            |   5 |          213 |      213 |      215 |         2 |       210 |       216 |
| tiny-many     | cold-create      |       1024 |              32 |            adaptive | shin           |   5 |           28 |       27 |       28 |         1 |        25 |        30 |
| tiny-many     | unchanged-update |       1024 |              32 |            adaptive | shin           |   5 |           23 |       23 |       25 |         2 |        23 |        25 |
| tiny-many     | changed-update   |       1024 |              32 |            adaptive | shin           |   5 |           23 |       23 |       23 |         0 |        23 |        25 |
| tiny-many     | pruned-update    |       1024 |              32 |            adaptive | shin           |   5 |           24 |       24 |       25 |         1 |        24 |        26 |
| tiny-many     | cold-create      |       2048 |                 |            adaptive | aws            |   5 |          269 |      261 |      272 |        11 |       259 |       276 |
| tiny-many     | unchanged-update |       2048 |                 |            adaptive | aws            |   5 |          265 |      264 |      267 |         3 |       262 |       270 |
| tiny-many     | changed-update   |       2048 |                 |            adaptive | aws            |   5 |          264 |      263 |      265 |         2 |       263 |       269 |
| tiny-many     | pruned-update    |       2048 |                 |            adaptive | aws            |   5 |          266 |      265 |      266 |         1 |       262 |       267 |
| tiny-many     | cold-create      |       2048 |              64 |            adaptive | shin           |   5 |           28 |       28 |       30 |         2 |        28 |        30 |
| tiny-many     | unchanged-update |       2048 |              64 |            adaptive | shin           |   5 |           23 |       23 |       24 |         1 |        23 |        25 |
| tiny-many     | changed-update   |       2048 |              64 |            adaptive | shin           |   5 |           23 |       23 |       23 |         0 |        23 |        23 |
| tiny-many     | pruned-update    |       2048 |              64 |            adaptive | shin           |   5 |           24 |       24 |       24 |         0 |        24 |        27 |

```text
large-few cold-create 1024//adaptive aws         | ############################# 275 MiB
large-few unchanged-update 1024//adaptive aws    | ############################ 265 MiB
large-few changed-update 1024//adaptive aws      | ############################# 275 MiB
large-few pruned-update 1024//adaptive aws       | ########################## 250 MiB
large-few cold-create 1024/32/adaptive shin      | ########### 107 MiB
large-few unchanged-update 1024/32/adaptive shin | ## 21 MiB
large-few changed-update 1024/32/adaptive shin   | ### 25 MiB
large-few pruned-update 1024/32/adaptive shin    | ### 26 MiB
large-few cold-create 2048//adaptive aws         | ############################## 287 MiB
large-few unchanged-update 2048//adaptive aws    | ############################## 288 MiB
large-few changed-update 2048//adaptive aws      | ############################## 284 MiB
large-few pruned-update 2048//adaptive aws       | ############################ 269 MiB
large-few cold-create 2048/64/adaptive shin      | ############# 128 MiB
large-few unchanged-update 2048/64/adaptive shin | ## 19 MiB
large-few changed-update 2048/64/adaptive shin   | ### 25 MiB
large-few pruned-update 2048/64/adaptive shin    | ### 27 MiB
mixed cold-create 1024//adaptive aws             | ##################### 200 MiB
mixed unchanged-update 1024//adaptive aws        | ##################### 206 MiB
mixed changed-update 1024//adaptive aws          | ##################### 206 MiB
mixed pruned-update 1024//adaptive aws           | ##################### 205 MiB
mixed cold-create 1024/32/adaptive shin          | ######## 75 MiB
mixed unchanged-update 1024/32/adaptive shin     | ## 20 MiB
mixed changed-update 1024/32/adaptive shin       | ## 21 MiB
mixed pruned-update 1024/32/adaptive shin        | ## 23 MiB
mixed cold-create 2048//adaptive aws             | ###################### 213 MiB
mixed unchanged-update 2048//adaptive aws        | ###################### 210 MiB
mixed changed-update 2048//adaptive aws          | ###################### 214 MiB
mixed pruned-update 2048//adaptive aws           | ##################### 204 MiB
mixed cold-create 2048/64/adaptive shin          | ####### 71 MiB
mixed unchanged-update 2048/64/adaptive shin     | ## 20 MiB
mixed changed-update 2048/64/adaptive shin       | ## 22 MiB
mixed pruned-update 2048/64/adaptive shin        | ## 23 MiB
tiny-many cold-create 1024//adaptive aws         | ##################### 202 MiB
tiny-many unchanged-update 1024//adaptive aws    | ###################### 210 MiB
tiny-many changed-update 1024//adaptive aws      | ###################### 210 MiB
tiny-many pruned-update 1024//adaptive aws       | ###################### 213 MiB
tiny-many cold-create 1024/32/adaptive shin      | ### 28 MiB
tiny-many unchanged-update 1024/32/adaptive shin | ## 23 MiB
tiny-many changed-update 1024/32/adaptive shin   | ## 23 MiB
tiny-many pruned-update 1024/32/adaptive shin    | ### 24 MiB
tiny-many cold-create 2048//adaptive aws         | ############################ 269 MiB
tiny-many unchanged-update 2048//adaptive aws    | ############################ 265 MiB
tiny-many changed-update 2048//adaptive aws      | ############################ 264 MiB
tiny-many pruned-update 2048//adaptive aws       | ############################ 266 MiB
tiny-many cold-create 2048/64/adaptive shin      | ### 28 MiB
tiny-many unchanged-update 2048/64/adaptive shin | ## 23 MiB
tiny-many changed-update 2048/64/adaptive shin   | ## 23 MiB
tiny-many pruned-update 2048/64/adaptive shin    | ### 24 MiB
```
