import { Bucket } from "aws-cdk-lib/aws-s3";
import { type App, CfnOutput, RemovalPolicy, Stack, type StackProps } from "aws-cdk-lib/core";
import { ShinBucketDeployment, Source } from "../../../src";
import { createScenarioApp } from "../scenario-app";
import { grantVerifierRead } from "../verification-access";

class DefaultRetentionShinBucketDeploymentStack extends Stack {
  constructor(scope: App, id: string, props?: StackProps) {
    super(scope, id, props);

    const websiteBucket = new Bucket(this, "WebsiteBucket", {
      autoDeleteObjects: true,
      removalPolicy: RemovalPolicy.DESTROY,
    });
    grantVerifierRead(websiteBucket);

    new ShinBucketDeployment(this, "DeployWebsite", {
      sources: [
        Source.asset("test/fixtures/my-website"),
        Source.data(
          "runtime/current.txt",
          "phase=updated\nstate=retain-previous-prefix-and-delete",
        ),
      ],
      destination: {
        bucket: websiteBucket,
        keyPrefix: "retain-updated",
      },
    });

    new CfnOutput(this, "BucketName", {
      value: websiteBucket.bucketName,
    });

    new CfnOutput(this, "ListBucketRecursiveCommand", {
      value: `aws s3 ls s3://${websiteBucket.bucketName}/ --recursive`,
    });

    new CfnOutput(this, "FetchInitialCurrentFileCommand", {
      value: `aws s3 cp s3://${websiteBucket.bucketName}/retain-initial/runtime/current.txt -`,
    });

    new CfnOutput(this, "FetchUpdatedCurrentFileCommand", {
      value: `aws s3 cp s3://${websiteBucket.bucketName}/retain-updated/runtime/current.txt -`,
    });

    new CfnOutput(this, "RemoveDeploymentCommand", {
      value: "pnpm verify deploy default-retention-bucket-only",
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

new DefaultRetentionShinBucketDeploymentStack(app, "ShinBucketDeploymentDefaultRetentionDemo", {
  env,
});
