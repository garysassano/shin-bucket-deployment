# Shin Provider Benchmark Telemetry

Generated from Shin rows in `results.jsonl`. Raw benchmark evidence stays outside the repo.

## Summary

| Field               | Value                       |
| ------------------- | --------------------------- |
| Shin telemetry rows | 120                         |
| Config groups       | 6                           |
| Snapshot dates      | 2026-12-29                  |
| Regions             | eu-central-1                |
| Profiles            | large-few, mixed, tiny-many |

## large-few / 1024 MiB / max concurrency 32

### Runtime

| Phase            | State    | Request | Deployment work | Files | Bytes     | CDK deploy s | Local wall s | CloudWatch provider s | Summary duration ms | Billed s | Init s | Max memory MiB | Available MiB | Max concurrency | Row |
| ---------------- | -------- | ------- | --------------- | ----- | --------- | ------------ | ------------ | --------------------- | ------------------- | -------- | ------ | -------------- | ------------- | --------------- | --- |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 52.82        | 65.028       | 0.995                 | 989                 | 1.029    | 0.034  | 109            | 1024          | 32              | 5   |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 53.19        | 67.667       | 1.345                 | 1339                | 1.384    | 0.038  | 77             | 1024          | 32              | 53  |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 52.89        | 65.779       | 1.244                 | 1238                | 1.282    | 0.037  | 112            | 1024          | 32              | 101 |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 53.4         | 67.536       | 1.012                 | 1007                | 1.044    | 0.032  | 107            | 1024          | 32              | 149 |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 53.58        | 68.891       | 1.227                 | 1221                | 1.267    | 0.039  | 107            | 1024          | 32              | 197 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 16.68        | 28.574       | 0.176                 | 173                 | 0.208    | 0.032  | 21             | 1024          | 32              | 6   |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 17.01        | 29.09        | 0.198                 | 195                 | 0.239    | 0.041  | 21             | 1024          | 32              | 54  |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 16.65        | 34.589       | 0.215                 | 210                 | 0.266    | 0.05   | 21             | 1024          | 32              | 102 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 17.17        | 30.933       | 0.204                 | 201                 | 0.25     | 0.045  | 19             | 1024          | 32              | 150 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 17.25        | 36.071       | 0.194                 | 190                 | 0.233    | 0.039  | 21             | 1024          | 32              | 198 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 16.77        | 34.771       | 0.371                 | 367                 | 0.42     | 0.048  | 25             | 1024          | 32              | 7   |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 16.97        | 34.829       | 0.549                 | 546                 | 0.588    | 0.038  | 23             | 1024          | 32              | 55  |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 16.69        | 34.93        | 0.399                 | 395                 | 0.446    | 0.046  | 25             | 1024          | 32              | 103 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 17.17        | 36.751       | 0.373                 | 370                 | 0.414    | 0.04   | 23             | 1024          | 32              | 151 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 17.25        | 36.39        | 0.387                 | 384                 | 0.428    | 0.041  | 26             | 1024          | 32              | 199 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 16.8         | 34.499       | 0.412                 | 409                 | 0.46     | 0.047  | 27             | 1024          | 32              | 8   |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 17.05        | 34.597       | 0.549                 | 546                 | 0.59     | 0.04   | 25             | 1024          | 32              | 56  |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 16.79        | 34.414       | 0.425                 | 421                 | 0.463    | 0.038  | 26             | 1024          | 32              | 104 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 17.19        | 38.836       | 0.457                 | 454                 | 0.506    | 0.048  | 25             | 1024          | 32              | 152 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 17.25        | 36.133       | 0.403                 | 399                 | 0.442    | 0.039  | 26             | 1024          | 32              | 200 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 121     | 1               | 0                 | 0               | 0                  | 0                   | 828         | 0         | 0             | 0                    | 38          |
| cold-create      | 225     | 1               | 0                 | 0               | 0                  | 0                   | 1069        | 0         | 0             | 0                    | 44          |
| cold-create      | 139     | 1               | 0                 | 0               | 0                  | 0                   | 1054        | 0         | 0             | 0                    | 44          |
| cold-create      | 133     | 1               | 0                 | 0               | 0                  | 0                   | 832         | 0         | 0             | 0                    | 41          |
| cold-create      | 130     | 1               | 0                 | 0               | 0                  | 0                   | 1045        | 0         | 0             | 0                    | 45          |
| unchanged-update | 131     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 42          |
| unchanged-update | 150     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 44          |
| unchanged-update | 165     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 45          |
| unchanged-update | 160     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 40          |
| unchanged-update | 140     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 50          |
| changed-update   | 151     | 1               | 0                 | 0               | 0                  | 0                   | 173         | 0         | 0             | 0                    | 42          |
| changed-update   | 206     | 2               | 0                 | 0               | 0                  | 0                   | 298         | 0         | 0             | 0                    | 41          |
| changed-update   | 153     | 1               | 0                 | 0               | 0                  | 0                   | 203         | 0         | 0             | 0                    | 38          |
| changed-update   | 138     | 1               | 0                 | 0               | 0                  | 0                   | 193         | 0         | 0             | 0                    | 38          |
| changed-update   | 156     | 1               | 0                 | 0               | 0                  | 0                   | 181         | 0         | 0             | 0                    | 45          |
| pruned-update    | 154     | 1               | 0                 | 0               | 0                  | 0                   | 179         | 37        | 0             | 0                    | 38          |
| pruned-update    | 230     | 1               | 0                 | 0               | 0                  | 0                   | 238         | 31        | 0             | 0                    | 45          |
| pruned-update    | 142     | 1               | 0                 | 0               | 0                  | 0                   | 205         | 34        | 0             | 0                    | 38          |
| pruned-update    | 167     | 1               | 0                 | 0               | 0                  | 0                   | 204         | 39        | 0             | 0                    | 42          |
| pruned-update    | 143     | 1               | 0                 | 0               | 0                  | 0                   | 178         | 33        | 0             | 0                    | 44          |

### Object Work

| Phase            | Planned | Filtered | Markers | Destination objects | Destination metadata retained | Destination page objects high | Uploaded | Skipped | Inferred deleted | Delete batches | Conditional conflicts | Copied | MD5 hash attempts | MD5 skips | Catalog skips |
| ---------------- | ------- | -------- | ------- | ------------------- | ----------------------------- | ----------------------------- | -------- | ------- | ---------------- | -------------- | --------------------- | ------ | ----------------- | --------- | ------------- |
| cold-create      | 32      | 0        | 0       | 0                   | 0                             | 0                             | 32       | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 32      | 0        | 0       | 0                   | 0                             | 0                             | 32       | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 32      | 0        | 0       | 0                   | 0                             | 0                             | 32       | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 32      | 0        | 0       | 0                   | 0                             | 0                             | 32       | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 32      | 0        | 0       | 0                   | 0                             | 0                             | 32       | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| unchanged-update | 32      | 0        | 0       | 32                  | 32                            | 32                            | 0        | 32      | 0                | 0              | 0                     | 0      | 0                 | 0         | 32            |
| unchanged-update | 32      | 0        | 0       | 32                  | 32                            | 32                            | 0        | 32      | 0                | 0              | 0                     | 0      | 0                 | 0         | 32            |
| unchanged-update | 32      | 0        | 0       | 32                  | 32                            | 32                            | 0        | 32      | 0                | 0              | 0                     | 0      | 0                 | 0         | 32            |
| unchanged-update | 32      | 0        | 0       | 32                  | 32                            | 32                            | 0        | 32      | 0                | 0              | 0                     | 0      | 0                 | 0         | 32            |
| unchanged-update | 32      | 0        | 0       | 32                  | 32                            | 32                            | 0        | 32      | 0                | 0              | 0                     | 0      | 0                 | 0         | 32            |
| changed-update   | 32      | 0        | 0       | 32                  | 32                            | 32                            | 3        | 29      | 0                | 0              | 0                     | 0      | 0                 | 0         | 29            |
| changed-update   | 32      | 0        | 0       | 32                  | 32                            | 32                            | 3        | 29      | 0                | 0              | 0                     | 0      | 0                 | 0         | 29            |
| changed-update   | 32      | 0        | 0       | 32                  | 32                            | 32                            | 3        | 29      | 0                | 0              | 0                     | 0      | 0                 | 0         | 29            |
| changed-update   | 32      | 0        | 0       | 32                  | 32                            | 32                            | 3        | 29      | 0                | 0              | 0                     | 0      | 0                 | 0         | 29            |
| changed-update   | 32      | 0        | 0       | 32                  | 32                            | 32                            | 3        | 29      | 0                | 0              | 0                     | 0      | 0                 | 0         | 29            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 4              | 0                     | 0      | 0                 | 0         | 25            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 4              | 0                     | 0      | 0                 | 0         | 25            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 4              | 0                     | 0      | 0                 | 0         | 25            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 4              | 0                     | 0      | 0                 | 0         | 25            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 4              | 0                     | 0      | 0                 | 0         | 25            |

### Catalog Trust And Fallback

| Phase            | Trusted archives | Untrusted archives | Trusted entries | Fallback hash attempts | Sparse skips |
| ---------------- | ---------------- | ------------------ | --------------- | ---------------------- | ------------ |
| cold-create      | 1                | 0                  | 32              | 0                      | 0            |
| cold-create      | 1                | 0                  | 32              | 0                      | 0            |
| cold-create      | 1                | 0                  | 32              | 0                      | 0            |
| cold-create      | 1                | 0                  | 32              | 0                      | 0            |
| cold-create      | 1                | 0                  | 32              | 0                      | 0            |
| unchanged-update | 1                | 0                  | 32              | 0                      | 32           |
| unchanged-update | 1                | 0                  | 32              | 0                      | 32           |
| unchanged-update | 1                | 0                  | 32              | 0                      | 32           |
| unchanged-update | 1                | 0                  | 32              | 0                      | 32           |
| unchanged-update | 1                | 0                  | 32              | 0                      | 32           |
| changed-update   | 1                | 0                  | 32              | 0                      | 29           |
| changed-update   | 1                | 0                  | 32              | 0                      | 29           |
| changed-update   | 1                | 0                  | 32              | 0                      | 29           |
| changed-update   | 1                | 0                  | 32              | 0                      | 29           |
| changed-update   | 1                | 0                  | 32              | 0                      | 29           |
| pruned-update    | 1                | 0                  | 28              | 0                      | 25           |
| pruned-update    | 1                | 0                  | 28              | 0                      | 25           |
| pruned-update    | 1                | 0                  | 28              | 0                      | 25           |
| pruned-update    | 1                | 0                  | 28              | 0                      | 25           |
| pruned-update    | 1                | 0                  | 28              | 0                      | 25           |

### Bytes And Memory Window

| Phase            | Source zip bytes | Uploaded bytes | Copied bytes | Source planned bytes | Source fetched bytes | Resident bytes high | Global budget bytes | Global resident bytes current | Global resident bytes high |
| ---------------- | ---------------- | -------------- | ------------ | -------------------- | -------------------- | ------------------- | ------------------- | ----------------------------- | -------------------------- |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 91784653            | 536870912           | 0                             | 91784653                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 93006254            | 536870912           | 0                             | 93006254                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 91784653            | 536870912           | 0                             | 91784653                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 96738300            | 536870912           | 0                             | 96738300                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 89292486            | 536870912           | 0                             | 89292486                   |
| unchanged-update | 96742169         | 0              | 0            | 0                    | 0                    | 0                   | 536870912           | 0                             | 21536100                   |
| unchanged-update | 96742169         | 0              | 0            | 0                    | 0                    | 0                   | 536870912           | 0                             | 21536100                   |
| unchanged-update | 96742169         | 0              | 0            | 0                    | 0                    | 0                   | 536870912           | 0                             | 21536100                   |
| unchanged-update | 96742169         | 0              | 0            | 0                    | 0                    | 0                   | 536870912           | 0                             | 21536100                   |
| unchanged-update | 96742169         | 0              | 0            | 0                    | 0                    | 0                   | 536870912           | 0                             | 21536100                   |
| changed-update   | 96741915         | 8209740        | 0            | 1633396              | 1633396              | 1633396             | 536870912           | 0                             | 21536100                   |
| changed-update   | 96741915         | 8209740        | 0            | 1633396              | 1633396              | 1633396             | 536870912           | 0                             | 21536100                   |
| changed-update   | 96741915         | 8209740        | 0            | 1633396              | 1633396              | 1633396             | 536870912           | 0                             | 21536100                   |
| changed-update   | 96741915         | 8209740        | 0            | 1633396              | 1633396              | 1633396             | 536870912           | 0                             | 21536100                   |
| changed-update   | 96741915         | 8209740        | 0            | 1633396              | 1633396              | 1633396             | 536870912           | 0                             | 21536100                   |
| pruned-update    | 85084035         | 8209740        | 0            | 1633651              | 1633651              | 1633651             | 536870912           | 0                             | 21531292                   |
| pruned-update    | 85084035         | 8209740        | 0            | 1633651              | 1633651              | 1633651             | 536870912           | 0                             | 21531292                   |
| pruned-update    | 85084035         | 8209740        | 0            | 1633651              | 1633651              | 1633651             | 536870912           | 0                             | 21531292                   |
| pruned-update    | 85084035         | 8209740        | 0            | 1633651              | 1633651              | 1633651             | 536870912           | 0                             | 21531292                   |
| pruned-update    | 85084035         | 8209740        | 0            | 1633651              | 1633651              | 1633651             | 536870912           | 0                             | 21531292                   |

### Source Range Reads

| Phase            | Planned blocks | Fetched blocks | Get attempts | Get retries | Get throttled | Get retryable errors | Get permanent errors | Get request errors | Get body errors | Get short bodies | Get errors | Block hits | Block misses | Block refetches | Block waits | Waits fetching | Waits capacity | Replay claims | Replay after release | Replay after failure | Body attempts | Body replays | Active GETs high | Active readers high |
| ---------------- | -------------- | -------------- | ------------ | ----------- | ------------- | -------------------- | -------------------- | ------------------ | --------------- | ---------------- | ---------- | ---------- | ------------ | --------------- | ----------- | -------------- | -------------- | ------------- | -------------------- | -------------------- | ------------- | ------------ | ---------------- | ------------------- |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 10           | 0               | 241         | 241            | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 15                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 10           | 0               | 92          | 92             | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 14                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 9            | 0               | 126         | 126            | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 12                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 9            | 0               | 112         | 112            | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 14                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 10           | 0               | 114         | 114            | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 13                  |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |

### Transfer Scheduler

| Phase            | Scheduled | Completed | Failed | Cancelled | Panicked | In flight high |
| ---------------- | --------- | --------- | ------ | --------- | -------- | -------------- |
| cold-create      | 32        | 32        | 0      | 0         | 0        | 32             |
| cold-create      | 32        | 32        | 0      | 0         | 0        | 32             |
| cold-create      | 32        | 32        | 0      | 0         | 0        | 32             |
| cold-create      | 32        | 32        | 0      | 0         | 0        | 32             |
| cold-create      | 32        | 32        | 0      | 0         | 0        | 32             |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| changed-update   | 3         | 3         | 0      | 0         | 0        | 3              |
| changed-update   | 3         | 3         | 0      | 0         | 0        | 3              |
| changed-update   | 3         | 3         | 0      | 0         | 0        | 3              |
| changed-update   | 3         | 3         | 0      | 0         | 0        | 3              |
| changed-update   | 3         | 3         | 0      | 0         | 0        | 3              |
| pruned-update    | 3         | 3         | 0      | 0         | 0        | 3              |
| pruned-update    | 3         | 3         | 0      | 0         | 0        | 3              |
| pruned-update    | 3         | 3         | 0      | 0         | 0        | 3              |
| pruned-update    | 3         | 3         | 0      | 0         | 0        | 3              |
| pruned-update    | 3         | 3         | 0      | 0         | 0        | 3              |

### PutObject Pressure

| Phase            | Wire attempts | Failed attempts | Retry attempts | Throttled attempts | Retry wait ms | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | ------------- | --------------- | -------------- | ------------------ | ------------- | ----------------------- | -------------------- |
| cold-create      | 32            | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 32            | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 32            | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 32            | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 32            | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |

### CopyObject Pressure

| Phase            | Wire attempts | Failed attempts | Retry attempts | Throttled attempts | Retry wait ms | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | ------------- | --------------- | -------------- | ------------------ | ------------- | ----------------------- | -------------------- |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |

### DeleteObjects Pressure

| Phase            | SDK calls | Failed calls | Requested objects | Inferred deleted objects | Unconfirmed objects | NoSuchBucket requested identifiers | Retry attempts | Throttled attempts | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | --------- | ------------ | ----------------- | ------------------------ | ------------------- | ---------------------------------- | -------------- | ------------------ | ----------------------- | -------------------- |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 4         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 4         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 4         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 4         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 4         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |

### CloudFormation Callback

| Phase            | Wire attempts | Failed attempts | Retry attempts | Confirmed responses |
| ---------------- | ------------- | --------------- | -------------- | ------------------- |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |

## large-few / 2048 MiB / max concurrency 64

### Runtime

| Phase            | State    | Request | Deployment work | Files | Bytes     | CDK deploy s | Local wall s | CloudWatch provider s | Summary duration ms | Billed s | Init s | Max memory MiB | Available MiB | Max concurrency | Row |
| ---------------- | -------- | ------- | --------------- | ----- | --------- | ------------ | ------------ | --------------------- | ------------------- | -------- | ------ | -------------- | ------------- | --------------- | --- |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 52.87        | 65.509       | 1.02                  | 1015                | 1.062    | 0.041  | 128            | 2048          | 64              | 13  |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 53.17        | 65.415       | 1.344                 | 1338                | 1.392    | 0.048  | 160            | 2048          | 64              | 61  |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 52.87        | 69.077       | 1.028                 | 1022                | 1.071    | 0.043  | 149            | 2048          | 64              | 109 |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 53.64        | 72.993       | 0.862                 | 858                 | 0.897    | 0.035  | 128            | 2048          | 64              | 157 |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 53.6         | 67.876       | 1.342                 | 1336                | 1.39     | 0.048  | 118            | 2048          | 64              | 205 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 16.64        | 28.893       | 0.152                 | 150                 | 0.193    | 0.04   | 20             | 2048          | 64              | 14  |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 16.97        | 31.316       | 0.172                 | 169                 | 0.221    | 0.049  | 19             | 2048          | 64              | 62  |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 16.73        | 29.645       | 0.148                 | 145                 | 0.19     | 0.042  | 20             | 2048          | 64              | 110 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 17.18        | 32.147       | 0.148                 | 146                 | 0.189    | 0.04   | 19             | 2048          | 64              | 158 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 17.25        | 31.329       | 0.148                 | 146                 | 0.19     | 0.041  | 19             | 2048          | 64              | 206 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 16.71        | 34.54        | 0.325                 | 323                 | 0.364    | 0.039  | 25             | 2048          | 64              | 15  |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 17.14        | 32.194       | 0.376                 | 373                 | 0.416    | 0.039  | 24             | 2048          | 64              | 63  |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 16.72        | 34.545       | 0.313                 | 310                 | 0.354    | 0.04   | 26             | 2048          | 64              | 111 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 17.25        | 37.035       | 0.321                 | 318                 | 0.359    | 0.038  | 24             | 2048          | 64              | 159 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 17.28        | 36.646       | 0.363                 | 360                 | 0.411    | 0.047  | 26             | 2048          | 64              | 207 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 16.77        | 34.366       | 0.386                 | 384                 | 0.43     | 0.043  | 27             | 2048          | 64              | 16  |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 17.16        | 34.978       | 0.466                 | 464                 | 0.508    | 0.042  | 29             | 2048          | 64              | 64  |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 16.79        | 39.326       | 0.364                 | 358                 | 0.405    | 0.04   | 25             | 2048          | 64              | 112 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 17.27        | 36.615       | 0.369                 | 366                 | 0.41     | 0.041  | 26             | 2048          | 64              | 160 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 17.28        | 31.147       | 0.371                 | 368                 | 0.412    | 0.041  | 28             | 2048          | 64              | 208 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 115     | 1               | 0                 | 0               | 0                  | 0                   | 831         | 0         | 0             | 0                    | 68          |
| cold-create      | 122     | 1               | 0                 | 0               | 0                  | 0                   | 1178        | 0         | 0             | 0                    | 37          |
| cold-create      | 119     | 1               | 0                 | 0               | 0                  | 0                   | 867         | 0         | 0             | 0                    | 34          |
| cold-create      | 108     | 1               | 0                 | 0               | 0                  | 0                   | 706         | 0         | 0             | 0                    | 44          |
| cold-create      | 117     | 1               | 0                 | 0               | 0                  | 0                   | 1173        | 0         | 0             | 0                    | 45          |
| unchanged-update | 106     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 43          |
| unchanged-update | 125     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 43          |
| unchanged-update | 108     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 36          |
| unchanged-update | 109     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 37          |
| unchanged-update | 107     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 38          |
| changed-update   | 105     | 1               | 0                 | 0               | 0                  | 0                   | 178         | 0         | 0             | 0                    | 39          |
| changed-update   | 139     | 1               | 0                 | 0               | 0                  | 0                   | 183         | 0         | 0             | 0                    | 50          |
| changed-update   | 106     | 1               | 0                 | 0               | 0                  | 0                   | 167         | 0         | 0             | 0                    | 35          |
| changed-update   | 103     | 1               | 0                 | 0               | 0                  | 0                   | 169         | 0         | 0             | 0                    | 45          |
| changed-update   | 127     | 1               | 0                 | 0               | 0                  | 0                   | 186         | 0         | 0             | 0                    | 46          |
| pruned-update    | 111     | 1               | 0                 | 0               | 0                  | 0                   | 180         | 45        | 0             | 0                    | 46          |
| pruned-update    | 164     | 1               | 0                 | 0               | 0                  | 0                   | 214         | 39        | 0             | 0                    | 45          |
| pruned-update    | 105     | 1               | 0                 | 0               | 0                  | 0                   | 168         | 36        | 0             | 0                    | 48          |
| pruned-update    | 106     | 1               | 0                 | 0               | 0                  | 0                   | 175         | 38        | 0             | 0                    | 46          |
| pruned-update    | 115     | 1               | 0                 | 0               | 0                  | 0                   | 166         | 38        | 0             | 0                    | 47          |

### Object Work

| Phase            | Planned | Filtered | Markers | Destination objects | Destination metadata retained | Destination page objects high | Uploaded | Skipped | Inferred deleted | Delete batches | Conditional conflicts | Copied | MD5 hash attempts | MD5 skips | Catalog skips |
| ---------------- | ------- | -------- | ------- | ------------------- | ----------------------------- | ----------------------------- | -------- | ------- | ---------------- | -------------- | --------------------- | ------ | ----------------- | --------- | ------------- |
| cold-create      | 32      | 0        | 0       | 0                   | 0                             | 0                             | 32       | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 32      | 0        | 0       | 0                   | 0                             | 0                             | 32       | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 32      | 0        | 0       | 0                   | 0                             | 0                             | 32       | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 32      | 0        | 0       | 0                   | 0                             | 0                             | 32       | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 32      | 0        | 0       | 0                   | 0                             | 0                             | 32       | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| unchanged-update | 32      | 0        | 0       | 32                  | 32                            | 32                            | 0        | 32      | 0                | 0              | 0                     | 0      | 0                 | 0         | 32            |
| unchanged-update | 32      | 0        | 0       | 32                  | 32                            | 32                            | 0        | 32      | 0                | 0              | 0                     | 0      | 0                 | 0         | 32            |
| unchanged-update | 32      | 0        | 0       | 32                  | 32                            | 32                            | 0        | 32      | 0                | 0              | 0                     | 0      | 0                 | 0         | 32            |
| unchanged-update | 32      | 0        | 0       | 32                  | 32                            | 32                            | 0        | 32      | 0                | 0              | 0                     | 0      | 0                 | 0         | 32            |
| unchanged-update | 32      | 0        | 0       | 32                  | 32                            | 32                            | 0        | 32      | 0                | 0              | 0                     | 0      | 0                 | 0         | 32            |
| changed-update   | 32      | 0        | 0       | 32                  | 32                            | 32                            | 3        | 29      | 0                | 0              | 0                     | 0      | 0                 | 0         | 29            |
| changed-update   | 32      | 0        | 0       | 32                  | 32                            | 32                            | 3        | 29      | 0                | 0              | 0                     | 0      | 0                 | 0         | 29            |
| changed-update   | 32      | 0        | 0       | 32                  | 32                            | 32                            | 3        | 29      | 0                | 0              | 0                     | 0      | 0                 | 0         | 29            |
| changed-update   | 32      | 0        | 0       | 32                  | 32                            | 32                            | 3        | 29      | 0                | 0              | 0                     | 0      | 0                 | 0         | 29            |
| changed-update   | 32      | 0        | 0       | 32                  | 32                            | 32                            | 3        | 29      | 0                | 0              | 0                     | 0      | 0                 | 0         | 29            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 4              | 0                     | 0      | 0                 | 0         | 25            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 4              | 0                     | 0      | 0                 | 0         | 25            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 4              | 0                     | 0      | 0                 | 0         | 25            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 4              | 0                     | 0      | 0                 | 0         | 25            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 4              | 0                     | 0      | 0                 | 0         | 25            |

### Catalog Trust And Fallback

| Phase            | Trusted archives | Untrusted archives | Trusted entries | Fallback hash attempts | Sparse skips |
| ---------------- | ---------------- | ------------------ | --------------- | ---------------------- | ------------ |
| cold-create      | 1                | 0                  | 32              | 0                      | 0            |
| cold-create      | 1                | 0                  | 32              | 0                      | 0            |
| cold-create      | 1                | 0                  | 32              | 0                      | 0            |
| cold-create      | 1                | 0                  | 32              | 0                      | 0            |
| cold-create      | 1                | 0                  | 32              | 0                      | 0            |
| unchanged-update | 1                | 0                  | 32              | 0                      | 32           |
| unchanged-update | 1                | 0                  | 32              | 0                      | 32           |
| unchanged-update | 1                | 0                  | 32              | 0                      | 32           |
| unchanged-update | 1                | 0                  | 32              | 0                      | 32           |
| unchanged-update | 1                | 0                  | 32              | 0                      | 32           |
| changed-update   | 1                | 0                  | 32              | 0                      | 29           |
| changed-update   | 1                | 0                  | 32              | 0                      | 29           |
| changed-update   | 1                | 0                  | 32              | 0                      | 29           |
| changed-update   | 1                | 0                  | 32              | 0                      | 29           |
| changed-update   | 1                | 0                  | 32              | 0                      | 29           |
| pruned-update    | 1                | 0                  | 28              | 0                      | 25           |
| pruned-update    | 1                | 0                  | 28              | 0                      | 25           |
| pruned-update    | 1                | 0                  | 28              | 0                      | 25           |
| pruned-update    | 1                | 0                  | 28              | 0                      | 25           |
| pruned-update    | 1                | 0                  | 28              | 0                      | 25           |

### Bytes And Memory Window

| Phase            | Source zip bytes | Uploaded bytes | Copied bytes | Source planned bytes | Source fetched bytes | Resident bytes high | Global budget bytes | Global resident bytes current | Global resident bytes high |
| ---------------- | ---------------- | -------------- | ------------ | -------------------- | -------------------- | ------------------- | ------------------- | ----------------------------- | -------------------------- |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 96738300            | 1073741824          | 0                             | 96738300                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 93006254            | 1073741824          | 0                             | 93006254                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 96738300            | 1073741824          | 0                             | 96738300                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 96738300            | 1073741824          | 0                             | 96738300                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 96738300            | 1073741824          | 0                             | 96738300                   |
| unchanged-update | 96742169         | 0              | 0            | 0                    | 0                    | 0                   | 1073741824          | 0                             | 21536100                   |
| unchanged-update | 96742169         | 0              | 0            | 0                    | 0                    | 0                   | 1073741824          | 0                             | 21536100                   |
| unchanged-update | 96742169         | 0              | 0            | 0                    | 0                    | 0                   | 1073741824          | 0                             | 21536100                   |
| unchanged-update | 96742169         | 0              | 0            | 0                    | 0                    | 0                   | 1073741824          | 0                             | 21536100                   |
| unchanged-update | 96742169         | 0              | 0            | 0                    | 0                    | 0                   | 1073741824          | 0                             | 21536100                   |
| changed-update   | 96741915         | 8209740        | 0            | 1633396              | 1633396              | 1633396             | 1073741824          | 0                             | 21536100                   |
| changed-update   | 96741915         | 8209740        | 0            | 1633396              | 1633396              | 1633396             | 1073741824          | 0                             | 21536100                   |
| changed-update   | 96741915         | 8209740        | 0            | 1633396              | 1633396              | 1633396             | 1073741824          | 0                             | 21536100                   |
| changed-update   | 96741915         | 8209740        | 0            | 1633396              | 1633396              | 1633396             | 1073741824          | 0                             | 21536100                   |
| changed-update   | 96741915         | 8209740        | 0            | 1633396              | 1633396              | 1633396             | 1073741824          | 0                             | 21536100                   |
| pruned-update    | 85084035         | 8209740        | 0            | 1633651              | 1633651              | 1633651             | 1073741824          | 0                             | 21531292                   |
| pruned-update    | 85084035         | 8209740        | 0            | 1633651              | 1633651              | 1633651             | 1073741824          | 0                             | 21531292                   |
| pruned-update    | 85084035         | 8209740        | 0            | 1633651              | 1633651              | 1633651             | 1073741824          | 0                             | 21531292                   |
| pruned-update    | 85084035         | 8209740        | 0            | 1633651              | 1633651              | 1633651             | 1073741824          | 0                             | 21531292                   |
| pruned-update    | 85084035         | 8209740        | 0            | 1633651              | 1633651              | 1633651             | 1073741824          | 0                             | 21531292                   |

### Source Range Reads

| Phase            | Planned blocks | Fetched blocks | Get attempts | Get retries | Get throttled | Get retryable errors | Get permanent errors | Get request errors | Get body errors | Get short bodies | Get errors | Block hits | Block misses | Block refetches | Block waits | Waits fetching | Waits capacity | Replay claims | Replay after release | Replay after failure | Body attempts | Body replays | Active GETs high | Active readers high |
| ---------------- | -------------- | -------------- | ------------ | ----------- | ------------- | -------------------- | -------------------- | ------------------ | --------------- | ---------------- | ---------- | ---------- | ------------ | --------------- | ----------- | -------------- | -------------- | ------------- | -------------------- | -------------------- | ------------- | ------------ | ---------------- | ------------------- |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 227         | 227            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 13                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 162         | 162            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 10                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 183         | 183            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 13                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 212         | 212            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 14                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 323         | 323            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 13                  |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 3            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 7           | 7              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 7           | 6              | 1              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 7           | 7              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |

### Transfer Scheduler

| Phase            | Scheduled | Completed | Failed | Cancelled | Panicked | In flight high |
| ---------------- | --------- | --------- | ------ | --------- | -------- | -------------- |
| cold-create      | 32        | 32        | 0      | 0         | 0        | 32             |
| cold-create      | 32        | 32        | 0      | 0         | 0        | 32             |
| cold-create      | 32        | 32        | 0      | 0         | 0        | 32             |
| cold-create      | 32        | 32        | 0      | 0         | 0        | 32             |
| cold-create      | 32        | 32        | 0      | 0         | 0        | 32             |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| changed-update   | 3         | 3         | 0      | 0         | 0        | 3              |
| changed-update   | 3         | 3         | 0      | 0         | 0        | 3              |
| changed-update   | 3         | 3         | 0      | 0         | 0        | 3              |
| changed-update   | 3         | 3         | 0      | 0         | 0        | 3              |
| changed-update   | 3         | 3         | 0      | 0         | 0        | 3              |
| pruned-update    | 3         | 3         | 0      | 0         | 0        | 3              |
| pruned-update    | 3         | 3         | 0      | 0         | 0        | 3              |
| pruned-update    | 3         | 3         | 0      | 0         | 0        | 3              |
| pruned-update    | 3         | 3         | 0      | 0         | 0        | 3              |
| pruned-update    | 3         | 3         | 0      | 0         | 0        | 3              |

### PutObject Pressure

| Phase            | Wire attempts | Failed attempts | Retry attempts | Throttled attempts | Retry wait ms | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | ------------- | --------------- | -------------- | ------------------ | ------------- | ----------------------- | -------------------- |
| cold-create      | 32            | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 32            | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 32            | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 32            | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 32            | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 3             | 0               | 0              | 0                  | 0             | 0                       | 0                    |

### CopyObject Pressure

| Phase            | Wire attempts | Failed attempts | Retry attempts | Throttled attempts | Retry wait ms | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | ------------- | --------------- | -------------- | ------------------ | ------------- | ----------------------- | -------------------- |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |

### DeleteObjects Pressure

| Phase            | SDK calls | Failed calls | Requested objects | Inferred deleted objects | Unconfirmed objects | NoSuchBucket requested identifiers | Retry attempts | Throttled attempts | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | --------- | ------------ | ----------------- | ------------------------ | ------------------- | ---------------------------------- | -------------- | ------------------ | ----------------------- | -------------------- |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 4         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 4         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 4         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 4         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 4         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |

### CloudFormation Callback

| Phase            | Wire attempts | Failed attempts | Retry attempts | Confirmed responses |
| ---------------- | ------------- | --------------- | -------------- | ------------------- |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |

## mixed / 1024 MiB / max concurrency 32

### Runtime

| Phase            | State    | Request | Deployment work | Files | Bytes    | CDK deploy s | Local wall s | CloudWatch provider s | Summary duration ms | Billed s | Init s | Max memory MiB | Available MiB | Max concurrency | Row |
| ---------------- | -------- | ------- | --------------- | ----- | -------- | ------------ | ------------ | --------------------- | ------------------- | -------- | ------ | -------------- | ------------- | --------------- | --- |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 53.12        | 65.583       | 1.069                 | 1063                | 1.116    | 0.046  | 77             | 1024          | 32              | 21  |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 53.21        | 66.122       | 1.079                 | 1073                | 1.123    | 0.044  | 78             | 1024          | 32              | 69  |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 53.02        | 64.988       | 0.882                 | 876                 | 0.923    | 0.041  | 67             | 1024          | 32              | 117 |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 53.59        | 67.114       | 0.893                 | 888                 | 0.934    | 0.041  | 75             | 1024          | 32              | 165 |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 53.66        | 67.052       | 0.845                 | 840                 | 0.877    | 0.032  | 71             | 1024          | 32              | 213 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 16.65        | 28.332       | 0.201                 | 198                 | 0.239    | 0.037  | 22             | 1024          | 32              | 22  |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 17.1         | 29.435       | 0.181                 | 178                 | 0.212    | 0.031  | 22             | 1024          | 32              | 70  |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 16.75        | 29.093       | 0.222                 | 219                 | 0.267    | 0.044  | 19             | 1024          | 32              | 118 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 17.23        | 30.661       | 0.184                 | 181                 | 0.217    | 0.033  | 20             | 1024          | 32              | 166 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 17.26        | 30.566       | 0.205                 | 201                 | 0.242    | 0.037  | 20             | 1024          | 32              | 214 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 16.78        | 33.849       | 0.547                 | 543                 | 0.587    | 0.04   | 23             | 1024          | 32              | 23  |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 17.07        | 34.228       | 0.338                 | 335                 | 0.377    | 0.038  | 21             | 1024          | 32              | 71  |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 16.9         | 34.286       | 0.346                 | 342                 | 0.391    | 0.045  | 21             | 1024          | 32              | 119 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 17.13        | 35.668       | 0.35                  | 346                 | 0.398    | 0.047  | 21             | 1024          | 32              | 167 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 17.23        | 35.578       | 0.373                 | 369                 | 0.418    | 0.045  | 23             | 1024          | 32              | 215 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 16.75        | 33.604       | 0.569                 | 565                 | 0.617    | 0.048  | 23             | 1024          | 32              | 24  |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 17.07        | 33.945       | 0.434                 | 430                 | 0.481    | 0.046  | 22             | 1024          | 32              | 72  |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 16.75        | 28.951       | 0.365                 | 361                 | 0.405    | 0.04   | 23             | 1024          | 32              | 120 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 17.29        | 35.681       | 0.407                 | 404                 | 0.445    | 0.037  | 24             | 1024          | 32              | 168 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 17.26        | 35.597       | 0.355                 | 352                 | 0.387    | 0.031  | 23             | 1024          | 32              | 216 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 175     | 2               | 0                 | 0               | 0                  | 0                   | 842         | 0         | 0             | 0                    | 45          |
| cold-create      | 260     | 1               | 0                 | 0               | 0                  | 0                   | 767         | 0         | 0             | 0                    | 45          |
| cold-create      | 143     | 2               | 0                 | 0               | 0                  | 0                   | 686         | 0         | 0             | 0                    | 46          |
| cold-create      | 150     | 1               | 0                 | 0               | 0                  | 0                   | 699         | 0         | 0             | 0                    | 37          |
| cold-create      | 145     | 1               | 0                 | 0               | 0                  | 0                   | 652         | 0         | 0             | 0                    | 41          |
| unchanged-update | 159     | 2               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 38          |
| unchanged-update | 128     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 50          |
| unchanged-update | 172     | 2               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 46          |
| unchanged-update | 142     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 38          |
| unchanged-update | 154     | 2               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 47          |
| changed-update   | 265     | 2               | 0                 | 0               | 0                  | 0                   | 237         | 0         | 0             | 0                    | 40          |
| changed-update   | 150     | 1               | 0                 | 0               | 0                  | 0                   | 137         | 0         | 0             | 0                    | 46          |
| changed-update   | 165     | 2               | 0                 | 0               | 0                  | 0                   | 134         | 0         | 0             | 0                    | 41          |
| changed-update   | 174     | 2               | 0                 | 0               | 0                  | 0                   | 129         | 0         | 0             | 0                    | 42          |
| changed-update   | 176     | 2               | 0                 | 0               | 0                  | 0                   | 137         | 0         | 0             | 0                    | 54          |
| pruned-update    | 243     | 2               | 0                 | 0               | 0                  | 0                   | 208         | 68        | 0             | 0                    | 45          |
| pruned-update    | 191     | 2               | 0                 | 0               | 0                  | 0                   | 142         | 58        | 0             | 0                    | 37          |
| pruned-update    | 138     | 1               | 0                 | 0               | 0                  | 0                   | 127         | 55        | 0             | 0                    | 38          |
| pruned-update    | 143     | 1               | 0                 | 0               | 0                  | 0                   | 154         | 61        | 0             | 0                    | 44          |
| pruned-update    | 139     | 1               | 0                 | 0               | 0                  | 0                   | 128         | 49        | 0             | 0                    | 35          |

### Object Work

| Phase            | Planned | Filtered | Markers | Destination objects | Destination metadata retained | Destination page objects high | Uploaded | Skipped | Inferred deleted | Delete batches | Conditional conflicts | Copied | MD5 hash attempts | MD5 skips | Catalog skips |
| ---------------- | ------- | -------- | ------- | ------------------- | ----------------------------- | ----------------------------- | -------- | ------- | ---------------- | -------------- | --------------------- | ------ | ----------------- | --------- | ------------- |
| cold-create      | 442     | 0        | 0       | 0                   | 0                             | 0                             | 442      | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 442     | 0        | 0       | 0                   | 0                             | 0                             | 442      | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 442     | 0        | 0       | 0                   | 0                             | 0                             | 442      | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 442     | 0        | 0       | 0                   | 0                             | 0                             | 442      | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 442     | 0        | 0       | 0                   | 0                             | 0                             | 442      | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| unchanged-update | 442     | 0        | 0       | 442                 | 442                           | 442                           | 0        | 442     | 0                | 0              | 0                     | 0      | 0                 | 0         | 442           |
| unchanged-update | 442     | 0        | 0       | 442                 | 442                           | 442                           | 0        | 442     | 0                | 0              | 0                     | 0      | 0                 | 0         | 442           |
| unchanged-update | 442     | 0        | 0       | 442                 | 442                           | 442                           | 0        | 442     | 0                | 0              | 0                     | 0      | 0                 | 0         | 442           |
| unchanged-update | 442     | 0        | 0       | 442                 | 442                           | 442                           | 0        | 442     | 0                | 0              | 0                     | 0      | 0                 | 0         | 442           |
| unchanged-update | 442     | 0        | 0       | 442                 | 442                           | 442                           | 0        | 442     | 0                | 0              | 0                     | 0      | 0                 | 0         | 442           |
| changed-update   | 442     | 0        | 0       | 442                 | 442                           | 442                           | 6        | 436     | 0                | 0              | 0                     | 0      | 0                 | 0         | 436           |
| changed-update   | 442     | 0        | 0       | 442                 | 442                           | 442                           | 6        | 436     | 0                | 0              | 0                     | 0      | 0                 | 0         | 436           |
| changed-update   | 442     | 0        | 0       | 442                 | 442                           | 442                           | 6        | 436     | 0                | 0              | 0                     | 0      | 0                 | 0         | 436           |
| changed-update   | 442     | 0        | 0       | 442                 | 442                           | 442                           | 6        | 436     | 0                | 0              | 0                     | 0      | 0                 | 0         | 436           |
| changed-update   | 442     | 0        | 0       | 442                 | 442                           | 442                           | 6        | 436     | 0                | 0              | 0                     | 0      | 0                 | 0         | 436           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 45             | 0                     | 0      | 0                 | 0         | 391           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 45             | 0                     | 0      | 0                 | 0         | 391           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 45             | 0                     | 0      | 0                 | 0         | 391           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 45             | 0                     | 0      | 0                 | 0         | 391           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 45             | 0                     | 0      | 0                 | 0         | 391           |

### Catalog Trust And Fallback

| Phase            | Trusted archives | Untrusted archives | Trusted entries | Fallback hash attempts | Sparse skips |
| ---------------- | ---------------- | ------------------ | --------------- | ---------------------- | ------------ |
| cold-create      | 1                | 0                  | 442             | 0                      | 0            |
| cold-create      | 1                | 0                  | 442             | 0                      | 0            |
| cold-create      | 1                | 0                  | 442             | 0                      | 0            |
| cold-create      | 1                | 0                  | 442             | 0                      | 0            |
| cold-create      | 1                | 0                  | 442             | 0                      | 0            |
| unchanged-update | 1                | 0                  | 442             | 0                      | 442          |
| unchanged-update | 1                | 0                  | 442             | 0                      | 442          |
| unchanged-update | 1                | 0                  | 442             | 0                      | 442          |
| unchanged-update | 1                | 0                  | 442             | 0                      | 442          |
| unchanged-update | 1                | 0                  | 442             | 0                      | 442          |
| changed-update   | 1                | 0                  | 442             | 0                      | 436          |
| changed-update   | 1                | 0                  | 442             | 0                      | 436          |
| changed-update   | 1                | 0                  | 442             | 0                      | 436          |
| changed-update   | 1                | 0                  | 442             | 0                      | 436          |
| changed-update   | 1                | 0                  | 442             | 0                      | 436          |
| pruned-update    | 1                | 0                  | 397             | 0                      | 391          |
| pruned-update    | 1                | 0                  | 397             | 0                      | 391          |
| pruned-update    | 1                | 0                  | 397             | 0                      | 391          |
| pruned-update    | 1                | 0                  | 397             | 0                      | 391          |
| pruned-update    | 1                | 0                  | 397             | 0                      | 391          |

### Bytes And Memory Window

| Phase            | Source zip bytes | Uploaded bytes | Copied bytes | Source planned bytes | Source fetched bytes | Resident bytes high | Global budget bytes | Global resident bytes current | Global resident bytes high |
| ---------------- | ---------------- | -------------- | ------------ | -------------------- | -------------------- | ------------------- | ------------------- | ----------------------------- | -------------------------- |
| cold-create      | 26662015         | 52904649       | 0            | 26611368             | 26611368             | 26611368            | 536870912           | 0                             | 26611368                   |
| cold-create      | 26662015         | 52904649       | 0            | 26611368             | 26611368             | 26611368            | 536870912           | 0                             | 26611368                   |
| cold-create      | 26662015         | 52904649       | 0            | 26611368             | 26611368             | 26611368            | 536870912           | 0                             | 26611368                   |
| cold-create      | 26662015         | 52904649       | 0            | 26611368             | 26611368             | 26611368            | 536870912           | 0                             | 26611368                   |
| cold-create      | 26662015         | 52904649       | 0            | 26611368             | 26611368             | 26611368            | 536870912           | 0                             | 26611368                   |
| unchanged-update | 26662015         | 0              | 0            | 0                    | 0                    | 0                   | 536870912           | 0                             | 22042860                   |
| unchanged-update | 26662015         | 0              | 0            | 0                    | 0                    | 0                   | 536870912           | 0                             | 22042860                   |
| unchanged-update | 26662015         | 0              | 0            | 0                    | 0                    | 0                   | 536870912           | 0                             | 22042860                   |
| unchanged-update | 26662015         | 0              | 0            | 0                    | 0                    | 0                   | 536870912           | 0                             | 22042860                   |
| unchanged-update | 26662015         | 0              | 0            | 0                    | 0                    | 0                   | 536870912           | 0                             | 22042860                   |
| changed-update   | 26662091         | 1379190        | 0            | 641929               | 641929               | 641929              | 536870912           | 0                             | 22042860                   |
| changed-update   | 26662091         | 1379190        | 0            | 641929               | 641929               | 641929              | 536870912           | 0                             | 22042860                   |
| changed-update   | 26662091         | 1379190        | 0            | 641929               | 641929               | 641929              | 536870912           | 0                             | 22042860                   |
| changed-update   | 26662091         | 1379190        | 0            | 641929               | 641929               | 641929              | 536870912           | 0                             | 22042860                   |
| changed-update   | 26662091         | 1379190        | 0            | 641929               | 641929               | 641929              | 536870912           | 0                             | 22042860                   |
| pruned-update    | 24469268         | 1379190        | 0            | 636937               | 636937               | 636937              | 536870912           | 0                             | 21987396                   |
| pruned-update    | 24469268         | 1379190        | 0            | 636937               | 636937               | 636937              | 536870912           | 0                             | 21987396                   |
| pruned-update    | 24469268         | 1379190        | 0            | 636937               | 636937               | 636937              | 536870912           | 0                             | 21987396                   |
| pruned-update    | 24469268         | 1379190        | 0            | 636937               | 636937               | 636937              | 536870912           | 0                             | 21987396                   |
| pruned-update    | 24469268         | 1379190        | 0            | 636937               | 636937               | 636937              | 536870912           | 0                             | 21987396                   |

### Source Range Reads

| Phase            | Planned blocks | Fetched blocks | Get attempts | Get retries | Get throttled | Get retryable errors | Get permanent errors | Get request errors | Get body errors | Get short bodies | Get errors | Block hits | Block misses | Block refetches | Block waits | Waits fetching | Waits capacity | Replay claims | Replay after release | Replay after failure | Body attempts | Body replays | Active GETs high | Active readers high |
| ---------------- | -------------- | -------------- | ------------ | ----------- | ------------- | -------------------- | -------------------- | ------------------ | --------------- | ---------------- | ---------- | ---------- | ------------ | --------------- | ----------- | -------------- | -------------- | ------------- | -------------------- | -------------------- | ------------- | ------------ | ---------------- | ------------------- |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 96          | 96             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 98          | 98             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 84          | 84             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 95          | 95             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 89          | 89             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 21          | 21             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 18          | 18             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 17          | 17             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 21          | 21             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 19          | 19             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 17          | 17             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 17          | 17             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |

### Transfer Scheduler

| Phase            | Scheduled | Completed | Failed | Cancelled | Panicked | In flight high |
| ---------------- | --------- | --------- | ------ | --------- | -------- | -------------- |
| cold-create      | 442       | 442       | 0      | 0         | 0        | 32             |
| cold-create      | 442       | 442       | 0      | 0         | 0        | 32             |
| cold-create      | 442       | 442       | 0      | 0         | 0        | 32             |
| cold-create      | 442       | 442       | 0      | 0         | 0        | 32             |
| cold-create      | 442       | 442       | 0      | 0         | 0        | 32             |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| changed-update   | 6         | 6         | 0      | 0         | 0        | 6              |
| changed-update   | 6         | 6         | 0      | 0         | 0        | 6              |
| changed-update   | 6         | 6         | 0      | 0         | 0        | 6              |
| changed-update   | 6         | 6         | 0      | 0         | 0        | 6              |
| changed-update   | 6         | 6         | 0      | 0         | 0        | 6              |
| pruned-update    | 6         | 6         | 0      | 0         | 0        | 6              |
| pruned-update    | 6         | 6         | 0      | 0         | 0        | 6              |
| pruned-update    | 6         | 6         | 0      | 0         | 0        | 6              |
| pruned-update    | 6         | 6         | 0      | 0         | 0        | 6              |
| pruned-update    | 6         | 6         | 0      | 0         | 0        | 6              |

### PutObject Pressure

| Phase            | Wire attempts | Failed attempts | Retry attempts | Throttled attempts | Retry wait ms | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | ------------- | --------------- | -------------- | ------------------ | ------------- | ----------------------- | -------------------- |
| cold-create      | 442           | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 442           | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 442           | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 442           | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 442           | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |

### CopyObject Pressure

| Phase            | Wire attempts | Failed attempts | Retry attempts | Throttled attempts | Retry wait ms | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | ------------- | --------------- | -------------- | ------------------ | ------------- | ----------------------- | -------------------- |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |

### DeleteObjects Pressure

| Phase            | SDK calls | Failed calls | Requested objects | Inferred deleted objects | Unconfirmed objects | NoSuchBucket requested identifiers | Retry attempts | Throttled attempts | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | --------- | ------------ | ----------------- | ------------------------ | ------------------- | ---------------------------------- | -------------- | ------------------ | ----------------------- | -------------------- |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 45        | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 45        | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 45        | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 45        | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 45        | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |

### CloudFormation Callback

| Phase            | Wire attempts | Failed attempts | Retry attempts | Confirmed responses |
| ---------------- | ------------- | --------------- | -------------- | ------------------- |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |

## mixed / 2048 MiB / max concurrency 64

### Runtime

| Phase            | State    | Request | Deployment work | Files | Bytes    | CDK deploy s | Local wall s | CloudWatch provider s | Summary duration ms | Billed s | Init s | Max memory MiB | Available MiB | Max concurrency | Row |
| ---------------- | -------- | ------- | --------------- | ----- | -------- | ------------ | ------------ | --------------------- | ------------------- | -------- | ------ | -------------- | ------------- | --------------- | --- |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 52.73        | 64.844       | 0.67                  | 665                 | 0.708    | 0.038  | 70             | 2048          | 64              | 29  |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 53.2         | 65.849       | 0.766                 | 760                 | 0.813    | 0.047  | 71             | 2048          | 64              | 77  |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 52.88        | 64.516       | 0.617                 | 613                 | 0.65     | 0.033  | 84             | 2048          | 64              | 125 |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 53.24        | 66.522       | 0.73                  | 724                 | 0.777    | 0.047  | 71             | 2048          | 64              | 173 |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 53.39        | 66.139       | 0.741                 | 736                 | 0.787    | 0.045  | 69             | 2048          | 64              | 221 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 16.69        | 28.07        | 0.167                 | 165                 | 0.209    | 0.041  | 20             | 2048          | 64              | 30  |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 17.09        | 34.135       | 0.178                 | 175                 | 0.226    | 0.048  | 20             | 2048          | 64              | 78  |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 16.72        | 29.97        | 0.191                 | 188                 | 0.239    | 0.048  | 20             | 2048          | 64              | 126 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 17.25        | 30.385       | 0.155                 | 153                 | 0.197    | 0.041  | 20             | 2048          | 64              | 174 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 17.28        | 30.238       | 0.161                 | 158                 | 0.204    | 0.042  | 20             | 2048          | 64              | 222 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 16.68        | 33.602       | 0.297                 | 295                 | 0.338    | 0.04   | 22             | 2048          | 64              | 31  |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 17.03        | 34.14        | 0.317                 | 314                 | 0.368    | 0.05   | 22             | 2048          | 64              | 79  |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 16.86        | 34.246       | 0.35                  | 348                 | 0.391    | 0.041  | 21             | 2048          | 64              | 127 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 17.21        | 35.841       | 0.29                  | 288                 | 0.332    | 0.041  | 22             | 2048          | 64              | 175 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 17.27        | 32.57        | 0.315                 | 313                 | 0.36     | 0.045  | 22             | 2048          | 64              | 223 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 16.79        | 33.68        | 0.334                 | 331                 | 0.376    | 0.042  | 23             | 2048          | 64              | 32  |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 17.18        | 34.298       | 0.369                 | 367                 | 0.412    | 0.042  | 22             | 2048          | 64              | 80  |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 16.82        | 33.694       | 0.351                 | 349                 | 0.384    | 0.032  | 23             | 2048          | 64              | 128 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 17.23        | 35.608       | 0.338                 | 335                 | 0.379    | 0.041  | 23             | 2048          | 64              | 176 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 17.24        | 35.375       | 0.376                 | 372                 | 0.417    | 0.041  | 23             | 2048          | 64              | 224 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 131     | 1               | 0                 | 0               | 0                  | 0                   | 494         | 0         | 0             | 0                    | 39          |
| cold-create      | 122     | 2               | 0                 | 1               | 0                  | 0                   | 590         | 0         | 0             | 0                    | 47          |
| cold-create      | 110     | 1               | 0                 | 0               | 0                  | 0                   | 464         | 0         | 0             | 0                    | 39          |
| cold-create      | 132     | 2               | 0                 | 0               | 0                  | 0                   | 553         | 0         | 0             | 0                    | 38          |
| cold-create      | 135     | 2               | 0                 | 0               | 0                  | 0                   | 553         | 0         | 0             | 0                    | 46          |
| unchanged-update | 112     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 52          |
| unchanged-update | 134     | 2               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 40          |
| unchanged-update | 140     | 2               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 47          |
| unchanged-update | 114     | 2               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 38          |
| unchanged-update | 117     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 40          |
| changed-update   | 125     | 1               | 0                 | 0               | 0                  | 0                   | 128         | 0         | 0             | 0                    | 40          |
| changed-update   | 142     | 2               | 0                 | 1               | 0                  | 0                   | 126         | 0         | 0             | 0                    | 45          |
| changed-update   | 125     | 2               | 0                 | 0               | 0                  | 0                   | 172         | 0         | 0             | 0                    | 49          |
| changed-update   | 116     | 1               | 0                 | 0               | 0                  | 0                   | 131         | 0         | 0             | 0                    | 40          |
| changed-update   | 136     | 2               | 0                 | 0               | 0                  | 0                   | 137         | 0         | 0             | 0                    | 38          |
| pruned-update    | 106     | 1               | 0                 | 0               | 0                  | 0                   | 120         | 56        | 0             | 0                    | 47          |
| pruned-update    | 113     | 2               | 0                 | 0               | 0                  | 0                   | 156         | 53        | 0             | 0                    | 43          |
| pruned-update    | 102     | 1               | 0                 | 0               | 0                  | 0                   | 148         | 50        | 0             | 0                    | 47          |
| pruned-update    | 105     | 1               | 0                 | 0               | 0                  | 0                   | 129         | 55        | 0             | 0                    | 44          |
| pruned-update    | 114     | 1               | 0                 | 0               | 0                  | 0                   | 130         | 83        | 0             | 0                    | 44          |

### Object Work

| Phase            | Planned | Filtered | Markers | Destination objects | Destination metadata retained | Destination page objects high | Uploaded | Skipped | Inferred deleted | Delete batches | Conditional conflicts | Copied | MD5 hash attempts | MD5 skips | Catalog skips |
| ---------------- | ------- | -------- | ------- | ------------------- | ----------------------------- | ----------------------------- | -------- | ------- | ---------------- | -------------- | --------------------- | ------ | ----------------- | --------- | ------------- |
| cold-create      | 442     | 0        | 0       | 0                   | 0                             | 0                             | 442      | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 442     | 0        | 0       | 0                   | 0                             | 0                             | 442      | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 442     | 0        | 0       | 0                   | 0                             | 0                             | 442      | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 442     | 0        | 0       | 0                   | 0                             | 0                             | 442      | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 442     | 0        | 0       | 0                   | 0                             | 0                             | 442      | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| unchanged-update | 442     | 0        | 0       | 442                 | 442                           | 442                           | 0        | 442     | 0                | 0              | 0                     | 0      | 0                 | 0         | 442           |
| unchanged-update | 442     | 0        | 0       | 442                 | 442                           | 442                           | 0        | 442     | 0                | 0              | 0                     | 0      | 0                 | 0         | 442           |
| unchanged-update | 442     | 0        | 0       | 442                 | 442                           | 442                           | 0        | 442     | 0                | 0              | 0                     | 0      | 0                 | 0         | 442           |
| unchanged-update | 442     | 0        | 0       | 442                 | 442                           | 442                           | 0        | 442     | 0                | 0              | 0                     | 0      | 0                 | 0         | 442           |
| unchanged-update | 442     | 0        | 0       | 442                 | 442                           | 442                           | 0        | 442     | 0                | 0              | 0                     | 0      | 0                 | 0         | 442           |
| changed-update   | 442     | 0        | 0       | 442                 | 442                           | 442                           | 6        | 436     | 0                | 0              | 0                     | 0      | 0                 | 0         | 436           |
| changed-update   | 442     | 0        | 0       | 442                 | 442                           | 442                           | 6        | 436     | 0                | 0              | 0                     | 0      | 0                 | 0         | 436           |
| changed-update   | 442     | 0        | 0       | 442                 | 442                           | 442                           | 6        | 436     | 0                | 0              | 0                     | 0      | 0                 | 0         | 436           |
| changed-update   | 442     | 0        | 0       | 442                 | 442                           | 442                           | 6        | 436     | 0                | 0              | 0                     | 0      | 0                 | 0         | 436           |
| changed-update   | 442     | 0        | 0       | 442                 | 442                           | 442                           | 6        | 436     | 0                | 0              | 0                     | 0      | 0                 | 0         | 436           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 45             | 0                     | 0      | 0                 | 0         | 391           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 45             | 0                     | 0      | 0                 | 0         | 391           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 45             | 0                     | 0      | 0                 | 0         | 391           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 45             | 0                     | 0      | 0                 | 0         | 391           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 45             | 0                     | 0      | 0                 | 0         | 391           |

### Catalog Trust And Fallback

| Phase            | Trusted archives | Untrusted archives | Trusted entries | Fallback hash attempts | Sparse skips |
| ---------------- | ---------------- | ------------------ | --------------- | ---------------------- | ------------ |
| cold-create      | 1                | 0                  | 442             | 0                      | 0            |
| cold-create      | 1                | 0                  | 442             | 0                      | 0            |
| cold-create      | 1                | 0                  | 442             | 0                      | 0            |
| cold-create      | 1                | 0                  | 442             | 0                      | 0            |
| cold-create      | 1                | 0                  | 442             | 0                      | 0            |
| unchanged-update | 1                | 0                  | 442             | 0                      | 442          |
| unchanged-update | 1                | 0                  | 442             | 0                      | 442          |
| unchanged-update | 1                | 0                  | 442             | 0                      | 442          |
| unchanged-update | 1                | 0                  | 442             | 0                      | 442          |
| unchanged-update | 1                | 0                  | 442             | 0                      | 442          |
| changed-update   | 1                | 0                  | 442             | 0                      | 436          |
| changed-update   | 1                | 0                  | 442             | 0                      | 436          |
| changed-update   | 1                | 0                  | 442             | 0                      | 436          |
| changed-update   | 1                | 0                  | 442             | 0                      | 436          |
| changed-update   | 1                | 0                  | 442             | 0                      | 436          |
| pruned-update    | 1                | 0                  | 397             | 0                      | 391          |
| pruned-update    | 1                | 0                  | 397             | 0                      | 391          |
| pruned-update    | 1                | 0                  | 397             | 0                      | 391          |
| pruned-update    | 1                | 0                  | 397             | 0                      | 391          |
| pruned-update    | 1                | 0                  | 397             | 0                      | 391          |

### Bytes And Memory Window

| Phase            | Source zip bytes | Uploaded bytes | Copied bytes | Source planned bytes | Source fetched bytes | Resident bytes high | Global budget bytes | Global resident bytes current | Global resident bytes high |
| ---------------- | ---------------- | -------------- | ------------ | -------------------- | -------------------- | ------------------- | ------------------- | ----------------------------- | -------------------------- |
| cold-create      | 26662015         | 52904649       | 0            | 26611368             | 26611368             | 26611368            | 1073741824          | 0                             | 26611368                   |
| cold-create      | 26662015         | 52904649       | 0            | 26611368             | 26611368             | 26611368            | 1073741824          | 0                             | 26611368                   |
| cold-create      | 26662015         | 52904649       | 0            | 26611368             | 26611368             | 26611368            | 1073741824          | 0                             | 26611368                   |
| cold-create      | 26662015         | 52904649       | 0            | 26611368             | 26611368             | 26611368            | 1073741824          | 0                             | 26611368                   |
| cold-create      | 26662015         | 52904649       | 0            | 26611368             | 26611368             | 26611368            | 1073741824          | 0                             | 26611368                   |
| unchanged-update | 26662015         | 0              | 0            | 0                    | 0                    | 0                   | 1073741824          | 0                             | 22042860                   |
| unchanged-update | 26662015         | 0              | 0            | 0                    | 0                    | 0                   | 1073741824          | 0                             | 22042860                   |
| unchanged-update | 26662015         | 0              | 0            | 0                    | 0                    | 0                   | 1073741824          | 0                             | 22042860                   |
| unchanged-update | 26662015         | 0              | 0            | 0                    | 0                    | 0                   | 1073741824          | 0                             | 22042860                   |
| unchanged-update | 26662015         | 0              | 0            | 0                    | 0                    | 0                   | 1073741824          | 0                             | 22042860                   |
| changed-update   | 26662091         | 1379190        | 0            | 641929               | 641929               | 641929              | 1073741824          | 0                             | 22042860                   |
| changed-update   | 26662091         | 1379190        | 0            | 641929               | 641929               | 641929              | 1073741824          | 0                             | 22042860                   |
| changed-update   | 26662091         | 1379190        | 0            | 641929               | 641929               | 641929              | 1073741824          | 0                             | 22042860                   |
| changed-update   | 26662091         | 1379190        | 0            | 641929               | 641929               | 641929              | 1073741824          | 0                             | 22042860                   |
| changed-update   | 26662091         | 1379190        | 0            | 641929               | 641929               | 641929              | 1073741824          | 0                             | 22042860                   |
| pruned-update    | 24469268         | 1379190        | 0            | 636937               | 636937               | 636937              | 1073741824          | 0                             | 21987396                   |
| pruned-update    | 24469268         | 1379190        | 0            | 636937               | 636937               | 636937              | 1073741824          | 0                             | 21987396                   |
| pruned-update    | 24469268         | 1379190        | 0            | 636937               | 636937               | 636937              | 1073741824          | 0                             | 21987396                   |
| pruned-update    | 24469268         | 1379190        | 0            | 636937               | 636937               | 636937              | 1073741824          | 0                             | 21987396                   |
| pruned-update    | 24469268         | 1379190        | 0            | 636937               | 636937               | 636937              | 1073741824          | 0                             | 21987396                   |

### Source Range Reads

| Phase            | Planned blocks | Fetched blocks | Get attempts | Get retries | Get throttled | Get retryable errors | Get permanent errors | Get request errors | Get body errors | Get short bodies | Get errors | Block hits | Block misses | Block refetches | Block waits | Waits fetching | Waits capacity | Replay claims | Replay after release | Replay after failure | Body attempts | Body replays | Active GETs high | Active readers high |
| ---------------- | -------------- | -------------- | ------------ | ----------- | ------------- | -------------------- | -------------------- | ------------------ | --------------- | ---------------- | ---------- | ---------- | ------------ | --------------- | ----------- | -------------- | -------------- | ------------- | -------------------- | -------------------- | ------------- | ------------ | ---------------- | ------------------- |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 203         | 203            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 155         | 155            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 172         | 172            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 211         | 211            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 228         | 228            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 19          | 19             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 17          | 17             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 15          | 15             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 15          | 15             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 18          | 18             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 19          | 19             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 15          | 15             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |

### Transfer Scheduler

| Phase            | Scheduled | Completed | Failed | Cancelled | Panicked | In flight high |
| ---------------- | --------- | --------- | ------ | --------- | -------- | -------------- |
| cold-create      | 442       | 442       | 0      | 0         | 0        | 64             |
| cold-create      | 442       | 442       | 0      | 0         | 0        | 64             |
| cold-create      | 442       | 442       | 0      | 0         | 0        | 64             |
| cold-create      | 442       | 442       | 0      | 0         | 0        | 64             |
| cold-create      | 442       | 442       | 0      | 0         | 0        | 64             |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| changed-update   | 6         | 6         | 0      | 0         | 0        | 6              |
| changed-update   | 6         | 6         | 0      | 0         | 0        | 6              |
| changed-update   | 6         | 6         | 0      | 0         | 0        | 6              |
| changed-update   | 6         | 6         | 0      | 0         | 0        | 6              |
| changed-update   | 6         | 6         | 0      | 0         | 0        | 6              |
| pruned-update    | 6         | 6         | 0      | 0         | 0        | 6              |
| pruned-update    | 6         | 6         | 0      | 0         | 0        | 6              |
| pruned-update    | 6         | 6         | 0      | 0         | 0        | 6              |
| pruned-update    | 6         | 6         | 0      | 0         | 0        | 6              |
| pruned-update    | 6         | 6         | 0      | 0         | 0        | 6              |

### PutObject Pressure

| Phase            | Wire attempts | Failed attempts | Retry attempts | Throttled attempts | Retry wait ms | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | ------------- | --------------- | -------------- | ------------------ | ------------- | ----------------------- | -------------------- |
| cold-create      | 442           | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 442           | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 442           | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 442           | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 442           | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 6             | 0               | 0              | 0                  | 0             | 0                       | 0                    |

### CopyObject Pressure

| Phase            | Wire attempts | Failed attempts | Retry attempts | Throttled attempts | Retry wait ms | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | ------------- | --------------- | -------------- | ------------------ | ------------- | ----------------------- | -------------------- |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |

### DeleteObjects Pressure

| Phase            | SDK calls | Failed calls | Requested objects | Inferred deleted objects | Unconfirmed objects | NoSuchBucket requested identifiers | Retry attempts | Throttled attempts | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | --------- | ------------ | ----------------- | ------------------------ | ------------------- | ---------------------------------- | -------------- | ------------------ | ----------------------- | -------------------- |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 45        | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 45        | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 45        | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 45        | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 45        | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |

### CloudFormation Callback

| Phase            | Wire attempts | Failed attempts | Retry attempts | Confirmed responses |
| ---------------- | ------------- | --------------- | -------------- | ------------------- |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |

## tiny-many / 1024 MiB / max concurrency 32

### Runtime

| Phase            | State    | Request | Deployment work | Files | Bytes   | CDK deploy s | Local wall s | CloudWatch provider s | Summary duration ms | Billed s | Init s | Max memory MiB | Available MiB | Max concurrency | Row |
| ---------------- | -------- | ------- | --------------- | ----- | ------- | ------------ | ------------ | --------------------- | ------------------- | -------- | ------ | -------------- | ------------- | --------------- | --- |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 52.9         | 64.098       | 2.425                 | 2419                | 2.464    | 0.038  | 30             | 1024          | 32              | 37  |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 53.27        | 64.598       | 2.463                 | 2457                | 2.502    | 0.039  | 28             | 1024          | 32              | 85  |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 52.92        | 63.971       | 2.34                  | 2335                | 2.379    | 0.039  | 28             | 1024          | 32              | 133 |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 53.58        | 66.261       | 2.294                 | 2289                | 2.334    | 0.039  | 27             | 1024          | 32              | 181 |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 53.57        | 66.511       | 2.453                 | 2446                | 2.504    | 0.051  | 25             | 1024          | 32              | 229 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 16.77        | 27.962       | 0.347                 | 344                 | 0.393    | 0.045  | 25             | 1024          | 32              | 38  |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 16.97        | 33.527       | 0.345                 | 341                 | 0.393    | 0.048  | 25             | 1024          | 32              | 86  |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 16.71        | 28.329       | 0.31                  | 307                 | 0.348    | 0.037  | 23             | 1024          | 32              | 134 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 17.26        | 29.906       | 0.296                 | 292                 | 0.336    | 0.04   | 23             | 1024          | 32              | 182 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 17.23        | 29.881       | 0.276                 | 273                 | 0.309    | 0.033  | 23             | 1024          | 32              | 230 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 16.7         | 33.367       | 0.448                 | 445                 | 0.495    | 0.047  | 23             | 1024          | 32              | 39  |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 16.98        | 34.03        | 0.522                 | 519                 | 0.566    | 0.044  | 23             | 1024          | 32              | 87  |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 16.81        | 33.686       | 0.419                 | 416                 | 0.462    | 0.042  | 25             | 1024          | 32              | 135 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 17.21        | 35.289       | 0.45                  | 446                 | 0.497    | 0.046  | 23             | 1024          | 32              | 183 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 17.22        | 35.479       | 0.388                 | 385                 | 0.429    | 0.041  | 23             | 1024          | 32              | 231 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 16.76        | 33.027       | 0.587                 | 583                 | 0.635    | 0.047  | 24             | 1024          | 32              | 40  |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 17.06        | 33.958       | 0.673                 | 669                 | 0.717    | 0.043  | 24             | 1024          | 32              | 88  |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 16.79        | 33.672       | 0.506                 | 503                 | 0.545    | 0.039  | 24             | 1024          | 32              | 136 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 17.34        | 35.515       | 0.551                 | 548                 | 0.59     | 0.038  | 26             | 1024          | 32              | 184 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 17.26        | 35.608       | 0.47                  | 467                 | 0.507    | 0.036  | 25             | 1024          | 32              | 232 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 168     | 3               | 0                 | 2               | 2                  | 0                   | 2211        | 0         | 0             | 0                    | 38          |
| cold-create      | 223     | 4               | 0                 | 2               | 2                  | 0                   | 2190        | 0         | 0             | 0                    | 42          |
| cold-create      | 147     | 3               | 0                 | 2               | 2                  | 0                   | 2145        | 0         | 0             | 0                    | 42          |
| cold-create      | 146     | 4               | 0                 | 2               | 2                  | 0                   | 2101        | 0         | 0             | 0                    | 41          |
| cold-create      | 183     | 4               | 0                 | 3               | 3                  | 0                   | 2218        | 0         | 0             | 0                    | 44          |
| unchanged-update | 198     | 5               | 0                 | 3               | 2                  | 104                 | 1           | 0         | 0             | 0                    | 38          |
| unchanged-update | 207     | 5               | 0                 | 3               | 2                  | 96                  | 1           | 0         | 0             | 0                    | 35          |
| unchanged-update | 180     | 3               | 0                 | 2               | 1                  | 84                  | 0           | 0         | 0             | 0                    | 40          |
| unchanged-update | 161     | 3               | 0                 | 2               | 2                  | 83                  | 0           | 0         | 0             | 0                    | 46          |
| unchanged-update | 167     | 3               | 0                 | 2               | 1                  | 71                  | 0           | 0         | 0             | 0                    | 32          |
| changed-update   | 187     | 5               | 0                 | 3               | 2                  | 103                 | 110         | 0         | 0             | 0                    | 42          |
| changed-update   | 238     | 4               | 0                 | 3               | 2                  | 98                  | 133         | 0         | 0             | 0                    | 47          |
| changed-update   | 172     | 4               | 0                 | 2               | 2                  | 88                  | 103         | 0         | 0             | 0                    | 51          |
| changed-update   | 196     | 4               | 0                 | 3               | 2                  | 98                  | 107         | 0         | 0             | 0                    | 43          |
| changed-update   | 151     | 4               | 0                 | 2               | 2                  | 93                  | 100         | 0         | 0             | 0                    | 40          |
| pruned-update    | 200     | 4               | 0                 | 3               | 2                  | 82                  | 106         | 145       | 0             | 0                    | 47          |
| pruned-update    | 273     | 4               | 0                 | 3               | 2                  | 78                  | 127         | 144       | 0             | 0                    | 45          |
| pruned-update    | 169     | 3               | 0                 | 2               | 2                  | 72                  | 89          | 122       | 0             | 0                    | 48          |
| pruned-update    | 161     | 3               | 0                 | 2               | 2                  | 121                 | 98          | 124       | 0             | 0                    | 42          |
| pruned-update    | 147     | 3               | 0                 | 2               | 1                  | 59                  | 106         | 109       | 0             | 0                    | 44          |

### Object Work

| Phase            | Planned | Filtered | Markers | Destination objects | Destination metadata retained | Destination page objects high | Uploaded | Skipped | Inferred deleted | Delete batches | Conditional conflicts | Copied | MD5 hash attempts | MD5 skips | Catalog skips |
| ---------------- | ------- | -------- | ------- | ------------------- | ----------------------------- | ----------------------------- | -------- | ------- | ---------------- | -------------- | --------------------- | ------ | ----------------- | --------- | ------------- |
| cold-create      | 2584    | 0        | 0       | 0                   | 0                             | 0                             | 2584     | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 2584    | 0        | 0       | 0                   | 0                             | 0                             | 2584     | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 2584    | 0        | 0       | 0                   | 0                             | 0                             | 2584     | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 2584    | 0        | 0       | 0                   | 0                             | 0                             | 2584     | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 2584    | 0        | 0       | 0                   | 0                             | 0                             | 2584     | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| unchanged-update | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 0        | 2584    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2584          |
| unchanged-update | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 0        | 2584    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2584          |
| unchanged-update | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 0        | 2584    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2584          |
| unchanged-update | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 0        | 2584    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2584          |
| unchanged-update | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 0        | 2584    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2584          |
| changed-update   | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 2        | 2582    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2582          |
| changed-update   | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 2        | 2582    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2582          |
| changed-update   | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 2        | 2582    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2582          |
| changed-update   | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 2        | 2582    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2582          |
| changed-update   | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 2        | 2582    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2582          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 259            | 0                     | 0      | 0                 | 0         | 2323          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 259            | 0                     | 0      | 0                 | 0         | 2323          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 259            | 0                     | 0      | 0                 | 0         | 2323          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 259            | 0                     | 0      | 0                 | 0         | 2323          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 259            | 0                     | 0      | 0                 | 0         | 2323          |

### Catalog Trust And Fallback

| Phase            | Trusted archives | Untrusted archives | Trusted entries | Fallback hash attempts | Sparse skips |
| ---------------- | ---------------- | ------------------ | --------------- | ---------------------- | ------------ |
| cold-create      | 1                | 0                  | 2584            | 0                      | 0            |
| cold-create      | 1                | 0                  | 2584            | 0                      | 0            |
| cold-create      | 1                | 0                  | 2584            | 0                      | 0            |
| cold-create      | 1                | 0                  | 2584            | 0                      | 0            |
| cold-create      | 1                | 0                  | 2584            | 0                      | 0            |
| unchanged-update | 1                | 0                  | 2584            | 0                      | 2584         |
| unchanged-update | 1                | 0                  | 2584            | 0                      | 2584         |
| unchanged-update | 1                | 0                  | 2584            | 0                      | 2584         |
| unchanged-update | 1                | 0                  | 2584            | 0                      | 2584         |
| unchanged-update | 1                | 0                  | 2584            | 0                      | 2584         |
| changed-update   | 1                | 0                  | 2584            | 0                      | 2582         |
| changed-update   | 1                | 0                  | 2584            | 0                      | 2582         |
| changed-update   | 1                | 0                  | 2584            | 0                      | 2582         |
| changed-update   | 1                | 0                  | 2584            | 0                      | 2582         |
| changed-update   | 1                | 0                  | 2584            | 0                      | 2582         |
| pruned-update    | 1                | 0                  | 2325            | 0                      | 2323         |
| pruned-update    | 1                | 0                  | 2325            | 0                      | 2323         |
| pruned-update    | 1                | 0                  | 2325            | 0                      | 2323         |
| pruned-update    | 1                | 0                  | 2325            | 0                      | 2323         |
| pruned-update    | 1                | 0                  | 2325            | 0                      | 2323         |

### Bytes And Memory Window

| Phase            | Source zip bytes | Uploaded bytes | Copied bytes | Source planned bytes | Source fetched bytes | Resident bytes high | Global budget bytes | Global resident bytes current | Global resident bytes high |
| ---------------- | ---------------- | -------------- | ------------ | -------------------- | -------------------- | ------------------- | ------------------- | ----------------------------- | -------------------------- |
| cold-create      | 2729559          | 8178618        | 0            | 2439130              | 2439130              | 2439130             | 536870912           | 0                             | 6222976                    |
| cold-create      | 2729559          | 8178618        | 0            | 2439130              | 2439130              | 2439130             | 536870912           | 0                             | 6222976                    |
| cold-create      | 2729559          | 8178618        | 0            | 2439130              | 2439130              | 2439130             | 536870912           | 0                             | 6222976                    |
| cold-create      | 2729559          | 8178618        | 0            | 2439130              | 2439130              | 2439130             | 536870912           | 0                             | 6222976                    |
| cold-create      | 2729559          | 8178618        | 0            | 2439130              | 2439130              | 2439130             | 536870912           | 0                             | 6222976                    |
| unchanged-update | 2729559          | 0              | 0            | 0                    | 0                    | 0                   | 536870912           | 0                             | 6222976                    |
| unchanged-update | 2729559          | 0              | 0            | 0                    | 0                    | 0                   | 536870912           | 0                             | 6222976                    |
| unchanged-update | 2729559          | 0              | 0            | 0                    | 0                    | 0                   | 536870912           | 0                             | 6222976                    |
| unchanged-update | 2729559          | 0              | 0            | 0                    | 0                    | 0                   | 536870912           | 0                             | 6222976                    |
| unchanged-update | 2729559          | 0              | 0            | 0                    | 0                    | 0                   | 536870912           | 0                             | 6222976                    |
| changed-update   | 2729537          | 20712          | 0            | 3347                 | 3347                 | 3347                | 536870912           | 0                             | 6222954                    |
| changed-update   | 2729537          | 20712          | 0            | 3347                 | 3347                 | 3347                | 536870912           | 0                             | 6222954                    |
| changed-update   | 2729537          | 20712          | 0            | 3347                 | 3347                 | 3347                | 536870912           | 0                             | 6222954                    |
| changed-update   | 2729537          | 20712          | 0            | 3347                 | 3347                 | 3347                | 536870912           | 0                             | 6222954                    |
| changed-update   | 2729537          | 20712          | 0            | 3347                 | 3347                 | 3347                | 536870912           | 0                             | 6222954                    |
| pruned-update    | 2449453          | 20712          | 0            | 3364                 | 2895                 | 2895                | 536870912           | 0                             | 5645432                    |
| pruned-update    | 2449453          | 20712          | 0            | 3364                 | 2895                 | 2895                | 536870912           | 0                             | 5645432                    |
| pruned-update    | 2449453          | 20712          | 0            | 3364                 | 2895                 | 2895                | 536870912           | 0                             | 5645432                    |
| pruned-update    | 2449453          | 20712          | 0            | 3364                 | 2895                 | 2895                | 536870912           | 0                             | 5645432                    |
| pruned-update    | 2449453          | 20712          | 0            | 3364                 | 2895                 | 2895                | 536870912           | 0                             | 5645432                    |

### Source Range Reads

| Phase            | Planned blocks | Fetched blocks | Get attempts | Get retries | Get throttled | Get retryable errors | Get permanent errors | Get request errors | Get body errors | Get short bodies | Get errors | Block hits | Block misses | Block refetches | Block waits | Waits fetching | Waits capacity | Replay claims | Replay after release | Replay after failure | Body attempts | Body replays | Active GETs high | Active readers high |
| ---------------- | -------------- | -------------- | ------------ | ----------- | ------------- | -------------------- | -------------------- | ------------------ | --------------- | ---------------- | ---------- | ---------- | ------------ | --------------- | ----------- | -------------- | -------------- | ------------- | -------------------- | -------------------- | ------------- | ------------ | ---------------- | ------------------- |
| cold-create      | 1              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 5168       | 0            | 0               | 32          | 32             | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |
| cold-create      | 1              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 5168       | 0            | 0               | 32          | 32             | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |
| cold-create      | 1              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 5168       | 0            | 0               | 32          | 32             | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |
| cold-create      | 1              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 5168       | 0            | 0               | 32          | 32             | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |
| cold-create      | 1              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 5168       | 0            | 0               | 32          | 32             | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 2              | 2              | 3            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 3           | 3              | 0              | 0             | 0                    | 0                    | 0             | 0            | 2                | 1                   |
| changed-update   | 2              | 2              | 3            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 3           | 3              | 0              | 0             | 0                    | 0                    | 0             | 0            | 2                | 1                   |
| changed-update   | 2              | 2              | 3            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 3           | 3              | 0              | 0             | 0                    | 0                    | 0             | 0            | 2                | 1                   |
| changed-update   | 2              | 2              | 3            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 3           | 3              | 0              | 0             | 0                    | 0                    | 0             | 0            | 2                | 1                   |
| changed-update   | 2              | 2              | 3            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 3           | 3              | 0              | 0             | 0                    | 0                    | 0             | 0            | 2                | 1                   |
| pruned-update    | 2              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 1           | 1              | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |
| pruned-update    | 2              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 1           | 1              | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |
| pruned-update    | 2              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 1           | 1              | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |
| pruned-update    | 2              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 1           | 1              | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |
| pruned-update    | 2              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 1           | 1              | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |

### Transfer Scheduler

| Phase            | Scheduled | Completed | Failed | Cancelled | Panicked | In flight high |
| ---------------- | --------- | --------- | ------ | --------- | -------- | -------------- |
| cold-create      | 2584      | 2584      | 0      | 0         | 0        | 32             |
| cold-create      | 2584      | 2584      | 0      | 0         | 0        | 32             |
| cold-create      | 2584      | 2584      | 0      | 0         | 0        | 32             |
| cold-create      | 2584      | 2584      | 0      | 0         | 0        | 32             |
| cold-create      | 2584      | 2584      | 0      | 0         | 0        | 32             |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| changed-update   | 2         | 2         | 0      | 0         | 0        | 2              |
| changed-update   | 2         | 2         | 0      | 0         | 0        | 2              |
| changed-update   | 2         | 2         | 0      | 0         | 0        | 2              |
| changed-update   | 2         | 2         | 0      | 0         | 0        | 2              |
| changed-update   | 2         | 2         | 0      | 0         | 0        | 2              |
| pruned-update    | 2         | 2         | 0      | 0         | 0        | 2              |
| pruned-update    | 2         | 2         | 0      | 0         | 0        | 2              |
| pruned-update    | 2         | 2         | 0      | 0         | 0        | 2              |
| pruned-update    | 2         | 2         | 0      | 0         | 0        | 2              |
| pruned-update    | 2         | 2         | 0      | 0         | 0        | 2              |

### PutObject Pressure

| Phase            | Wire attempts | Failed attempts | Retry attempts | Throttled attempts | Retry wait ms | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | ------------- | --------------- | -------------- | ------------------ | ------------- | ----------------------- | -------------------- |
| cold-create      | 2584          | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 2584          | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 2584          | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 2584          | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 2584          | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |

### CopyObject Pressure

| Phase            | Wire attempts | Failed attempts | Retry attempts | Throttled attempts | Retry wait ms | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | ------------- | --------------- | -------------- | ------------------ | ------------- | ----------------------- | -------------------- |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |

### DeleteObjects Pressure

| Phase            | SDK calls | Failed calls | Requested objects | Inferred deleted objects | Unconfirmed objects | NoSuchBucket requested identifiers | Retry attempts | Throttled attempts | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | --------- | ------------ | ----------------- | ------------------------ | ------------------- | ---------------------------------- | -------------- | ------------------ | ----------------------- | -------------------- |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 259       | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 259       | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 259       | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 259       | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 259       | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |

### CloudFormation Callback

| Phase            | Wire attempts | Failed attempts | Retry attempts | Confirmed responses |
| ---------------- | ------------- | --------------- | -------------- | ------------------- |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |

## tiny-many / 2048 MiB / max concurrency 64

### Runtime

| Phase            | State    | Request | Deployment work | Files | Bytes   | CDK deploy s | Local wall s | CloudWatch provider s | Summary duration ms | Billed s | Init s | Max memory MiB | Available MiB | Max concurrency | Row |
| ---------------- | -------- | ------- | --------------- | ----- | ------- | ------------ | ------------ | --------------------- | ------------------- | -------- | ------ | -------------- | ------------- | --------------- | --- |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 52.83        | 63.642       | 1.302                 | 1298                | 1.336    | 0.034  | 28             | 2048          | 64              | 45  |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 53.43        | 64.599       | 1.331                 | 1326                | 1.373    | 0.041  | 28             | 2048          | 64              | 93  |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 52.87        | 63.724       | 1.348                 | 1344                | 1.388    | 0.039  | 30             | 2048          | 64              | 141 |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 53.5         | 66.305       | 1.342                 | 1338                | 1.376    | 0.034  | 28             | 2048          | 64              | 189 |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 53.59        | 66.534       | 1.359                 | 1354                | 1.397    | 0.038  | 30             | 2048          | 64              | 237 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 16.68        | 28.142       | 0.24                  | 238                 | 0.275    | 0.035  | 25             | 2048          | 64              | 46  |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 17.06        | 28.647       | 0.267                 | 265                 | 0.3      | 0.032  | 24             | 2048          | 64              | 94  |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 16.65        | 27.815       | 0.251                 | 249                 | 0.29     | 0.039  | 23             | 2048          | 64              | 142 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 17.22        | 30.071       | 0.251                 | 249                 | 0.291    | 0.04   | 23             | 2048          | 64              | 190 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 17.26        | 31.035       | 0.255                 | 252                 | 0.296    | 0.041  | 23             | 2048          | 64              | 238 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 16.71        | 33.379       | 0.375                 | 373                 | 0.409    | 0.034  | 23             | 2048          | 64              | 47  |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 17           | 33.885       | 0.409                 | 406                 | 0.457    | 0.048  | 23             | 2048          | 64              | 95  |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 16.74        | 33.286       | 0.355                 | 353                 | 0.395    | 0.04   | 23             | 2048          | 64              | 143 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 17.24        | 35.396       | 0.388                 | 385                 | 0.429    | 0.041  | 23             | 2048          | 64              | 191 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 17.3         | 30.274       | 0.414                 | 411                 | 0.455    | 0.041  | 23             | 2048          | 64              | 239 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 16.82        | 33.346       | 0.504                 | 502                 | 0.537    | 0.032  | 24             | 2048          | 64              | 48  |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 17.15        | 33.785       | 0.471                 | 468                 | 0.504    | 0.032  | 27             | 2048          | 64              | 96  |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 16.77        | 33.328       | 0.483                 | 481                 | 0.526    | 0.042  | 24             | 2048          | 64              | 144 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 17.26        | 35.26        | 0.479                 | 476                 | 0.522    | 0.043  | 24             | 2048          | 64              | 192 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 17.31        | 35.373       | 0.491                 | 488                 | 0.53     | 0.039  | 24             | 2048          | 64              | 240 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 111     | 3               | 0                 | 2               | 1                  | 0                   | 1146        | 0         | 0             | 0                    | 40          |
| cold-create      | 140     | 4               | 0                 | 2               | 2                  | 0                   | 1141        | 0         | 0             | 0                    | 44          |
| cold-create      | 112     | 4               | 0                 | 2               | 2                  | 0                   | 1186        | 0         | 0             | 0                    | 43          |
| cold-create      | 98      | 3               | 0                 | 2               | 1                  | 0                   | 1191        | 0         | 0             | 0                    | 47          |
| cold-create      | 115     | 4               | 0                 | 2               | 2                  | 0                   | 1197        | 0         | 0             | 0                    | 41          |
| unchanged-update | 112     | 3               | 0                 | 2               | 1                  | 79                  | 0           | 0         | 0             | 0                    | 44          |
| unchanged-update | 131     | 3               | 0                 | 2               | 1                  | 89                  | 0           | 0         | 0             | 0                    | 42          |
| unchanged-update | 134     | 4               | 0                 | 2               | 2                  | 72                  | 0           | 0         | 0             | 0                    | 40          |
| unchanged-update | 127     | 4               | 0                 | 2               | 2                  | 74                  | 0           | 0         | 0             | 0                    | 45          |
| unchanged-update | 129     | 4               | 0                 | 2               | 2                  | 81                  | 0           | 0         | 0             | 0                    | 40          |
| changed-update   | 132     | 3               | 0                 | 2               | 1                  | 85                  | 104         | 0         | 0             | 0                    | 50          |
| changed-update   | 167     | 5               | 0                 | 3               | 2                  | 81                  | 109         | 0         | 0             | 0                    | 46          |
| changed-update   | 132     | 4               | 0                 | 2               | 2                  | 75                  | 107         | 0         | 0             | 0                    | 37          |
| changed-update   | 148     | 4               | 0                 | 2               | 2                  | 84                  | 110         | 0         | 0             | 0                    | 41          |
| changed-update   | 137     | 4               | 0                 | 2               | 2                  | 112                 | 118         | 0         | 0             | 0                    | 42          |
| pruned-update    | 125     | 3               | 0                 | 1               | 1                  | 84                  | 136         | 107       | 0             | 0                    | 46          |
| pruned-update    | 119     | 3               | 0                 | 2               | 1                  | 70                  | 87          | 146       | 0             | 0                    | 44          |
| pruned-update    | 127     | 4               | 0                 | 2               | 1                  | 96                  | 92          | 121       | 0             | 0                    | 43          |
| pruned-update    | 120     | 3               | 0                 | 2               | 2                  | 87                  | 95          | 131       | 0             | 0                    | 41          |
| pruned-update    | 139     | 3               | 0                 | 2               | 2                  | 93                  | 89          | 120       | 0             | 0                    | 46          |

### Object Work

| Phase            | Planned | Filtered | Markers | Destination objects | Destination metadata retained | Destination page objects high | Uploaded | Skipped | Inferred deleted | Delete batches | Conditional conflicts | Copied | MD5 hash attempts | MD5 skips | Catalog skips |
| ---------------- | ------- | -------- | ------- | ------------------- | ----------------------------- | ----------------------------- | -------- | ------- | ---------------- | -------------- | --------------------- | ------ | ----------------- | --------- | ------------- |
| cold-create      | 2584    | 0        | 0       | 0                   | 0                             | 0                             | 2584     | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 2584    | 0        | 0       | 0                   | 0                             | 0                             | 2584     | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 2584    | 0        | 0       | 0                   | 0                             | 0                             | 2584     | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 2584    | 0        | 0       | 0                   | 0                             | 0                             | 2584     | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| cold-create      | 2584    | 0        | 0       | 0                   | 0                             | 0                             | 2584     | 0       | 0                | 0              | 0                     | 0      | 0                 | 0         | 0             |
| unchanged-update | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 0        | 2584    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2584          |
| unchanged-update | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 0        | 2584    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2584          |
| unchanged-update | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 0        | 2584    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2584          |
| unchanged-update | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 0        | 2584    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2584          |
| unchanged-update | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 0        | 2584    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2584          |
| changed-update   | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 2        | 2582    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2582          |
| changed-update   | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 2        | 2582    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2582          |
| changed-update   | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 2        | 2582    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2582          |
| changed-update   | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 2        | 2582    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2582          |
| changed-update   | 2584    | 0        | 0       | 2584                | 2584                          | 1000                          | 2        | 2582    | 0                | 0              | 0                     | 0      | 0                 | 0         | 2582          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 259            | 0                     | 0      | 0                 | 0         | 2323          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 259            | 0                     | 0      | 0                 | 0         | 2323          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 259            | 0                     | 0      | 0                 | 0         | 2323          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 259            | 0                     | 0      | 0                 | 0         | 2323          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 259            | 0                     | 0      | 0                 | 0         | 2323          |

### Catalog Trust And Fallback

| Phase            | Trusted archives | Untrusted archives | Trusted entries | Fallback hash attempts | Sparse skips |
| ---------------- | ---------------- | ------------------ | --------------- | ---------------------- | ------------ |
| cold-create      | 1                | 0                  | 2584            | 0                      | 0            |
| cold-create      | 1                | 0                  | 2584            | 0                      | 0            |
| cold-create      | 1                | 0                  | 2584            | 0                      | 0            |
| cold-create      | 1                | 0                  | 2584            | 0                      | 0            |
| cold-create      | 1                | 0                  | 2584            | 0                      | 0            |
| unchanged-update | 1                | 0                  | 2584            | 0                      | 2584         |
| unchanged-update | 1                | 0                  | 2584            | 0                      | 2584         |
| unchanged-update | 1                | 0                  | 2584            | 0                      | 2584         |
| unchanged-update | 1                | 0                  | 2584            | 0                      | 2584         |
| unchanged-update | 1                | 0                  | 2584            | 0                      | 2584         |
| changed-update   | 1                | 0                  | 2584            | 0                      | 2582         |
| changed-update   | 1                | 0                  | 2584            | 0                      | 2582         |
| changed-update   | 1                | 0                  | 2584            | 0                      | 2582         |
| changed-update   | 1                | 0                  | 2584            | 0                      | 2582         |
| changed-update   | 1                | 0                  | 2584            | 0                      | 2582         |
| pruned-update    | 1                | 0                  | 2325            | 0                      | 2323         |
| pruned-update    | 1                | 0                  | 2325            | 0                      | 2323         |
| pruned-update    | 1                | 0                  | 2325            | 0                      | 2323         |
| pruned-update    | 1                | 0                  | 2325            | 0                      | 2323         |
| pruned-update    | 1                | 0                  | 2325            | 0                      | 2323         |

### Bytes And Memory Window

| Phase            | Source zip bytes | Uploaded bytes | Copied bytes | Source planned bytes | Source fetched bytes | Resident bytes high | Global budget bytes | Global resident bytes current | Global resident bytes high |
| ---------------- | ---------------- | -------------- | ------------ | -------------------- | -------------------- | ------------------- | ------------------- | ----------------------------- | -------------------------- |
| cold-create      | 2729559          | 8178618        | 0            | 2439130              | 2439130              | 2439130             | 1073741824          | 0                             | 6222976                    |
| cold-create      | 2729559          | 8178618        | 0            | 2439130              | 2439130              | 2439130             | 1073741824          | 0                             | 6222976                    |
| cold-create      | 2729559          | 8178618        | 0            | 2439130              | 2439130              | 2439130             | 1073741824          | 0                             | 6222976                    |
| cold-create      | 2729559          | 8178618        | 0            | 2439130              | 2439130              | 2439130             | 1073741824          | 0                             | 6222976                    |
| cold-create      | 2729559          | 8178618        | 0            | 2439130              | 2439130              | 2439130             | 1073741824          | 0                             | 6222976                    |
| unchanged-update | 2729559          | 0              | 0            | 0                    | 0                    | 0                   | 1073741824          | 0                             | 6222976                    |
| unchanged-update | 2729559          | 0              | 0            | 0                    | 0                    | 0                   | 1073741824          | 0                             | 6222976                    |
| unchanged-update | 2729559          | 0              | 0            | 0                    | 0                    | 0                   | 1073741824          | 0                             | 6222976                    |
| unchanged-update | 2729559          | 0              | 0            | 0                    | 0                    | 0                   | 1073741824          | 0                             | 6222976                    |
| unchanged-update | 2729559          | 0              | 0            | 0                    | 0                    | 0                   | 1073741824          | 0                             | 6222976                    |
| changed-update   | 2729537          | 20712          | 0            | 3347                 | 3347                 | 3347                | 1073741824          | 0                             | 6222954                    |
| changed-update   | 2729537          | 20712          | 0            | 3347                 | 3347                 | 3347                | 1073741824          | 0                             | 6222954                    |
| changed-update   | 2729537          | 20712          | 0            | 3347                 | 3347                 | 3347                | 1073741824          | 0                             | 6222954                    |
| changed-update   | 2729537          | 20712          | 0            | 3347                 | 3347                 | 3347                | 1073741824          | 0                             | 6222954                    |
| changed-update   | 2729537          | 20712          | 0            | 3347                 | 3347                 | 3347                | 1073741824          | 0                             | 6222954                    |
| pruned-update    | 2449453          | 20712          | 0            | 3364                 | 2895                 | 2895                | 1073741824          | 0                             | 5645432                    |
| pruned-update    | 2449453          | 20712          | 0            | 3364                 | 2895                 | 2895                | 1073741824          | 0                             | 5645432                    |
| pruned-update    | 2449453          | 20712          | 0            | 3364                 | 2895                 | 2895                | 1073741824          | 0                             | 5645432                    |
| pruned-update    | 2449453          | 20712          | 0            | 3364                 | 2895                 | 2895                | 1073741824          | 0                             | 5645432                    |
| pruned-update    | 2449453          | 20712          | 0            | 3364                 | 2895                 | 2895                | 1073741824          | 0                             | 5645432                    |

### Source Range Reads

| Phase            | Planned blocks | Fetched blocks | Get attempts | Get retries | Get throttled | Get retryable errors | Get permanent errors | Get request errors | Get body errors | Get short bodies | Get errors | Block hits | Block misses | Block refetches | Block waits | Waits fetching | Waits capacity | Replay claims | Replay after release | Replay after failure | Body attempts | Body replays | Active GETs high | Active readers high |
| ---------------- | -------------- | -------------- | ------------ | ----------- | ------------- | -------------------- | -------------------- | ------------------ | --------------- | ---------------- | ---------- | ---------- | ------------ | --------------- | ----------- | -------------- | -------------- | ------------- | -------------------- | -------------------- | ------------- | ------------ | ---------------- | ------------------- |
| cold-create      | 1              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 5168       | 0            | 0               | 64          | 64             | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 2                   |
| cold-create      | 1              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 5168       | 0            | 0               | 64          | 64             | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 2                   |
| cold-create      | 1              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 5168       | 0            | 0               | 64          | 64             | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 2                   |
| cold-create      | 1              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 5168       | 0            | 0               | 64          | 64             | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |
| cold-create      | 1              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 5168       | 0            | 0               | 64          | 64             | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 2              | 2              | 3            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 3           | 3              | 0              | 0             | 0                    | 0                    | 0             | 0            | 2                | 1                   |
| changed-update   | 2              | 2              | 3            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 3           | 3              | 0              | 0             | 0                    | 0                    | 0             | 0            | 2                | 1                   |
| changed-update   | 2              | 2              | 3            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 3           | 3              | 0              | 0             | 0                    | 0                    | 0             | 0            | 2                | 1                   |
| changed-update   | 2              | 2              | 3            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 3           | 3              | 0              | 0             | 0                    | 0                    | 0             | 0            | 2                | 1                   |
| changed-update   | 2              | 2              | 3            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 3           | 3              | 0              | 0             | 0                    | 0                    | 0             | 0            | 2                | 1                   |
| pruned-update    | 2              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 1           | 1              | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |
| pruned-update    | 2              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 1           | 1              | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |
| pruned-update    | 2              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 1           | 1              | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |
| pruned-update    | 2              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 1           | 1              | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |
| pruned-update    | 2              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 4          | 0            | 0               | 1           | 1              | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |

### Transfer Scheduler

| Phase            | Scheduled | Completed | Failed | Cancelled | Panicked | In flight high |
| ---------------- | --------- | --------- | ------ | --------- | -------- | -------------- |
| cold-create      | 2584      | 2584      | 0      | 0         | 0        | 64             |
| cold-create      | 2584      | 2584      | 0      | 0         | 0        | 64             |
| cold-create      | 2584      | 2584      | 0      | 0         | 0        | 64             |
| cold-create      | 2584      | 2584      | 0      | 0         | 0        | 64             |
| cold-create      | 2584      | 2584      | 0      | 0         | 0        | 64             |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| unchanged-update | 0         | 0         | 0      | 0         | 0        | 0              |
| changed-update   | 2         | 2         | 0      | 0         | 0        | 2              |
| changed-update   | 2         | 2         | 0      | 0         | 0        | 2              |
| changed-update   | 2         | 2         | 0      | 0         | 0        | 2              |
| changed-update   | 2         | 2         | 0      | 0         | 0        | 2              |
| changed-update   | 2         | 2         | 0      | 0         | 0        | 2              |
| pruned-update    | 2         | 2         | 0      | 0         | 0        | 2              |
| pruned-update    | 2         | 2         | 0      | 0         | 0        | 2              |
| pruned-update    | 2         | 2         | 0      | 0         | 0        | 2              |
| pruned-update    | 2         | 2         | 0      | 0         | 0        | 2              |
| pruned-update    | 2         | 2         | 0      | 0         | 0        | 2              |

### PutObject Pressure

| Phase            | Wire attempts | Failed attempts | Retry attempts | Throttled attempts | Retry wait ms | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | ------------- | --------------- | -------------- | ------------------ | ------------- | ----------------------- | -------------------- |
| cold-create      | 2584          | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 2584          | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 2584          | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 2584          | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 2584          | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 2             | 0               | 0              | 0                  | 0             | 0                       | 0                    |

### CopyObject Pressure

| Phase            | Wire attempts | Failed attempts | Retry attempts | Throttled attempts | Retry wait ms | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | ------------- | --------------- | -------------- | ------------------ | ------------- | ----------------------- | -------------------- |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| cold-create      | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| unchanged-update | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| changed-update   | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |
| pruned-update    | 0             | 0               | 0              | 0                  | 0             | 0                       | 0                    |

### DeleteObjects Pressure

| Phase            | SDK calls | Failed calls | Requested objects | Inferred deleted objects | Unconfirmed objects | NoSuchBucket requested identifiers | Retry attempts | Throttled attempts | Throttle cooldown waits | Throttle cooldown ms |
| ---------------- | --------- | ------------ | ----------------- | ------------------------ | ------------------- | ---------------------------------- | -------------- | ------------------ | ----------------------- | -------------------- |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| cold-create      | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| unchanged-update | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| changed-update   | 0         | 0            | 0                 | 0                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 259       | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 259       | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 259       | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 259       | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 259       | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |

### CloudFormation Callback

| Phase            | Wire attempts | Failed attempts | Retry attempts | Confirmed responses |
| ---------------- | ------------- | --------------- | -------------- | ------------------- |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| cold-create      | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| unchanged-update | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| changed-update   | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
| pruned-update    | 1             | 0               | 0              | 1                   |
