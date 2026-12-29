import { Bucket } from "aws-cdk-lib/aws-s3";
import { type App, CfnOutput, RemovalPolicy, Stack, type StackProps } from "aws-cdk-lib/core";
import { ShinBucketDeployment, Source } from "../../../src";
import { createScenarioApp } from "../scenario-app";
import { grantVerifierRead } from "../verification-access";

class ObjectDeletionShinBucketDeploymentStack extends Stack {
  constructor(scope: App, id: string, props?: StackProps) {
    super(scope, id, props);

    const websiteBucket = new Bucket(this, "WebsiteBucket", {
      autoDeleteObjects: true,
      removalPolicy: RemovalPolicy.DESTROY,
    });
    grantVerifierRead(websiteBucket);

    new ShinBucketDeployment(this, "DeployWebsite", {
      sources: [Source.data("runtime/current.txt", "phase=updated\n")],
      destination: {
        bucket: websiteBucket,
        keyPrefix: "cleanup/updated",
      },
      destinationLifecycle: {
        onChange: {
          deletePreviousObjects: true,
        },
        onDelete: {
          deleteCurrentObjects: true,
        },
      },
    });

    new CfnOutput(this, "BucketName", {
      value: websiteBucket.bucketName,
    });

    new CfnOutput(this, "FetchUpdatedCurrentFileCommand", {
      value: `aws s3 cp s3://${websiteBucket.bucketName}/cleanup/updated/runtime/current.txt -`,
    });

    new CfnOutput(this, "ConfirmInitialObjectRemovedCommand", {
      value: `aws s3api head-object --bucket ${websiteBucket.bucketName} --key cleanup/runtime/current.txt`,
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

new ObjectDeletionShinBucketDeploymentStack(app, "ShinBucketDeploymentObjectDeletionDemo", {
  env,
});
