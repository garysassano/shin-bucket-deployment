# Breaking Changes

This file holds authored release notes for `ShinBucketDeployment` changes that break adopters' deployed state or in-repo contracts. Run `pnpm release:prepare X.Y.Z` to promote the nonempty `## Unreleased` section and update `package.json` together. The release workflow requires a nonempty section matching the release tag before publication and places that section first under “Upgrade notes” in the GitHub release body, followed by GitHub-generated pull request notes and the full changelog link. Reruns regenerate and replace the complete body; historical authored sections are not included.

## Unreleased

## 0.19.0

### GitHub release downloads

The npm tarball is now the only GitHub release asset. Scripts that downloaded the separate `.sha256` file should use the release asset’s `digest` field or verify the tarball with `gh attestation verify <file> --repo garysassano/shin-bucket-deployment`. This change has no effect on deployed resources.

## 0.18.0

### Provider build toolchain, dependencies, and multipart recovery updated

Provider archives now build with Rust 1.101.0 and Zig 0.17.1 and include updated dependencies, sovereign partition S3/callback host matching (EUSC, ISO-E, ISO-F), full XML reference decoding in S3 and CloudFront responses, jittered CloudFront invalidation retry backoff, and multipart write retry and cancellation recovery. Their bytes and toolchain provenance change. On upgrade, stack-shared handlers and custom resources advance through the existing ownership-safe replacement path. Deployment-scoped handlers update their code in place. The custom-resource wire contract is unchanged.

Multipart creation and completion now use the configured destination retry limit independently of each part. The summary includes these requests in `putObject.wireAttempts` and counts a cataloged multipart skip once. Cleanup of incomplete uploads is best effort. A lifecycle rule can remove remaining parts if S3 never returns an upload ID or the invocation runs out of time.

### Cataloged sources package directory output from CDK asset bundling

`Source.asset` now packages directory output from CDK asset `bundling` into an authenticated cataloged archive instead of falling back to an uncataloged CDK asset. Single-file archive outputs and skipped bundling continue to work through standard CDK assets.

Affected: apps passing `bundling` with directory output to Shin's `Source.asset`. Their source asset hash changes once and CDK uploads the newly cataloged archive again; unchanged destination objects are still skipped.

### Object asset hash salts are hashed by content

Cataloged sources reduced an object in the `@aws-cdk/core:assetHashSalt` context to `[object Object]`, so different object salts gave the same asset hash. The salt's content is now hashed instead.

Affected: apps whose salt is an object, array, number or `true`. Their cataloged asset hashes change once, and CDK uploads each source archive again. String salts keep their current hashes.

## 0.17.0

### Provider build toolchain updated

Provider archives now build with Rust 1.100.1. Their bytes and toolchain provenance change. On upgrade, stack-shared handlers and custom resources advance through the existing ownership-safe replacement path; deployment-scoped handlers update their code in place. The custom-resource wire contract is unchanged.

### Small cleanups delete objects individually

Stale-object, previous-namespace and on-delete cleanup now sends one `DeleteObject` request per key for up to 1,000 keys, instead of `DeleteObjects` batches. It needs no new permissions, and S3 does not charge for DELETE requests.

Affected: tools that count or filter S3 server access log entries or CloudTrail data events see one `DeleteObject` event per key where they saw a few `DeleteObjects` events.

## 0.16.0

### Provider signs its own S3 and CloudFront requests

The provider no longer uses the AWS SDK for Rust. It signs S3 and CloudFront requests with SigV4 and sends them over `hyper` and `rustls`, and the prebuilt archives are compiled for the CPU baselines of Lambda's hosts: Neoverse-N1 for arm64 and x86-64-v2 for x86_64. The compressed arm64 archive shrinks from 5.0 MiB to 2.8 MiB, and the x86_64 archive from 6.1 MiB to 3.1 MiB. Provider archive bytes change, so stack-shared handlers and custom resources advance through the existing ownership-safe replacement path, while deployment-scoped handlers update code in place. The custom-resource wire contract is unchanged.

Cataloged sources are now written by a single-pass ZIP writer, so their asset hashes change once and CDK uploads each source archive again. Destination objects whose content is unchanged are still skipped.

### Large files upload in parts

Files of 32 MiB or more, in sources without deploy-time values, now upload as S3 multipart uploads of 8 MiB parts, up to 8 parts at a time. A failed upload is aborted, so the generated destination policy now grants `s3:AbortMultipartUpload` on the destination keys. These objects get a multipart `ETag` (`<md5-of-part-md5s>-<part count>`) instead of the file's MD5. They also carry `x-amz-meta-shin-content-md5` user metadata, which later deployments of cataloged sources compare to skip unchanged files.

Affected: every deployment's role policy gains `s3:AbortMultipartUpload`. Only destinations with files of 32 MiB or more see the multipart `ETag` and the extra metadata; tools that compare an object's `ETag` with its file's MD5 no longer match for those objects.

### Keys with XML-incompatible control characters can be deleted

`DeleteObjects` cannot carry keys that contain characters XML 1.0 forbids, such as U+0001. The provider now deletes such keys one at a time with `DeleteObject`, so stale-object, previous-namespace and on-delete cleanup no longer fails on them. Other keys are still deleted in batches, now spread across 16 concurrent requests.

### Uploads fail when S3 reports an `ETag` that is not the uploaded MD5

After each successful `PutObject`, the provider now compares the response `ETag` with the MD5 of the bytes it sent and fails the deployment when they differ. Under the supported SSE-S3 destination encryption they always match, so a mismatch means the stored bytes differ from what was sent, or the bucket applied another encryption mode. The error names the encryption S3 reported.

Affected: only destinations whose default encryption was changed outside the construct to SSE-KMS or DSSE-KMS, which synthesis already rejects. Those deployments previously succeeded while re-uploading every object on every run, because no skip decision could ever match; they now fail on the first upload. Restore SSE-S3 on the bucket.

### Deploy-time values are encoded per marker and require `aws-cdk-lib` 2.276.0

`aws-cdk-lib` 2.276.0 ([aws/aws-cdk#39542](https://github.com/aws/aws-cdk/pull/39542)) changed what `Source.data`, `Source.jsonData` and `Source.yamlData` bind. Values now arrive unquoted, with a per-marker `markerEncodings` map, and `jsonData` escapes by default. Shin's previous provider rejected that shape, and its JSON escaping assumed the old pre-quoted values, so the peer dependency is now `aws-cdk-lib` `^2.276.0`. That release writes cloud-assembly schema 55, so apps also need AWS CDK CLI 2.1148.0 or later.

The custom-resource wire contract changes:

- `SourceMarkers` is now one list per source of `{ Marker, Value, Encoding }` entries. `Encoding` is the effective upstream `MarkerEncoding` (`LITERAL`, `UNQUOTED_JSON_VALUE`, `JSON_VALUE` or `YAML_STRING`), resolved at synthesis, so the template states how each value is escaped.
- `SourceMarkersConfig` is removed.
- `Value` may be a list or map, for list tokens.
- A deployment whose sources carry no marker sends no `SourceMarkers`.

The wire-schema digest changes with it, so every handler identity changes. Stack-shared and deployment-scoped handlers and their custom resources are replaced through the ownership-safe handoff described under [Handler identities include the wire-schema digest](#handler-identities-include-the-wire-schema-digest). Each generation decodes only its own properties, and destination objects are preserved.

Deployed content changes for some sources:

- **JSON escaping.** Every `Source.jsonData` string value is now escaped as the contents of a JSON string. Previously, `jsonData` without `{ escape: true }` inserted values unescaped. With it, the provider still left a value unescaped when it parsed as JSON (such as `{"a":1}`) or was wrapped in double quotes. Both could produce invalid JSON. Values that need no escaping deploy byte-for-byte as before.
- **YAML quoting.** `Source.yamlData` string values that are simple identifiers (a letter followed by letters, digits, `.`, `_` or `-`, and not a word YAML reads as a boolean or null) now deploy unquoted, and other strings deploy double-quoted. Previously every value was double-quoted. The parsed YAML is unchanged, but the object bytes differ, so those objects upload once on the next deployment.
- **List tokens.** A list token in `jsonData` or `yamlData` deploys as a JSON array, such as `["80", "443"]`. Upstream no longer adds its `CdkJsonStringify` helper resource for these lists.
- **Non-ASCII text.** JSON and YAML output keeps it as UTF-8 rather than ASCII escapes, unlike upstream's handler.

Construct API changes:

- `Source.jsonData` no longer takes `jsonProcessingOptions`. Values are always escaped. Code that passed `{ escape: true }` drops the argument, and code that needs the unescaped legacy output can pass upstream `Source.jsonData(..., { escape: false })` from `aws-cdk-lib/aws-s3-deployment`.
- `Source.data` takes upstream `SourceDataOptions` (`jsonEscape`) instead of `MarkersConfig`. Upstream `Source.data` never applied `markerEncodings` passed there.
- `Source.yamlData` rejects a deploy-time value used as a mapping key with `ShinBucketDeploymentYamlTokenKey`. Upstream substitutes such keys without escaping, so a value could change the document's structure.
- A marker whose encoding Shin does not implement, such as one a later `aws-cdk-lib` adds, fails synthesis instead of deployment.
- A `Source.data` source without deploy-time values no longer counts as a marker source, so it is allowed with `sourceProcessing.extract: false`.

Affected: every deployment, through the handler replacement. Deployed objects change only for sources with deploy-time values in `Source.jsonData`, `Source.yamlData` or `Source.data` with `jsonEscape`, as listed above.

## 0.15.0

### Provider TLS and signing dependencies patched

The provider lockfile now resolves `rustls` 0.23.46, `rustls-webpki` 0.103.16, `webpki-root-certs` 1.0.11, `aws-sigv4` 1.6.4 with `crypto-bigint` 0.7.10, `ctutils` 0.4.6 and `tokio` 1.54.1, fixing RUSTSEC-2026-0346 through 0349, 0382, 0383, 0385, 0386 and 0387, and replaces the yanked `yoke-derive` 0.8.3. No runtime `Cargo.toml` range changed. Provider archive bytes change, so stack-shared handlers and custom resources advance through the existing ownership-safe replacement path, while deployment-scoped handlers update code in place. The custom-resource wire contract is unchanged.

### Provider runtime dependencies refreshed

The provider lockfile now resolves `aws-sdk-s3` 1.149.0, `aws-sdk-cloudfront` 1.133.0, `async-compression` 0.4.48, `reqwest` 0.13.5 and `flate2` 1.1.10 with `miniz_oxide` 0.9.1, plus their compatible transitive updates. No `Cargo.toml` range changed. Provider archive bytes change, so stack-shared handlers and custom resources advance through the existing ownership-safe replacement path, while deployment-scoped handlers update code in place. The custom-resource wire contract is unchanged.

### Handler identities include the wire-schema digest

The handler and custom resource for `ProviderSharing.DEPLOYMENT`, including `localBuild`, are replaced once on upgrade because their IDs now include the package's wire-schema digest. The new generation takes destination ownership before the old generation is deleted, preserving current objects even when `onDelete.deleteCurrentObjects` is enabled. Later releases keep these identities stable unless the wire contract changes; a schema change then uses separate old and new handlers instead of sending old properties to new code in an in-place Update. Local builds must implement the wire contract emitted by the installed package. Stack-shared prebuilt handler identities also include the digest, so every handler identity changes whenever the wire contract does, independently of the provider archive.

### Replaced handlers leave their Lambda log groups

When a handler is replaced, including the one-time replacements above, CloudFormation deletes the old function but not its Lambda-managed `/aws/lambda/<function>` log group, which never expires. The 2026-09-25 wire-schema verification confirmed this for every replaced and deleted handler. Remove old groups after upgrading if they are unwanted. To bound retention for future generations, pass a caller-owned `providerLambda.logGroup` with a retention period.

### Shared handler identity no longer includes the package version

Stack-shared prebuilt handlers are now identified by architecture, provider archive SHA-256, wire-schema digest, and Lambda settings; the package version was removed. Provider archives are now reproducible, so a later release that changes only TypeScript keeps the existing handler, role, custom resource, and generated security group instead of replacing them. Upgrading to the release that introduces this still changes every stack-shared handler logical ID once, and CloudFormation replaces those resources through the existing ownership-safe handoff. Deployment-scoped handlers are unaffected. The `ShinBucketDeploymentPackageVersionUnresolved` warning and the `ShinBucketDeploymentPackageManifest` error are removed because synthesis no longer reads the package manifest.

### Provider archives are reproducible

`pnpm build:bootstrap` now pins the `bootstrap` entry timestamp in each provider ZIP to 1980-01-01. The compiled executable was already byte-identical across clean builds, but the archive embedded the build time, so every rebuild produced a new archive digest and a new stack-shared handler identity. The next release's archive digests change once for this reason; stack-shared handlers and custom resources advance through the existing replacement path, and deployment-scoped handlers update code in place. The executable and the custom-resource wire contract are unchanged.

### Default CloudFront invalidation paths encode spaces and non-ASCII characters

Default invalidation paths now URL-encode spaces and non-ASCII destination-prefix characters. For example, `summer photos/café` produces `/summer%20photos/caf%C3%A9/*`. This fixes invalidations that previously used raw characters outside CloudFront's documented path format, for both current and previous destinations. Explicit paths remain caller-owned and unchanged. The provider archive bytes change, so stack-shared prebuilt handlers advance through the existing replacement path; the custom-resource wire contract is unchanged.

### Source buckets must be in the provider Region

`Source.bucket` archives in another AWS Region are unsupported because the Rust S3 client does not follow bucket-region redirects. Source metadata failures now include the same-Region requirement. Move a cross-Region archive to a bucket in the deployment Region before using it as a source. This changes error text and provider archive bytes, but adds no new source lookup or transfer calls; stack-shared prebuilt handlers advance through the existing replacement path.

### Destination Object Lock default retention is rejected

Destination buckets with Object Lock default retention now fail synthesis. S3 requires a checksum header for retained uploads, which the provider does not send. Remove the bucket's default retention to use it as a destination; Object Lock enabled without default retention remains accepted. Existing stacks with default retention previously reached a failing upload and now fail before deployment. Handler and custom-resource identities are unchanged.

### Provider request lifecycle is typed internally

The provider now uses enums for Create, Update, Delete, and deployment summary status. The CloudFormation wire payload and `shin_deployment_summary` JSON are unchanged. Rebuilt provider archives advance stack-shared handler identities through the existing safe replacement path.

### Provider build toolchain updated

Provider archives now build with Rust 1.98.1 and cargo-lambda 1.9.2. Their bytes and toolchain provenance change. On upgrade, stack-shared handlers and custom resources advance through the existing ownership-safe replacement path; deployment-scoped handlers update their code in place. The custom-resource wire contract is unchanged.

### Provider build tool now comes from its pinned release binary

CI now installs the published `cargo-lambda 1.9.1` executable instead of compiling it from source. This changes the recorded build-toolchain digest. The next package release will rebuild both provider archives with this tool; if their digests change, stack-shared handlers and custom resources advance through the existing safe replacement path, while deployment-scoped handlers update code in place. The custom-resource wire contract and destination behavior are unchanged.

### ZIP root directory entries no longer abort deployments

ZIP sources with directory entries such as `./`, `/`, or `.//` now skip those entries and deploy their files. These archives previously failed planning with `archive entry resolved to an empty key`. Path traversal entries remain rejected, and a file whose path normalizes to an empty key still fails. The fix changes no construct or custom-resource identity beyond the provider archive change when it is released.

### Provider logs no longer contain ANSI color escapes

The provider now emits plain-text tracing lines in CloudWatch Logs. This changes log formatting only; deployment behavior and resource identities are unchanged apart from the provider archive when this change is released. Log queries that match literal ANSI escape bytes should be updated.

### Cataloged source staging directories are removed after each bind

`Source.asset(directory)` now removes its temporary materialization tree after CDK stages the asset, including when construction fails. This prevents repeated synthesis from leaving copied source trees under the system temporary directory. Asset hashes, staged ZIP paths, synthesized templates, and deployed resource identities are unchanged.

## 0.14.1

### Update the packaged provider to rustls 0.23.45

The provider now uses `rustls 0.23.45`, which fixes [RUSTSEC-2026-0285](https://rustsec.org/advisories/RUSTSEC-2026-0285.html). The custom-resource wire contract and deployment behavior are unchanged.

Upgrading from `0.14.0` changes the package version and both provider archive digests. For packaged deployments using the default or explicit `ProviderSharing.STACK`, the handler identity advances and CloudFormation creates a new function, generated role, and custom resource (and a new generated security group when applicable). The destination ownership handoff preserves the live namespace, including when `onDelete.deleteCurrentObjects` is enabled. Deployments using `ProviderSharing.DEPLOYMENT` retain their handler and custom-resource identities and update the provider code in place. Caller-supplied roles, security groups, and log groups remain caller-owned.

## 0.14.0

### All stack-shared prebuilt handlers advance to the new provider identity

Affected: every deployment using the packaged provider with omitted sharing or explicit `ProviderSharing.STACK`, on arm64 and x86_64, with or without a VPC. The package version and provider archive SHA-256 both participate in the shared handler identity, so upgrading to this release changes the handler logical ID even when consumer settings are unchanged. CloudFormation creates new generated execution roles and custom resources, and new generated security groups where applicable. The new custom-resource generation has a distinct destination owner and physical resource ID.

The destination ownership tag advances before the old generation is deleted. The old handler detects the overlapping owner and retains the live namespace, including when `onDelete.deleteCurrentObjects` is enabled; the new deployment still applies its normal source comparison and writes. Prebuilt deployments using `ProviderSharing.DEPLOYMENT` keep their handler and custom-resource identities and update provider code in place. Caller-supplied roles, security groups, and log groups remain caller-owned. The local-build change below describes its separate isolation consequences. The reviewed runtime dependency refresh also changes the provider archive on both architectures; it uses this same replacement path and introduces no separate local-build manifest identity.

### Shared VPC handlers use the effective subnet selection

Stack-shared provider handlers now identify subnet placement by the selected subnet IDs resolved to CloudFormation expressions, preserving the order passed to Lambda. Filters with identical executable source but different captured values or prototype methods can no longer place the second deployment in the first deployment's subnets. Equivalent effective selections share a handler, whether specified through VPC defaults, CDK filters, or explicit subnet objects. Each deployment's selectors run once; Lambda receives the same selected subnet objects and retains CDK's public-subnet validation and connectivity dependencies. When a later equivalent selection contributes connectivity dependencies missing from an imported subnet view, the reused handler also gains those dependencies; unselected subnet dependencies are not added.

Affected: every existing deployment with `providerLambda.vpc` using the default or explicit `ProviderSharing.STACK`, including omitted `vpcSubnets`, explicit lists, filters, and imported VPCs or unresolved subnet IDs. On upgrade, the handler identity changes, generated execution roles and security groups are recreated, and CloudFormation replaces the custom resource because its service token and logical ID change. The destination ownership tag moves to the new generation before the old generation is deleted; the old handler retains the live namespace when it sees the overlapping owner, including when `onDelete.deleteCurrentObjects` is enabled. Caller-supplied roles, security groups, and log groups remain caller-owned. Deployments that previously collided now use their own requested subnet placement; equivalent configurations can consolidate onto one shared handler.

The subnet-selection change itself preserves identities for non-VPC deployments and for `ProviderSharing.DEPLOYMENT`, including explicit local builds. Prebuilt stack-shared deployments still receive the release-wide identity change described above. Deployment-scoped VPC handlers receive the evaluated subnet placement in place. Changing the effective subnet order still selects a different shared handler because the emitted Lambda configuration preserves that order. Supplying `vpcSubnets` without `vpc` continues to fail, now before handler reuse with `ShinBucketDeploymentProviderVpcRequired`.

### Local provider compilation is explicit and deployment-scoped

`providerLambda.localBuild` now defaults to `ProviderSharing.DEPLOYMENT`. Explicit `ProviderSharing.STACK` with `localBuild` fails before resource creation with `ShinBucketDeploymentLocalProviderBuildSharing`; omit `sharing` or select `DEPLOYMENT`. Separate local source trees and captured bundling-hook values can no longer silently reuse the first deployment's compiled provider.

Affected: deployments that used `localBuild` with omitted sharing previously used stack-shared handlers. On upgrade they receive distinct deployment-scoped handlers, generated execution roles, and custom-resource identities. CloudFormation replaces those custom resources because their service tokens change. The destination ownership tag moves to the new generation before the old generation is deleted; the previous handler sees the overlapping owner and retains the live namespace even with `onDelete.deleteCurrentObjects` enabled. Caller-supplied roles and log groups remain caller-owned and may still be shared. Local builds already using `ProviderSharing.DEPLOYMENT` keep their handler and custom-resource identities, and later local source edits or checkout moves update code in place.

A missing prebuilt archive now fails synthesis with `ShinBucketDeploymentPrebuiltProviderArchiveMissing` instead of implicitly compiling Rust. This affects source checkouts without the requested `assets/bootstrap-<arch>/bootstrap.zip` and incomplete package installations. Run `pnpm build:bootstrap` in the checkout, or explicitly configure `providerLambda.localBuild` and the optional `cargo-lambda-cdk` dependency. Ordinary prebuilt installations retain their sharing policy and need no Rust toolchain; their release-wide identity change is described above.

### Repeated sources now take precedence at their last position

Deployments that repeat a source with another source in between now honor the documented last-source-wins order. For example, `[A, B, A]` previously emitted `[A, B]` and deployed B's contents for overlapping keys; it now emits `[B, A]` and deploys A's contents. This also applies to incremental `addSource()` calls and distinct marker-free sources with equivalent bound configurations, including their authenticated catalogs. Repeated marker-bearing objects reuse their original binding and move to the last position; distinct marker bindings remain separate.

Affected: existing deployments with non-adjacent repeated sources. Their next deployment updates the source sequence in place and can overwrite overlapping destination objects with the last source's contents. This change itself preserves the provider, custom-resource, and destination ownership identities. Each source object is still bound only once, and adjacent repeats of the same object remain idempotent.

### Destination tag overrides must preserve ownership

Synthesis now validates the destination bucket's rendered `Tags` array after CDK aspects and escape-hatch overrides. A complete `Tags` replacement must preserve every Shin deployment's ownership tag with the literal value `"true"`, use unique keys, and stay within S3's 50-tag quota. Overrides that removed, renamed, or disabled an ownership tag previously passed synthesis and now fail with `ShinBucketDeploymentDestinationOwnershipTagRequired`; malformed arrays, duplicate keys, and quota violations also fail before deployment.

Affected: applications overriding the entire destination tag set or removing Shin ownership tags through CDK tagging aspects. Preserve the tags added by every deployment sharing the bucket. Valid templates, handler identities, lifecycle behavior, and provider execution are unchanged; this validation does not coordinate arbitrary external writers.

### Destination listings preserve exact object keys

Destination planning and cleanup now request URL-encoded S3 listings and decode each key exactly once before filtering, comparison, pagination, or deletion. This fixes listing failures for XML-incompatible key text and preserves distinct literal-percent, slash, plus, space, carriage-return, and line-feed keys. For example, a literal `a%2Fb.txt` key remains distinct from `a/b.txt`; excluded keys cannot redirect deletion to another spelling.

Affected: deployments whose destination contains keys that an unencoded XML listing could not represent. Malformed percent escapes or invalid UTF-8 in an encoded listing now fail the page before its keys reach predicates or deletion. Work from earlier valid pages may already have completed; this does not make deployment transactional. The change does not alter the destination identity formula or lifecycle controls, and it does not add a deletion fallback for XML-incompatible control characters. The release-wide provider replacement described above still applies.

## 0.13.0

### Stack-shared handlers advance to the 0.13.0 provider identity

The package version is part of the provider source identity so different installed Shin versions cannot silently share a handler that implements a different request contract. Upgrading to `0.13.0` therefore changes the handler logical ID for every deployment using the default `ProviderSharing.STACK`, and CloudFormation replaces the custom resource because its service token changes.

The replacement preserves deployed objects: the new generation moves the destination ownership tag before the previous generation is deleted, and the previous handler detects the overlapping owner and retains the live namespace even when `onDelete.deleteCurrentObjects` is enabled. Deployments using `ProviderSharing.DEPLOYMENT` keep their stable deployment-scoped handler and custom-resource identities; the package version bump alone changes neither their handler logical ID nor service token.

### Default cataloged directory asset identities change once

Cataloged local directories now derive a collision-resistant custom asset identity while Shin reads each file to generate `.shin/catalog.v1.json`. The identity binds normalized paths, byte lengths, per-file SHA-256 digests, exact catalog bytes, and identity-affecting options, removing the separate CDK source-fingerprint pass without relying on the catalog's MD5 values for collision resistance.

Affected: `Source.asset(directory)` with the default `embeddedCatalog:true` behavior and no caller-supplied `assetHash`. On the first synthesis and deployment after upgrading, an unchanged directory receives a new source asset hash and S3 asset key, so CDK publishes that ZIP once under the new key. The deployment custom resource keeps the same logical ID, destination owner, bucket, and prefix, so its destination-derived physical resource ID is unchanged and CloudFormation sends an in-place Update. Destination objects remain in the same namespace and ownership domain; the provider's normal comparison decides whether any object content needs uploading.

Unaffected: an explicit custom `assetHash`, `embeddedCatalog:false`, local ZIP files, `Source.bucket`, and other upstream `ISource` implementations.

Cataloged directories now reject caller-supplied `AssetHashType.SOURCE` and `AssetHashType.OUTPUT`. Omit `assetHashType` to use Shin's generated identity, provide `assetHash` with an omitted type or `AssetHashType.CUSTOM` to retain a caller-controlled identity, or pass `embeddedCatalog:false` to use another CDK hash mode. A caller-controlled hash must still change whenever its content changes.

### Handler-identity key ordering no longer depends on the runtime's ICU collation

Object keys in the shared-handler identity hash are now ordered by UTF-16 code unit instead of by `localeCompare`. The previous form made a value that decides custom-resource identity depend on the Node build's ICU collation, so the same configuration could hash differently on different runtimes.

Affected: only deployments whose `providerLambda.localBuild.bundling.environment` (or another caller-supplied key map reaching the hash) mixes upper- and lower-case initial letters in a way the two orderings disagree on — ICU sorts case-insensitively at the primary level, so it places `cargoHome` before `RUSTFLAGS` where code-unit order places `RUSTFLAGS` first. Conventional all-caps environment variable names are unaffected, as are all-lowercase key sets and every fixed key set the construct itself contributes.

For an affected deployment the handler identity changes once on upgrade, which replaces the custom resource under the default `ProviderSharing.STACK`. That replacement is the same safe path described for the 0.12.0 memory default below: each generation carries a distinct destination owner, the ownership tag moves before the previous generation is deleted, and deployed objects are neither deleted nor recreated. There is no action to take and no way to opt out; the ordering is now fixed by construction rather than by the host's ICU data.

## 0.12.0

### The provider Lambda default memory and transfer concurrency change

`providerLambda.memorySize` now defaults to **2048 MiB** (was 1024) and `transfer.maxConcurrency` now defaults to **64** (was 32). The pairing measured 31–44% faster cold-create than 1024/32 on every canonical benchmark profile, at peak memory well under either allocation. (The 31–39% figure used while 0.12.0 was prepared came from the since-superseded `3a1fe594` run; the range above is re-derived from the committed ledger run `62f8ad5d`. The defaults decision is unchanged.)

Affected: any stack that did not set `providerLambda.memorySize` explicitly. On the next update after upgrading, what happens depends on handler sharing. With the default `ProviderSharing.STACK`, provider memory participates in the shared-handler identity hash, so the resolved default change moves the handler to a new logical ID and CloudFormation **replaces** the custom resource — a changed service token cannot be updated in place. The replacement is safe by design: each handler generation carries a distinct destination owner, the ownership tag moves before the previous generation is deleted, and the previous handler sees the replacement as an overlapping owner and retains the live namespace, so deployed objects are neither deleted nor recreated even when `onDelete.deleteCurrentObjects` is enabled (see [architecture.md](architecture.md#handler-flow)). Deployments using `ProviderSharing.DEPLOYMENT` keep the fixed handler ID and instead receive an in-place `MemorySize` update with no custom-resource replacement. The `transfer.maxConcurrency` default change is request-scoped: it updates custom-resource properties in place and replaces nothing. Same-stack deployments that relied on the old default resolve to the same new handler together. (This entry originally described the change as an in-place function update with no custom-resource replacement; that holds only for `ProviderSharing.DEPLOYMENT`. The original v0.12.0 GitHub release body omitted this consequence; it now includes the upgrade notes alongside the generated pull request list.)

Cost note: Lambda bills memory × duration, so the faster default is not automatically the cheaper one. To keep the previous behaviour, set `providerLambda.memorySize: 1024` and `transfer.maxConcurrency: 32` explicitly.

### `SourceMarkersConfig` entries are now strict

Each `SourceMarkersConfig` entry is now decoded with the same strictness as every other provider input: a key the provider does not declare fails the request instead of being silently ignored. The only declared key is `jsonEscape` (the public `markersConfig.jsonEscape` property); anything else — a misspelled key, a key from an older or newer version, a typo'd container name — is now a hard failure.

Previously, an unknown key in a markers config entry was dropped and the deployment proceeded, so a stack carrying one deployed successfully and there was no signal that the key was not doing anything. After this change the request fails on Create, Update, and Delete alike. The Delete case is the one that strands a stack: CloudFormation sends a Delete carrying the same `ResourceProperties` when the resource is removed from a template, the strict decoder rejects it, and the stack is left in `DELETE_FAILED` with the custom resource as the sole blocking resource.

Affected: any stack whose `markersConfig` (or equivalent hand-authored `SourceMarkersConfig`) carries a key other than `jsonEscape`. No deployment work has happened by the time the failure occurs — the rejection happens while decoding the request, before any destination listing, deletion, or object transfer — so destination objects are untouched throughout, exactly as with the wire-rename rejection above.

Recovery: remove the unknown key from the configuration and redeploy. For a stack already stuck by an attempted upgrade, the recovery sequences are the same as for the custom-resource wire rename — [`UPDATE_ROLLBACK_FAILED`](#recovering-a-stack-stuck-in-update_rollback_failed) is recovered by skipping the custom resource during `continue-update-rollback`, and [`DELETE_FAILED`](#recovering-a-stack-stuck-in-delete_failed) by deleting the stack with the custom resource retained. Both sequences were verified on real stuck stacks and are safe because the custom resource owns no physical infrastructure.

There is no compatibility path, and none will be added: permissive decoding of marker configs would contradict the strictness of every sibling provider input, and the pre-`1.0` policy makes this a clean break.

### The destination ownership-tag suffix doubles from 32 to 64 bits

The ownership tag suffix derived from the custom resource's tree address is now 16 hex characters instead of 8, raising the birthday bound (the collision point at p≈0.5) from ~77,000 to ~5.06 billion deployments per prefix (1.1774 · sqrt(2^bits); at 2^32 ≈ 4.30 billion deployments the collision probability is ~39%, not 50%). Every deployment therefore receives a new ownership identity on upgrade: the previous 32-bit ownership tag key (`aws-cdk:cr-owned:<prefix>:<8 hex>`) is replaced by the new 64-bit key on the destination bucket, and objects previously attributed to the old identity are no longer attributed to the deployment's current owner.

To keep the complete tag key within the S3 128-character tag-key limit, the accepted `destination.keyPrefix` length drops from 102 to 94 characters. S3 counts tag-key characters in UTF-16 code units (astral-plane characters consume two positions), which is exactly what JavaScript string length measures, so the validation matches the service limit. A stack using a prefix longer than 94 characters now fails synthesis with `ShinBucketDeploymentDestinationKeyPrefixTooLong`; shorten the prefix or split the deployment.

Affected: every stack, on the update that follows the upgrade (the tag change is a template change, not a resource replacement — deployed objects are untouched). Stacks with a `destination.keyPrefix` over 94 characters must shorten the prefix before upgrading.

### Custom-resource wire property names now mirror the public API paths

The custom-resource property names the construct sends to the provider were renamed to mirror the public API property paths: each camelCase path segment becomes one PascalCase key, nested as a dotted object (`destinationLifecycle.onChange.deletePreviousObjects` travels as `DestinationLifecycle.OnChange.DeletePreviousObjects`), and the leaf property name is PascalCased under its container (`cloudfrontInvalidation.paths` becomes `CloudfrontInvalidation.Paths`; `distributionId` keeps its qualifier because it is part of the leaf name). Values without a public property — bound `Source*` data, the transport envelope (`ServiceToken`/`ServiceTimeout`), and internal identities (`DestinationOwnerId`, `OutputObjectKeys`, `DestinationBucketArn`) — keep their flat wire names. This is a clean pre-`1.0` break: the provider's strict decoder (`deny_unknown_fields`) rejects any payload carrying the old names, and no alias or fallback reader exists. The complete old-to-new mapping, for an operator diffing a template:

| Old wire key                             | New wire key                                                                                                                                                       |
| ---------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `DestinationBucketName`                  | `Destination.BucketName`                                                                                                                                           |
| `DestinationBucketKeyPrefix`             | `Destination.KeyPrefix`                                                                                                                                            |
| `DeletePreviousObjectsOnChange`          | `DestinationLifecycle.OnChange.DeletePreviousObjects`; the old object's nested `DestinationBucketName` moves to `DestinationLifecycle.OnChange.PreviousBucketName` |
| `InvalidatePreviousDistributionOnChange` | `DestinationLifecycle.OnChange.InvalidatePreviousDistribution`                                                                                                     |
| `WaitForDistributionInvalidation`        | `CloudfrontInvalidation.WaitForCompletion`                                                                                                                         |
| `DeleteCurrentObjectsOnDelete`           | `DestinationLifecycle.OnDelete.DeleteCurrentObjects`                                                                                                               |
| `DeleteStaleObjectsOnDeployment`         | `DestinationLifecycle.OnDeploy.DeleteStaleObjects`                                                                                                                 |
| `Extract`                                | `SourceProcessing.Extract`                                                                                                                                         |
| `MaxUncompressedEntryBytes`              | `SourceProcessing.MaxUncompressedEntryBytes`                                                                                                                       |
| `MaxCompressionRatio`                    | `SourceProcessing.MaxCompressionRatio`                                                                                                                             |
| `Exclude`                                | `SourceProcessing.Exclude`                                                                                                                                         |
| `Include`                                | `SourceProcessing.Include`                                                                                                                                         |
| `DistributionId`                         | `CloudfrontInvalidation.DistributionId`                                                                                                                            |
| `DistributionPaths`                      | `CloudfrontInvalidation.Paths`                                                                                                                                     |
| `MaxParallelTransfers`                   | `Transfer.MaxConcurrency`                                                                                                                                          |
| `SourceBlockBytes`                       | `Transfer.AdvancedTuning.SourceBlockBytes`                                                                                                                         |
| `SourceBlockMergeGapBytes`               | `Transfer.AdvancedTuning.SourceBlockMergeGapBytes`                                                                                                                 |
| `SourceGetConcurrency`                   | `Transfer.AdvancedTuning.SourceGetConcurrency`                                                                                                                     |
| `SourceWindowBytes`                      | `Transfer.AdvancedTuning.SourceWindowBytes`                                                                                                                        |
| `SourceWindowMemoryBudgetMb`             | `Transfer.AdvancedTuning.SourceWindowMemoryBudgetMiB` (the value was always MiB; the rename fixes the unit mismatch in the name)                                   |
| `PutObjectMaxAttempts`                   | `Transfer.AdvancedTuning.DestinationWriteRetry.MaxAttempts`                                                                                                        |
| `PutObjectRetryBaseDelayMs`              | `Transfer.AdvancedTuning.DestinationWriteRetry.BaseDelayMs`                                                                                                        |
| `PutObjectRetryMaxDelayMs`               | `Transfer.AdvancedTuning.DestinationWriteRetry.MaxDelayMs`                                                                                                         |
| `PutObjectSlowdownRetryBaseDelayMs`      | `Transfer.AdvancedTuning.DestinationWriteRetry.SlowdownBaseDelayMs`                                                                                                |
| `PutObjectSlowdownRetryMaxDelayMs`       | `Transfer.AdvancedTuning.DestinationWriteRetry.SlowdownMaxDelayMs`                                                                                                 |
| `PutObjectRetryJitter`                   | `Transfer.AdvancedTuning.DestinationWriteRetry.Jitter`                                                                                                             |

Affected: every stack upgrades, because the first Update after the upgrade delivers the _previous_ template's property names in `OldResourceProperties`, which the provider now rejects. The Update fails before any deployment, destination listing, or deletion work happens. In particular, a stack using `destinationLifecycle.onChange.deletePreviousObjects` fails its first Update after upgrading.

The rejection is loud on every request type: the Update rejects the old names, and so does the Delete that CloudFormation sends when a resource carrying them is removed from a template. A stack that already attempted the upgrade is therefore stuck in `UPDATE_ROLLBACK_FAILED` (failed Update) or `DELETE_FAILED` (failed teardown), with the custom resource as the sole blocking resource. Destination objects are untouched throughout: the failed Update performs no deployment work, and neither recovery sequence below performs any.

#### Recovering a stack stuck in `UPDATE_ROLLBACK_FAILED`

Skip the custom resource during the rollback:

    aws cloudformation continue-update-rollback --stack-name <stack> --resources-to-skip <CustomResourceLogicalId>

The AWS CLI reference for `continue-update-rollback` says the command "continues rolling back a stack from `UPDATE_ROLLBACK_FAILED` to `UPDATE_ROLLBACK_COMPLETE` state", and its `--resources-to-skip` option is "a list of the logical IDs of the resources that CloudFormation skips during the continue update rollback operation. You can specify only resources that are in the `UPDATE_FAILED` state because a rollback failed" — exactly the custom resource's state after the failed rollback. Skipping it is safe because it owns no physical infrastructure: its physical resource ID is a synthetic string, so there is no real resource whose state diverges. CloudFormation sets the skipped resource to `UPDATE_COMPLETE` and returns the stack to `UPDATE_ROLLBACK_COMPLETE`; deploy the upgraded template from there, and the custom resource's next Update carries the new property names and succeeds. The reference also warns that a skipped resource's state is inconsistent with the template until the next update, so do not run other stack updates in between.

#### Recovering a stack stuck in `DELETE_FAILED`

    aws cloudformation delete-stack --stack-name <stack> --retain-resources <CustomResourceLogicalId>

Per the AWS CLI reference for `delete-stack`, `--retain-resources` is "for stacks in the `DELETE_FAILED` state, a list of resource logical IDs that are associated with the resources you want to retain. During deletion, CloudFormation deletes the stack but doesn't delete the retained resources." CloudFormation deletes every real resource (buckets, roles, functions) and retains only the custom resource, which owns no physical infrastructure, so nothing is left behind. This exact sequence was exercised on real stuck stacks: four stacks stranded by the decoder rejection were deleted this way, and zero stacks and zero orphaned resources remained.

What is NOT a recovery: changing the construct id alone does not remove the old resource — CloudFormation sends `Delete` to the old logical resource carrying the previous template's property names, which the decoder rejects exactly as it rejects the Update, stranding the stack in `DELETE_FAILED` — and re-running the failed Update without deploying code that emits the new names fails again for the same reason.

There is no compatibility path, and none will be added: the loud rejection is deliberate so an old payload can never be partially parsed into a wrong previous-namespace deletion decision.

### Provider diagnostics drop the `schemaVersion` marker

The provider's structured diagnostics no longer carry a constant `schemaVersion` marker: `shin_deployment_summary` previously carried `schemaVersion: 6` and `shin_put_object_attempt_failure` carried `schemaVersion: 1`. The marker is gone, not renumbered. Nothing may branch on it: the event discriminator (`event`) plus strict field-shape validation is the contract gate, and the marker was a constant on the single living contract, so it carried no information.

Affected: any consumer that parses these events and validates or branches on `schemaVersion` breaks silently — the field is simply absent from current payloads. The in-repo benchmark collector fails closed on shape alone: `sanitizeProviderSummary` rejects unknown top-level members, so a summary that still carries the marker is rejected as a stale-contract payload rather than accepted or silently stripped. Consumers should drop marker checks and validate the current field shape instead.

### Destination prefix normalization changes the destination physical resource ID

`normalize_destination_prefix` now trims leading and trailing slashes, so `"/"`, `"//"`, `"site/"`, and `"/site/"` all normalize the way only the exact `"/"` root did before. Interior repeated slashes are preserved, because S3 keys may legitimately contain them.

The normalized value is hashed into the destination physical resource ID by `destination_physical_resource_id`. An affected stack therefore resolves to a new physical resource ID on its next update, and CloudFormation replaces the custom resource: the new namespace is created and the old one is deleted, removing the objects previously deployed under it.

Affected: any stack whose `destination.keyPrefix` has a leading or trailing slash, such as `site/`, `/site`, `/site/`, or `//`. (The construct passes that value through as the `Destination.KeyPrefix` custom-resource property, which is what the provider normalizes.)

Unaffected: a slash-free prefix such as `site`, or no prefix at all.

There is no compatibility path, and none will be added: the change is deliberate under the pre-`1.0` clean-break policy. Before upgrading, check each deployment's configured `destination.keyPrefix` for boundary slashes. A stack that has one will be replaced on its next update, and the replacement deletes the old namespace's objects, so confirm that deleting those objects is acceptable before deploying the update.
