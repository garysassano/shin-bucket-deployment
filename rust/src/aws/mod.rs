pub(crate) mod cloudfront;
pub(crate) mod credentials;
pub(crate) mod error;
pub(crate) mod http;
pub(crate) mod s3;
pub(crate) mod sigv4;

pub(crate) use cloudfront::CloudFrontClient;
#[allow(unused_imports)]
pub(crate) use credentials::AwsConfig;
pub(crate) use error::AwsError;
#[cfg(test)]
pub(crate) use error::DispatchFailureKind;
#[cfg(any(test, feature = "bench-internals"))]
pub(crate) use http::StaticReplayClient;
pub(crate) use http::{HttpBody, HttpClient};
#[cfg(test)]
pub(crate) use http::{RecordedRequest, ReplayEvent};
pub(crate) use s3::S3Client;
pub(crate) use sigv4::sha256_bytes;
