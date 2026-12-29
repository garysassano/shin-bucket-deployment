---
name: shin-verification
description: |
  Run, sanitize, document, and commit the latest ShinBucketDeployment correctness verification snapshot.

  Use this skill when:
  1. Running local correctness gates for this repository
  2. Running AWS end-to-end verification scenarios where the provider Lambda runs in AWS
  3. Updating docs/verification.md
  4. Reviewing whether verification evidence is safe to commit
---

# Shin Verification Workflow

This skill is for correctness evidence only. Benchmarks and AWS CDK `BucketDeployment` comparisons are tracked separately in `docs/benchmark.md` and `benchmarks/results.jsonl`.

## Source Of Truth

- `docs/verification.md` is the latest human verification snapshot.
- Verification does not keep append-only committed history.
- Deployable correctness apps live in `scenarios/apps/**` and are run through `pnpm verify`.
- Raw AWS logs, CloudWatch extracts, and scratch outputs must stay outside git.

## Sanitization Rules

Never commit:

- AWS account IDs
- ARNs
- bucket names
- CloudFront distribution IDs
- stack-specific physical IDs
- request IDs
- object keys from private/user data
- ETags
- raw CDK deploy logs
- raw CloudWatch log exports
- profile names

Treat a maintainer-supplied AWS profile name as a local-only command input. In committed docs, PR text, evidence summaries, and final reports, refer to it only as the configured test profile.

Committed verification docs may include:

- region
- commit SHA and subject
- scenario names
- sanitized pass/fail or known-limitation status
- sanitized aggregate counters when they are relevant to correctness
- cleanup status
- notes without resource identifiers

## Verification Categories

Verification covers correctness of `ShinBucketDeployment`, not benchmark efficiency and not comparison with upstream AWS CDK `BucketDeployment`.

Use these categories:

- `local`: unit tests, static checks, build/typecheck/lint, and local synthesis.
- `aws`: deployed AWS end-to-end checks where the custom resource Lambda runs in AWS.

Benchmark rows and AWS `BucketDeployment` comparison rows belong in `benchmarks/results.jsonl`, not in verification docs.

## Local Verification

Run local unit/static gates first:

```bash
pnpm rust:fmt:check
pnpm rust:check
pnpm rust:test
pnpm build
pnpm typecheck
pnpm lint
pnpm test
```

Local synthesis should cover every default verification scenario:

```bash
pnpm verify list
pnpm verify synth
```

Do not include benchmark configs in correctness verification unless the task is explicitly about benchmark harness health.

## AWS End-To-End Verification

The construct requires `assets/bootstrap-<arch>/bootstrap.zip` unless `providerLambda.localBuild` explicitly selects compilation (`src/provider.ts`). A missing archive fails synthesis with an actionable error; it never triggers an implicit compile. Explicit local builds default to deployment-scoped handlers and reject `ProviderSharing.STACK`.

`pnpm verify deploy` does not rebuild archives. Run `pnpm build:bootstrap` after changes to provider sources or the build recipe and before deploying; it stages both arm64 and x86_64 archives. The runner checks each selected staged archive against `build-provenance.json` before starting deployment: provider-input, resolved toolchain, environment, archive, and binary digests must match. Missing provenance or drift fails with an architecture-specific reason and rebuild instruction. Unrelated documentation changes do not invalidate the provider-input identity.

The deploy-time freshness check does not run for `synth` or `destroy`. Synthesis still needs the selected archive unless local compilation is explicit. A scenario that compiles the provider locally or deploys no Shin provider declares `providerArchitectures: []`; other scenarios declare the architectures they deploy, defaulting to arm64 when omitted. Direct CDK deployments outside this runner do not gain its freshness check.

`SHIN_ALLOW_STALE_BOOTSTRAP=1` explicitly bypasses the runner's freshness check for a deliberately stale deployment. Record that choice when describing the run; it does not prove the current provider was exercised. Automated benchmark artifact preparation and its stronger provenance assertions are described in the `shin-benchmark` skill.

AWS end-to-end verification is opt-in because it creates billable AWS resources and requests. Never run it automatically for every push or pull request. Run local gates first, then choose the smallest AWS scope that can validate the changed boundary.

Do not run AWS verification for documentation, formatting, workflow syntax, local validation, synthesis-only API changes, or refactors whose deployed template/provider behavior is proven unchanged. Record why no AWS run was needed when documenting meaningful verification work.

The manual Deploy smoke workflow defaults to `simple`. Select `core` only when the approved scope covers `simple`, `marker-replacement`, `multipart-archive` and `replacement-safety`. It shares a single arm64 build, runs the groups concurrently and attempts each destroy separately. Check cleanup independently as usual.

Use a targeted group when a change affects a narrow AWS boundary. Examples include:

- S3 object or lifecycle behavior: the directly affected create/update/delete chain
- destination identity, lifecycle, or ownership: `replacement-safety`
- CloudFront invalidation: `cloudfront-sync` or `cloudfront-async`
- destination-encryption validation or IAM: local synthesis and policy tests
- scenario assertions or IAM: the scenarios whose verifier or grants changed

Run the full suite only when a change crosses several scenario groups, changes shared provider or scenario-runner behavior, changes the common assertion/cleanup infrastructure, or is an intentionally selected release candidate that needs a fresh combined snapshot. A release does not require a full rerun when no relevant deployed boundary changed after the latest successful evidence.

AWS verification is run deliberately by a maintainer through the shared scenario runner. There is no hosted full-matrix workflow. Do not add automatic push, pull-request, merge, or schedule execution. Reintroduce hosted execution only after an explicit maintainer decision accounts for cost, least-privilege deployment permissions, definitive cleanup permissions, and recovery from partial runs.

AWS end-to-end verification must verify S3, KMS, CloudFormation, and CloudFront state where applicable. Group aliases expand to their ordered phases. An explicit phase name runs only that phase. `pnpm verify list` prints both phase names and group aliases.

```bash
# One ordered group.
pnpm verify deploy replacement-safety
pnpm verify destroy replacement-safety

# Several independent groups; phases inside each group remain serial.
pnpm verify deploy --groups simple,filters,replacement-safety --concurrency 3
pnpm verify destroy --groups simple,filters,replacement-safety --concurrency 3

# Rare full suite: use only at the decision points described above.
pnpm verify deploy --concurrency 4
pnpm verify destroy --concurrency 4
```

Use the same group selector for deploy and destroy; destroy selects each group's terminal phase. If a deploy is interrupted or fails, run the cleanup commands printed by the runner. The runner preserves ordered update chains such as `*-initial` before `*-updated`, while running independent groups concurrently. Scenario phases use these suffixes rather than release-like `v1`/`v2` or `alpha`/`beta` labels. Use `--concurrency 1` for serial debugging. Benchmark concurrency follows the separately recorded benchmark configuration: the current canonical workflow runs five repetition jobs in parallel and orders each stack's phases serially. Do not compare contended benchmark wall times with sequential runs.

The default suite includes:

- simple create/update/destroy
- root-prefix deployment without `destinationKeyPrefix`
- include/exclude filters
- marker replacement
- stale-object cleanup during deployment
- stale-object retention with `onDeploy.deleteStaleObjects=false`
- default object retention across update/delete
- `extract=false`
- explicit previous-object deletion on destination change and current-object deletion on Delete
- duplicate source overwrite order
- larger archive ranged-read path
- synthesis-time rejection of unsupported destination encryption modes
- CloudFront sync/async invalidation with explicit and default invalidation paths

Lifecycle scenarios and assertions must use the public phase names `onDeploy`, `onChange`, and `onDelete`. Use `deleteStaleObjects`, `onChange.deletePreviousObjects`, `onChange.previousBucket`, `onChange.invalidatePreviousDistribution`, and `onDelete.deleteCurrentObjects` for the actions and cross-bucket target. Do not describe the public behavior as `prune` or `retainOnDelete`.

### Destination-Move Revalidation Boundary

Keep the destination-move protocol tests and scenario synthesis in the normal local and CI gates. Rerun the targeted `replacement-safety-initial` / `replacement-safety-updated` AWS chain when a change can affect any of these boundaries:

- CloudFormation request handling, callback responses, or physical resource IDs
- destination lifecycle mapping, update ordering, or previous/current cleanup
- namespace-overlap classification or destination ownership protection
- current/previous destination or CloudFront IAM and dependencies
- handler identity, service-token changes, or custom-resource replacement
- the destination-move scenarios, verifier, or scenario runner

Changes outside those boundaries do not require this targeted matrix merely because they share a release. Before a release, require a current successful destination-move AWS run only if one of the boundaries changed after the latest recorded successful run. Record the sanitized result and confirmed cleanup in `docs/verification.md`.

Always destroy every started AWS verification stack and independently verify its scoped resources are absent before finalizing `docs/verification.md`. Cleanup probes must be resource-scoped and definitive: exact not-found responses prove absence; authorization, network, and ambiguous service errors fail cleanup. Do not require account-wide bucket listing merely to prove a captured bucket is absent. Cleanup failure is a failed verification run, not a warning. Partial cleanup records are recovery material; they cannot be published as a completed pass. Omit unavailable optional values in evidence summaries rather than writing `null`, and never infer a missing result. Raw AWS logs and resource identifiers stay in scratch only.

## Verification Human Page

Update `docs/verification.md` for humans after meaningful validation changes.

The human page should include:

- current coverage table
- latest verification run summary
- known limitations
- cleanup status
- raw-evidence exclusion note

## Final Checks

Before committing verification updates:

```bash
git diff --check
pnpm verify synth
```

Run broader `pnpm typecheck`, `pnpm lint`, and `pnpm test` if source, scripts, or validation-sensitive scenarios changed.

Only commit sanitized docs, source, tests, and scenarios. Never commit scratch raw output.
