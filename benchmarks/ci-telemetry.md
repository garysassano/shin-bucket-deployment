# Shin Provider Benchmark Telemetry

Generated from Shin rows in `results.jsonl`. Raw benchmark evidence stays outside the repo.

## Summary

| Field               | Value                       |
| ------------------- | --------------------------- |
| Shin telemetry rows | 120                         |
| Config groups       | 6                           |
| Snapshot dates      | 2026-12-04                  |
| Regions             | eu-central-1                |
| Profiles            | large-few, mixed, tiny-many |

## large-few / 1024 MiB / max concurrency 32

### Runtime

| Phase            | State    | Request | Deployment work | Files | Bytes     | CDK deploy s | Local wall s | CloudWatch provider s | Summary duration ms | Billed s | Init s | Max memory MiB | Available MiB | Max concurrency | Row |
| ---------------- | -------- | ------- | --------------- | ----- | --------- | ------------ | ------------ | --------------------- | ------------------- | -------- | ------ | -------------- | ------------- | --------------- | --- |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 52.51        | 68.526       | 1.585                 | 1580                | 1.624    | 0.039  | 99             | 1024          | 32              | 5   |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 55.58        | 69.147       | 1.796                 | 1791                | 1.834    | 0.037  | 128            | 1024          | 32              | 53  |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 52.96        | 71.19        | 1.642                 | 1636                | 1.681    | 0.039  | 126            | 1024          | 32              | 101 |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 55.61        | 70.402       | 1.613                 | 1608                | 1.653    | 0.039  | 115            | 1024          | 32              | 149 |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 55.47        | 71.078       | 1.569                 | 1565                | 1.606    | 0.036  | 91             | 1024          | 32              | 197 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 19.86        | 37.713       | 0.182                 | 179                 | 0.22     | 0.038  | 21             | 1024          | 32              | 6   |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 18.24        | 32.724       | 0.178                 | 175                 | 0.216    | 0.038  | 19             | 1024          | 32              | 54  |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 20.19        | 38.941       | 0.186                 | 183                 | 0.225    | 0.038  | 21             | 1024          | 32              | 102 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 18.26        | 32.681       | 0.195                 | 191                 | 0.232    | 0.037  | 19             | 1024          | 32              | 150 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 18.25        | 36.352       | 0.188                 | 184                 | 0.23     | 0.042  | 19             | 1024          | 32              | 198 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 19.93        | 40.548       | 0.41                  | 406                 | 0.451    | 0.041  | 26             | 1024          | 32              | 7   |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 18.36        | 38.959       | 0.42                  | 416                 | 0.459    | 0.038  | 25             | 1024          | 32              | 55  |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 20.14        | 39.015       | 0.395                 | 392                 | 0.434    | 0.038  | 25             | 1024          | 32              | 103 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 18.36        | 32.878       | 0.397                 | 394                 | 0.435    | 0.038  | 26             | 1024          | 32              | 151 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 18.31        | 32.821       | 0.385                 | 382                 | 0.422    | 0.037  | 23             | 1024          | 32              | 199 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 20.14        | 47.449       | 0.464                 | 461                 | 0.502    | 0.038  | 24             | 1024          | 32              | 8   |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 23.77        | 46.987       | 0.506                 | 503                 | 0.539    | 0.032  | 25             | 1024          | 32              | 56  |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 20.57        | 39.595       | 0.476                 | 473                 | 0.515    | 0.039  | 26             | 1024          | 32              | 104 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 18.43        | 38.104       | 0.449                 | 445                 | 0.489    | 0.04   | 25             | 1024          | 32              | 152 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 18.46        | 32.669       | 0.458                 | 455                 | 0.497    | 0.038  | 23             | 1024          | 32              | 200 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 141     | 0               | 0                 | 0               | 0                  | 0                   | 1394        | 0         | 0             | 0                    | 44          |
| cold-create      | 212     | 0               | 0                 | 0               | 0                  | 0                   | 1524        | 0         | 0             | 0                    | 54          |
| cold-create      | 132     | 0               | 0                 | 0               | 0                  | 0                   | 1470        | 0         | 0             | 0                    | 33          |
| cold-create      | 131     | 0               | 0                 | 0               | 0                  | 0                   | 1439        | 0         | 0             | 0                    | 37          |
| cold-create      | 147     | 0               | 0                 | 0               | 0                  | 0                   | 1373        | 0         | 0             | 0                    | 43          |
| unchanged-update | 139     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 39          |
| unchanged-update | 127     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 48          |
| unchanged-update | 137     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 46          |
| unchanged-update | 149     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 42          |
| unchanged-update | 137     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 47          |
| changed-update   | 140     | 0               | 0                 | 0               | 0                  | 0                   | 218         | 0         | 0             | 0                    | 46          |
| changed-update   | 143     | 0               | 0                 | 0               | 0                  | 0                   | 229         | 0         | 0             | 0                    | 44          |
| changed-update   | 139     | 0               | 0                 | 0               | 0                  | 0                   | 222         | 0         | 0             | 0                    | 29          |
| changed-update   | 134     | 0               | 0                 | 0               | 0                  | 0                   | 215         | 0         | 0             | 0                    | 43          |
| changed-update   | 115     | 0               | 0                 | 0               | 0                  | 0                   | 218         | 0         | 0             | 0                    | 48          |
| pruned-update    | 118     | 0               | 0                 | 0               | 0                  | 0                   | 226         | 71        | 0             | 0                    | 44          |
| pruned-update    | 134     | 0               | 0                 | 0               | 0                  | 0                   | 251         | 68        | 0             | 0                    | 48          |
| pruned-update    | 136     | 0               | 0                 | 0               | 0                  | 0                   | 222         | 68        | 0             | 0                    | 45          |
| pruned-update    | 141     | 0               | 0                 | 0               | 0                  | 0                   | 193         | 64        | 0             | 0                    | 46          |
| pruned-update    | 131     | 0               | 0                 | 0               | 0                  | 0                   | 201         | 75        | 0             | 0                    | 46          |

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
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 1              | 0                     | 0      | 0                 | 0         | 25            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 1              | 0                     | 0      | 0                 | 0         | 25            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 1              | 0                     | 0      | 0                 | 0         | 25            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 1              | 0                     | 0      | 0                 | 0         | 25            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 1              | 0                     | 0      | 0                 | 0         | 25            |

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
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 96738300            | 536870912           | 0                             | 96738300                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 92118294            | 536870912           | 0                             | 92118294                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 96738300            | 536870912           | 0                             | 96738300                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 93006254            | 536870912           | 0                             | 93006254                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 96738300            | 536870912           | 0                             | 96738300                   |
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
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 9            | 0               | 122         | 122            | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 13                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 9            | 0               | 94          | 94             | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 15                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 9            | 0               | 95          | 95             | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 17                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 9            | 0               | 98          | 98             | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 17                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 9            | 0               | 97          | 97             | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 13                  |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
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
| pruned-update    | 1         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 1         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 1         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 1         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 1         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |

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
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 52.53        | 69.493       | 1.105                 | 1099                | 1.149    | 0.044  | 123            | 2048          | 64              | 13  |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 55.63        | 72.215       | 1.085                 | 1079                | 1.122    | 0.037  | 126            | 2048          | 64              | 61  |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 52.93        | 75.578       | 1.074                 | 1068                | 1.114    | 0.04   | 125            | 2048          | 64              | 109 |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 50.06        | 76.301       | 1.154                 | 1149                | 1.194    | 0.039  | 141            | 2048          | 64              | 157 |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 55.28        | 68.924       | 1.065                 | 1059                | 1.104    | 0.039  | 141            | 2048          | 64              | 205 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 19.83        | 40.404       | 0.152                 | 149                 | 0.192    | 0.039  | 19             | 2048          | 64              | 14  |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 18.23        | 32.533       | 0.151                 | 147                 | 0.19     | 0.039  | 20             | 2048          | 64              | 62  |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 20.09        | 44.236       | 0.158                 | 155                 | 0.201    | 0.043  | 21             | 2048          | 64              | 110 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 18.26        | 32.425       | 0.155                 | 151                 | 0.193    | 0.038  | 20             | 2048          | 64              | 158 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 18.24        | 32.601       | 0.154                 | 150                 | 0.191    | 0.037  | 20             | 2048          | 64              | 206 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 19.96        | 37.592       | 0.321                 | 317                 | 0.361    | 0.04   | 26             | 2048          | 64              | 15  |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 18.34        | 41.678       | 0.338                 | 334                 | 0.377    | 0.039  | 26             | 2048          | 64              | 63  |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 20.15        | 39.243       | 0.318                 | 314                 | 0.359    | 0.04   | 26             | 2048          | 64              | 111 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 18.32        | 38.151       | 0.334                 | 331                 | 0.375    | 0.04   | 26             | 2048          | 64              | 159 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 18.36        | 38.725       | 0.487                 | 483                 | 0.526    | 0.039  | 25             | 2048          | 64              | 207 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 20.07        | 43.19        | 0.427                 | 424                 | 0.469    | 0.041  | 28             | 2048          | 64              | 16  |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 18.43        | 38.438       | 0.404                 | 400                 | 0.442    | 0.038  | 27             | 2048          | 64              | 64  |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 20.63        | 50.678       | 0.407                 | 404                 | 0.447    | 0.04   | 25             | 2048          | 64              | 112 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 18.48        | 38.162       | 0.397                 | 394                 | 0.437    | 0.039  | 25             | 2048          | 64              | 160 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 18.41        | 37.963       | 0.564                 | 560                 | 0.604    | 0.04   | 26             | 2048          | 64              | 208 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 107     | 0               | 0                 | 0               | 0                  | 0                   | 948         | 0         | 0             | 0                    | 43          |
| cold-create      | 100     | 0               | 0                 | 0               | 0                  | 0                   | 931         | 0         | 0             | 0                    | 47          |
| cold-create      | 107     | 0               | 0                 | 0               | 0                  | 0                   | 914         | 0         | 0             | 0                    | 46          |
| cold-create      | 112     | 0               | 0                 | 0               | 0                  | 0                   | 997         | 0         | 0             | 0                    | 39          |
| cold-create      | 95      | 0               | 0                 | 0               | 0                  | 0                   | 917         | 0         | 0             | 0                    | 46          |
| unchanged-update | 110     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 39          |
| unchanged-update | 98      | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 49          |
| unchanged-update | 111     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 43          |
| unchanged-update | 110     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 41          |
| unchanged-update | 110     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 40          |
| changed-update   | 99      | 0               | 0                 | 0               | 0                  | 0                   | 177         | 0         | 0             | 0                    | 40          |
| changed-update   | 109     | 0               | 0                 | 0               | 0                  | 0                   | 180         | 0         | 0             | 0                    | 44          |
| changed-update   | 100     | 0               | 0                 | 0               | 0                  | 0                   | 171         | 0         | 0             | 0                    | 43          |
| changed-update   | 110     | 0               | 0                 | 0               | 0                  | 0                   | 176         | 0         | 0             | 0                    | 45          |
| changed-update   | 170     | 0               | 0                 | 0               | 0                  | 0                   | 269         | 0         | 0             | 0                    | 43          |
| pruned-update    | 111     | 0               | 0                 | 0               | 0                  | 0                   | 194         | 74        | 0             | 0                    | 44          |
| pruned-update    | 119     | 0               | 0                 | 0               | 0                  | 0                   | 162         | 64        | 0             | 0                    | 53          |
| pruned-update    | 123     | 0               | 0                 | 0               | 0                  | 0                   | 171         | 66        | 0             | 0                    | 41          |
| pruned-update    | 99      | 0               | 0                 | 0               | 0                  | 0                   | 185         | 63        | 0             | 0                    | 45          |
| pruned-update    | 192     | 0               | 0                 | 0               | 0                  | 0                   | 259         | 64        | 0             | 0                    | 44          |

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
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 1              | 0                     | 0      | 0                 | 0         | 25            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 1              | 0                     | 0      | 0                 | 0         | 25            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 1              | 0                     | 0      | 0                 | 0         | 25            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 1              | 0                     | 0      | 0                 | 0         | 25            |
| pruned-update    | 28      | 0        | 0       | 32                  | 28                            | 32                            | 3        | 25      | 4                | 1              | 0                     | 0      | 0                 | 0         | 25            |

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
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 96738300            | 1073741824          | 0                             | 96738300                   |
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
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 272         | 272            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 13                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 235         | 235            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 12                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 171         | 171            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 17                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 180         | 180            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 13                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 247         | 247            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 16                  |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 5           | 5              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |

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
| pruned-update    | 1         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 1         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 1         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 1         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 1         | 0            | 4                 | 4                        | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |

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
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 58           | 74.388       | 1.089                 | 1085                | 1.129    | 0.039  | 71             | 1024          | 32              | 21  |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 49.98        | 65.924       | 0.994                 | 989                 | 1.034    | 0.039  | 71             | 1024          | 32              | 69  |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 52.88        | 70.444       | 1.022                 | 1017                | 1.061    | 0.039  | 72             | 1024          | 32              | 117 |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 55.5         | 69.654       | 1.014                 | 1010                | 1.055    | 0.04   | 75             | 1024          | 32              | 165 |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 55.48        | 69.847       | 1.13                  | 1125                | 1.167    | 0.036  | 75             | 1024          | 32              | 213 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 19.92        | 36.815       | 0.187                 | 183                 | 0.225    | 0.038  | 20             | 1024          | 32              | 22  |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 18.23        | 32.22        | 0.194                 | 191                 | 0.233    | 0.039  | 20             | 1024          | 32              | 70  |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 20.04        | 38.344       | 0.196                 | 193                 | 0.233    | 0.036  | 22             | 1024          | 32              | 118 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 18.24        | 32.37        | 0.193                 | 190                 | 0.231    | 0.038  | 20             | 1024          | 32              | 166 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 18.21        | 32.09        | 0.217                 | 214                 | 0.256    | 0.038  | 22             | 1024          | 32              | 214 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 19.93        | 36.854       | 0.316                 | 312                 | 0.354    | 0.038  | 24             | 1024          | 32              | 23  |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 18.28        | 37.808       | 0.332                 | 329                 | 0.371    | 0.038  | 23             | 1024          | 32              | 71  |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 20.23        | 38.488       | 0.323                 | 320                 | 0.363    | 0.04   | 22             | 1024          | 32              | 119 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 18.35        | 37.614       | 0.483                 | 479                 | 0.519    | 0.036  | 25             | 1024          | 32              | 167 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 18.41        | 37.847       | 0.336                 | 333                 | 0.377    | 0.041  | 22             | 1024          | 32              | 215 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 20.14        | 43.045       | 0.555                 | 553                 | 0.586    | 0.031  | 23             | 1024          | 32              | 24  |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 18.45        | 38.032       | 0.598                 | 594                 | 0.636    | 0.038  | 24             | 1024          | 32              | 72  |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 20.6         | 38.853       | 0.56                  | 557                 | 0.6      | 0.039  | 22             | 1024          | 32              | 120 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 18.46        | 32.374       | 0.744                 | 741                 | 0.78     | 0.036  | 23             | 1024          | 32              | 168 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 18.44        | 37.736       | 0.58                  | 577                 | 0.619    | 0.039  | 23             | 1024          | 32              | 216 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 144     | 0               | 0                 | 0               | 0                  | 0                   | 894         | 0         | 0             | 0                    | 46          |
| cold-create      | 138     | 0               | 0                 | 0               | 0                  | 0                   | 807         | 0         | 0             | 0                    | 43          |
| cold-create      | 132     | 0               | 0                 | 0               | 0                  | 0                   | 840         | 0         | 0             | 0                    | 44          |
| cold-create      | 139     | 1               | 0                 | 0               | 0                  | 0                   | 830         | 0         | 0             | 0                    | 39          |
| cold-create      | 263     | 0               | 0                 | 0               | 0                  | 0                   | 813         | 0         | 0             | 0                    | 48          |
| unchanged-update | 140     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 43          |
| unchanged-update | 142     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 48          |
| unchanged-update | 144     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 48          |
| unchanged-update | 145     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 43          |
| unchanged-update | 178     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 35          |
| changed-update   | 146     | 0               | 0                 | 0               | 0                  | 0                   | 125         | 0         | 0             | 0                    | 40          |
| changed-update   | 149     | 0               | 0                 | 0               | 0                  | 0                   | 140         | 0         | 0             | 0                    | 39          |
| changed-update   | 143     | 0               | 0                 | 0               | 0                  | 0                   | 130         | 0         | 0             | 0                    | 45          |
| changed-update   | 239     | 0               | 0                 | 0               | 0                  | 0                   | 199         | 0         | 0             | 0                    | 41          |
| changed-update   | 167     | 0               | 0                 | 0               | 0                  | 0                   | 129         | 0         | 0             | 0                    | 35          |
| pruned-update    | 126     | 0               | 0                 | 0               | 0                  | 0                   | 130         | 245       | 0             | 0                    | 50          |
| pruned-update    | 148     | 0               | 0                 | 0               | 0                  | 0                   | 134         | 265       | 0             | 0                    | 46          |
| pruned-update    | 139     | 0               | 0                 | 0               | 0                  | 0                   | 131         | 246       | 0             | 0                    | 40          |
| pruned-update    | 227     | 0               | 0                 | 0               | 0                  | 0                   | 222         | 250       | 0             | 0                    | 40          |
| pruned-update    | 135     | 0               | 0                 | 0               | 0                  | 0                   | 138         | 261       | 0             | 0                    | 42          |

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
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 3              | 0                     | 0      | 0                 | 0         | 391           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 3              | 0                     | 0      | 0                 | 0         | 391           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 3              | 0                     | 0      | 0                 | 0         | 391           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 3              | 0                     | 0      | 0                 | 0         | 391           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 3              | 0                     | 0      | 0                 | 0         | 391           |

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
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 81          | 81             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 83          | 83             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 84          | 84             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 4                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 98          | 98             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 100         | 100            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 17          | 17             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 18          | 18             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 17          | 17             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 21          | 21             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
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
| pruned-update    | 3         | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 3         | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 3         | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 3         | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 3         | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |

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
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 52.53        | 68.071       | 0.631                 | 625                 | 0.67     | 0.039  | 75             | 2048          | 64              | 29  |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 55.41        | 68.499       | 0.656                 | 650                 | 0.695    | 0.039  | 72             | 2048          | 64              | 77  |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 52.94        | 69.275       | 0.742                 | 737                 | 0.784    | 0.042  | 82             | 2048          | 64              | 125 |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 55.57        | 69.152       | 0.647                 | 642                 | 0.686    | 0.038  | 77             | 2048          | 64              | 173 |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 49.98        | 63.037       | 0.67                  | 664                 | 0.71     | 0.04   | 75             | 2048          | 64              | 221 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 19.78        | 37.199       | 0.155                 | 152                 | 0.196    | 0.04   | 20             | 2048          | 64              | 30  |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 18.22        | 32.466       | 0.219                 | 215                 | 0.27     | 0.05   | 20             | 2048          | 64              | 78  |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 20.06        | 39.181       | 0.165                 | 162                 | 0.196    | 0.031  | 20             | 2048          | 64              | 126 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 18.23        | 33.819       | 0.169                 | 165                 | 0.21     | 0.04   | 20             | 2048          | 64              | 174 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 18.24        | 32.564       | 0.159                 | 156                 | 0.199    | 0.04   | 22             | 2048          | 64              | 222 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 20.01        | 42.867       | 0.289                 | 286                 | 0.329    | 0.04   | 23             | 2048          | 64              | 31  |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 18.27        | 37.399       | 0.293                 | 290                 | 0.333    | 0.04   | 23             | 2048          | 64              | 79  |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 20.26        | 38.388       | 0.304                 | 301                 | 0.345    | 0.04   | 25             | 2048          | 64              | 127 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 18.38        | 37.568       | 0.305                 | 301                 | 0.342    | 0.037  | 23             | 2048          | 64              | 175 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 18.37        | 37.534       | 0.293                 | 289                 | 0.333    | 0.04   | 23             | 2048          | 64              | 223 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 20.06        | 37.068       | 0.561                 | 557                 | 0.6      | 0.039  | 22             | 2048          | 64              | 32  |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 18.41        | 37.555       | 0.603                 | 599                 | 0.643    | 0.039  | 23             | 2048          | 64              | 80  |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 20.43        | 38.363       | 0.576                 | 573                 | 0.616    | 0.039  | 22             | 2048          | 64              | 128 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 18.45        | 32.294       | 0.535                 | 532                 | 0.574    | 0.039  | 25             | 2048          | 64              | 176 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 18.42        | 32.254       | 0.539                 | 536                 | 0.577    | 0.037  | 23             | 2048          | 64              | 224 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 113     | 0               | 0                 | 0               | 0                  | 0                   | 483         | 0         | 0             | 0                    | 28          |
| cold-create      | 109     | 0               | 0                 | 0               | 0                  | 0                   | 491         | 0         | 0             | 0                    | 49          |
| cold-create      | 116     | 0               | 0                 | 0               | 0                  | 0                   | 576         | 0         | 0             | 0                    | 43          |
| cold-create      | 110     | 0               | 0                 | 0               | 0                  | 0                   | 482         | 0         | 0             | 0                    | 49          |
| cold-create      | 117     | 0               | 0                 | 0               | 0                  | 0                   | 499         | 0         | 0             | 0                    | 47          |
| unchanged-update | 112     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 38          |
| unchanged-update | 168     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 46          |
| unchanged-update | 108     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 53          |
| unchanged-update | 120     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 44          |
| unchanged-update | 114     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 41          |
| changed-update   | 117     | 0               | 0                 | 0               | 0                  | 0                   | 123         | 0         | 0             | 0                    | 45          |
| changed-update   | 109     | 0               | 0                 | 0               | 0                  | 0                   | 133         | 0         | 0             | 0                    | 47          |
| changed-update   | 115     | 1               | 0                 | 0               | 0                  | 0                   | 143         | 0         | 0             | 0                    | 42          |
| changed-update   | 144     | 0               | 0                 | 0               | 0                  | 0                   | 127         | 0         | 0             | 0                    | 29          |
| changed-update   | 118     | 0               | 0                 | 0               | 0                  | 0                   | 127         | 0         | 0             | 0                    | 43          |
| pruned-update    | 121     | 0               | 0                 | 0               | 0                  | 0                   | 127         | 268       | 0             | 0                    | 40          |
| pruned-update    | 113     | 0               | 0                 | 0               | 0                  | 0                   | 152         | 282       | 0             | 0                    | 50          |
| pruned-update    | 126     | 0               | 0                 | 0               | 0                  | 0                   | 120         | 283       | 0             | 0                    | 43          |
| pruned-update    | 108     | 0               | 0                 | 0               | 0                  | 0                   | 129         | 253       | 0             | 0                    | 40          |
| pruned-update    | 106     | 0               | 0                 | 0               | 0                  | 0                   | 133         | 260       | 0             | 0                    | 35          |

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
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 3              | 0                     | 0      | 0                 | 0         | 391           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 3              | 0                     | 0      | 0                 | 0         | 391           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 3              | 0                     | 0      | 0                 | 0         | 391           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 3              | 0                     | 0      | 0                 | 0         | 391           |
| pruned-update    | 397     | 0        | 0       | 442                 | 397                           | 442                           | 6        | 391     | 45               | 3              | 0                     | 0      | 0                 | 0         | 391           |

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
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 172         | 172            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 187         | 187            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 173         | 173            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 150         | 150            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 17          | 17             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 20          | 20             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 19          | 19             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 19          | 19             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 18          | 18             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 17          | 17             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 18          | 18             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 18          | 18             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |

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
| pruned-update    | 3         | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 3         | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 3         | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 3         | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 3         | 0            | 45                | 45                       | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |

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
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 52.49        | 68.072       | 2.4                   | 2394                | 2.439    | 0.038  | 32             | 1024          | 32              | 37  |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 55.66        | 68.645       | 2.388                 | 2383                | 2.426    | 0.038  | 32             | 1024          | 32              | 85  |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 52.9         | 69.54        | 2.332                 | 2326                | 2.371    | 0.039  | 32             | 1024          | 32              | 133 |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 55.62        | 68.533       | 2.426                 | 2421                | 2.465    | 0.038  | 31             | 1024          | 32              | 181 |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 55.6         | 68.354       | 2.388                 | 2383                | 2.427    | 0.038  | 31             | 1024          | 32              | 229 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 19.82        | 36.419       | 0.318                 | 314                 | 0.356    | 0.037  | 24             | 1024          | 32              | 38  |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 18.23        | 31.736       | 0.377                 | 374                 | 0.415    | 0.037  | 24             | 1024          | 32              | 86  |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 20.13        | 37.773       | 0.351                 | 348                 | 0.389    | 0.038  | 22             | 1024          | 32              | 134 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 18.24        | 31.724       | 0.36                  | 357                 | 0.398    | 0.037  | 24             | 1024          | 32              | 182 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 18.28        | 31.829       | 0.325                 | 322                 | 0.362    | 0.037  | 24             | 1024          | 32              | 230 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 19.94        | 42.664       | 0.424                 | 422                 | 0.458    | 0.033  | 24             | 1024          | 32              | 39  |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 18.32        | 37.495       | 0.39                  | 386                 | 0.429    | 0.038  | 22             | 1024          | 32              | 87  |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 20.05        | 43.584       | 0.401                 | 397                 | 0.439    | 0.038  | 24             | 1024          | 32              | 135 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 18.35        | 37.452       | 0.487                 | 484                 | 0.525    | 0.037  | 24             | 1024          | 32              | 183 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 18.34        | 37.242       | 0.437                 | 433                 | 0.475    | 0.038  | 24             | 1024          | 32              | 231 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 20.11        | 36.938       | 0.739                 | 736                 | 0.775    | 0.036  | 22             | 1024          | 32              | 40  |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 18.45        | 32.148       | 0.739                 | 736                 | 0.786    | 0.046  | 24             | 1024          | 32              | 88  |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 20.62        | 43.779       | 0.873                 | 869                 | 0.91     | 0.037  | 24             | 1024          | 32              | 136 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 18.45        | 31.994       | 0.812                 | 809                 | 0.854    | 0.042  | 24             | 1024          | 32              | 184 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 18.43        | 32.022       | 0.797                 | 794                 | 0.836    | 0.038  | 24             | 1024          | 32              | 232 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 157     | 2               | 0                 | 2               | 2                  | 0                   | 2189        | 0         | 0             | 0                    | 47          |
| cold-create      | 151     | 2               | 0                 | 2               | 2                  | 0                   | 2186        | 0         | 0             | 0                    | 45          |
| cold-create      | 139     | 2               | 0                 | 2               | 2                  | 0                   | 2154        | 0         | 0             | 0                    | 32          |
| cold-create      | 195     | 2               | 0                 | 2               | 2                  | 0                   | 2183        | 0         | 0             | 0                    | 41          |
| cold-create      | 144     | 2               | 0                 | 2               | 2                  | 0                   | 2200        | 0         | 0             | 0                    | 38          |
| unchanged-update | 150     | 2               | 0                 | 2               | 2                  | 113                 | 0           | 0         | 0             | 0                    | 49          |
| unchanged-update | 192     | 2               | 0                 | 2               | 2                  | 127                 | 0           | 0         | 0             | 0                    | 53          |
| unchanged-update | 173     | 2               | 0                 | 2               | 2                  | 131                 | 0           | 0         | 0             | 0                    | 41          |
| unchanged-update | 185     | 2               | 0                 | 2               | 2                  | 120                 | 0           | 0         | 0             | 0                    | 49          |
| unchanged-update | 169     | 2               | 0                 | 2               | 2                  | 114                 | 0           | 0         | 0             | 0                    | 36          |
| changed-update   | 159     | 2               | 0                 | 2               | 2                  | 117                 | 99          | 0         | 0             | 0                    | 44          |
| changed-update   | 163     | 2               | 0                 | 2               | 2                  | 96                  | 94          | 0         | 0             | 0                    | 31          |
| changed-update   | 161     | 2               | 0                 | 2               | 2                  | 97                  | 98          | 0         | 0             | 0                    | 39          |
| changed-update   | 184     | 2               | 0                 | 2               | 2                  | 146                 | 110         | 0         | 0             | 0                    | 43          |
| changed-update   | 178     | 2               | 0                 | 2               | 2                  | 100                 | 111         | 0         | 0             | 0                    | 43          |
| pruned-update    | 153     | 2               | 0                 | 2               | 2                  | 108                 | 106         | 321       | 0             | 0                    | 45          |
| pruned-update    | 185     | 3               | 0                 | 3               | 3                  | 94                  | 103         | 300       | 0             | 0                    | 51          |
| pruned-update    | 172     | 2               | 0                 | 2               | 2                  | 169                 | 89          | 387       | 0             | 0                    | 50          |
| pruned-update    | 181     | 2               | 0                 | 2               | 2                  | 118                 | 143         | 320       | 0             | 0                    | 44          |
| pruned-update    | 183     | 2               | 0                 | 2               | 2                  | 130                 | 109         | 327       | 0             | 0                    | 42          |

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
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 16             | 0                     | 0      | 0                 | 0         | 2323          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 16             | 0                     | 0      | 0                 | 0         | 2323          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 16             | 0                     | 0      | 0                 | 0         | 2323          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 16             | 0                     | 0      | 0                 | 0         | 2323          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 16             | 0                     | 0      | 0                 | 0         | 2323          |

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
| pruned-update    | 16        | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 16        | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 16        | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 16        | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 16        | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |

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
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 52.52        | 68.383       | 1.312                 | 1306                | 1.351    | 0.039  | 36             | 2048          | 64              | 45  |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 55.58        | 68.529       | 1.349                 | 1343                | 1.394    | 0.045  | 36             | 2048          | 64              | 93  |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 53.04        | 69.241       | 1.312                 | 1306                | 1.352    | 0.04   | 36             | 2048          | 64              | 141 |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 55.64        | 68.596       | 1.393                 | 1388                | 1.431    | 0.037  | 36             | 2048          | 64              | 189 |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 55.62        | 68.559       | 1.318                 | 1313                | 1.358    | 0.04   | 36             | 2048          | 64              | 237 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 19.8         | 36.485       | 0.265                 | 261                 | 0.305    | 0.04   | 23             | 2048          | 64              | 46  |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 18.25        | 31.784       | 0.29                  | 287                 | 0.323    | 0.033  | 23             | 2048          | 64              | 94  |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 20.25        | 38.196       | 0.283                 | 280                 | 0.323    | 0.04   | 23             | 2048          | 64              | 142 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 18.27        | 31.76        | 0.296                 | 292                 | 0.335    | 0.039  | 23             | 2048          | 64              | 190 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 18.27        | 32.015       | 0.28                  | 276                 | 0.318    | 0.038  | 23             | 2048          | 64              | 238 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 19.91        | 36.748       | 0.383                 | 379                 | 0.422    | 0.039  | 25             | 2048          | 64              | 47  |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 18.32        | 37.24        | 0.418                 | 415                 | 0.46     | 0.041  | 23             | 2048          | 64              | 95  |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 20.21        | 38.392       | 0.369                 | 366                 | 0.41     | 0.04   | 23             | 2048          | 64              | 143 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 18.34        | 37.203       | 0.437                 | 434                 | 0.477    | 0.04   | 23             | 2048          | 64              | 191 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 18.36        | 32.36        | 0.484                 | 481                 | 0.525    | 0.041  | 23             | 2048          | 64              | 239 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 20.13        | 36.849       | 0.747                 | 743                 | 0.789    | 0.041  | 23             | 2048          | 64              | 48  |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 18.43        | 32.221       | 0.726                 | 722                 | 0.766    | 0.04   | 23             | 2048          | 64              | 96  |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 20.34        | 38.263       | 0.785                 | 782                 | 0.827    | 0.041  | 23             | 2048          | 64              | 144 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 18.44        | 37.419       | 0.682                 | 679                 | 0.715    | 0.033  | 23             | 2048          | 64              | 192 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 18.44        | 32.135       | 0.747                 | 743                 | 0.787    | 0.04   | 23             | 2048          | 64              | 240 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 106     | 2               | 0                 | 2               | 2                  | 0                   | 1161        | 0         | 0             | 0                    | 37          |
| cold-create      | 129     | 3               | 0                 | 3               | 3                  | 0                   | 1173        | 0         | 0             | 0                    | 40          |
| cold-create      | 120     | 2               | 0                 | 2               | 2                  | 0                   | 1143        | 0         | 0             | 0                    | 41          |
| cold-create      | 119     | 3               | 0                 | 2               | 2                  | 0                   | 1225        | 0         | 0             | 0                    | 43          |
| cold-create      | 119     | 3               | 0                 | 2               | 2                  | 0                   | 1161        | 0         | 0             | 0                    | 31          |
| unchanged-update | 115     | 3               | 0                 | 2               | 2                  | 95                  | 1           | 0         | 0             | 0                    | 48          |
| unchanged-update | 143     | 2               | 0                 | 2               | 1                  | 100                 | 0           | 0         | 0             | 0                    | 42          |
| unchanged-update | 141     | 3               | 0                 | 2               | 2                  | 93                  | 0           | 0         | 0             | 0                    | 43          |
| unchanged-update | 126     | 3               | 0                 | 2               | 2                  | 115                 | 0           | 0         | 0             | 0                    | 49          |
| unchanged-update | 124     | 2               | 0                 | 2               | 2                  | 101                 | 0           | 0         | 0             | 0                    | 49          |
| changed-update   | 130     | 3               | 0                 | 3               | 2                  | 103                 | 100         | 0         | 0             | 0                    | 44          |
| changed-update   | 130     | 3               | 0                 | 2               | 2                  | 134                 | 104         | 0         | 0             | 0                    | 45          |
| changed-update   | 128     | 3               | 0                 | 2               | 2                  | 113                 | 90          | 0         | 0             | 0                    | 33          |
| changed-update   | 161     | 3               | 0                 | 2               | 2                  | 129                 | 100         | 0         | 0             | 0                    | 43          |
| changed-update   | 185     | 3               | 0                 | 2               | 2                  | 131                 | 121         | 0         | 0             | 0                    | 42          |
| pruned-update    | 138     | 2               | 0                 | 2               | 2                  | 144                 | 103         | 329       | 0             | 0                    | 27          |
| pruned-update    | 142     | 2               | 0                 | 2               | 2                  | 131                 | 104         | 293       | 0             | 0                    | 49          |
| pruned-update    | 139     | 2               | 0                 | 2               | 2                  | 132                 | 96          | 365       | 0             | 0                    | 48          |
| pruned-update    | 124     | 2               | 0                 | 2               | 1                  | 102                 | 94          | 314       | 0             | 0                    | 42          |
| pruned-update    | 182     | 2               | 0                 | 2               | 2                  | 99                  | 120         | 294       | 0             | 0                    | 45          |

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
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 16             | 0                     | 0      | 0                 | 0         | 2323          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 16             | 0                     | 0      | 0                 | 0         | 2323          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 16             | 0                     | 0      | 0                 | 0         | 2323          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 16             | 0                     | 0      | 0                 | 0         | 2323          |
| pruned-update    | 2325    | 0        | 0       | 2584                | 2325                          | 1000                          | 2        | 2323    | 259              | 16             | 0                     | 0      | 0                 | 0         | 2323          |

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
| cold-create      | 1              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 5168       | 0            | 0               | 64          | 64             | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 2                   |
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
| pruned-update    | 16        | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 16        | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 16        | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 16        | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |
| pruned-update    | 16        | 0            | 259               | 259                      | 0                   | 0                                  | 0              | 0                  | 0                       | 0                    |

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
