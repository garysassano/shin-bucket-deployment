# ShinBucketDeployment

Rust-backed AWS CDK construct for performance-sensitive S3 asset deployment.

`ShinBucketDeployment` is a focused alternative to AWS CDK's official [`BucketDeployment`](https://docs.aws.amazon.com/cdk/api/v2/docs/aws-cdk-lib.aws_s3_deployment.BucketDeployment.html), intended for static assets when you want a purpose-built Rust provider and fewer full-archive extraction costs. It accepts upstream CDK `ISource` implementations while owning its configuration API directly.

The published package ships prebuilt Rust provider binaries for both Lambda architectures (`arm64` and `x86_64`), so consumers do not need a Rust toolchain.

## Quick Start

Install the package in your CDK project:

```sh
npm install shin-bucket-deployment
```

### Minimal Example

```ts
import { Stack } from "aws-cdk-lib";
import { Bucket } from "aws-cdk-lib/aws-s3";
import { Construct } from "constructs";
import { ShinBucketDeployment, Source } from "shin-bucket-deployment";

export class DemoStack extends Stack {
  constructor(scope: Construct, id: string) {
    super(scope, id);

    const bucket = new Bucket(this, "WebsiteBucket");

    new ShinBucketDeployment(this, "DeployWebsite", {
      sources: [Source.asset("site")],
      destination: { bucket },
    });
  }
}
```

### Migrating from `BucketDeployment`

Migration usually starts with this import change:

```diff
-import { BucketDeployment, Source } from "aws-cdk-lib/aws-s3-deployment";
+import { ShinBucketDeployment, Source } from "shin-bucket-deployment";
```

Shin's `Source.jsonData` always escapes deploy-time values and takes no `{ escape }` option, so drop that argument; pass upstream's `Source.jsonData` instead only if you rely on unescaped output.

See the [full property mapping](#bucketdeployment-property-mapping) for replaced and unsupported properties.

## Why Build This

The official `BucketDeployment` is a good default for many stacks, whether using its legacy Python and AWS CLI handler or the newer Node.js 24 handler enabled by `@aws-cdk/aws-s3-deployment:modernResource`. Shin uses a purpose-built Rust Lambda function and a configuration model that exposes provider identity separately from request-scoped transfer controls.

| Advantage                   | What changes                                                                                                                                                                                                                                                                                                                                                        |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Leaner runtime              | Shin's provider runs on the [Lambda Rust runtime](https://github.com/aws/aws-lambda-rust-runtime) (`provided.al2023`) instead of the Python or Node.js runtimes used upstream. In practice, the lower runtime overhead can mean faster cold starts and a lower memory footprint. See [lambda-perf](https://maxday.github.io/lambda-perf/).                          |
| Direct signed HTTP client   | S3 and CloudFront requests are signed with SigV4 and sent directly over `hyper` and `rustls`, without the AWS CLI subprocesses or a full cloud SDK runtime.                                                                                                                                                                                                         |
| Archive-aware planning      | For extracted assets, the provider plans directly from the zip archive instead of extracting the whole archive to a working directory before syncing.                                                                                                                                                                                                               |
| Invocation-wide memory cap  | Central-directory planning and every source archive share a source-memory budget capped at half the provider's actual Lambda memory by default; destination cleanup retains manifest metadata plus stale keys capped at 4 MiB each for the current and previous namespaces, then re-lists one S3 page at a time if a cap overflows.                                 |
| Bounded fail-fast transfers | Transfer concurrency is capped by `transfer.maxConcurrency`. The first observed failure or panic stops admission and drains outstanding work before cleanup or invalidation can continue.                                                                                                                                                                           |
| Skips unchanged objects     | Unchanged objects are identified from one destination listing and never re-uploaded. Marker-free files of 32 MiB or more upload in parallel 8 MiB multipart parts with `x-amz-meta-shin-content-md5` metadata so cataloged sources can still skip them. Only SSE-S3 destinations are supported so object identities stay plaintext MD5 or compound multipart ETags. |
| Bounded marker replacement  | Marker-free entries stream directly. Marker entries use deterministic simultaneous replacement with one exact-length planning pass and a second retryable streaming pass only when upload is required; neither pass retains the complete entry or output.                                                                                                           |
| Safer destination moves     | Opt-in cleanup deploys new content first, infers the previous prefix, and preserves overlapping current namespaces. See [Destination Lifecycle](#destination-lifecycle).                                                                                                                                                                                            |

## Benchmark Snapshots

> [!CAUTION]
> These charts are illustrative, not performance guarantees or guidance for production defaults. See [Benchmark](docs/benchmark.md) for the supporting evidence.

The snapshots below compare Shin against upstream AWS CDK's `modernResource` Node.js 24 `arm64` handler at 2048 MiB with 64 max transfers.

<img src="https://raw.githubusercontent.com/garysassano/shin-bucket-deployment/main/benchmarks/snapshots/mixed-2048mib-64.svg" alt="ShinBucketDeployment mixed 2048 MiB max concurrency 64 benchmark" width="100%">

<img src="https://raw.githubusercontent.com/garysassano/shin-bucket-deployment/main/benchmarks/snapshots/tiny-many-2048mib-64.svg" alt="ShinBucketDeployment tiny-many 2048 MiB max concurrency 64 benchmark" width="100%">

<img src="https://raw.githubusercontent.com/garysassano/shin-bucket-deployment/main/benchmarks/snapshots/large-few-2048mib-64.svg" alt="ShinBucketDeployment large-few 2048 MiB max concurrency 64 benchmark" width="100%">

## Construct API

Only `sources` and `destination` are required. Sources accept any upstream CDK `ISource`; Shin also provides `Source.asset`, `Source.bucket`, `Source.data`, `Source.jsonData`, and `Source.yamlData` helpers. `Source.asset` packages directory output from CDK asset `bundling` into an authenticated cataloged archive (single-file archive outputs and skipped bundling continue to work through standard CDK assets). You can also register CDK Blueprints (`PropertyInjectors`) against `ShinBucketDeployment.PROPERTY_INJECTION_ID` to supply default props before validation.

```ts
interface ShinBucketDeploymentProps {
  // Ordered upstream ISource values. Later sources overwrite earlier sources.
  readonly sources: ISource[];

  // Bound source-archive handling and object selection. Exclusions constrain stale deletion.
  readonly sourceProcessing?: {
    readonly extract?: boolean; // Default: true
    readonly maxUncompressedEntryBytes?: number; // Default: 1 GiB
    readonly maxCompressionRatio?: number; // Default: 100
    readonly include?: string[]; // Default: include every non-excluded path
    readonly exclude?: string[]; // Default: exclude nothing
  };

  // Current S3 destination location.
  readonly destination: {
    readonly bucket: Bucket;
    readonly keyPrefix?: string; // Default: bucket root
  };

  // Explicit destructive behavior by CloudFormation lifecycle phase.
  readonly destinationLifecycle?: {
    readonly onDeploy?: {
      readonly deleteStaleObjects?: boolean; // Default: true
    };
    readonly onChange?: {
      readonly deletePreviousObjects?: boolean; // Default: false
      readonly previousBucket?: IBucket; // Required to delete from a changed bucket
      readonly invalidatePreviousDistribution?: IDistributionRef; // Required to invalidate a changed distribution
    };
    readonly onDelete?: {
      readonly deleteCurrentObjects?: boolean; // Default: false
    };
  };

  // Optional cache invalidation after successful destination work.
  readonly cloudfrontInvalidation?: {
    readonly distribution: IDistributionRef;
    readonly paths?: string[]; // Default: the destination prefix followed by "*"
    readonly waitForCompletion?: boolean; // Default: true
  };

  // Lambda resource, identity, sharing, networking, and build configuration.
  readonly providerLambda?: {
    readonly sharing?: ProviderSharing; // Default: STACK for prebuilt; DEPLOYMENT for localBuild
    readonly architecture?: Architecture; // Default: Architecture.ARM_64
    readonly memorySize?: number; // Default: 2048 MiB
    readonly failureDiagnostics?: FailureDiagnostics; // Default: STANDARD
    readonly role?: IRole; // Default: create a role following the handler sharing mode
    readonly logGroup?: ILogGroupRef; // Default: CDK-managed when @aws-cdk/aws-lambda:useCdkManagedLogGroup is enabled; otherwise Lambda-managed
    readonly vpc?: IVpc; // Default: no VPC
    readonly vpcSubnets?: SubnetSelection; // Default: VPC default selection
    readonly securityGroups?: ISecurityGroup[]; // Default: dedicated group in a VPC
    readonly localBuild?: {
      readonly projectPath?: string;
      readonly bundling?: ShinBucketDeploymentBundlingOptions;
    }; // Default: use the packaged prebuilt provider
  };

  // Request-scoped controls; these do not split an identically configured shared handler.
  readonly transfer?: {
    readonly maxConcurrency?: number; // Default: 64; values above 64 warn at synthesis
    readonly advancedTuning?: {
      readonly sourceBlockBytes?: number; // Default: 8 MiB
      readonly sourceBlockMergeGapBytes?: number; // Default: 256 KiB
      readonly sourceGetConcurrency?: number; // Default: derived from Lambda memory
      readonly sourceWindowBytes?: number; // Default: derived from memory and source shape
      readonly sourceWindowMemoryBudgetMiB?: number; // Default: 50% of Lambda memory
      readonly destinationWriteRetry?: {
        readonly maxAttempts?: number; // Default: 6
        readonly baseDelayMs?: number; // Default: 250
        readonly maxDelayMs?: number; // Default: 5000
        readonly slowdownBaseDelayMs?: number; // Default: 1000
        readonly slowdownMaxDelayMs?: number; // Default: 30000
        readonly jitter?: DestinationWriteRetryJitter; // Default: FULL
      };
    };
  };
}
```

Most consumers should omit `providerLambda.localBuild` and use the packaged provider, which defaults to `ProviderSharing.STACK`. Local builds use `ProviderSharing.DEPLOYMENT`; explicitly combining `localBuild` with `ProviderSharing.STACK` fails synthesis. See [Building from source](docs/building-from-source.md) when you need to compile it yourself.

### Outputs and Methods

The constructed deployment exposes these values and methods; these are construct members, not CloudFormation outputs or input props.

| Member                         | Description                                                                                                                         |
| ------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------- |
| `deployment.deployedBucket`    | Destination bucket reconstructed lazily from the custom-resource response.                                                          |
| `deployment.objectKeys`        | Bound source archive keys (`SourceObjectKeys`), not extracted destination keys, requested lazily from the custom-resource response. |
| `deployment.handlerRole`       | Execution role used by the backing provider Lambda.                                                                                 |
| `deployment.handlerFunction`   | Backing provider Lambda function.                                                                                                   |
| `deployment.addSource(source)` | Adds another ordered source after construction.                                                                                     |

## `BucketDeployment` Property Mapping

`ShinBucketDeployment` accepts the same upstream CDK `ISource` implementations, but uses its own grouped configuration API. Keep `sources`, move the destination into `destination`, and then map only the behavior your deployment needs.

### Replaced Properties

| Upstream prop                     | Use instead                                                                                                    |
| --------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| `prune`                           | `destinationLifecycle.onDeploy.deleteStaleObjects`                                                             |
| `retainOnDelete`                  | `destinationLifecycle.onChange.deletePreviousObjects` and `destinationLifecycle.onDelete.deleteCurrentObjects` |
| `distribution`                    | `cloudfrontInvalidation.distribution`                                                                          |
| `distributionPaths`               | `cloudfrontInvalidation.paths`                                                                                 |
| `waitForDistributionInvalidation` | `cloudfrontInvalidation.waitForCompletion`                                                                     |
| `outputObjectKeys`                | `objectKeys`; Shin returns the key list only when this property is accessed.                                   |
| `logRetention`                    | `providerLambda.logGroup`                                                                                      |

### Unsupported Properties

| Upstream prop                                                                                                                                                 | Shin behavior                                                                                                                                          |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `accessControl`, `cacheControl`, `contentDisposition`, `contentEncoding`, `contentLanguage`, `expires`, `metadata`, `storageClass`, `websiteRedirectLocation` | Object metadata is intentionally outside the deployment contract. Configure cache behavior in CloudFront and storage/lifecycle behavior on the bucket. |
| `contentType`                                                                                                                                                 | Shin automatically infers `Content-Type` from each deployed object's file extension, with `application/octet-stream` as the fallback.                  |
| `serverSideEncryption`, `serverSideEncryptionAwsKmsKeyId`, `serverSideEncryptionCustomerAlgorithm`                                                            | Only SSE-S3 destinations are supported, which S3 applies by default. SSE-C, SSE-KMS, and SSE-DSSE are rejected.                                        |
| `ephemeralStorageSize`                                                                                                                                        | The provider does not stage archives or extracted files in Lambda `/tmp`.                                                                              |
| `signContent`                                                                                                                                                 | The provider signs S3 HTTP requests directly, not through the upstream AWS CLI upload path.                                                            |
| `useEfs`                                                                                                                                                      | EFS is not needed because the provider streams data with bounded memory instead of staging archives or extracted files on disk.                        |

## Destination Lifecycle

Most deployments should omit `destinationLifecycle`. By default, Shin removes stale objects from the current destination on Create and Update, retains previous objects after a destination change, and retains current objects when the stack or custom resource is deleted. It never deletes the bucket or CloudFront distribution resources themselves.

### Deployment

> [!WARNING]
> `destinationLifecycle.onDeploy.deleteStaleObjects` defaults to `true` and assumes this deployment owns the destination prefix. Set it to `false` if other tools or users write objects there that must be preserved.

### Destination Change

`onChange` applies only when an update changes `destination.keyPrefix`, `destination.bucket`, or `cloudfrontInvalidation.distribution` and you want to act on the previous location. Use the relevant table for each action and combine the settings when both are needed.

#### Object Cleanup

Previous objects are retained by default. To delete them:

| `destination.bucket` | `destination.keyPrefix` | Object-cleanup configuration                                                            |
| -------------------- | ----------------------- | --------------------------------------------------------------------------------------- |
| Unchanged            | Unchanged               | None; there is no previous object location.                                             |
| Unchanged            | Changed                 | Set `deletePreviousObjects: true`. Omit `previousBucket`; Shin uses the current bucket. |
| Changed              | Unchanged               | Set `deletePreviousObjects: true` and provide `previousBucket`.                         |
| Changed              | Changed                 | Set `deletePreviousObjects: true` and provide `previousBucket`.                         |

> [!WARNING]
> `deletePreviousObjects` grants the provider role `s3:ListBucket`, `s3:GetBucketTagging`, and `s3:DeleteObject` across the **whole** previous bucket, not a single prefix. CloudFormation only reveals the previous prefix at deploy time through `OldResourceProperties`, so the grant cannot be narrowed at synthesis. The provider derives the actual prefix from the Update event and confines deletion to that namespace, and it validates the selected bucket before using the grant — but the IAM authority is bucket-wide and is inherited by every deployment sharing the handler role.

#### CloudFront Invalidation

| `cloudfrontInvalidation.distribution` | Invalidation configuration                                                                                                   |
| ------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| Unchanged                             | Omit `invalidatePreviousDistribution`; any configured current distribution is invalidated normally.                          |
| Changed                               | Provide `invalidatePreviousDistribution: previousDistribution` only if the previous distribution should also be invalidated. |

> [!IMPORTANT]
> After destination-change cleanup succeeds, remove previous-resource references and any `onChange` actions that are no longer needed to drop access to the previous bucket or distribution.

### Resource Deletion

Set `destinationLifecycle.onDelete.deleteCurrentObjects` to `true` only when current destination objects should be removed with the stack or custom resource. Otherwise, omit it.

> [!WARNING]
> With an omitted `destination.keyPrefix` or `/`, Delete cleanup selects the entire bucket namespace. Shin emits an acknowledgeable synthesis warning for this combination; acknowledge it only when removing every object in the bucket is intended.

## How It Works

Shin plans extracted assets directly from ranged S3 reads without staging complete archives or entries in Lambda `/tmp`. It compares the deployment plan with the destination, streams changed objects with bounded concurrency and memory using `PutObject` (or parallel 8 MiB multipart uploads for marker-free entries of 32 MiB or more), optionally removes stale objects, and then creates any configured CloudFront invalidation. Direct-copy sources use S3 `CopyObject` instead of extraction.

Content checks and write reconciliation use SSE-S3 object identities; other destination encryption modes are rejected during synthesis. Transfer failures stop later cleanup and invalidation, and structured diagnostics are emitted without resource identifiers or presigned URLs.

See [Architecture](docs/architecture.md) for the handler flow, archive planning, memory model, retry and write-safety rules, marker replacement, lifecycle behavior, engine boundaries, limits, and diagnostics field reference. The latest correctness snapshot is recorded in [Verification](docs/verification.md).
