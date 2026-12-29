import { Bucket } from "aws-cdk-lib/aws-s3";
import { type App, Aws, CfnOutput, RemovalPolicy, Stack, type StackProps } from "aws-cdk-lib/core";
import { ShinBucketDeployment, Source } from "../../../src";
import { decodeListingKeyZipFixture } from "../listing-key-zip-fixture";
import { createScenarioApp } from "../scenario-app";
import { grantVerifierRead } from "../verification-access";

class FiltersShinBucketDeploymentStack extends Stack {
  constructor(scope: App, id: string, props?: StackProps) {
    super(scope, id, props);

    const websiteBucket = new Bucket(this, "WebsiteBucket", {
      removalPolicy: RemovalPolicy.DESTROY,
    });
    grantVerifierRead(websiteBucket);

    new ShinBucketDeployment(this, "FilteredDeployment", {
      sources: [
        Source.asset("test/fixtures/my-website"),
        Source.asset(decodeListingKeyZipFixture("filters")),
        Source.data(
          "runtime/probe.txt",
          [`stack=${Aws.STACK_NAME}`, `region=${Aws.REGION}`, "mode=include-exclude"].join("\n"),
        ),
      ],
      // Shin owns every object in this fixture prefix, including CR/LF keys.
      destinationLifecycle: { onDelete: { deleteCurrentObjects: true } },
      destination: {
        bucket: websiteBucket,
        keyPrefix: "filtered-site",
      },
      sourceProcessing: {
        exclude: ["**/*.js"],
        include: ["**/*.html", "runtime/**"],
      },
    });

    new CfnOutput(this, "BucketName", { value: websiteBucket.bucketName });
    new CfnOutput(this, "ListFilteredPrefixCommand", {
      value: `aws s3 ls s3://${websiteBucket.bucketName}/filtered-site/ --recursive`,
    });
    new CfnOutput(this, "FetchFilteredProbeCommand", {
      value: `aws s3 cp s3://${websiteBucket.bucketName}/filtered-site/runtime/probe.txt -`,
    });
    new CfnOutput(this, "HeadFilteredHtmlCommand", {
      value: `aws s3api head-object --bucket ${websiteBucket.bucketName} --key filtered-site/index.html`,
    });
    new CfnOutput(this, "MissingFilteredJsCommand", {
      value: `aws s3api head-object --bucket ${websiteBucket.bucketName} --key filtered-site/app.js`,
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

new FiltersShinBucketDeploymentStack(app, "ShinBucketDeploymentFiltersDemo", { env });
