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
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 52.77        | 63.834       | 1.161                 | 1156                | 1.194    | 0.032  | 76             | 1024          | 32              | 5   |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 53.61        | 66.373       | 1.609                 | 1602                | 1.657    | 0.048  | 109            | 1024          | 32              | 53  |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 53.8         | 84.597       | 1.293                 | 1287                | 1.33     | 0.036  | 103            | 1024          | 32              | 101 |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 52.9         | 68.249       | 1.294                 | 1288                | 1.332    | 0.038  | 105            | 1024          | 32              | 149 |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 52.88        | 64.779       | 1.183                 | 1177                | 1.221    | 0.038  | 100            | 1024          | 32              | 197 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 16.65        | 28.039       | 0.163                 | 161                 | 0.194    | 0.031  | 21             | 1024          | 32              | 6   |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 17.24        | 30.037       | 0.182                 | 179                 | 0.221    | 0.039  | 20             | 1024          | 32              | 54  |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 17.34        | 30.378       | 0.207                 | 203                 | 0.251    | 0.044  | 19             | 1024          | 32              | 102 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 16.68        | 28.839       | 0.19                  | 186                 | 0.232    | 0.042  | 21             | 1024          | 32              | 150 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 16.76        | 29.069       | 0.185                 | 182                 | 0.217    | 0.032  | 19             | 1024          | 32              | 198 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 16.66        | 33.436       | 0.485                 | 482                 | 0.517    | 0.031  | 24             | 1024          | 32              | 7   |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 17.23        | 35.543       | 0.353                 | 350                 | 0.39     | 0.037  | 27             | 1024          | 32              | 55  |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 17.36        | 35.76        | 0.408                 | 405                 | 0.452    | 0.043  | 23             | 1024          | 32              | 103 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 16.71        | 33.776       | 0.413                 | 410                 | 0.447    | 0.034  | 25             | 1024          | 32              | 151 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 16.71        | 36.598       | 0.399                 | 395                 | 0.447    | 0.048  | 23             | 1024          | 32              | 199 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 16.79        | 33.301       | 0.472                 | 469                 | 0.51     | 0.037  | 25             | 1024          | 32              | 8   |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 17.22        | 35.517       | 0.423                 | 419                 | 0.46     | 0.037  | 26             | 1024          | 32              | 56  |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 17.34        | 35.781       | 0.361                 | 359                 | 0.393    | 0.031  | 25             | 1024          | 32              | 104 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 16.85        | 33.85        | 0.425                 | 421                 | 0.467    | 0.041  | 26             | 1024          | 32              | 152 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 16.8         | 34.557       | 0.439                 | 435                 | 0.485    | 0.046  | 25             | 1024          | 32              | 200 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 156     | 1               | 0                 | 0               | 0                  | 0                   | 958         | 0         | 0             | 0                    | 42          |
| cold-create      | 141     | 1               | 0                 | 0               | 0                  | 0                   | 1413        | 0         | 0             | 0                    | 47          |
| cold-create      | 149     | 1               | 0                 | 0               | 0                  | 0                   | 1089        | 0         | 0             | 0                    | 48          |
| cold-create      | 147     | 1               | 0                 | 0               | 0                  | 0                   | 1094        | 0         | 0             | 0                    | 46          |
| cold-create      | 129     | 1               | 0                 | 0               | 0                  | 0                   | 1000        | 0         | 0             | 0                    | 47          |
| unchanged-update | 119     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 40          |
| unchanged-update | 136     | 1               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 42          |
| unchanged-update | 162     | 1               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 39          |
| unchanged-update | 139     | 1               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 46          |
| unchanged-update | 136     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 45          |
| changed-update   | 181     | 1               | 0                 | 0               | 0                  | 0                   | 258         | 0         | 0             | 0                    | 42          |
| changed-update   | 133     | 1               | 0                 | 0               | 0                  | 0                   | 166         | 0         | 0             | 0                    | 49          |
| changed-update   | 152     | 1               | 0                 | 0               | 0                  | 0                   | 206         | 0         | 0             | 0                    | 46          |
| changed-update   | 181     | 1               | 0                 | 0               | 0                  | 0                   | 187         | 0         | 0             | 0                    | 41          |
| changed-update   | 167     | 1               | 0                 | 0               | 0                  | 0                   | 181         | 0         | 0             | 0                    | 46          |
| pruned-update    | 198     | 1               | 0                 | 0               | 0                  | 0                   | 198         | 31        | 0             | 0                    | 40          |
| pruned-update    | 134     | 1               | 0                 | 0               | 0                  | 0                   | 204         | 41        | 0             | 0                    | 38          |
| pruned-update    | 131     | 1               | 0                 | 0               | 0                  | 0                   | 150         | 33        | 0             | 0                    | 43          |
| pruned-update    | 149     | 1               | 0                 | 0               | 0                  | 0                   | 207         | 34        | 0             | 0                    | 30          |
| pruned-update    | 154     | 1               | 0                 | 0               | 0                  | 0                   | 187         | 34        | 0             | 0                    | 58          |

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
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 93006254            | 536870912           | 0                             | 93006254                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 91784653            | 536870912           | 0                             | 91784653                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 93006254            | 536870912           | 0                             | 93006254                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 93006254            | 536870912           | 0                             | 93006254                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 93006254            | 536870912           | 0                             | 93006254                   |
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
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 9            | 0               | 89          | 89             | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 13                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 9            | 0               | 84          | 84             | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 13                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 9            | 0               | 104         | 104            | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 10                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 9            | 0               | 104         | 104            | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 14                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 10           | 0               | 202         | 202            | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 13                  |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |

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
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 52.83        | 64.114       | 0.967                 | 961                 | 1.007    | 0.039  | 138            | 2048          | 64              | 13  |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 53.62        | 66.335       | 0.869                 | 864                 | 0.903    | 0.033  | 132            | 2048          | 64              | 61  |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 53.55        | 70.909       | 1.457                 | 1450                | 1.505    | 0.047  | 140            | 2048          | 64              | 109 |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 52.85        | 64.977       | 0.996                 | 990                 | 1.035    | 0.039  | 121            | 2048          | 64              | 157 |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 53.14        | 65.654       | 1.017                 | 1010                | 1.06     | 0.043  | 142            | 2048          | 64              | 205 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 16.64        | 27.957       | 0.151                 | 148                 | 0.182    | 0.031  | 20             | 2048          | 64              | 14  |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 17.24        | 34.025       | 0.158                 | 155                 | 0.197    | 0.039  | 20             | 2048          | 64              | 62  |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 17.34        | 30.266       | 0.167                 | 163                 | 0.213    | 0.046  | 20             | 2048          | 64              | 110 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 16.67        | 28.139       | 0.155                 | 151                 | 0.189    | 0.033  | 20             | 2048          | 64              | 158 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 16.68        | 34.315       | 0.155                 | 152                 | 0.195    | 0.039  | 20             | 2048          | 64              | 206 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 16.7         | 33.49        | 0.393                 | 388                 | 0.432    | 0.038  | 24             | 2048          | 64              | 15  |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 17.29        | 35.746       | 0.322                 | 318                 | 0.362    | 0.04   | 26             | 2048          | 64              | 63  |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 17.34        | 36.232       | 0.344                 | 341                 | 0.376    | 0.032  | 28             | 2048          | 64              | 111 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 16.71        | 35.501       | 0.386                 | 383                 | 0.429    | 0.042  | 24             | 2048          | 64              | 159 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 16.78        | 34.709       | 0.317                 | 314                 | 0.358    | 0.04   | 26             | 2048          | 64              | 207 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 16.81        | 33.41        | 0.525                 | 521                 | 0.572    | 0.046  | 24             | 2048          | 64              | 16  |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 17.27        | 35.726       | 0.358                 | 354                 | 0.4      | 0.042  | 28             | 2048          | 64              | 64  |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 17.35        | 35.7         | 0.397                 | 393                 | 0.444    | 0.047  | 24             | 2048          | 64              | 112 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 16.77        | 33.574       | 0.404                 | 400                 | 0.451    | 0.046  | 23             | 2048          | 64              | 160 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 16.86        | 34.41        | 0.391                 | 388                 | 0.43     | 0.038  | 26             | 2048          | 64              | 208 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 111     | 1               | 0                 | 0               | 0                  | 0                   | 818         | 0         | 0             | 0                    | 30          |
| cold-create      | 107     | 1               | 0                 | 0               | 0                  | 0                   | 711         | 0         | 0             | 0                    | 45          |
| cold-create      | 124     | 1               | 0                 | 0               | 0                  | 0                   | 1281        | 0         | 0             | 0                    | 44          |
| cold-create      | 96      | 1               | 0                 | 0               | 0                  | 0                   | 851         | 0         | 0             | 0                    | 42          |
| cold-create      | 104     | 1               | 0                 | 0               | 0                  | 0                   | 869         | 0         | 0             | 0                    | 36          |
| unchanged-update | 103     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 43          |
| unchanged-update | 109     | 1               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 44          |
| unchanged-update | 118     | 1               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 43          |
| unchanged-update | 108     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 42          |
| unchanged-update | 109     | 1               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 41          |
| changed-update   | 115     | 1               | 0                 | 0               | 0                  | 0                   | 232         | 0         | 0             | 0                    | 40          |
| changed-update   | 105     | 1               | 0                 | 0               | 0                  | 0                   | 166         | 0         | 0             | 0                    | 46          |
| changed-update   | 123     | 1               | 0                 | 0               | 0                  | 0                   | 174         | 0         | 0             | 0                    | 43          |
| changed-update   | 125     | 1               | 0                 | 0               | 0                  | 0                   | 221         | 0         | 0             | 0                    | 36          |
| changed-update   | 110     | 1               | 0                 | 0               | 0                  | 0                   | 163         | 0         | 0             | 0                    | 40          |
| pruned-update    | 132     | 1               | 0                 | 0               | 0                  | 0                   | 192         | 77        | 0             | 0                    | 119         |
| pruned-update    | 106     | 1               | 0                 | 0               | 0                  | 0                   | 172         | 35        | 0             | 0                    | 41          |
| pruned-update    | 125     | 1               | 0                 | 0               | 0                  | 0                   | 184         | 38        | 0             | 0                    | 45          |
| pruned-update    | 121     | 1               | 0                 | 0               | 0                  | 0                   | 198         | 34        | 0             | 0                    | 46          |
| pruned-update    | 99      | 1               | 0                 | 0               | 0                  | 0                   | 200         | 38        | 0             | 0                    | 49          |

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
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 91784653            | 1073741824          | 0                             | 91784653                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 93006254            | 1073741824          | 0                             | 93006254                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 96738300            | 1073741824          | 0                             | 96738300                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 93006254            | 1073741824          | 0                             | 93006254                   |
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
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 7            | 0               | 222         | 222            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 14                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 156         | 156            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 13                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 239         | 239            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 15                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 288         | 288            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 13                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 132         | 132            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 16                  |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 7           | 6              | 1              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 1            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 3            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 4           | 4              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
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

## mixed / 1024 MiB / max concurrency 32

### Runtime

| Phase            | State    | Request | Deployment work | Files | Bytes    | CDK deploy s | Local wall s | CloudWatch provider s | Summary duration ms | Billed s | Init s | Max memory MiB | Available MiB | Max concurrency | Row |
| ---------------- | -------- | ------- | --------------- | ----- | -------- | ------------ | ------------ | --------------------- | ------------------- | -------- | ------ | -------------- | ------------- | --------------- | --- |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 52.9         | 63.963       | 0.855                 | 849                 | 0.895    | 0.04   | 67             | 1024          | 32              | 21  |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 53.27        | 66.31        | 0.86                  | 854                 | 0.903    | 0.042  | 66             | 1024          | 32              | 69  |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 53.75        | 66.507       | 0.827                 | 822                 | 0.864    | 0.036  | 60             | 1024          | 32              | 117 |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 52.9         | 65.361       | 0.969                 | 963                 | 1.008    | 0.039  | 74             | 1024          | 32              | 165 |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 52.89        | 64.91        | 1.043                 | 1036                | 1.091    | 0.047  | 72             | 1024          | 32              | 213 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 16.64        | 27.809       | 0.19                  | 186                 | 0.228    | 0.038  | 20             | 1024          | 32              | 22  |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 17.19        | 29.665       | 0.197                 | 194                 | 0.24     | 0.042  | 22             | 1024          | 32              | 70  |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 17.36        | 30.169       | 0.184                 | 181                 | 0.216    | 0.032  | 22             | 1024          | 32              | 118 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 16.65        | 27.952       | 0.171                 | 168                 | 0.202    | 0.031  | 22             | 1024          | 32              | 166 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 16.72        | 28.487       | 0.211                 | 208                 | 0.252    | 0.041  | 20             | 1024          | 32              | 214 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 16.69        | 32.831       | 0.32                  | 317                 | 0.353    | 0.033  | 21             | 1024          | 32              | 23  |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 17.22        | 34.79        | 0.334                 | 329                 | 0.375    | 0.041  | 21             | 1024          | 32              | 71  |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 17.42        | 35.189       | 0.328                 | 324                 | 0.366    | 0.038  | 21             | 1024          | 32              | 119 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 16.65        | 27.963       | 0.504                 | 501                 | 0.544    | 0.039  | 21             | 1024          | 32              | 167 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 16.73        | 33.462       | 0.342                 | 338                 | 0.38     | 0.038  | 21             | 1024          | 32              | 215 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 16.81        | 32.945       | 0.427                 | 423                 | 0.475    | 0.048  | 21             | 1024          | 32              | 24  |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 17.28        | 34.675       | 0.365                 | 362                 | 0.397    | 0.032  | 24             | 1024          | 32              | 72  |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 17.38        | 35.166       | 0.419                 | 415                 | 0.468    | 0.049  | 21             | 1024          | 32              | 120 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 16.86        | 33.429       | 0.498                 | 495                 | 0.537    | 0.038  | 23             | 1024          | 32              | 168 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 16.78        | 33.473       | 0.419                 | 415                 | 0.46     | 0.041  | 23             | 1024          | 32              | 216 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 139     | 1               | 0                 | 0               | 0                  | 0                   | 667         | 0         | 0             | 0                    | 43          |
| cold-create      | 148     | 2               | 0                 | 0               | 0                  | 0                   | 667         | 0         | 0             | 0                    | 38          |
| cold-create      | 139     | 1               | 0                 | 0               | 0                  | 0                   | 640         | 0         | 0             | 0                    | 41          |
| cold-create      | 220     | 1               | 0                 | 0               | 0                  | 0                   | 696         | 0         | 0             | 0                    | 45          |
| cold-create      | 191     | 2               | 0                 | 0               | 0                  | 0                   | 798         | 0         | 0             | 0                    | 46          |
| unchanged-update | 148     | 2               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 36          |
| unchanged-update | 146     | 2               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 46          |
| unchanged-update | 137     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 43          |
| unchanged-update | 133     | 1               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 34          |
| unchanged-update | 159     | 2               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 46          |
| changed-update   | 159     | 1               | 0                 | 0               | 0                  | 0                   | 119         | 0         | 0             | 0                    | 38          |
| changed-update   | 141     | 1               | 0                 | 0               | 0                  | 0                   | 140         | 0         | 0             | 0                    | 48          |
| changed-update   | 150     | 1               | 0                 | 0               | 0                  | 0                   | 127         | 0         | 0             | 0                    | 46          |
| changed-update   | 245     | 2               | 0                 | 0               | 0                  | 0                   | 213         | 0         | 0             | 0                    | 42          |
| changed-update   | 151     | 1               | 0                 | 0               | 0                  | 0                   | 141         | 0         | 0             | 0                    | 44          |
| pruned-update    | 175     | 2               | 0                 | 0               | 0                  | 0                   | 128         | 80        | 0             | 0                    | 39          |
| pruned-update    | 135     | 1               | 0                 | 0               | 0                  | 0                   | 129         | 48        | 0             | 0                    | 48          |
| pruned-update    | 166     | 2               | 0                 | 0               | 0                  | 0                   | 138         | 61        | 0             | 0                    | 49          |
| pruned-update    | 206     | 1               | 0                 | 0               | 0                  | 0                   | 193         | 50        | 0             | 0                    | 45          |
| pruned-update    | 157     | 1               | 0                 | 0               | 0                  | 0                   | 131         | 84        | 0             | 0                    | 42          |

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
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 86          | 86             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 80          | 80             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 80          | 80             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 99          | 99             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 96          | 96             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 17          | 17             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 17          | 17             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 19          | 19             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 18          | 18             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 18          | 18             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 18          | 18             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 19          | 19             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |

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
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 52.85        | 63.505       | 0.646                 | 640                 | 0.685    | 0.039  | 72             | 2048          | 64              | 29  |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 53.54        | 65.857       | 0.634                 | 628                 | 0.673    | 0.039  | 72             | 2048          | 64              | 77  |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 53.63        | 66.721       | 0.749                 | 742                 | 0.795    | 0.046  | 83             | 2048          | 64              | 125 |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 52.84        | 63.899       | 0.648                 | 641                 | 0.689    | 0.04   | 70             | 2048          | 64              | 173 |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 52.89        | 64.225       | 0.646                 | 640                 | 0.684    | 0.038  | 65             | 2048          | 64              | 221 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 16.67        | 32.507       | 0.163                 | 160                 | 0.202    | 0.038  | 20             | 2048          | 64              | 30  |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 17.21        | 29.488       | 0.189                 | 185                 | 0.236    | 0.047  | 20             | 2048          | 64              | 78  |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 17.35        | 30.862       | 0.165                 | 162                 | 0.204    | 0.039  | 20             | 2048          | 64              | 126 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 16.64        | 27.588       | 0.172                 | 168                 | 0.213    | 0.041  | 20             | 2048          | 64              | 174 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 16.73        | 33.245       | 0.15                  | 146                 | 0.192    | 0.042  | 20             | 2048          | 64              | 222 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 16.64        | 32.498       | 0.284                 | 280                 | 0.325    | 0.04   | 22             | 2048          | 64              | 31  |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 17.23        | 34.904       | 0.281                 | 278                 | 0.314    | 0.032  | 21             | 2048          | 64              | 79  |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 17.42        | 35.595       | 0.409                 | 405                 | 0.458    | 0.048  | 22             | 2048          | 64              | 127 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 16.68        | 32.883       | 0.272                 | 269                 | 0.305    | 0.032  | 22             | 2048          | 64              | 175 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 16.7         | 33.514       | 0.308                 | 304                 | 0.356    | 0.047  | 22             | 2048          | 64              | 223 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 16.77        | 32.597       | 0.383                 | 380                 | 0.422    | 0.038  | 25             | 2048          | 64              | 32  |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 17.29        | 29.577       | 0.387                 | 383                 | 0.428    | 0.041  | 23             | 2048          | 64              | 80  |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 17.29        | 34.921       | 0.339                 | 336                 | 0.38     | 0.04   | 25             | 2048          | 64              | 128 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 16.77        | 32.83        | 0.347                 | 343                 | 0.39     | 0.042  | 22             | 2048          | 64              | 176 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 16.82        | 33.766       | 0.351                 | 347                 | 0.392    | 0.041  | 23             | 2048          | 64              | 224 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 122     | 1               | 0                 | 0               | 0                  | 0                   | 482         | 0         | 0             | 0                    | 36          |
| cold-create      | 110     | 2               | 0                 | 0               | 0                  | 0                   | 474         | 0         | 0             | 0                    | 43          |
| cold-create      | 122     | 2               | 0                 | 1               | 0                  | 0                   | 576         | 0         | 0             | 0                    | 43          |
| cold-create      | 117     | 2               | 0                 | 0               | 0                  | 0                   | 477         | 0         | 0             | 0                    | 46          |
| cold-create      | 124     | 1               | 0                 | 0               | 0                  | 0                   | 477         | 0         | 0             | 0                    | 38          |
| unchanged-update | 113     | 2               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 45          |
| unchanged-update | 135     | 2               | 0                 | 1               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 47          |
| unchanged-update | 117     | 2               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 43          |
| unchanged-update | 122     | 2               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 44          |
| unchanged-update | 107     | 2               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 37          |
| changed-update   | 119     | 2               | 0                 | 0               | 0                  | 0                   | 117         | 0         | 0             | 0                    | 43          |
| changed-update   | 110     | 1               | 0                 | 0               | 0                  | 0                   | 127         | 0         | 0             | 0                    | 40          |
| changed-update   | 139     | 2               | 0                 | 0               | 0                  | 0                   | 181         | 0         | 0             | 0                    | 84          |
| changed-update   | 103     | 1               | 0                 | 0               | 0                  | 0                   | 123         | 0         | 0             | 0                    | 42          |
| changed-update   | 129     | 2               | 0                 | 1               | 0                  | 0                   | 128         | 0         | 0             | 0                    | 46          |
| pruned-update    | 110     | 1               | 0                 | 0               | 0                  | 0                   | 146         | 83        | 0             | 0                    | 39          |
| pruned-update    | 110     | 2               | 0                 | 0               | 0                  | 0                   | 171         | 50        | 0             | 0                    | 51          |
| pruned-update    | 111     | 1               | 0                 | 0               | 0                  | 0                   | 123         | 54        | 0             | 0                    | 46          |
| pruned-update    | 113     | 1               | 0                 | 0               | 0                  | 0                   | 138         | 48        | 0             | 0                    | 42          |
| pruned-update    | 116     | 1               | 0                 | 0               | 0                  | 0                   | 128         | 53        | 0             | 0                    | 47          |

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
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 185         | 185            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 172         | 172            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 174         | 174            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 174         | 174            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 124         | 124            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 18          | 18             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 5            | 0               | 5           | 5              | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 20          | 20             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 19          | 19             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 15          | 15             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 5            | 0               | 3           | 3              | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 17          | 17             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |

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
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 52.84        | 63.295       | 2.332                 | 2326                | 2.371    | 0.038  | 27             | 1024          | 32              | 37  |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 53.58        | 65.265       | 2.515                 | 2509                | 2.555    | 0.039  | 25             | 1024          | 32              | 85  |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 53.8         | 65.974       | 2.438                 | 2432                | 2.485    | 0.046  | 26             | 1024          | 32              | 133 |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 53.17        | 64.193       | 2.322                 | 2317                | 2.363    | 0.04   | 27             | 1024          | 32              | 181 |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 52.9         | 63.956       | 2.528                 | 2521                | 2.574    | 0.046  | 25             | 1024          | 32              | 229 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 16.71        | 27.109       | 0.295                 | 291                 | 0.336    | 0.041  | 23             | 1024          | 32              | 38  |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 17.22        | 29.507       | 0.34                  | 337                 | 0.378    | 0.038  | 25             | 1024          | 32              | 86  |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 17.35        | 34.823       | 0.304                 | 301                 | 0.344    | 0.039  | 25             | 1024          | 32              | 134 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 16.76        | 27.712       | 0.304                 | 301                 | 0.346    | 0.041  | 25             | 1024          | 32              | 182 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 16.63        | 28.126       | 0.296                 | 294                 | 0.329    | 0.032  | 25             | 1024          | 32              | 230 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 16.67        | 32.477       | 0.482                 | 478                 | 0.528    | 0.046  | 23             | 1024          | 32              | 39  |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 17.27        | 34.915       | 0.435                 | 431                 | 0.483    | 0.048  | 25             | 1024          | 32              | 87  |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 17.36        | 30.003       | 0.392                 | 388                 | 0.431    | 0.039  | 23             | 1024          | 32              | 135 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 16.74        | 32.656       | 0.366                 | 363                 | 0.405    | 0.038  | 23             | 1024          | 32              | 183 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 16.73        | 33.118       | 0.412                 | 410                 | 0.445    | 0.032  | 25             | 1024          | 32              | 231 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 16.73        | 32.439       | 0.652                 | 649                 | 0.694    | 0.041  | 24             | 1024          | 32              | 40  |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 17.26        | 35.28        | 0.572                 | 568                 | 0.604    | 0.031  | 24             | 1024          | 32              | 88  |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 17.38        | 35.136       | 0.514                 | 511                 | 0.554    | 0.039  | 26             | 1024          | 32              | 136 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 16.84        | 32.907       | 0.535                 | 532                 | 0.574    | 0.039  | 26             | 1024          | 32              | 184 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 16.78        | 33.01        | 0.577                 | 574                 | 0.623    | 0.045  | 24             | 1024          | 32              | 232 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 218     | 4               | 0                 | 2               | 2                  | 0                   | 2060        | 0         | 0             | 0                    | 47          |
| cold-create      | 148     | 3               | 0                 | 2               | 2                  | 0                   | 2314        | 0         | 0             | 0                    | 45          |
| cold-create      | 155     | 4               | 0                 | 3               | 2                  | 0                   | 2229        | 0         | 0             | 0                    | 46          |
| cold-create      | 137     | 4               | 0                 | 2               | 2                  | 0                   | 2145        | 0         | 0             | 0                    | 34          |
| cold-create      | 171     | 5               | 0                 | 3               | 2                  | 0                   | 2311        | 0         | 0             | 0                    | 38          |
| unchanged-update | 147     | 4               | 0                 | 2               | 2                  | 93                  | 2           | 0         | 0             | 0                    | 47          |
| unchanged-update | 191     | 3               | 0                 | 2               | 2                  | 106                 | 2           | 0         | 0             | 0                    | 36          |
| unchanged-update | 156     | 4               | 0                 | 2               | 2                  | 98                  | 2           | 0         | 0             | 0                    | 44          |
| unchanged-update | 165     | 3               | 0                 | 2               | 2                  | 89                  | 2           | 0         | 0             | 0                    | 44          |
| unchanged-update | 170     | 3               | 0                 | 2               | 1                  | 81                  | 1           | 0         | 0             | 0                    | 40          |
| changed-update   | 242     | 4               | 0                 | 3               | 2                  | 84                  | 106         | 0         | 0             | 0                    | 44          |
| changed-update   | 189     | 4               | 0                 | 3               | 3                  | 100                 | 96          | 0         | 0             | 0                    | 44          |
| changed-update   | 171     | 3               | 0                 | 2               | 2                  | 72                  | 101         | 0         | 0             | 0                    | 42          |
| changed-update   | 148     | 4               | 0                 | 2               | 2                  | 75                  | 100         | 0         | 0             | 0                    | 38          |
| changed-update   | 178     | 3               | 0                 | 2               | 1                  | 82                  | 98          | 0         | 0             | 0                    | 49          |
| pruned-update    | 215     | 3               | 0                 | 2               | 2                  | 92                  | 133         | 167       | 0             | 0                    | 39          |
| pruned-update    | 140     | 3               | 0                 | 1               | 1                  | 76                  | 103         | 198       | 0             | 0                    | 49          |
| pruned-update    | 154     | 3               | 0                 | 2               | 2                  | 89                  | 100         | 119       | 0             | 0                    | 47          |
| pruned-update    | 181     | 3               | 0                 | 2               | 2                  | 82                  | 108         | 113       | 0             | 0                    | 44          |
| pruned-update    | 180     | 4               | 0                 | 3               | 2                  | 85                  | 98          | 162       | 0             | 0                    | 46          |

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
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 52.83        | 63.071       | 1.378                 | 1371                | 1.426    | 0.047  | 29             | 2048          | 64              | 45  |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 53.56        | 64.993       | 1.288                 | 1282                | 1.327    | 0.038  | 28             | 2048          | 64              | 93  |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 53.79        | 65.938       | 1.265                 | 1259                | 1.305    | 0.039  | 28             | 2048          | 64              | 141 |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 53.12        | 63.648       | 1.36                  | 1353                | 1.402    | 0.042  | 28             | 2048          | 64              | 189 |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 52.81        | 63.6         | 1.345                 | 1339                | 1.384    | 0.038  | 28             | 2048          | 64              | 237 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 16.69        | 27.1         | 0.269                 | 266                 | 0.303    | 0.033  | 24             | 2048          | 64              | 46  |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 17.3         | 29.365       | 0.254                 | 250                 | 0.292    | 0.037  | 23             | 2048          | 64              | 94  |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 17.34        | 29.68        | 0.275                 | 271                 | 0.316    | 0.041  | 24             | 2048          | 64              | 142 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 16.75        | 27.743       | 0.251                 | 246                 | 0.285    | 0.034  | 23             | 2048          | 64              | 190 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 16.72        | 27.948       | 0.258                 | 254                 | 0.298    | 0.04   | 23             | 2048          | 64              | 238 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 16.74        | 27.192       | 0.374                 | 371                 | 0.413    | 0.039  | 24             | 2048          | 64              | 47  |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 17.29        | 34.791       | 0.341                 | 336                 | 0.379    | 0.038  | 23             | 2048          | 64              | 95  |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 17.32        | 34.978       | 0.401                 | 398                 | 0.449    | 0.048  | 23             | 2048          | 64              | 143 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 16.67        | 32.954       | 0.367                 | 363                 | 0.407    | 0.04   | 24             | 2048          | 64              | 191 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 16.72        | 33.915       | 0.374                 | 371                 | 0.413    | 0.038  | 26             | 2048          | 64              | 239 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 16.76        | 32.501       | 0.456                 | 453                 | 0.493    | 0.036  | 25             | 2048          | 64              | 48  |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 17.26        | 34.688       | 0.467                 | 463                 | 0.509    | 0.042  | 24             | 2048          | 64              | 96  |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 17.35        | 34.87        | 0.454                 | 450                 | 0.495    | 0.041  | 24             | 2048          | 64              | 144 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 16.84        | 33.072       | 0.474                 | 468                 | 0.519    | 0.044  | 25             | 2048          | 64              | 192 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 16.78        | 33.474       | 0.489                 | 486                 | 0.527    | 0.038  | 25             | 2048          | 64              | 240 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 137     | 5               | 0                 | 3               | 2                  | 0                   | 1190        | 0         | 0             | 0                    | 43          |
| cold-create      | 120     | 4               | 0                 | 3               | 2                  | 0                   | 1113        | 0         | 0             | 0                    | 49          |
| cold-create      | 113     | 4               | 0                 | 2               | 2                  | 0                   | 1111        | 0         | 0             | 0                    | 34          |
| cold-create      | 115     | 4               | 0                 | 2               | 2                  | 0                   | 1195        | 0         | 0             | 0                    | 43          |
| cold-create      | 116     | 4               | 0                 | 2               | 2                  | 0                   | 1175        | 0         | 0             | 0                    | 47          |
| unchanged-update | 141     | 3               | 0                 | 2               | 1                  | 73                  | 1           | 0         | 0             | 0                    | 49          |
| unchanged-update | 124     | 4               | 0                 | 2               | 2                  | 89                  | 2           | 0         | 0             | 0                    | 34          |
| unchanged-update | 135     | 4               | 0                 | 3               | 2                  | 85                  | 2           | 0         | 0             | 0                    | 47          |
| unchanged-update | 121     | 3               | 0                 | 2               | 1                  | 82                  | 1           | 0         | 0             | 0                    | 41          |
| unchanged-update | 128     | 4               | 0                 | 2               | 2                  | 82                  | 2           | 0         | 0             | 0                    | 40          |
| changed-update   | 120     | 4               | 0                 | 2               | 2                  | 101                 | 105         | 0         | 0             | 0                    | 42          |
| changed-update   | 122     | 4               | 0                 | 2               | 2                  | 73                  | 100         | 0         | 0             | 0                    | 39          |
| changed-update   | 145     | 5               | 0                 | 3               | 2                  | 102                 | 103         | 0         | 0             | 0                    | 45          |
| changed-update   | 131     | 4               | 0                 | 2               | 2                  | 89                  | 97          | 0         | 0             | 0                    | 44          |
| changed-update   | 135     | 4               | 0                 | 2               | 2                  | 82                  | 107         | 0         | 0             | 0                    | 45          |
| pruned-update    | 118     | 3               | 0                 | 2               | 2                  | 83                  | 105         | 102       | 0             | 0                    | 42          |
| pruned-update    | 136     | 3               | 0                 | 2               | 1                  | 77                  | 95          | 103       | 0             | 0                    | 50          |
| pruned-update    | 125     | 3               | 0                 | 2               | 1                  | 75                  | 100         | 112       | 0             | 0                    | 35          |
| pruned-update    | 139     | 4               | 0                 | 3               | 2                  | 78                  | 102         | 113       | 0             | 0                    | 33          |
| pruned-update    | 150     | 4               | 0                 | 2               | 1                  | 67                  | 111         | 112       | 0             | 0                    | 42          |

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
| cold-create      | 1              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 5168       | 0            | 0               | 64          | 64             | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 2                   |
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
