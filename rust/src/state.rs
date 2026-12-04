use std::ffi::OsStr;
use std::io;
#[cfg(any(test, feature = "bench-internals"))]
use std::sync::Arc;

#[cfg(any(test, feature = "bench-internals"))]
use crate::aws::AwsConfig;
#[cfg(test)]
use crate::aws::StaticReplayClient;
use crate::aws::{CloudFrontClient, HttpClient, S3Client};

#[derive(Clone)]
pub(crate) struct AppState {
    pub(crate) source_s3: S3Client,
    pub(crate) destination_s3: S3Client,
    pub(crate) cloudfront: CloudFrontClient,
    pub(crate) http: HttpClient,
    pub(crate) detailed_failure_diagnostics: bool,
}

pub(crate) fn detailed_failure_diagnostics_from_env() -> io::Result<bool> {
    parse_detailed_failure_diagnostics(std::env::var_os("SHIN_DETAILED_FAILURE_DIAGNOSTICS"))
}

fn parse_detailed_failure_diagnostics(value: Option<impl AsRef<OsStr>>) -> io::Result<bool> {
    match value {
        None => Ok(false),
        Some(value) if value.as_ref() == OsStr::new("true") => Ok(true),
        Some(_) => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "SHIN_DETAILED_FAILURE_DIAGNOSTICS must be absent or exactly `true`",
        )),
    }
}

/// `AppState` with deterministic test clients backed by a `StaticReplayClient`.
#[cfg(test)]
pub(crate) fn test_app_state_with_replay(replay: StaticReplayClient) -> AppState {
    test_app_state_with_http(HttpClient::from_replay(replay))
}

#[cfg(any(test, feature = "bench-internals"))]
pub(crate) fn test_app_state_with_http(http: HttpClient) -> AppState {
    let config = Arc::new(AwsConfig::for_test());
    let s3 = S3Client::new(Arc::clone(&config), http.clone());
    let cloudfront = CloudFrontClient::new(&config, http.clone());
    AppState {
        source_s3: s3.clone(),
        destination_s3: s3,
        cloudfront,
        http,
        detailed_failure_diagnostics: false,
    }
}

#[cfg(test)]
mod detailed_failure_diagnostics_tests {
    use std::ffi::{OsStr, OsString};

    use super::parse_detailed_failure_diagnostics;

    #[test]
    fn detailed_failure_diagnostics_default_to_disabled() {
        assert!(!parse_detailed_failure_diagnostics(None::<&OsStr>).expect("absent flag"));
    }

    #[test]
    fn detailed_failure_diagnostics_require_exact_true() {
        assert!(
            parse_detailed_failure_diagnostics(Some(OsStr::new("true")))
                .expect("exact true should enable diagnostics")
        );
        for invalid in ["false", "TRUE", " true", "true ", "1", ""] {
            let error = parse_detailed_failure_diagnostics(Some(OsString::from(invalid)))
                .expect_err("all non-exact values must fail closed");
            assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
        }
    }
}
