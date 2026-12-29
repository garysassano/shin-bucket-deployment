# Benchmarks

This folder contains committed benchmark support assets, sanitized current result rows, and report/render tooling. Raw benchmark evidence stays outside the repo.

Every row predating the current provider summary schema — with the reports, telemetry, and chart snapshots generated from it — moved to [`../archive/`](../archive/README.md) and is not current evidence.

`configs/concurrency-128-memory-sweep.json` is an exploratory Shin-only sweep at a fixed `maxConcurrency` of 128. It runs sequentially (`concurrency: 1`) on purpose: running several 128-transfer configurations at once puts roughly 384 uploads in flight across the account and has been observed to starve request bodies (see the note in [`../docs/benchmark.md`](../docs/benchmark.md)).

Deployable benchmark CDK apps live in `benchmarks/apps/**`. Curated benchmark matrices live in `benchmarks/configs/**`, shared JSON Schemas live in `benchmarks/schemas/**`, and benchmark configs are run through `pnpm benchmark:run-assets -- --config <path>`.

Every Shin benchmark sets `failureDiagnostics: FailureDiagnostics.DETAILED`; upstream AWS CDK samples record the corresponding evidence field as not applicable. Benchmark measurements therefore exercise the conservative, fully observable Shin mode, including detailed failed-attempt bookkeeping. Normal production deployments use `FailureDiagnostics.STANDARD`; counters, phase timings, and aggregate high-water marks remain always on, while retained per-attempt state and bounded failure strings require `DETAILED`. Diagnostics cannot be disabled for a run.

`configs/canonical.json` is the canonical approval-gated matrix: five repetitions of `mixed`, `tiny-many`, and `large-few` at 1024 MiB / 32 and 2048 MiB / 64, comparing Shin with upstream AWS CDK `BucketDeployment`. The five repetitions run as independent parallel workflow jobs (`repetitionParallelism: 5`). Within each repetition up to three independent stacks deploy concurrently (`concurrency: 3`), while phases within a configuration stay ordered because each mutates the same stack. Provider duration and peak memory come from the CloudWatch `REPORT` record and stay comparable across concurrent configurations; `localWallSeconds` and `cdkDeploySeconds` describe a contended parallel run and must not be compared with sequential evidence. The workflow builds the measured provider once from the clean evidence-source commit in a detached worktree, equivalent to `node scripts/build-bootstrap.mjs --benchmark arm64`, and gives that exact artifact to every repetition. The generated provenance binds the ignored archive to that commit, its complete source-tree identity, clean build state, build environment, and Cargo, Rust, cargo-lambda, and Zig versions. Each runner records a unique run/sample identity, exact source and deployed-provider identity, phase-local memory scope, and cleanup state. Upstream samples omit `parallel` because that setting does not apply to AWS CDK `BucketDeployment`; absent fields are never written as `null`. Shin implementation provenance lives in `runs.jsonl` under `provider.implementationCommit`, with samples linked by `runId` and `implementation`.

Run IDs are opaque UUIDs. Each repetition scratch directory contains a manifest binding that UUID to the source commit and bootstrap, package/CDK identities, normalized benchmark configuration, phases, destination, exact five-repetition sample matrix, and that shard's evidence-ledger digests. A rerun rejects identity drift or an evidence ledger change not recorded by the runner. The aggregator validates every relocated shard against those digests and writes a new manifest for the complete deterministic ledger. Report, telemetry, and snapshot publication also requires `--scratch-root <external-run-directory>` and rejects a ledger that no longer matches that manifest. The wall-clock limit is checked before every stack and between phases; an in-flight external command cannot be stopped at an exact timestamp, but after it returns the runner enters cleanup instead of starting another phase. `SIGINT` and `SIGTERM` terminate the active command process group and then attempt the same stack cleanup.

`--preserve-on-failure true` is an opt-in execution control and does not change benchmark configuration identity. Before deployment the runner arms a scratch-only `preserved-stack.json` intent manifest. A caught deployment failure marks it `preserved-after-failure` and leaves the tagged stack and provider log group intact for inspection; retained resources can incur AWS cost. A subsequent resume fails closed while that stack exists. Remove the stack manually, then rerun: after verified absence the runner removes the manifest and may continue. When preservation is enabled, a preexisting owned stack is never deleted automatically, even if no manifest is present, because it may contain failure evidence. A successful run still destroys and verifies the stack before removing the intent manifest. Abrupt process termination can leave the intent state armed; the same fail-closed resume check applies.

`configs/transfer-scheduler-2048-32.json` is the serialized 2048 MiB / max-concurrency-32 decision matrix for the bounded scheduler: `tiny-many` and `large-few`, Shin and upstream, and the four ordered lifecycle phases. Repeat it with unique scratch roots and output files when collecting a multi-sample decision run; raw per-repetition evidence remains outside git.

`configs/marker-replacement-2048-32.json` is the comparable marker-path matrix. Its `marker-heavy` profile deploys one 16 MiB marker-bearing object plus four small ordinary files through Shin and upstream across create, unchanged, and changed phases. The fixture pads against fixed resolved parameter defaults so synthesized token placeholder lengths cannot change the deployed payload.

`configs/multipart-large-2048-64.json` exercises the provider's `>= 32 MiB` parallel 8 MiB multipart upload path without altering the canonical matrix (`large-few` caps at 12 MiB per file). Its `multipart-large` profile deploys two incompressible binaries between 34 MiB and 40 MiB plus four small web root files across `cold-create`, `unchanged-update`, and `changed-update`, covering multipart creation, cataloged multipart skips, and conditional multipart overwrites. Run it through `aws-benchmark.yml` with `config: benchmarks/configs/multipart-large-2048-64.json`.

`configs/uncataloged-2048-64.json` and `configs/copy-archives-2048-64.json` close the two source-shape evidence gaps that no other committed config covers. The `uncataloged` profile generates exactly the `mixed` file shape but binds each directory through `Source.asset(root, { embeddedCatalog: false })`, so the comparison pass runs without trusted catalog skips and the read+hash cost on same-size entries becomes measurable against the canonical `mixed` rows. The `copy-archives` profile deploys four directory sources with `extract:false`, so each source archive becomes one copied destination object; it is the only coverage of the CopyObject path and its destination `HeadObject` identity probe. Its `changed-update` phase renames every destination key, because a changed asset produces a new archive object key, so that phase also exercises copy plus stale deletion. It configures no `pruned-update` phase: with `extract:false` a pruned tree only changes archive contents and never removes a destination object on its own.

`uncataloged` is also the profile that exposes the comparison-pass spool. Without a trusted catalog, an existing marker-free entry whose destination size matches is decompressed once to compute MD5, and on a mismatch its bytes are needed again for the upload. The provider spools that decoded output when the entry fits the per-entry threshold — a 16 MiB deployment-wide budget divided by `transfer.maxConcurrency`, so 256 KiB at this config's concurrency of 64 — and uploads from the spool instead of decompressing a second time. Entries above the threshold still pay both passes, which is the uncataloged fallback cost worth watching on `changed-update`. Read it alongside `source.blockRefetches` and `source.replayClaimsAfterRelease`: a spooled entry does not pin its source blocks for replay, so those counters should not rise as the spool hit rate goes up.

`configs/large-few-source-window-diagnostic-1024-32.json` is a one-repetition, Shin-only failure diagnostic. It runs `large-few` cold-create sequentially at 1024 MiB and `maxConcurrency=32`, first with the adaptive local source window and then with an explicit 128 MiB window (`sourceWindowBytes: 134217728`). `sourceWindowBytes` is a first-class configuration, sample-identity, deployed-environment, result-metadata, aggregation, and report dimension; `null` means adaptive. Run this comparison with `--preserve-on-failure true` only after local gates pass and the maintainer reconfirms the cost-incurring region/profile inputs. Stop after any preserved failure and inspect/capture it before manual cleanup or another sample. Do not interpret this diagnostic as performance acceptance without comparable before/after Shin and upstream evidence.

The runner varies the provider's `DeploymentNonce` property on the deployment custom resource for every phase. CloudFormation only re-invokes a custom resource when some property changes, so this is what guarantees that `unchanged-update` measures an actual provider invocation even when the deterministic asset and all functional deployment properties are unchanged; the nonce does not change the asset, destination, or provider algorithm. The provider declares the field and then ignores it, so the request stays strict about every other property — an undeclared token is rejected on both Create and Delete.

Every completed AWS benchmark run used to evaluate a change belongs in the sanitized ledger, including diagnostic sweeps; raw output remains in external scratch. Runs with partial cleanup are recovery evidence and cannot be published as completed acceptance evidence. Repeated decision runs belong in the ledger too. Their `decisionRunId` and `comparisonVariant` live on the run records in `runs.jsonl`; `repetition` stays on the samples in `results.jsonl`. Together they preserve every sample instead of replacing an earlier repetition. Canonical runs use the general `runId`, `sampleId`, and `repetition` identity instead. Renderers do not filter decision rows: once the ledger holds more than one run, every report, telemetry, and snapshot command needs an explicit `--run-id`.

Before a report, telemetry table, or README snapshot is published, every required field and the exact matrix from the selected configuration are validated; missing, duplicate, dirty, incomplete, or unplanned cells fail publication. Pass `--config <matching-config.json>` when the run used a different matrix from today's canonical configuration. `--preview true` reads validated records without a publication manifest and permits incomplete matrices for inspection; it does not establish acceptance. Tables report `n`, median, Q1, Q3, and IQR.

Before dispatching an AWS benchmark, inspect the complete matrix and obtain maintainer approval for the per-repetition wall-clock cap. The canonical Actions workflow prepares one exact provider artifact, launches repetitions 1–5 concurrently, and gives each repetition its own scratch directory, stacks, ledger, and manifest. Every completed repetition writes sanitized sample rows directly to its `results.jsonl` and its run record to `runs.jsonl`; evidence is not deferred until the whole matrix finishes.

Each `benchmark:run-assets` invocation executes exactly one repetition shard. The aggregation step downloads the five uniquely named artifacts without overlaying them, verifies identical source/config/provenance identities and ledger digests, requires repetitions 1–5 exactly once with cleanup complete, and then writes the deterministic publishable ledger. Asking a runner invocation to execute several repetitions or asking the aggregator to publish fewer than five is rejected.

## Reports

The manual workflow returns one `benchmark-complete-*` artifact with the validated ledger, original manifest, summary, full comparison, telemetry and any applicable charts for 14 days. It has no repository write permission. Supply the measured commit, decision label and approved cap. The workflow generates the UUID and UTC date once unless you supply them.

Use the numeric Actions run ID from the run URL or the directory containing the extracted manifest. Import the baseline and any targeted runs as evidence only. Add `--refresh` on the selected paired canonical run to update both documentation blocks, the six CI charts, the three root README charts and their manifest.

```bash
pnpm benchmark:import <before-run-id>
pnpm benchmark:import <targeted-run-id> --config benchmarks/configs/multipart-large-2048-64.json
pnpm benchmark:import <after-run-id> --refresh
```

Review the measured commit, configuration, cleanup and deltas. Record the decision in `docs/benchmark.md` and submit the changes together for review. Import never commits, pushes or runs AWS. Resuming an unfinished run still requires its original destination.

To inspect the full reports after the artifact expires, use the UUID in the generated section below and the matching config. Preview reads the committed rows and cannot replace manifest verification for publication.

```bash
pnpm benchmark:comparison-report -- --run-id <uuid> --config benchmarks/configs/canonical.json --preview true --output-file /tmp/comparison.md
pnpm benchmark:telemetry-table -- --run-id <uuid> --config benchmarks/configs/canonical.json --preview true --output-file /tmp/telemetry.md
```

<!-- benchmark-ci:start -->
## Latest Canonical CI Benchmark

GitHub Actions last published a complete five-repetition canonical run dated 2026-12-29 (run `536213a4-268e-4414-ae0d-f7443155e357`).

- [Comparison and telemetry reports](#reports)
- [Sanitized structured results](results.jsonl)
- [Run provenance records](runs.jsonl)

### large-few / 1024 MiB / max concurrency 32

![Latest large-few CI benchmark](snapshots/ci-large-few-1024mib-32.svg)

### large-few / 2048 MiB / max concurrency 64

![Latest large-few CI benchmark](snapshots/ci-large-few-2048mib-64.svg)

### mixed / 1024 MiB / max concurrency 32

![Latest mixed CI benchmark](snapshots/ci-mixed-1024mib-32.svg)

### mixed / 2048 MiB / max concurrency 64

![Latest mixed CI benchmark](snapshots/ci-mixed-2048mib-64.svg)

### tiny-many / 1024 MiB / max concurrency 32

![Latest tiny-many CI benchmark](snapshots/ci-tiny-many-1024mib-32.svg)

### tiny-many / 2048 MiB / max concurrency 64

![Latest tiny-many CI benchmark](snapshots/ci-tiny-many-2048mib-64.svg)

<!-- benchmark-ci:end -->

## Shin Provider Telemetry

Structured JSONL sources: [`results.jsonl`](results.jsonl) sample rows and [`runs.jsonl`](runs.jsonl) run provenance. Select a run explicitly when generating reports. The [historical ledgers](../archive/README.md#benchmark-ledgers-through-november-2026) retain earlier comparisons. The three older Shin run records and 136 samples remain archived because their provider summaries predate the required `DeleteObjects` retry and throttle fields; those values cannot be reconstructed without inventing evidence. Provider summaries follow the current diagnostics contract, including the invocation-global source release anomaly counter alongside deployment/callback, scheduler, source, deletion, replay, marker, `PutObject`, and `CopyObject` diagnostics. The exact fields and interpretation are documented in [`docs/architecture.md`](../docs/architecture.md#diagnostics).

For failed deploys, the runner waits until the phase's Lambda `REPORT` event is visible and then writes three independent CloudWatch captures under the external scratch sample directory: an unfiltered phase-scoped raw event export, `shin_put_object_attempt_failure` events, and `shin_deployment_summary` events when present. The immediate failure event is emitted before provider retry/backoff or transfer cleanup and does not depend on the final summary. Abruptly terminated invocations may have no summary; that absence must not discard an immediate attempt event. Raw CloudWatch exports, resource descriptions, log metadata, preservation manifests, and any identifiers remain outside git. A preserved stack/log group also permits later recapture when log ingestion is delayed.
