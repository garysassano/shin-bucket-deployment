import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { Bucket } from "aws-cdk-lib/aws-s3";
import { type App, CfnOutput, RemovalPolicy, Stack, type StackProps } from "aws-cdk-lib/core";
import { ShinBucketDeployment, Source } from "../../../src";
import { createScenarioApp } from "../scenario-app";
import { grantVerifierRead } from "../verification-access";

const MULTIPART_FILE_BYTES = 34 * 1024 * 1024;

class MultipartArchiveShinBucketDeploymentStack extends Stack {
  constructor(scope: App, id: string, props?: StackProps) {
    super(scope, id, props);

    const assetRoot = ensureMultipartArchiveAsset();
    const websiteBucket = new Bucket(this, "WebsiteBucket", {
      autoDeleteObjects: true,
      removalPolicy: RemovalPolicy.DESTROY,
    });
    grantVerifierRead(websiteBucket);

    new ShinBucketDeployment(this, "DeployMultipartArchive", {
      sources: [Source.asset(assetRoot)],
      destination: {
        bucket: websiteBucket,
        keyPrefix: "multipart-archive",
      },
    });

    new CfnOutput(this, "BucketName", {
      value: websiteBucket.bucketName,
    });

    new CfnOutput(this, "MultipartObjectKey", {
      value: "multipart-archive/assets/multipart.bin",
    });
  }
}

function ensureMultipartArchiveAsset(): string {
  const root = join(process.cwd(), ".verification-assets", "multipart-archive");
  const multipartPath = join(root, "assets", "multipart.bin");
  const markerPath = join(
    process.cwd(),
    ".verification-assets",
    "multipart-archive.generated.json",
  );
  if (reuseStagedMultipartArchive(markerPath, multipartPath)) {
    return root;
  }

  mkdirSync(dirname(multipartPath), { recursive: true });
  const bytes = deterministicBytes(MULTIPART_FILE_BYTES);
  writeFileSync(multipartPath, bytes);
  writeFileSync(
    join(root, "index.html"),
    "<!doctype html><title>multipart archive verification</title>\n",
  );
  writeFileSync(
    markerPath,
    `${JSON.stringify(
      {
        fileCount: 2,
        multipartFileBytes: MULTIPART_FILE_BYTES,
        multipartFileSha256: sha256Hex(bytes),
      },
      null,
      2,
    )}\n`,
  );
  return root;
}

function reuseStagedMultipartArchive(markerPath: string, multipartPath: string): boolean {
  if (!existsSync(markerPath) || !existsSync(multipartPath)) return false;
  let marker: unknown;
  try {
    marker = JSON.parse(readFileSync(markerPath, "utf8"));
  } catch {
    return false;
  }
  if (typeof marker !== "object" || marker === null) return false;
  const record = marker as Record<string, unknown>;
  if (record.fileCount !== 2 || record.multipartFileBytes !== MULTIPART_FILE_BYTES) return false;
  const expectedSha256 = record.multipartFileSha256;
  if (typeof expectedSha256 !== "string" || expectedSha256.length !== 64) return false;
  return sha256Hex(readFileSync(multipartPath)) === expectedSha256;
}

function sha256Hex(bytes: Buffer): string {
  return createHash("sha256").update(bytes).digest("hex");
}

function deterministicBytes(size: number): Buffer {
  const output = Buffer.allocUnsafe(size);
  let state = 0x3456789a;
  for (let index = 0; index < output.length; index++) {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    output[index] = state >>> 24;
  }
  return output;
}

const app = createScenarioApp();
const env =
  process.env.CDK_DEFAULT_ACCOUNT && process.env.CDK_DEFAULT_REGION
    ? {
        account: process.env.CDK_DEFAULT_ACCOUNT,
        region: process.env.CDK_DEFAULT_REGION,
      }
    : undefined;

new MultipartArchiveShinBucketDeploymentStack(app, "ShinBucketDeploymentMultipartArchiveDemo", {
  env,
});
