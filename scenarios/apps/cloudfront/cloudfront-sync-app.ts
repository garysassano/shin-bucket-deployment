import {
  AllowedMethods,
  CachePolicy,
  Distribution,
  ViewerProtocolPolicy,
} from "aws-cdk-lib/aws-cloudfront";
import { S3BucketOrigin } from "aws-cdk-lib/aws-cloudfront-origins";
import { Bucket } from "aws-cdk-lib/aws-s3";
import {
  type App,
  Aws,
  CfnOutput,
  Duration,
  RemovalPolicy,
  Stack,
  type StackProps,
} from "aws-cdk-lib/core";
import { ShinBucketDeployment, Source } from "../../../src";
import { createScenarioApp } from "../scenario-app";
import { grantVerifierRead } from "../verification-access";

class CloudFrontSyncShinBucketDeploymentStack extends Stack {
  constructor(scope: App, id: string, props?: StackProps) {
    super(scope, id, props);

    const websiteBucket = new Bucket(this, "WebsiteBucket", {
      autoDeleteObjects: true,
      removalPolicy: RemovalPolicy.DESTROY,
    });
    grantVerifierRead(websiteBucket);

    const distribution = new Distribution(this, "WebsiteDistribution", {
      comment: "Manual validation target for ShinBucketDeployment CloudFront invalidations.",
      defaultRootObject: "site/index.html",
      defaultBehavior: {
        origin: S3BucketOrigin.withOriginAccessControl(websiteBucket),
        allowedMethods: AllowedMethods.ALLOW_GET_HEAD_OPTIONS,
        viewerProtocolPolicy: ViewerProtocolPolicy.REDIRECT_TO_HTTPS,
        cachePolicy: new CachePolicy(this, "ManualValidationCachePolicy", {
          defaultTtl: Duration.days(30),
          minTtl: Duration.seconds(0),
          maxTtl: Duration.days(365),
          enableAcceptEncodingBrotli: true,
          enableAcceptEncodingGzip: true,
        }),
      },
    });

    const cacheProbeToken = process.env.SHIN_VERIFY_CACHE_PROBE_TOKEN ?? "sync-initial";

    new ShinBucketDeployment(this, "DeployWebsite", {
      sources: [
        Source.asset("test/fixtures/my-website"),
        Source.jsonData("runtime/cache-probe.json", {
          stackName: Aws.STACK_NAME,
          region: Aws.REGION,
          bucketName: websiteBucket.bucketName,
          distributionId: distribution.distributionId,
          cacheProbeToken,
          message: "redeploy with a different CacheProbeToken to validate invalidation",
        }),
      ],
      destination: {
        bucket: websiteBucket,
        keyPrefix: "site",
      },
      cloudfrontInvalidation: {
        distribution,
        paths: ["/site/index.html", "/site/app.js", "/site/runtime/cache-probe.json"],
        waitForCompletion: true,
      },
    });

    new CfnOutput(this, "BucketName", {
      value: websiteBucket.bucketName,
    });

    new CfnOutput(this, "DistributionId", {
      value: distribution.distributionId,
    });

    new CfnOutput(this, "DistributionDomainName", {
      value: distribution.domainName,
    });

    new CfnOutput(this, "CurrentCacheProbeToken", {
      value: cacheProbeToken,
    });

    new CfnOutput(this, "CloudFrontCacheProbeUrl", {
      value: `https://${distribution.domainName}/site/runtime/cache-probe.json`,
    });

    new CfnOutput(this, "FetchCloudFrontCacheProbeCommand", {
      value: `curl -fsSL https://${distribution.domainName}/site/runtime/cache-probe.json`,
    });

    new CfnOutput(this, "FetchS3CacheProbeCommand", {
      value: `aws s3 cp s3://${websiteBucket.bucketName}/site/runtime/cache-probe.json -`,
    });

    new CfnOutput(this, "RedeployWithNewTokenCommand", {
      value:
        "SHIN_VERIFY_CACHE_PROBE_TOKEN=<new-token-value> pnpm verify deploy cloudfront-sync-updated",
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

new CloudFrontSyncShinBucketDeploymentStack(app, "ShinBucketDeploymentCloudFrontSyncDemo", {
  env,
});
