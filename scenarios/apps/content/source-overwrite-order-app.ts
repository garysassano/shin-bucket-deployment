import { Bucket } from "aws-cdk-lib/aws-s3";
import { type App, CfnOutput, RemovalPolicy, Stack, type StackProps } from "aws-cdk-lib/core";
import { ShinBucketDeployment, Source } from "../../../src";
import { createScenarioApp } from "../scenario-app";
import { grantVerifierRead } from "../verification-access";

class SourceOverwriteOrderShinBucketDeploymentStack extends Stack {
  constructor(scope: App, id: string, props?: StackProps) {
    super(scope, id, props);

    const websiteBucket = new Bucket(this, "WebsiteBucket", {
      autoDeleteObjects: true,
      removalPolicy: RemovalPolicy.DESTROY,
    });
    grantVerifierRead(websiteBucket);

    const first = Source.data("runtime/overlap.txt", "first-source\n");
    new ShinBucketDeployment(this, "DeployWebsite", {
      sources: [first, Source.data("runtime/overlap.txt", "second-source\n"), first],
      destination: {
        bucket: websiteBucket,
        keyPrefix: "multi-source",
      },
    });

    new CfnOutput(this, "BucketName", {
      value: websiteBucket.bucketName,
    });

    new CfnOutput(this, "FetchOverlapCommand", {
      value: `aws s3 cp s3://${websiteBucket.bucketName}/multi-source/runtime/overlap.txt -`,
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

new SourceOverwriteOrderShinBucketDeploymentStack(
  app,
  "ShinBucketDeploymentSourceOverwriteOrderDemo",
  { env },
);
