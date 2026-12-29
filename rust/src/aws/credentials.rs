use anyhow::{Result, anyhow};

#[derive(Clone, Debug)]
pub(crate) struct AwsCredentials {
    pub(crate) access_key_id: String,
    pub(crate) secret_access_key: String,
    pub(crate) session_token: Option<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct AwsConfig {
    pub(crate) region: String,
    pub(crate) credentials: AwsCredentials,
    pub(crate) endpoint_override: Option<String>,
    pub(crate) force_path_style: bool,
}

impl AwsConfig {
    /// Loads AWS credentials and region directly from the Lambda execution environment.
    ///
    /// Avoiding the generic SDK credential chain skips filesystem profile probes, IMDS
    /// setup, and SSO/WebIdentity loaders on every cold start.
    pub(crate) fn from_env() -> Result<Self> {
        let region = std::env::var("AWS_REGION")
            .or_else(|_| std::env::var("AWS_DEFAULT_REGION"))
            .map_err(|_| anyhow!("AWS_REGION or AWS_DEFAULT_REGION must be set"))?;
        let access_key_id = std::env::var("AWS_ACCESS_KEY_ID")
            .map_err(|_| anyhow!("AWS_ACCESS_KEY_ID must be set"))?;
        let secret_access_key = std::env::var("AWS_SECRET_ACCESS_KEY")
            .map_err(|_| anyhow!("AWS_SECRET_ACCESS_KEY must be set"))?;
        let session_token = std::env::var("AWS_SESSION_TOKEN")
            .ok()
            .filter(|token| !token.is_empty());
        let endpoint_override = std::env::var("AWS_ENDPOINT_URL_S3")
            .or_else(|_| std::env::var("AWS_ENDPOINT_URL"))
            .ok()
            .filter(|url| !url.is_empty());

        Ok(Self {
            region,
            credentials: AwsCredentials {
                access_key_id,
                secret_access_key,
                session_token,
            },
            force_path_style: endpoint_override.is_some(),
            endpoint_override,
        })
    }

    #[cfg(any(test, feature = "bench-internals"))]
    pub(crate) fn for_test() -> Self {
        Self {
            region: "us-east-1".to_string(),
            credentials: AwsCredentials {
                access_key_id: "test-access-key".to_string(),
                secret_access_key: "test-secret-key".to_string(),
                session_token: None,
            },
            endpoint_override: Some("https://s3.test".to_string()),
            force_path_style: true,
        }
    }

    /// Resolves `(scheme, authority, path_prefix)` for an S3 bucket.
    ///
    /// Virtual-hosted style is preferred for standard buckets; buckets containing dots
    /// (which break wildcard TLS `*.s3.<region>.amazonaws.com`) or custom endpoints use
    /// path style.
    pub(crate) fn s3_target(&self, bucket: &str) -> (String, String, String) {
        if let Some(endpoint) = &self.endpoint_override {
            let trimmed = endpoint.trim_end_matches('/');
            let (scheme, authority) = trimmed.split_once("://").unwrap_or(("https", trimmed));
            if self.force_path_style || !is_virtual_host_compatible_bucket(bucket) {
                return (
                    scheme.to_string(),
                    authority.to_string(),
                    format!("/{bucket}"),
                );
            }
            return (
                scheme.to_string(),
                format!("{bucket}.{authority}"),
                String::new(),
            );
        }

        let suffix = dns_suffix_for_region(&self.region);
        if self.force_path_style || !is_virtual_host_compatible_bucket(bucket) {
            (
                "https".to_string(),
                format!("s3.{}.{suffix}", self.region),
                format!("/{bucket}"),
            )
        } else {
            (
                "https".to_string(),
                format!("{bucket}.s3.{}.{suffix}", self.region),
                String::new(),
            )
        }
    }

    pub(crate) fn cloudfront_target(&self) -> (&'static str, &'static str) {
        if self.region.starts_with("cn-") {
            (
                "cloudfront.cn-northwest-1.amazonaws.com.cn",
                "cn-northwest-1",
            )
        } else {
            ("cloudfront.amazonaws.com", "us-east-1")
        }
    }
}

fn dns_suffix_for_region(region: &str) -> &'static str {
    if region.starts_with("cn-") {
        "amazonaws.com.cn"
    } else if region.starts_with("eusc-") {
        "amazonaws.eu"
    } else if region.starts_with("us-iso-") {
        "c2s.ic.gov"
    } else if region.starts_with("us-isob-") {
        "sc2s.sgov.gov"
    } else if region.starts_with("eu-isoe-") {
        "cloud.adc-e.uk"
    } else if region.starts_with("us-isof-") {
        "csp.hci.ic.gov"
    } else {
        "amazonaws.com"
    }
}

fn is_virtual_host_compatible_bucket(bucket: &str) -> bool {
    !bucket.is_empty()
        && !bucket.contains('.')
        && bucket
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

#[cfg(test)]
mod tests {
    use super::dns_suffix_for_region;

    #[test]
    fn resolves_dns_suffixes_for_all_aws_partitions() {
        assert_eq!(dns_suffix_for_region("us-east-1"), "amazonaws.com");
        assert_eq!(dns_suffix_for_region("us-gov-west-1"), "amazonaws.com");
        assert_eq!(dns_suffix_for_region("cn-north-1"), "amazonaws.com.cn");
        assert_eq!(dns_suffix_for_region("eusc-de-east-1"), "amazonaws.eu");
        assert_eq!(dns_suffix_for_region("us-iso-east-1"), "c2s.ic.gov");
        assert_eq!(dns_suffix_for_region("us-isob-east-1"), "sc2s.sgov.gov");
        assert_eq!(dns_suffix_for_region("eu-isoe-west-1"), "cloud.adc-e.uk");
        assert_eq!(dns_suffix_for_region("us-isof-south-1"), "csp.hci.ic.gov");
    }
}
