# Shin Provider Benchmark Telemetry

Generated from Shin rows in `results.jsonl`. Raw benchmark evidence stays outside the repo.

## Summary

| Field               | Value                       |
| ------------------- | --------------------------- |
| Shin telemetry rows | 120                         |
| Config groups       | 6                           |
| Snapshot dates      | 2026-12-22                  |
| Regions             | eu-central-1                |
| Profiles            | large-few, mixed, tiny-many |

## large-few / 1024 MiB / max concurrency 32

### Runtime

| Phase            | State    | Request | Deployment work | Files | Bytes     | CDK deploy s | Local wall s | CloudWatch provider s | Summary duration ms | Billed s | Init s | Max memory MiB | Available MiB | Max concurrency | Row |
| ---------------- | -------- | ------- | --------------- | ----- | --------- | ------------ | ------------ | --------------------- | ------------------- | -------- | ------ | -------------- | ------------- | --------------- | --- |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 51.43        | 67.475       | 1.015                 | 1011                | 1.048    | 0.032  | 112            | 1024          | 32              | 5   |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 55.56        | 71.405       | 1.009                 | 1004                | 1.042    | 0.033  | 99             | 1024          | 32              | 53  |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 51.49        | 68.196       | 1.251                 | 1246                | 1.289    | 0.038  | 117            | 1024          | 32              | 101 |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 52.56        | 75.404       | 1.281                 | 1275                | 1.321    | 0.039  | 108            | 1024          | 32              | 149 |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 56.92        | 76.086       | 1.187                 | 1182                | 1.226    | 0.038  | 98             | 1024          | 32              | 197 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 19.23        | 38.42        | 0.179                 | 176                 | 0.217    | 0.038  | 19             | 1024          | 32              | 6   |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 18.35        | 36.046       | 0.187                 | 184                 | 0.228    | 0.04   | 19             | 1024          | 32              | 54  |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 19.18        | 37.728       | 0.188                 | 184                 | 0.226    | 0.038  | 21             | 1024          | 32              | 102 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 19.85        | 37.234       | 0.181                 | 178                 | 0.216    | 0.035  | 19             | 1024          | 32              | 150 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 19.18        | 41.66        | 0.188                 | 184                 | 0.226    | 0.038  | 20             | 1024          | 32              | 198 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 19.48        | 36.716       | 0.419                 | 415                 | 0.475    | 0.056  | 28             | 1024          | 32              | 7   |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 18.33        | 37.957       | 0.438                 | 436                 | 0.47     | 0.031  | 25             | 1024          | 32              | 55  |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 19.24        | 37.036       | 0.351                 | 348                 | 0.387    | 0.036  | 25             | 1024          | 32              | 103 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 19.99        | 37.683       | 0.381                 | 378                 | 0.422    | 0.04   | 28             | 1024          | 32              | 151 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 19.32        | 37.632       | 0.368                 | 365                 | 0.408    | 0.04   | 23             | 1024          | 32              | 199 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 19.31        | 36.272       | 0.397                 | 394                 | 0.439    | 0.041  | 25             | 1024          | 32              | 8   |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 18.45        | 32.867       | 0.469                 | 465                 | 0.516    | 0.046  | 25             | 1024          | 32              | 56  |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 19.43        | 36.595       | 0.393                 | 390                 | 0.424    | 0.031  | 28             | 1024          | 32              | 104 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 20.11        | 37.718       | 0.382                 | 378                 | 0.42     | 0.038  | 25             | 1024          | 32              | 152 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 19.52        | 37.687       | 0.43                  | 427                 | 0.466    | 0.036  | 26             | 1024          | 32              | 200 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 122     | 0               | 0                 | 0               | 0                  | 0                   | 843         | 0         | 0             | 0                    | 45          |
| cold-create      | 137     | 0               | 0                 | 0               | 0                  | 0                   | 821         | 0         | 0             | 0                    | 45          |
| cold-create      | 145     | 0               | 0                 | 0               | 0                  | 0                   | 1062        | 0         | 0             | 0                    | 38          |
| cold-create      | 136     | 0               | 0                 | 0               | 0                  | 0                   | 1089        | 0         | 0             | 0                    | 49          |
| cold-create      | 136     | 0               | 0                 | 0               | 0                  | 0                   | 1007        | 0         | 0             | 0                    | 38          |
| unchanged-update | 131     | 0               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 43          |
| unchanged-update | 143     | 0               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 39          |
| unchanged-update | 139     | 0               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 43          |
| unchanged-update | 135     | 0               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 41          |
| unchanged-update | 135     | 0               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 48          |
| changed-update   | 163     | 0               | 0                 | 0               | 0                  | 0                   | 197         | 0         | 0             | 0                    | 54          |
| changed-update   | 151     | 0               | 0                 | 0               | 0                  | 0                   | 243         | 0         | 0             | 0                    | 41          |
| changed-update   | 135     | 0               | 0                 | 0               | 0                  | 0                   | 166         | 0         | 0             | 0                    | 46          |
| changed-update   | 136     | 0               | 0                 | 0               | 0                  | 0                   | 207         | 0         | 0             | 0                    | 34          |
| changed-update   | 141     | 0               | 0                 | 0               | 0                  | 0                   | 176         | 0         | 0             | 0                    | 46          |
| pruned-update    | 141     | 0               | 0                 | 0               | 0                  | 0                   | 173         | 35        | 0             | 0                    | 42          |
| pruned-update    | 178     | 0               | 0                 | 0               | 0                  | 0                   | 205         | 32        | 0             | 0                    | 49          |
| pruned-update    | 134     | 0               | 0                 | 0               | 0                  | 0                   | 180         | 32        | 0             | 0                    | 42          |
| pruned-update    | 129     | 0               | 0                 | 0               | 0                  | 0                   | 169         | 32        | 0             | 0                    | 46          |
| pruned-update    | 150     | 0               | 0                 | 0               | 0                  | 0                   | 196         | 35        | 0             | 0                    | 45          |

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
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 96738300            | 536870912           | 0                             | 96738300                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 92118294            | 536870912           | 0                             | 92118294                   |
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 96738300            | 536870912           | 0                             | 96738300                   |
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
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 9            | 0               | 120         | 120            | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 18                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 9            | 0               | 114         | 114            | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 13                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 9            | 0               | 103         | 103            | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 17                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 9            | 0               | 106         | 106            | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 13                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 9            | 0               | 102         | 102            | 0              | 0             | 0                    | 0                    | 28            | 0            | 4                | 13                  |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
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
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 51.46        | 67.737       | 0.98                  | 975                 | 1.018    | 0.037  | 126            | 2048          | 64              | 13  |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 55.5         | 69.405       | 1.13                  | 1124                | 1.169    | 0.039  | 134            | 2048          | 64              | 61  |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 51.43        | 68.07        | 0.846                 | 841                 | 0.878    | 0.032  | 127            | 2048          | 64              | 109 |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 52.56        | 69.188       | 1.341                 | 1335                | 1.391    | 0.049  | 155            | 2048          | 64              | 157 |
| cold-create      | baseline | Create  | success         | 32    | 144167470 | 56.88        | 75.551       | 0.962                 | 957                 | 1.001    | 0.038  | 140            | 2048          | 64              | 205 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 19.14        | 36.26        | 0.147                 | 143                 | 0.187    | 0.039  | 20             | 2048          | 64              | 14  |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 18.32        | 33.119       | 0.161                 | 157                 | 0.203    | 0.042  | 20             | 2048          | 64              | 62  |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 19.26        | 37.321       | 0.164                 | 160                 | 0.203    | 0.039  | 20             | 2048          | 64              | 110 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 19.8         | 39.558       | 0.158                 | 154                 | 0.197    | 0.038  | 19             | 2048          | 64              | 158 |
| unchanged-update | baseline | Update  | success         | 32    | 144167470 | 19.22        | 37.632       | 0.139                 | 136                 | 0.178    | 0.039  | 20             | 2048          | 64              | 206 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 19.24        | 39.578       | 0.347                 | 344                 | 0.385    | 0.037  | 23             | 2048          | 64              | 15  |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 18.34        | 32.835       | 0.494                 | 490                 | 0.534    | 0.04   | 25             | 2048          | 64              | 63  |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 19.29        | 36.931       | 0.371                 | 367                 | 0.42     | 0.048  | 28             | 2048          | 64              | 111 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 19.96        | 37.726       | 0.325                 | 322                 | 0.364    | 0.039  | 24             | 2048          | 64              | 159 |
| changed-update   | changed  | Update  | success         | 32    | 144167470 | 19.42        | 40.583       | 0.307                 | 303                 | 0.345    | 0.038  | 25             | 2048          | 64              | 207 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 19.31        | 36.846       | 0.34                  | 336                 | 0.378    | 0.038  | 26             | 2048          | 64              | 16  |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 18.53        | 32.892       | 0.486                 | 483                 | 0.526    | 0.039  | 25             | 2048          | 64              | 64  |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 19.42        | 36.393       | 0.383                 | 379                 | 0.423    | 0.04   | 24             | 2048          | 64              | 112 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 20.14        | 37.49        | 0.355                 | 351                 | 0.395    | 0.04   | 24             | 2048          | 64              | 160 |
| pruned-update    | pruned   | Update  | success         | 28    | 125354239 | 19.42        | 37.582       | 0.393                 | 389                 | 0.433    | 0.039  | 25             | 2048          | 64              | 208 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 90      | 0               | 0                 | 0               | 0                  | 0                   | 840         | 0         | 0             | 0                    | 44          |
| cold-create      | 134     | 0               | 0                 | 0               | 0                  | 0                   | 949         | 0         | 0             | 0                    | 40          |
| cold-create      | 98      | 0               | 0                 | 0               | 0                  | 0                   | 688         | 0         | 0             | 0                    | 54          |
| cold-create      | 115     | 0               | 0                 | 0               | 0                  | 0                   | 1178        | 0         | 0             | 0                    | 42          |
| cold-create      | 92      | 0               | 0                 | 0               | 0                  | 0                   | 824         | 0         | 0             | 0                    | 40          |
| unchanged-update | 100     | 0               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 41          |
| unchanged-update | 112     | 0               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 43          |
| unchanged-update | 112     | 0               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 46          |
| unchanged-update | 108     | 0               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 45          |
| unchanged-update | 91      | 0               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 43          |
| changed-update   | 125     | 0               | 0                 | 0               | 0                  | 0                   | 178         | 0         | 0             | 0                    | 40          |
| changed-update   | 158     | 0               | 0                 | 0               | 0                  | 0                   | 282         | 0         | 0             | 0                    | 48          |
| changed-update   | 118     | 0               | 0                 | 0               | 0                  | 0                   | 194         | 0         | 0             | 0                    | 54          |
| changed-update   | 106     | 0               | 0                 | 0               | 0                  | 0                   | 167         | 0         | 0             | 0                    | 48          |
| changed-update   | 95      | 0               | 0                 | 0               | 0                  | 0                   | 159         | 0         | 0             | 0                    | 47          |
| pruned-update    | 103     | 0               | 0                 | 0               | 0                  | 0                   | 160         | 31        | 0             | 0                    | 41          |
| pruned-update    | 167     | 0               | 0                 | 0               | 0                  | 0                   | 241         | 38        | 0             | 0                    | 36          |
| pruned-update    | 108     | 0               | 0                 | 0               | 0                  | 0                   | 192         | 34        | 0             | 0                    | 44          |
| pruned-update    | 109     | 0               | 0                 | 0               | 0                  | 0                   | 162         | 37        | 0             | 0                    | 43          |
| pruned-update    | 99      | 0               | 0                 | 0               | 0                  | 0                   | 209         | 32        | 0             | 0                    | 48          |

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
| cold-create      | 96742169         | 144167470      | 0            | 96738300             | 96738300             | 96738300            | 1073741824          | 0                             | 96738300                   |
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
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 244         | 244            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 12                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 283         | 283            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 15                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 175         | 175            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 15                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 136         | 136            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 14                  |
| cold-create      | 17             | 17             | 18           | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 68         | 6            | 0               | 216         | 216            | 0              | 0             | 0                    | 0                    | 28            | 0            | 8                | 12                  |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 7           | 7              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 8           | 8              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| changed-update   | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 6           | 6              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 1                   |
| pruned-update    | 3              | 3              | 4            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 6          | 0            | 0               | 7           | 7              | 0              | 0             | 0                    | 0                    | 2             | 0            | 3                | 2                   |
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

## mixed / 1024 MiB / max concurrency 32

### Runtime

| Phase            | State    | Request | Deployment work | Files | Bytes    | CDK deploy s | Local wall s | CloudWatch provider s | Summary duration ms | Billed s | Init s | Max memory MiB | Available MiB | Max concurrency | Row |
| ---------------- | -------- | ------- | --------------- | ----- | -------- | ------------ | ------------ | --------------------- | ------------------- | -------- | ------ | -------------- | ------------- | --------------- | --- |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 51.53        | 67.523       | 0.906                 | 902                 | 0.938    | 0.031  | 69             | 1024          | 32              | 21  |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 50.33        | 63.979       | 0.868                 | 862                 | 0.907    | 0.039  | 68             | 1024          | 32              | 69  |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 56.96        | 73.253       | 0.879                 | 874                 | 0.918    | 0.038  | 75             | 1024          | 32              | 117 |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 58.05        | 75.184       | 0.984                 | 978                 | 1.027    | 0.043  | 76             | 1024          | 32              | 165 |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 51.59        | 68.681       | 0.783                 | 777                 | 0.815    | 0.032  | 71             | 1024          | 32              | 213 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 19.12        | 35.224       | 0.195                 | 192                 | 0.24     | 0.045  | 20             | 1024          | 32              | 22  |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 18.25        | 32.273       | 0.22                  | 216                 | 0.257    | 0.037  | 22             | 1024          | 32              | 70  |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 19.17        | 35.411       | 0.222                 | 218                 | 0.269    | 0.046  | 19             | 1024          | 32              | 118 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 19.83        | 36.781       | 0.192                 | 189                 | 0.225    | 0.032  | 20             | 1024          | 32              | 166 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 19.27        | 36.434       | 0.209                 | 206                 | 0.248    | 0.038  | 20             | 1024          | 32              | 214 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 19.3         | 35.554       | 0.503                 | 500                 | 0.536    | 0.032  | 23             | 1024          | 32              | 23  |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 18.39        | 32.28        | 0.336                 | 332                 | 0.377    | 0.04   | 23             | 1024          | 32              | 71  |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 19.6         | 36.19        | 0.332                 | 328                 | 0.372    | 0.04   | 21             | 1024          | 32              | 119 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 19.96        | 37.035       | 0.322                 | 317                 | 0.36     | 0.038  | 23             | 1024          | 32              | 167 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 19.31        | 36.516       | 0.358                 | 355                 | 0.407    | 0.048  | 21             | 1024          | 32              | 215 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 19.44        | 35.692       | 0.532                 | 528                 | 0.578    | 0.045  | 24             | 1024          | 32              | 24  |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 18.47        | 37.755       | 0.426                 | 423                 | 0.469    | 0.042  | 21             | 1024          | 32              | 72  |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 19.48        | 35.666       | 0.391                 | 386                 | 0.435    | 0.044  | 22             | 1024          | 32              | 120 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 20.15        | 37.209       | 0.444                 | 441                 | 0.492    | 0.047  | 21             | 1024          | 32              | 168 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 19.49        | 36.619       | 0.44                  | 436                 | 0.485    | 0.045  | 24             | 1024          | 32              | 216 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 205     | 0               | 0                 | 0               | 0                  | 0                   | 652         | 0         | 0             | 0                    | 44          |
| cold-create      | 151     | 0               | 0                 | 0               | 0                  | 0                   | 668         | 0         | 0             | 0                    | 42          |
| cold-create      | 156     | 0               | 0                 | 0               | 0                  | 0                   | 681         | 0         | 0             | 0                    | 36          |
| cold-create      | 168     | 0               | 0                 | 0               | 0                  | 0                   | 768         | 0         | 0             | 0                    | 41          |
| cold-create      | 126     | 0               | 0                 | 0               | 0                  | 0                   | 610         | 0         | 0             | 0                    | 40          |
| unchanged-update | 155     | 1               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 34          |
| unchanged-update | 150     | 0               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 64          |
| unchanged-update | 176     | 0               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 40          |
| unchanged-update | 138     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 49          |
| unchanged-update | 155     | 0               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 49          |
| changed-update   | 254     | 0               | 0                 | 0               | 0                  | 0                   | 195         | 0         | 0             | 0                    | 50          |
| changed-update   | 142     | 0               | 0                 | 0               | 0                  | 0                   | 146         | 0         | 0             | 0                    | 42          |
| changed-update   | 148     | 0               | 0                 | 0               | 0                  | 0                   | 133         | 0         | 0             | 0                    | 46          |
| changed-update   | 142     | 0               | 0                 | 0               | 0                  | 0                   | 131         | 0         | 0             | 0                    | 43          |
| changed-update   | 179     | 1               | 0                 | 0               | 0                  | 0                   | 135         | 0         | 0             | 0                    | 40          |
| pruned-update    | 227     | 0               | 0                 | 0               | 0                  | 0                   | 196         | 62        | 0             | 0                    | 41          |
| pruned-update    | 137     | 0               | 0                 | 0               | 0                  | 0                   | 126         | 116       | 0             | 0                    | 43          |
| pruned-update    | 159     | 0               | 0                 | 0               | 0                  | 0                   | 123         | 60        | 0             | 0                    | 41          |
| pruned-update    | 154     | 0               | 0                 | 0               | 0                  | 0                   | 139         | 100       | 0             | 0                    | 46          |
| pruned-update    | 166     | 0               | 0                 | 0               | 0                  | 0                   | 152         | 72        | 0             | 0                    | 44          |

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
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 99          | 99             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 63          | 63             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 98          | 98             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 82          | 82             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 92          | 92             | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 5                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 19          | 19             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 19          | 19             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 19          | 19             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 18          | 18             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 14          | 14             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 15          | 15             | 0              | 0             | 0                    | 0                    | 2             | 0            | 4                | 1                   |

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
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 56.85        | 71.943       | 0.617                 | 611                 | 0.656    | 0.039  | 74             | 2048          | 64              | 29  |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 50.13        | 63.129       | 0.787                 | 781                 | 0.836    | 0.048  | 75             | 2048          | 64              | 77  |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 51.51        | 66.488       | 0.543                 | 539                 | 0.576    | 0.032  | 73             | 2048          | 64              | 125 |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 52.6         | 68.263       | 0.657                 | 651                 | 0.696    | 0.039  | 68             | 2048          | 64              | 173 |
| cold-create      | baseline | Create  | success         | 442   | 52904649 | 51.46        | 67.696       | 0.617                 | 612                 | 0.652    | 0.034  | 71             | 2048          | 64              | 221 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 19.14        | 35.552       | 0.193                 | 189                 | 0.241    | 0.048  | 20             | 2048          | 64              | 30  |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 18.31        | 32.247       | 0.164                 | 161                 | 0.198    | 0.034  | 22             | 2048          | 64              | 78  |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 19.21        | 35.779       | 0.173                 | 170                 | 0.212    | 0.038  | 22             | 2048          | 64              | 126 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 20.86        | 38.292       | 0.17                  | 167                 | 0.204    | 0.034  | 20             | 2048          | 64              | 174 |
| unchanged-update | baseline | Update  | success         | 442   | 52904649 | 19.17        | 38.313       | 0.155                 | 151                 | 0.194    | 0.039  | 20             | 2048          | 64              | 222 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 19.16        | 35.42        | 0.298                 | 296                 | 0.329    | 0.03   | 23             | 2048          | 64              | 31  |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 18.34        | 37.546       | 0.35                  | 346                 | 0.393    | 0.043  | 23             | 2048          | 64              | 79  |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 19.32        | 35.807       | 0.297                 | 294                 | 0.332    | 0.034  | 22             | 2048          | 64              | 127 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 19.95        | 37.403       | 0.31                  | 306                 | 0.359    | 0.048  | 24             | 2048          | 64              | 175 |
| changed-update   | changed  | Update  | success         | 442   | 52904649 | 19.32        | 36.314       | 0.285                 | 281                 | 0.323    | 0.038  | 22             | 2048          | 64              | 223 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 19.33        | 35.527       | 0.335                 | 332                 | 0.367    | 0.032  | 25             | 2048          | 64              | 32  |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 18.48        | 32.275       | 0.341                 | 337                 | 0.382    | 0.04   | 23             | 2048          | 64              | 80  |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 19.35        | 35.796       | 0.383                 | 379                 | 0.434    | 0.05   | 23             | 2048          | 64              | 128 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 20.11        | 37.477       | 0.381                 | 377                 | 0.428    | 0.047  | 23             | 2048          | 64              | 176 |
| pruned-update    | pruned   | Update  | success         | 397   | 48185955 | 19.48        | 36.431       | 0.317                 | 314                 | 0.35     | 0.033  | 23             | 2048          | 64              | 224 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 113     | 0               | 0                 | 0               | 0                  | 0                   | 459         | 0         | 0             | 0                    | 39          |
| cold-create      | 139     | 1               | 0                 | 0               | 0                  | 0                   | 598         | 0         | 0             | 0                    | 43          |
| cold-create      | 101     | 0               | 0                 | 0               | 0                  | 0                   | 391         | 0         | 0             | 0                    | 46          |
| cold-create      | 111     | 0               | 0                 | 0               | 0                  | 0                   | 494         | 0         | 0             | 0                    | 45          |
| cold-create      | 107     | 0               | 0                 | 0               | 0                  | 0                   | 459         | 0         | 0             | 0                    | 44          |
| unchanged-update | 137     | 1               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 49          |
| unchanged-update | 116     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 43          |
| unchanged-update | 121     | 0               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 47          |
| unchanged-update | 123     | 0               | 0                 | 0               | 0                  | 0                   | 0           | 0         | 0             | 0                    | 42          |
| unchanged-update | 105     | 0               | 0                 | 0               | 0                  | 0                   | 1           | 0         | 0             | 0                    | 44          |
| changed-update   | 112     | 0               | 0                 | 0               | 0                  | 0                   | 140         | 0         | 0             | 0                    | 42          |
| changed-update   | 172     | 0               | 0                 | 0               | 0                  | 0                   | 135         | 0         | 0             | 0                    | 38          |
| changed-update   | 114     | 0               | 0                 | 0               | 0                  | 0                   | 130         | 0         | 0             | 0                    | 50          |
| changed-update   | 132     | 1               | 0                 | 0               | 0                  | 0                   | 127         | 0         | 0             | 0                    | 46          |
| changed-update   | 112     | 0               | 0                 | 0               | 0                  | 0                   | 129         | 0         | 0             | 0                    | 39          |
| pruned-update    | 108     | 0               | 0                 | 0               | 0                  | 0                   | 127         | 51        | 0             | 0                    | 44          |
| pruned-update    | 110     | 0               | 0                 | 0               | 0                  | 0                   | 143         | 52        | 0             | 0                    | 30          |
| pruned-update    | 128     | 0               | 0                 | 0               | 0                  | 0                   | 132         | 66        | 0             | 0                    | 52          |
| pruned-update    | 132     | 0               | 0                 | 0               | 0                  | 0                   | 135         | 64        | 0             | 0                    | 44          |
| pruned-update    | 95      | 0               | 0                 | 0               | 0                  | 0                   | 129         | 49        | 0             | 0                    | 39          |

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
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 187         | 187            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 119         | 119            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 196         | 196            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 186         | 186            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| cold-create      | 4              | 4              | 5            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 884        | 0            | 0               | 174         | 174            | 0              | 0             | 0                    | 0                    | 44            | 0            | 4                | 2                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| unchanged-update | 0              | 0              | 1            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 0          | 0            | 0               | 0           | 0              | 0              | 0             | 0                    | 0                    | 0             | 0            | 0                | 0                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 17          | 17             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 18          | 17             | 1              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 20          | 20             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 3            | 0               | 14          | 10             | 4              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| changed-update   | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 1            | 0               | 15          | 15             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 18          | 18             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 5            | 0               | 5           | 5              | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 1                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 23          | 22             | 1              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
| pruned-update    | 5              | 5              | 6            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 12         | 0            | 0               | 16          | 16             | 0              | 0             | 0                    | 0                    | 2             | 0            | 5                | 2                   |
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
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 56.98        | 72.119       | 2.385                 | 2380                | 2.424    | 0.039  | 29             | 1024          | 32              | 37  |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 55.57        | 68.464       | 2.34                  | 2335                | 2.383    | 0.042  | 26             | 1024          | 32              | 85  |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 56.85        | 71.697       | 2.472                 | 2467                | 2.513    | 0.041  | 29             | 1024          | 32              | 133 |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 58.03        | 73.661       | 2.32                  | 2314                | 2.364    | 0.044  | 26             | 1024          | 32              | 181 |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 56.96        | 72.94        | 2.39                  | 2384                | 2.44     | 0.049  | 26             | 1024          | 32              | 229 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 19.13        | 35.059       | 0.315                 | 312                 | 0.353    | 0.037  | 23             | 1024          | 32              | 38  |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 18.27        | 32.196       | 0.318                 | 315                 | 0.357    | 0.038  | 23             | 1024          | 32              | 86  |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 19.11        | 34.886       | 0.313                 | 310                 | 0.35     | 0.037  | 25             | 1024          | 32              | 134 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 19.85        | 36.484       | 0.299                 | 295                 | 0.338    | 0.039  | 25             | 1024          | 32              | 182 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 19.27        | 36.217       | 0.318                 | 314                 | 0.362    | 0.044  | 25             | 1024          | 32              | 230 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 19.13        | 35.117       | 0.384                 | 379                 | 0.423    | 0.039  | 23             | 1024          | 32              | 39  |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 18.41        | 32.559       | 0.477                 | 473                 | 0.514    | 0.037  | 23             | 1024          | 32              | 87  |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 19.28        | 35.392       | 0.4                   | 397                 | 0.44     | 0.039  | 23             | 1024          | 32              | 135 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 20.01        | 36.754       | 0.413                 | 410                 | 0.45     | 0.037  | 23             | 1024          | 32              | 183 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 19.33        | 35.923       | 0.406                 | 403                 | 0.447    | 0.041  | 23             | 1024          | 32              | 231 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 19.31        | 35.215       | 0.512                 | 509                 | 0.551    | 0.038  | 24             | 1024          | 32              | 40  |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 18.45        | 37.774       | 0.536                 | 532                 | 0.584    | 0.047  | 24             | 1024          | 32              | 88  |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 19.44        | 35.151       | 0.555                 | 551                 | 0.594    | 0.039  | 26             | 1024          | 32              | 136 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 20.11        | 37.839       | 0.513                 | 510                 | 0.552    | 0.038  | 24             | 1024          | 32              | 184 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 19.4         | 35.996       | 0.564                 | 560                 | 0.602    | 0.038  | 26             | 1024          | 32              | 232 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 161     | 2               | 0                 | 2               | 2                  | 0                   | 2176        | 0         | 0             | 0                    | 41          |
| cold-create      | 195     | 2               | 0                 | 2               | 2                  | 0                   | 2049        | 0         | 0             | 0                    | 89          |
| cold-create      | 152     | 2               | 0                 | 2               | 2                  | 0                   | 2271        | 0         | 0             | 0                    | 43          |
| cold-create      | 149     | 2               | 0                 | 2               | 2                  | 0                   | 2112        | 0         | 0             | 0                    | 51          |
| cold-create      | 179     | 3               | 0                 | 3               | 2                  | 0                   | 2162        | 0         | 0             | 0                    | 43          |
| unchanged-update | 177     | 2               | 0                 | 2               | 2                  | 89                  | 1           | 0         | 0             | 0                    | 43          |
| unchanged-update | 147     | 2               | 0                 | 3               | 2                  | 115                 | 1           | 0         | 0             | 0                    | 50          |
| unchanged-update | 168     | 2               | 0                 | 2               | 2                  | 90                  | 1           | 0         | 0             | 0                    | 48          |
| unchanged-update | 166     | 3               | 0                 | 2               | 2                  | 77                  | 1           | 0         | 0             | 0                    | 48          |
| unchanged-update | 176     | 2               | 0                 | 2               | 2                  | 76                  | 2           | 0         | 0             | 0                    | 58          |
| changed-update   | 160     | 2               | 0                 | 2               | 2                  | 72                  | 102         | 0         | 0             | 0                    | 42          |
| changed-update   | 206     | 2               | 0                 | 2               | 2                  | 89                  | 127         | 0         | 0             | 0                    | 48          |
| changed-update   | 168     | 2               | 0                 | 2               | 2                  | 81                  | 103         | 0         | 0             | 0                    | 42          |
| changed-update   | 177     | 2               | 0                 | 2               | 2                  | 80                  | 100         | 0         | 0             | 0                    | 50          |
| changed-update   | 157     | 2               | 0                 | 2               | 2                  | 101                 | 103         | 0         | 0             | 0                    | 40          |
| pruned-update    | 149     | 2               | 0                 | 2               | 2                  | 97                  | 96          | 115       | 0             | 0                    | 50          |
| pruned-update    | 173     | 3               | 0                 | 3               | 2                  | 80                  | 95          | 139       | 0             | 0                    | 44          |
| pruned-update    | 179     | 2               | 0                 | 2               | 1                  | 89                  | 107         | 126       | 0             | 0                    | 48          |
| pruned-update    | 159     | 2               | 0                 | 2               | 2                  | 69                  | 92          | 139       | 0             | 0                    | 48          |
| pruned-update    | 152     | 2               | 0                 | 2               | 2                  | 95                  | 110         | 153       | 0             | 0                    | 48          |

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
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 51.56        | 66.331       | 1.376                 | 1371                | 1.418    | 0.041  | 29             | 2048          | 64              | 45  |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 55.59        | 68.379       | 1.219                 | 1214                | 1.251    | 0.032  | 28             | 2048          | 64              | 93  |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 56.88        | 71.875       | 1.306                 | 1301                | 1.348    | 0.041  | 29             | 2048          | 64              | 141 |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 52.55        | 68.202       | 1.34                  | 1334                | 1.383    | 0.042  | 29             | 2048          | 64              | 189 |
| cold-create      | baseline | Create  | success         | 2584  | 8178618 | 51.45        | 66.904       | 1.367                 | 1361                | 1.416    | 0.048  | 31             | 2048          | 64              | 237 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 19.22        | 35.584       | 0.258                 | 255                 | 0.297    | 0.038  | 23             | 2048          | 64              | 46  |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 18.27        | 32.098       | 0.252                 | 248                 | 0.295    | 0.042  | 23             | 2048          | 64              | 94  |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 19.16        | 35.291       | 0.287                 | 284                 | 0.328    | 0.04   | 26             | 2048          | 64              | 142 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 19.85        | 36.467       | 0.281                 | 277                 | 0.321    | 0.04   | 23             | 2048          | 64              | 190 |
| unchanged-update | baseline | Update  | success         | 2584  | 8178618 | 19.17        | 35.607       | 0.28                  | 276                 | 0.328    | 0.047  | 23             | 2048          | 64              | 238 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 19.29        | 35.334       | 0.403                 | 399                 | 0.452    | 0.049  | 24             | 2048          | 64              | 47  |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 18.37        | 32.082       | 0.348                 | 344                 | 0.387    | 0.038  | 25             | 2048          | 64              | 95  |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 19.29        | 35.702       | 0.393                 | 389                 | 0.443    | 0.049  | 24             | 2048          | 64              | 143 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 20.01        | 36.839       | 0.385                 | 381                 | 0.432    | 0.047  | 24             | 2048          | 64              | 191 |
| changed-update   | changed  | Update  | success         | 2584  | 8178618 | 19.46        | 36.31        | 0.365                 | 362                 | 0.397    | 0.032  | 23             | 2048          | 64              | 239 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 19.42        | 35.463       | 0.447                 | 444                 | 0.486    | 0.039  | 25             | 2048          | 64              | 48  |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 18.47        | 32.115       | 0.563                 | 560                 | 0.594    | 0.031  | 25             | 2048          | 64              | 96  |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 19.57        | 35.511       | 0.543                 | 538                 | 0.589    | 0.046  | 25             | 2048          | 64              | 144 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 20.15        | 36.965       | 0.497                 | 494                 | 0.536    | 0.039  | 27             | 2048          | 64              | 192 |
| pruned-update    | pruned   | Update  | success         | 2325  | 7332858 | 19.38        | 36.426       | 0.486                 | 483                 | 0.519    | 0.033  | 27             | 2048          | 64              | 240 |

### Provider Phase Timing

| Phase            | Plan ms | Plan catalog ms | Plan directory ms | Plan entries ms | Plan validation ms | Destination list ms | Transfer ms | Delete ms | CloudFront ms | Old prefix delete ms | Callback ms |
| ---------------- | ------- | --------------- | ----------------- | --------------- | ------------------ | ------------------- | ----------- | --------- | ------------- | -------------------- | ----------- |
| cold-create      | 119     | 3               | 0                 | 2               | 2                  | 0                   | 1207        | 0         | 0             | 0                    | 44          |
| cold-create      | 101     | 2               | 0                 | 2               | 1                  | 0                   | 1072        | 0         | 0             | 0                    | 39          |
| cold-create      | 134     | 3               | 0                 | 2               | 2                  | 0                   | 1136        | 0         | 0             | 0                    | 29          |
| cold-create      | 109     | 3               | 0                 | 2               | 2                  | 0                   | 1174        | 0         | 0             | 0                    | 50          |
| cold-create      | 143     | 3               | 0                 | 3               | 2                  | 0                   | 1183        | 0         | 0             | 0                    | 33          |
| unchanged-update | 127     | 3               | 0                 | 2               | 2                  | 82                  | 2           | 0         | 0             | 0                    | 43          |
| unchanged-update | 124     | 3               | 0                 | 2               | 2                  | 78                  | 2           | 0         | 0             | 0                    | 43          |
| unchanged-update | 155     | 3               | 0                 | 3               | 2                  | 78                  | 2           | 0         | 0             | 0                    | 47          |
| unchanged-update | 129     | 3               | 0                 | 2               | 2                  | 93                  | 1           | 0         | 0             | 0                    | 51          |
| unchanged-update | 147     | 3               | 0                 | 3               | 2                  | 76                  | 2           | 0         | 0             | 0                    | 48          |
| changed-update   | 167     | 3               | 0                 | 3               | 2                  | 83                  | 101         | 0         | 0             | 0                    | 45          |
| changed-update   | 129     | 3               | 0                 | 2               | 2                  | 74                  | 111         | 0         | 0             | 0                    | 29          |
| changed-update   | 162     | 3               | 0                 | 3               | 2                  | 78                  | 104         | 0         | 0             | 0                    | 44          |
| changed-update   | 144     | 3               | 0                 | 3               | 2                  | 99                  | 97          | 0         | 0             | 0                    | 38          |
| changed-update   | 113     | 2               | 0                 | 2               | 1                  | 96                  | 102         | 0         | 0             | 0                    | 49          |
| pruned-update    | 116     | 2               | 0                 | 2               | 1                  | 69                  | 103         | 113       | 0             | 0                    | 40          |
| pruned-update    | 186     | 2               | 0                 | 1               | 1                  | 86                  | 121         | 114       | 0             | 0                    | 50          |
| pruned-update    | 148     | 3               | 0                 | 3               | 2                  | 89                  | 103         | 143       | 0             | 0                    | 51          |
| pruned-update    | 139     | 2               | 0                 | 2               | 1                  | 82                  | 103         | 126       | 0             | 0                    | 41          |
| pruned-update    | 139     | 2               | 0                 | 1               | 1                  | 81                  | 102         | 118       | 0             | 0                    | 41          |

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
| cold-create      | 1              | 1              | 2            | 0           | 0             | 0                    | 0                    | 0                  | 0               | 0                | 0          | 5168       | 0            | 0               | 64          | 64             | 0              | 0             | 0                    | 0                    | 0             | 0            | 1                | 1                   |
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
