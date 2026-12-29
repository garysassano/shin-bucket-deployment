import { Bucket } from "aws-cdk-lib/aws-s3";
import { Asset } from "aws-cdk-lib/aws-s3-assets";
import { type App, CfnOutput, Fn, RemovalPolicy, Stack, type StackProps } from "aws-cdk-lib/core";
import { ShinBucketDeployment, Source } from "../../../src";
import { decodeExternalZipFixture } from "../external-zip-fixture";
import { createScenarioApp } from "../scenario-app";
import { grantVerifierRead } from "../verification-access";

class ExtractFalseShinBucketDeploymentStack extends Stack {
  constructor(scope: App, id: string, props?: StackProps) {
    super(scope, id, props);

    const websiteBucket = new Bucket(this, "WebsiteBucket", {
      autoDeleteObjects: true,
      removalPolicy: RemovalPolicy.DESTROY,
    });
    grantVerifierRead(websiteBucket);
    const sourceArchive = new Asset(this, "SourceArchive", {
      path: decodeExternalZipFixture("info-zip.zip"),
    });

    const deployment = new ShinBucketDeployment(this, "DeployArchive", {
      sources: [Source.bucket(sourceArchive.bucket, sourceArchive.s3ObjectKey)],
      destination: {
        bucket: websiteBucket,
        keyPrefix: "archive",
      },
      sourceProcessing: {
        extract: false,
      },
    });

    new CfnOutput(this, "BucketName", {
      value: websiteBucket.bucketName,
    });

    new CfnOutput(this, "DestinationPrefix", {
      value: "archive",
    });

    new CfnOutput(this, "ObjectKeys", {
      value: Fn.join(",", deployment.objectKeys),
    });

    new CfnOutput(this, "ListArchivePrefixCommand", {
      value: `aws s3 ls s3://${websiteBucket.bucketName}/archive/ --recursive`,
    });
  }
}

const app = createScenarioApp();
const env =
  process.env.CDK_DEFAULT_ACCOUNT && process.env.CDK_DEFAULT_REGION
    ? {
        account: process.env.CDK_DEFAULT_ACCOUNT,
        region: process.env.CDK_DEFAULT_REGION,
      }
    : undefined;

new ExtractFalseShinBucketDeploymentStack(app, "ShinBucketDeploymentExtractFalseDemo", { env });
