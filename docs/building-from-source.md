# Building from source

Most CDK apps should use the published npm package as-is. It ships prebuilt Rust Lambda archives for both supported Lambda architectures, and the npm tarball intentionally excludes the `rust/` source tree.

Use this page when you want to change the Rust provider, audit or rebuild the provider artifacts yourself, or make a CDK app compile a local Rust provider with `providerLambda.localBuild`.

## Rebuild packaged provider binaries

This path rebuilds the bootstrap assets that are included in the npm package.

Install the contributor tools from `mise.toml` with `mise install`. It selects Node.js 26 and the pnpm version pinned in `package.json`, and installs the exactly pinned Rust, `cargo-lambda`, and Zig versions used to build the provider archives.

The published npm package supports Node.js 22 or newer. Source development uses Node.js 26 or newer through `mise.toml` so the repo stays on an active LTS while still emitting a Node.js 22-compatible construct package.

From a source checkout:

```sh
mise install
pnpm install
pnpm build:bootstrap
pnpm verify:package
```

`pnpm build:bootstrap` stages the archives at `assets/bootstrap-arm64/bootstrap.zip` and `assets/bootstrap-x86_64/bootstrap.zip`. Each archive contains one executable root `bootstrap`. To build only one architecture, pass it through to the script:

```sh
pnpm build:bootstrap arm64
pnpm build:bootstrap x86_64
```

`pnpm verify:package` rebuilds the package output, creates one tarball, verifies that both archives contain an executable architecture-correct `bootstrap`, and smoke-tests CommonJS and ESM consumers without `cargo-lambda-cdk`.

## Run contributor checks

After the bootstrap archives exist, run the same local contributor gates through one command:

```sh
pnpm check
```

The aggregate check covers TypeScript build, package output, strict type checking, Biome, unit tests, Rust formatting, Clippy, Rust tests, npm and Cargo audits, cargo-deny, arbitre, Taplo, the package contract, and verification scenario synthesis. Individual scripts remain available when iterating on one area.

The check starts with `pnpm verify:bootstrap-assets` and stops before the longer gates when either required archive or its `build-provenance.json` is missing. Run `pnpm build:bootstrap` to prepare both architectures.

CI also compares declarations, exports and synthesized assemblies with the PR base for titles starting with `refactor(` or `refactor:` and for PRs carrying `verify-contract` when opened, reopened or synchronized. Run `pnpm verify:typescript-contract -- --baseline-ref origin/main` for the same strict comparison locally.

## Prepare a release

Write upgrade notes under Unreleased in [breaking changes](breaking-changes.md), then run `pnpm release:prepare X.Y.Z`. Review the two changed files. Refresh [correctness](verification.md) and [performance](benchmark.md) evidence when the changed behavior warrants it. A version bump alone needs no AWS run.

After the release PR merges and main CI succeeds, tag the exact tested commit. Tag pushes select the main package for that SHA. If its 14-day retention expires, rerun the original main push workflow before retrying the release. A manual Release run only rehearses publication, even when targeting a tag.

## Compile a local provider from a CDK app

The construct uses the prebuilt provider by default. If the archive for the selected architecture is missing, synthesis fails with `ShinBucketDeploymentPrebuiltProviderArchiveMissing`: run `pnpm build:bootstrap` in a source checkout, or explicitly select `providerLambda.localBuild` to compile during CDK asset bundling. A missing archive never starts compilation implicitly.

Passing `providerLambda.localBuild` creates a deployment-scoped handler and generated role by default. Explicit `providerLambda.sharing: ProviderSharing.STACK` is rejected; omit `sharing` or set `ProviderSharing.DEPLOYMENT`. Each local build reaches the bundler independently, including separate source trees with identical Cargo manifests or hooks with different captured values. The handler ID follows the package's wire schema, so moving the checkout or changing source and bundling options updates its code without changing its handler identity; a wire-schema change replaces the handler and custom resource. The local build must implement the package's wire contract. Caller-supplied roles and log groups can still be shared intentionally.

Install the optional compile dependency in the CDK app:

```sh
pnpm add -D cargo-lambda-cdk
```

Then point `providerLambda.localBuild.projectPath` at a source checkout that contains `rust/Cargo.toml`:

```ts
new ShinBucketDeployment(this, "DeployWebsite", {
  sources: [Source.asset("site")],
  destination: { bucket },
  providerLambda: {
    localBuild: {
      projectPath: "/absolute/path/to/shin-bucket-deployment/rust",
    },
  },
});
```

When using the published npm package, provide `projectPath` explicitly. The published package includes the prebuilt `assets/bootstrap-*` directories, not the `rust/` source directory. Additional cargo-lambda options belong under `providerLambda.localBuild.bundling`; `providerLambda.architecture` remains the single architecture setting for both the build and Lambda function.
