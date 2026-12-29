import { Bucket } from "aws-cdk-lib/aws-s3";
import { type App, CfnOutput, Fn, RemovalPolicy, Stack, type StackProps } from "aws-cdk-lib/core";
import { ShinBucketDeployment, Source } from "../../../src";
import { createScenarioApp } from "../scenario-app";
import { grantVerifierRead } from "../verification-access";

class RootPrefixShinBucketDeploymentStack extends Stack {
  constructor(scope: App, id: string, props?: StackProps) {
    super(scope, id, props);

    const websiteBucket = new Bucket(this, "WebsiteBucket", {
      autoDeleteObjects: true,
      removalPolicy: RemovalPolicy.DESTROY,
    });
    grantVerifierRead(websiteBucket);

    const deployment = new ShinBucketDeployment(this, "DeployWebsite", {
      sources: [
        Source.asset("test/fixtures/my-website"),
        Source.data("runtime/root-prefix.txt", "deployed-without-destination-prefix\n"),
      ],
      destination: {
        bucket: websiteBucket,
      },
    });

    new CfnOutput(this, "BucketName", {
      value: websiteBucket.bucketName,
    });

    new CfnOutput(this, "ObjectKeys", {
      value: Fn.join(",", deployment.objectKeys),
    });

    new CfnOutput(this, "FetchRootProbeCommand", {
      value: `aws s3 cp s3://${websiteBucket.bucketName}/runtime/root-prefix.txt -`,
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

new RootPrefixShinBucketDeploymentStack(app, "ShinBucketDeploymentRootPrefixDemo", { env });
