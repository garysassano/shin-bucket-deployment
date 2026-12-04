use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use aws_lc_rs::digest::{Context, SHA256};
use aws_lc_rs::hmac::{HMAC_SHA256, Key, sign};
use http::header::{AUTHORIZATION, HOST, HeaderName, HeaderValue};
use http::{HeaderMap, Method};

use crate::util::lower_hex;

use super::credentials::AwsCredentials;
use super::error::AwsError;

pub(crate) const UNSIGNED_PAYLOAD: &str = "UNSIGNED-PAYLOAD";
pub(crate) const EMPTY_SHA256_HEX: &str =
    "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

const X_AMZ_DATE: HeaderName = HeaderName::from_static("x-amz-date");
const X_AMZ_CONTENT_SHA256: HeaderName = HeaderName::from_static("x-amz-content-sha256");
const X_AMZ_SECURITY_TOKEN: HeaderName = HeaderName::from_static("x-amz-security-token");

/// SigV4 signer with a cached daily signing key (`kSigning`).
///
/// A deployment that uploads thousands of objects within a single invocation derives the
/// 4-step HMAC key chain once and performs only one HMAC-SHA256 per signed request.
pub(crate) struct SigV4Signer {
    credentials: AwsCredentials,
    region: String,
    service: &'static str,
    cached_key: Mutex<Option<CachedSigningKey>>,
}

struct CachedSigningKey {
    date_stamp: String,
    key: Key,
}

impl SigV4Signer {
    pub(crate) fn new(credentials: AwsCredentials, region: String, service: &'static str) -> Self {
        Self {
            credentials,
            region,
            service,
            cached_key: Mutex::new(None),
        }
    }

    pub(crate) fn sign_headers(
        &self,
        method: &Method,
        authority: &str,
        canonical_uri: &str,
        query_params: &[(&str, &str)],
        headers: &mut HeaderMap,
        payload_hash: &str,
    ) -> Result<(), AwsError> {
        let now = SystemTime::now();
        let (amz_date, date_stamp) = format_amz_timestamps(now);
        self.sign_headers_at(
            method,
            authority,
            canonical_uri,
            query_params,
            headers,
            payload_hash,
            &amz_date,
            &date_stamp,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn sign_headers_at(
        &self,
        method: &Method,
        authority: &str,
        canonical_uri: &str,
        query_params: &[(&str, &str)],
        headers: &mut HeaderMap,
        payload_hash: &str,
        amz_date: &str,
        date_stamp: &str,
    ) -> Result<(), AwsError> {
        headers.insert(
            HOST,
            HeaderValue::from_str(authority)
                .map_err(|err| AwsError::ConstructionFailure(format!("invalid host: {err}")))?,
        );
        headers.insert(
            X_AMZ_DATE,
            HeaderValue::from_str(amz_date)
                .map_err(|err| AwsError::ConstructionFailure(format!("invalid date: {err}")))?,
        );
        headers.insert(
            X_AMZ_CONTENT_SHA256,
            HeaderValue::from_str(payload_hash).map_err(|err| {
                AwsError::ConstructionFailure(format!("invalid payload hash: {err}"))
            })?,
        );
        if let Some(token) = &self.credentials.session_token {
            headers.insert(
                X_AMZ_SECURITY_TOKEN,
                HeaderValue::from_str(token).map_err(|err| {
                    AwsError::ConstructionFailure(format!("invalid session token: {err}"))
                })?,
            );
        }

        let canonical_query = build_canonical_query(query_params);

        let mut signed_pairs = Vec::<(String, String)>::with_capacity(headers.len());
        for (name, value) in headers.iter() {
            let name_lower = name.as_str().to_ascii_lowercase();
            let value_str = value.to_str().map_err(|err| {
                AwsError::ConstructionFailure(format!(
                    "header `{name_lower}` is not valid ASCII: {err}"
                ))
            })?;
            signed_pairs.push((name_lower, trim_and_collapse_spaces(value_str)));
        }
        signed_pairs.sort_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));

        let mut canonical_headers = String::new();
        let mut signed_headers = String::new();
        let mut idx = 0_usize;
        while idx < signed_pairs.len() {
            let name = &signed_pairs[idx].0;
            if !signed_headers.is_empty() {
                signed_headers.push(';');
            }
            signed_headers.push_str(name);
            canonical_headers.push_str(name);
            canonical_headers.push(':');
            canonical_headers.push_str(&signed_pairs[idx].1);
            idx += 1;
            while idx < signed_pairs.len() && signed_pairs[idx].0 == *name {
                canonical_headers.push(',');
                canonical_headers.push_str(&signed_pairs[idx].1);
                idx += 1;
            }
            canonical_headers.push('\n');
        }

        let mut canonical_request_hash = Context::new(&SHA256);
        canonical_request_hash.update(method.as_str().as_bytes());
        canonical_request_hash.update(b"\n");
        canonical_request_hash.update(canonical_uri.as_bytes());
        canonical_request_hash.update(b"\n");
        canonical_request_hash.update(canonical_query.as_bytes());
        canonical_request_hash.update(b"\n");
        canonical_request_hash.update(canonical_headers.as_bytes());
        canonical_request_hash.update(b"\n");
        canonical_request_hash.update(signed_headers.as_bytes());
        canonical_request_hash.update(b"\n");
        canonical_request_hash.update(payload_hash.as_bytes());
        let canonical_request_digest = lower_hex(canonical_request_hash.finish().as_ref());

        let scope = format!("{date_stamp}/{}/{}/aws4_request", self.region, self.service);
        let string_to_sign =
            format!("AWS4-HMAC-SHA256\n{amz_date}\n{scope}\n{canonical_request_digest}");

        let signature = {
            let mut cache = self
                .cached_key
                .lock()
                .expect("SigV4 signing key cache mutex should not be poisoned");
            let signing_key = match cache.as_ref() {
                Some(entry) if entry.date_stamp == date_stamp => &entry.key,
                _ => {
                    let derived = derive_signing_key(
                        &self.credentials.secret_access_key,
                        date_stamp,
                        &self.region,
                        self.service,
                    );
                    *cache = Some(CachedSigningKey {
                        date_stamp: date_stamp.to_string(),
                        key: derived,
                    });
                    &cache.as_ref().expect("just inserted signing key").key
                }
            };
            lower_hex(sign(signing_key, string_to_sign.as_bytes()).as_ref())
        };

        let authorization = format!(
            "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={signed_headers}, Signature={signature}",
            self.credentials.access_key_id
        );
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&authorization).map_err(|err| {
                AwsError::ConstructionFailure(format!("invalid authorization header: {err}"))
            })?,
        );
        Ok(())
    }
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return EMPTY_SHA256_HEX.to_string();
    }
    let mut context = Context::new(&SHA256);
    context.update(bytes);
    lower_hex(context.finish().as_ref())
}

pub(crate) fn sha256_bytes(bytes: &[u8]) -> [u8; 32] {
    let mut context = Context::new(&SHA256);
    context.update(bytes);
    let digest = context.finish();
    let mut out = [0_u8; 32];
    out.copy_from_slice(digest.as_ref());
    out
}

pub(crate) fn uri_encode(input: &str, encode_slash: bool) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'_' | b'.' | b'~')
            || (!encode_slash && byte == b'/')
        {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push(HEX[(byte >> 4) as usize] as char);
            out.push(HEX[(byte & 0x0f) as usize] as char);
        }
    }
    out
}

pub(crate) fn build_canonical_query(params: &[(&str, &str)]) -> String {
    if params.is_empty() {
        return String::new();
    }
    let mut encoded = params
        .iter()
        .map(|(key, value)| (uri_encode(key, true), uri_encode(value, true)))
        .collect::<Vec<_>>();
    encoded.sort_unstable();
    let mut out = String::new();
    for (index, (key, value)) in encoded.iter().enumerate() {
        if index > 0 {
            out.push('&');
        }
        out.push_str(key);
        out.push('=');
        out.push_str(value);
    }
    out
}

fn derive_signing_key(secret: &str, date_stamp: &str, region: &str, service: &str) -> Key {
    let mut initial = Vec::with_capacity(4 + secret.len());
    initial.extend_from_slice(b"AWS4");
    initial.extend_from_slice(secret.as_bytes());
    let k_date = sign(&Key::new(HMAC_SHA256, &initial), date_stamp.as_bytes());
    let k_region = sign(&Key::new(HMAC_SHA256, k_date.as_ref()), region.as_bytes());
    let k_service = sign(
        &Key::new(HMAC_SHA256, k_region.as_ref()),
        service.as_bytes(),
    );
    let k_signing = sign(&Key::new(HMAC_SHA256, k_service.as_ref()), b"aws4_request");
    Key::new(HMAC_SHA256, k_signing.as_ref())
}

fn trim_and_collapse_spaces(value: &str) -> String {
    let trimmed = value.trim();
    if !trimmed.contains("  ") {
        return trimmed.to_string();
    }
    let mut out = String::with_capacity(trimmed.len());
    let mut prev_space = false;
    for ch in trimmed.chars() {
        if ch == ' ' {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    out
}

/// Formats UTC `YYYYMMDDTHHMMSSZ` and `YYYYMMDD` using Howard Hinnant's civil-from-days
/// algorithm, avoiding a calendar-crate dependency.
fn format_amz_timestamps(time: SystemTime) -> (String, String) {
    let secs = time
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let secs_of_day = secs % 86_400;
    let hour = secs_of_day / 3_600;
    let minute = (secs_of_day % 3_600) / 60;
    let second = secs_of_day % 60;

    let (year, month, day) = civil_from_days(days);
    let date_stamp = format!("{year:04}{month:02}{day:02}");
    let amz_date = format!("{date_stamp}T{hour:02}{minute:02}{second:02}Z");
    (amz_date, date_stamp)
}

fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);
    (year, m as u32, d as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_date_matches_known_utc_timestamps() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(15_849), (2013, 5, 24));
        assert_eq!(civil_from_days(20_000), (2024, 10, 4));
    }

    #[test]
    fn sigv4_matches_aws_s3_get_object_reference_vector() {
        // Official AWS S3 SigV4 test vector:
        // https://docs.aws.amazon.com/AmazonS3/latest/API/sig-v4-header-based-auth.html
        let signer = SigV4Signer::new(
            AwsCredentials {
                access_key_id: "AKIAIOSFODNN7EXAMPLE".to_string(),
                secret_access_key: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".to_string(),
                session_token: None,
            },
            "us-east-1".to_string(),
            "s3",
        );
        let mut headers = HeaderMap::new();
        headers.insert("range", HeaderValue::from_static("bytes=0-9"));
        signer
            .sign_headers_at(
                &Method::GET,
                "examplebucket.s3.amazonaws.com",
                "/test.txt",
                &[],
                &mut headers,
                EMPTY_SHA256_HEX,
                "20130524T000000Z",
                "20130524",
            )
            .expect("signing should succeed");

        assert_eq!(
            headers
                .get(AUTHORIZATION)
                .and_then(|value| value.to_str().ok()),
            Some(
                "AWS4-HMAC-SHA256 Credential=AKIAIOSFODNN7EXAMPLE/20130524/us-east-1/s3/aws4_request, SignedHeaders=host;range;x-amz-content-sha256;x-amz-date, Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
            )
        );
    }
}
