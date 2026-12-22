use std::collections::HashMap;
use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use bytes::Bytes;
use http::header::{
    CONTENT_LENGTH, CONTENT_TYPE, ETAG, HeaderName, HeaderValue, IF_MATCH, IF_NONE_MATCH, RANGE,
};
use http::{HeaderMap, Method, Request, Response};
use md5::{Digest as Md5Digest, Md5};
use quick_xml::Reader;
use quick_xml::events::Event;

use crate::s3::retry::{capped_exponential_backoff_millis, full_jitter_delay};

use super::credentials::AwsConfig;
use super::error::AwsError;
use super::http::{HttpBody, HttpClient, build_uri};
use super::sigv4::{
    EMPTY_SHA256_HEX, SigV4Signer, UNSIGNED_PAYLOAD, build_canonical_query, sha256_hex, uri_encode,
};

const CONTENT_MD5: HeaderName = HeaderName::from_static("content-md5");
const X_AMZ_CHECKSUM_CRC32: HeaderName = HeaderName::from_static("x-amz-checksum-crc32");
const X_AMZ_CHECKSUM_ALGORITHM: HeaderName = HeaderName::from_static("x-amz-checksum-algorithm");
const X_AMZ_CHECKSUM_TYPE: HeaderName = HeaderName::from_static("x-amz-checksum-type");
const X_AMZ_COPY_SOURCE: HeaderName = HeaderName::from_static("x-amz-copy-source");
const X_AMZ_COPY_SOURCE_IF_MATCH: HeaderName =
    HeaderName::from_static("x-amz-copy-source-if-match");
const X_AMZ_METADATA_DIRECTIVE: HeaderName = HeaderName::from_static("x-amz-metadata-directive");
const X_AMZ_SERVER_SIDE_ENCRYPTION: HeaderName =
    HeaderName::from_static("x-amz-server-side-encryption");

const READ_RETRY_MAX_ATTEMPTS: usize = 3;
const READ_RETRY_BASE_MS: u64 = 100;
const READ_RETRY_MAX_MS: u64 = 1_000;

#[derive(Clone)]
pub(crate) struct S3Client {
    config: Arc<AwsConfig>,
    signer: Arc<SigV4Signer>,
    http: HttpClient,
}

impl std::fmt::Debug for S3Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("S3Client")
            .field("region", &self.config.region)
            .finish()
    }
}

pub(crate) struct GetObjectOutput {
    pub(crate) etag: Option<String>,
    pub(crate) content_range: Option<String>,
    pub(crate) content_length: Option<u64>,
    pub(crate) body: HttpBody,
}

pub(crate) struct HeadObjectOutput {
    pub(crate) content_length: Option<u64>,
    pub(crate) etag: Option<String>,
    pub(crate) metadata: HashMap<String, String>,
}

pub(crate) struct PutObjectInput<'a> {
    pub(crate) bucket: &'a str,
    pub(crate) key: &'a str,
    pub(crate) content_type: &'a str,
    pub(crate) content_length: u64,
    pub(crate) content_md5_base64: Option<&'a str>,
    pub(crate) content_crc32_base64: Option<&'a str>,
    pub(crate) if_match: Option<&'a str>,
    pub(crate) if_none_match: Option<&'a str>,
    pub(crate) body: HttpBody,
}

pub(crate) struct PutObjectOutput {
    pub(crate) etag: Option<String>,
    pub(crate) server_side_encryption: Option<String>,
}

pub(crate) struct CopyObjectInput<'a> {
    pub(crate) bucket: &'a str,
    pub(crate) key: &'a str,
    pub(crate) copy_source: &'a str,
    pub(crate) copy_source_if_match: &'a str,
    pub(crate) content_type: &'a str,
    pub(crate) metadata_key: &'a str,
    pub(crate) metadata_value: &'a str,
    pub(crate) if_match: Option<&'a str>,
    pub(crate) if_none_match: Option<&'a str>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ListedObject {
    pub(crate) key: Option<String>,
    pub(crate) etag: Option<String>,
    pub(crate) size: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ListObjectsV2Output {
    pub(crate) is_truncated: bool,
    pub(crate) contents: Vec<ListedObject>,
}

#[derive(Clone, Debug)]
pub(crate) struct DeleteObjectTarget<'a> {
    pub(crate) key: &'a str,
    pub(crate) etag: Option<&'a str>,
}

#[derive(Clone, Debug)]
pub(crate) struct DeleteErrorEntry {
    pub(crate) key: Option<String>,
    pub(crate) code: Option<String>,
    pub(crate) message: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct DeleteObjectsOutput {
    pub(crate) errors: Vec<DeleteErrorEntry>,
}

impl S3Client {
    pub(crate) fn new(config: Arc<AwsConfig>, http: HttpClient) -> Self {
        let signer = Arc::new(SigV4Signer::new(
            config.credentials.clone(),
            config.region.clone(),
            "s3",
        ));
        Self {
            config,
            signer,
            http,
        }
    }

    pub(crate) async fn get_object_range(
        &self,
        bucket: &str,
        key: &str,
        range: &str,
        if_match: Option<&str>,
    ) -> Result<GetObjectOutput, AwsError> {
        let mut headers = HeaderMap::new();
        headers.insert(RANGE, header_value("range", range)?);
        if let Some(etag) = if_match {
            headers.insert(IF_MATCH, header_value("if-match", etag)?);
        }
        let response = self
            .send_signed(
                Method::GET,
                bucket,
                Some(key),
                &[],
                headers,
                EMPTY_SHA256_HEX,
                HttpBody::empty(),
            )
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(parse_s3_error_response(response).await);
        }
        let etag = header_str(response.headers(), &ETAG).map(ToOwned::to_owned);
        let content_range =
            header_str(response.headers(), &http::header::CONTENT_RANGE).map(ToOwned::to_owned);
        let content_length = header_str(response.headers(), &CONTENT_LENGTH)
            .and_then(|value| value.parse::<u64>().ok());
        Ok(GetObjectOutput {
            etag,
            content_range,
            content_length,
            body: response.into_body(),
        })
    }

    pub(crate) async fn head_object(
        &self,
        bucket: &str,
        key: &str,
        with_retries: bool,
    ) -> Result<HeadObjectOutput, AwsError> {
        let max_attempts = if with_retries {
            READ_RETRY_MAX_ATTEMPTS
        } else {
            1
        };
        for attempt in 1..=max_attempts {
            match self.head_object_once(bucket, key).await {
                Ok(output) => return Ok(output),
                Err(error)
                    if error.is_retryable_status_or_transport() && attempt < max_attempts =>
                {
                    sleep_read_retry(attempt).await;
                }
                Err(error) => return Err(error),
            }
        }
        unreachable!("loop always returns on final attempt")
    }

    async fn head_object_once(
        &self,
        bucket: &str,
        key: &str,
    ) -> Result<HeadObjectOutput, AwsError> {
        let response = self
            .send_signed(
                Method::HEAD,
                bucket,
                Some(key),
                &[],
                HeaderMap::new(),
                EMPTY_SHA256_HEX,
                HttpBody::empty(),
            )
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(parse_s3_error_response(response).await);
        }
        let content_length = header_str(response.headers(), &CONTENT_LENGTH)
            .and_then(|value| value.parse::<u64>().ok());
        let etag = header_str(response.headers(), &ETAG).map(ToOwned::to_owned);
        let mut metadata = HashMap::new();
        for (name, value) in response.headers() {
            if let Some(meta_key) = name.as_str().strip_prefix("x-amz-meta-")
                && let Ok(meta_val) = value.to_str()
            {
                metadata.insert(meta_key.to_ascii_lowercase(), meta_val.to_string());
            }
        }
        Ok(HeadObjectOutput {
            content_length,
            etag,
            metadata,
        })
    }

    pub(crate) async fn put_object(
        &self,
        input: PutObjectInput<'_>,
    ) -> Result<PutObjectOutput, AwsError> {
        let mut headers = HeaderMap::new();
        headers.insert(
            CONTENT_TYPE,
            header_value("content-type", input.content_type)?,
        );
        headers.insert(
            CONTENT_LENGTH,
            header_value("content-length", &input.content_length.to_string())?,
        );
        if let Some(md5) = input.content_md5_base64 {
            headers.insert(CONTENT_MD5, header_value("content-md5", md5)?);
        } else if let Some(crc32) = input.content_crc32_base64 {
            headers.insert(
                X_AMZ_CHECKSUM_CRC32,
                header_value("x-amz-checksum-crc32", crc32)?,
            );
        }
        if let Some(etag) = input.if_match {
            headers.insert(IF_MATCH, header_value("if-match", etag)?);
        }
        if let Some(none_match) = input.if_none_match {
            headers.insert(IF_NONE_MATCH, header_value("if-none-match", none_match)?);
        }
        let response = self
            .send_signed(
                Method::PUT,
                input.bucket,
                Some(input.key),
                &[],
                headers,
                UNSIGNED_PAYLOAD,
                input.body,
            )
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(parse_s3_error_response(response).await);
        }
        let etag = header_str(response.headers(), &ETAG).map(ToOwned::to_owned);
        let server_side_encryption =
            header_str(response.headers(), &X_AMZ_SERVER_SIDE_ENCRYPTION).map(ToOwned::to_owned);
        // Drain any empty response body so hyper returns the connection to the keep-alive pool.
        let _ = response.into_body().collect_bytes().await;
        Ok(PutObjectOutput {
            etag,
            server_side_encryption,
        })
    }

    /// Starts an upload whose parts and completed object are checked against CRC32.
    pub(crate) async fn create_multipart_upload(
        &self,
        bucket: &str,
        key: &str,
        content_type: &str,
        metadata: &[(&str, &str)],
    ) -> Result<String, AwsError> {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, header_value("content-type", content_type)?);
        headers.insert(X_AMZ_CHECKSUM_ALGORITHM, HeaderValue::from_static("CRC32"));
        headers.insert(X_AMZ_CHECKSUM_TYPE, HeaderValue::from_static("FULL_OBJECT"));
        for (meta_key, meta_value) in metadata {
            let meta_name = HeaderName::from_bytes(format!("x-amz-meta-{meta_key}").as_bytes())
                .map_err(|err| {
                    AwsError::ConstructionFailure(format!("invalid metadata header: {err}"))
                })?;
            headers.insert(meta_name, header_value("metadata", meta_value)?);
        }
        let response = self
            .send_signed(
                Method::POST,
                bucket,
                Some(key),
                &[("uploads", "")],
                headers,
                EMPTY_SHA256_HEX,
                HttpBody::empty(),
            )
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(parse_s3_error_response(response).await);
        }
        let body = collect_response_body(status, response.into_body()).await?;
        parse_single_xml_element(&body, b"UploadId").ok_or_else(|| AwsError::ResponseError {
            status,
            message: "CreateMultipartUpload response missing UploadId".to_string(),
        })
    }

    pub(crate) async fn upload_part(
        &self,
        bucket: &str,
        key: &str,
        upload_id: &str,
        part_number: u32,
        crc32_base64: &str,
        body: Bytes,
    ) -> Result<String, AwsError> {
        let part_num_str = part_number.to_string();
        let mut headers = HeaderMap::new();
        headers.insert(
            CONTENT_LENGTH,
            header_value("content-length", &body.len().to_string())?,
        );
        headers.insert(
            X_AMZ_CHECKSUM_CRC32,
            header_value("x-amz-checksum-crc32", crc32_base64)?,
        );
        let response = self
            .send_signed(
                Method::PUT,
                bucket,
                Some(key),
                &[("partNumber", &part_num_str), ("uploadId", upload_id)],
                headers,
                UNSIGNED_PAYLOAD,
                HttpBody::from_bytes(body),
            )
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(parse_s3_error_response(response).await);
        }
        let etag = header_str(response.headers(), &ETAG)
            .map(ToOwned::to_owned)
            .ok_or_else(|| AwsError::ResponseError {
                status,
                message: "UploadPart response missing ETag".to_string(),
            })?;
        let _ = response.into_body().collect_bytes().await;
        Ok(etag)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn complete_multipart_upload(
        &self,
        bucket: &str,
        key: &str,
        upload_id: &str,
        parts: &[(u32, String)],
        crc32_base64: &str,
        if_match: Option<&str>,
        if_none_match: Option<&str>,
    ) -> Result<PutObjectOutput, AwsError> {
        let mut xml = String::with_capacity(parts.len() * 80 + 64);
        xml.push_str("<CompleteMultipartUpload xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\">");
        for (part_number, etag) in parts {
            xml.push_str("<Part><PartNumber>");
            xml.push_str(&part_number.to_string());
            xml.push_str("</PartNumber><ETag>");
            push_xml_escaped(&mut xml, etag);
            xml.push_str("</ETag></Part>");
        }
        xml.push_str("</CompleteMultipartUpload>");
        let body_bytes = Bytes::from(xml);
        let payload_hash = sha256_hex(&body_bytes);

        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/xml"));
        headers.insert(
            CONTENT_LENGTH,
            header_value("content-length", &body_bytes.len().to_string())?,
        );
        headers.insert(
            X_AMZ_CHECKSUM_CRC32,
            header_value("x-amz-checksum-crc32", crc32_base64)?,
        );
        headers.insert(X_AMZ_CHECKSUM_TYPE, HeaderValue::from_static("FULL_OBJECT"));
        if let Some(etag) = if_match {
            headers.insert(IF_MATCH, header_value("if-match", etag)?);
        }
        if let Some(none_match) = if_none_match {
            headers.insert(IF_NONE_MATCH, header_value("if-none-match", none_match)?);
        }

        let response = self
            .send_signed(
                Method::POST,
                bucket,
                Some(key),
                &[("uploadId", upload_id)],
                headers,
                &payload_hash,
                HttpBody::from_bytes(body_bytes),
            )
            .await?;
        let status = response.status().as_u16();
        let sse =
            header_str(response.headers(), &X_AMZ_SERVER_SIDE_ENCRYPTION).map(ToOwned::to_owned);
        if !(200..300).contains(&status) {
            return Err(parse_s3_error_response(response).await);
        }
        let body = collect_response_body(status, response.into_body()).await?;
        // S3 can report an internal failure inside an HTTP 200 CompleteMultipartUpload XML body.
        if let Some(err) = try_parse_embedded_s3_error(status, &body) {
            return Err(err);
        }
        let etag = parse_single_xml_element(&body, b"ETag");
        Ok(PutObjectOutput {
            etag,
            server_side_encryption: sse,
        })
    }

    pub(crate) async fn abort_multipart_upload(
        &self,
        bucket: &str,
        key: &str,
        upload_id: &str,
    ) -> Result<(), AwsError> {
        let response = self
            .send_signed(
                Method::DELETE,
                bucket,
                Some(key),
                &[("uploadId", upload_id)],
                HeaderMap::new(),
                EMPTY_SHA256_HEX,
                HttpBody::empty(),
            )
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(parse_s3_error_response(response).await);
        }
        let _ = response.into_body().collect_bytes().await;
        Ok(())
    }

    pub(crate) async fn copy_object(&self, input: CopyObjectInput<'_>) -> Result<(), AwsError> {
        let mut headers = HeaderMap::new();
        headers.insert(
            X_AMZ_COPY_SOURCE,
            header_value("x-amz-copy-source", input.copy_source)?,
        );
        headers.insert(
            X_AMZ_COPY_SOURCE_IF_MATCH,
            header_value("x-amz-copy-source-if-match", input.copy_source_if_match)?,
        );
        headers.insert(
            X_AMZ_METADATA_DIRECTIVE,
            HeaderValue::from_static("REPLACE"),
        );
        let meta_name =
            HeaderName::from_bytes(format!("x-amz-meta-{}", input.metadata_key).as_bytes())
                .map_err(|err| {
                    AwsError::ConstructionFailure(format!("invalid metadata header: {err}"))
                })?;
        headers.insert(meta_name, header_value("metadata", input.metadata_value)?);
        headers.insert(
            CONTENT_TYPE,
            header_value("content-type", input.content_type)?,
        );
        if let Some(etag) = input.if_match {
            headers.insert(IF_MATCH, header_value("if-match", etag)?);
        }
        if let Some(none_match) = input.if_none_match {
            headers.insert(IF_NONE_MATCH, header_value("if-none-match", none_match)?);
        }
        let response = self
            .send_signed(
                Method::PUT,
                input.bucket,
                Some(input.key),
                &[],
                headers,
                EMPTY_SHA256_HEX,
                HttpBody::empty(),
            )
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(parse_s3_error_response(response).await);
        }
        let body = collect_response_body(status, response.into_body()).await?;
        // S3 CopyObject may return HTTP 200 with an <Error> body when an internal error
        // occurs mid-copy. Always inspect the XML body!
        if let Some(err) = try_parse_embedded_s3_error(status, &body) {
            return Err(err);
        }
        Ok(())
    }

    pub(crate) async fn list_objects_v2(
        &self,
        bucket: &str,
        prefix: Option<&str>,
        start_after: Option<&str>,
        url_encode: bool,
    ) -> Result<ListObjectsV2Output, AwsError> {
        for attempt in 1..=READ_RETRY_MAX_ATTEMPTS {
            match self
                .list_objects_v2_once(bucket, prefix, start_after, url_encode)
                .await
            {
                Ok(output) => return Ok(output),
                Err(error)
                    if error.is_retryable_status_or_transport()
                        && attempt < READ_RETRY_MAX_ATTEMPTS =>
                {
                    sleep_read_retry(attempt).await;
                }
                Err(error) => return Err(error),
            }
        }
        unreachable!("loop always returns on final attempt")
    }

    async fn list_objects_v2_once(
        &self,
        bucket: &str,
        prefix: Option<&str>,
        start_after: Option<&str>,
        url_encode: bool,
    ) -> Result<ListObjectsV2Output, AwsError> {
        let mut query = Vec::with_capacity(4);
        if url_encode {
            query.push(("encoding-type", "url"));
        }
        query.push(("list-type", "2"));
        if let Some(prefix) = prefix {
            query.push(("prefix", prefix));
        }
        if let Some(start_after) = start_after {
            query.push(("start-after", start_after));
        }
        let response = self
            .send_signed(
                Method::GET,
                bucket,
                None,
                &query,
                HeaderMap::new(),
                EMPTY_SHA256_HEX,
                HttpBody::empty(),
            )
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(parse_s3_error_response(response).await);
        }
        let body = collect_response_body(status, response.into_body()).await?;
        parse_list_objects_v2_xml(status, &body)
    }

    pub(crate) async fn delete_objects(
        &self,
        bucket: &str,
        objects: &[DeleteObjectTarget<'_>],
    ) -> Result<DeleteObjectsOutput, AwsError> {
        let mut xml = String::with_capacity(objects.len() * 64 + 96);
        xml.push_str(
            "<Delete xmlns=\"http://s3.amazonaws.com/doc/2006-03-01/\"><Quiet>true</Quiet>",
        );
        for object in objects {
            xml.push_str("<Object><Key>");
            push_xml_escaped(&mut xml, object.key);
            xml.push_str("</Key>");
            if let Some(etag) = object.etag {
                xml.push_str("<ETag>");
                push_xml_escaped(&mut xml, etag);
                xml.push_str("</ETag>");
            }
            xml.push_str("</Object>");
        }
        xml.push_str("</Delete>");
        let body_bytes = Bytes::from(xml);
        let md5_base64 = BASE64_STANDARD.encode(Md5::digest(&body_bytes));
        let payload_hash = sha256_hex(&body_bytes);

        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/xml"));
        headers.insert(
            CONTENT_LENGTH,
            header_value("content-length", &body_bytes.len().to_string())?,
        );
        headers.insert(CONTENT_MD5, header_value("content-md5", &md5_base64)?);

        let response = self
            .send_signed(
                Method::POST,
                bucket,
                None,
                &[("delete", "")],
                headers,
                &payload_hash,
                HttpBody::from_bytes(body_bytes),
            )
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(parse_s3_error_response(response).await);
        }
        let body = collect_response_body(status, response.into_body()).await?;
        parse_delete_objects_xml(status, &body)
    }

    /// Single-object delete used as a fallback for keys containing XML 1.0 illegal
    /// control characters (which S3's batch `DeleteObjects` XML parser rejects with
    /// `400 MalformedXML`).
    pub(crate) async fn delete_object(
        &self,
        bucket: &str,
        key: &str,
        if_match: Option<&str>,
    ) -> Result<(), AwsError> {
        let mut headers = HeaderMap::new();
        if let Some(etag) = if_match {
            headers.insert(IF_MATCH, header_value("if-match", etag)?);
        }
        let response = self
            .send_signed(
                Method::DELETE,
                bucket,
                Some(key),
                &[],
                headers,
                EMPTY_SHA256_HEX,
                HttpBody::empty(),
            )
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(parse_s3_error_response(response).await);
        }
        let _ = response.into_body().collect_bytes().await;
        Ok(())
    }

    pub(crate) async fn get_bucket_tagging(&self, bucket: &str) -> Result<Vec<String>, AwsError> {
        for attempt in 1..=READ_RETRY_MAX_ATTEMPTS {
            match self.get_bucket_tagging_once(bucket).await {
                Ok(keys) => return Ok(keys),
                Err(error)
                    if error.is_retryable_status_or_transport()
                        && attempt < READ_RETRY_MAX_ATTEMPTS =>
                {
                    sleep_read_retry(attempt).await;
                }
                Err(error) => return Err(error),
            }
        }
        unreachable!("loop always returns on final attempt")
    }

    async fn get_bucket_tagging_once(&self, bucket: &str) -> Result<Vec<String>, AwsError> {
        let response = self
            .send_signed(
                Method::GET,
                bucket,
                None,
                &[("tagging", "")],
                HeaderMap::new(),
                EMPTY_SHA256_HEX,
                HttpBody::empty(),
            )
            .await?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(parse_s3_error_response(response).await);
        }
        let body = collect_response_body(status, response.into_body()).await?;
        parse_bucket_tagging_xml(status, &body)
    }

    #[allow(clippy::too_many_arguments)]
    async fn send_signed(
        &self,
        method: Method,
        bucket: &str,
        key: Option<&str>,
        query: &[(&str, &str)],
        mut headers: HeaderMap,
        payload_hash: &str,
        body: HttpBody,
    ) -> Result<Response<HttpBody>, AwsError> {
        let (scheme, authority, path_prefix) = self.config.s3_target(bucket);
        let canonical_uri = match key {
            Some(key) => {
                let encoded_key = uri_encode(key, false);
                let trimmed = encoded_key.trim_start_matches('/');
                if path_prefix.is_empty() {
                    format!("/{trimmed}")
                } else {
                    format!("{path_prefix}/{trimmed}")
                }
            }
            None => {
                if path_prefix.is_empty() {
                    "/".to_string()
                } else {
                    path_prefix
                }
            }
        };

        self.signer.sign_headers(
            &method,
            &authority,
            &canonical_uri,
            query,
            &mut headers,
            payload_hash,
        )?;

        let canonical_query = build_canonical_query(query);
        let uri = build_uri(&scheme, &authority, &canonical_uri, &canonical_query)?;
        let mut builder = Request::builder().method(method).uri(uri);
        for (name, value) in headers {
            if let Some(name) = name {
                builder = builder.header(name, value);
            }
        }
        let request = builder.body(body).map_err(|err| {
            AwsError::ConstructionFailure(format!("failed to build request: {err}"))
        })?;
        self.http.send(request).await
    }
}

async fn sleep_read_retry(attempt: usize) {
    let cap = capped_exponential_backoff_millis(attempt, READ_RETRY_BASE_MS, READ_RETRY_MAX_MS);
    tokio::time::sleep(full_jitter_delay(cap, fastrand::u64(..))).await;
}

fn header_value(name: &str, value: &str) -> Result<HeaderValue, AwsError> {
    HeaderValue::from_str(value)
        .map_err(|err| AwsError::ConstructionFailure(format!("invalid {name} header: {err}")))
}

fn header_str<'a>(headers: &'a HeaderMap, name: &HeaderName) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

async fn collect_response_body(status: u16, body: HttpBody) -> Result<Bytes, AwsError> {
    body.collect_bytes()
        .await
        .map_err(|err| AwsError::ResponseError {
            status,
            message: format!("failed to read S3 response body: {err}"),
        })
}

async fn parse_s3_error_response(response: Response<HttpBody>) -> AwsError {
    let status = response.status().as_u16();
    let header_code = response
        .headers()
        .get("x-amzn-errortype")
        .and_then(|value| value.to_str().ok())
        .map(ToOwned::to_owned);
    let body = response
        .into_body()
        .collect_bytes()
        .await
        .unwrap_or_default();
    if let Some((code, message)) = parse_xml_error_fields(&body) {
        return AwsError::ServiceError {
            status,
            code: code
                .or(header_code)
                .or_else(|| default_s3_error_code(status)),
            message,
        };
    }
    AwsError::ServiceError {
        status,
        code: header_code.or_else(|| default_s3_error_code(status)),
        message: (!body.is_empty()).then(|| String::from_utf8_lossy(&body).into_owned()),
    }
}

fn default_s3_error_code(status: u16) -> Option<String> {
    match status {
        400 => Some("BadRequest".to_string()),
        403 => Some("AccessDenied".to_string()),
        404 => Some("NotFound".to_string()),
        409 => Some("ConditionalRequestConflict".to_string()),
        412 => Some("PreconditionFailed".to_string()),
        429 => Some("TooManyRequestsException".to_string()),
        500 => Some("InternalError".to_string()),
        503 => Some("SlowDown".to_string()),
        _ => None,
    }
}

fn try_parse_embedded_s3_error(status: u16, body: &[u8]) -> Option<AwsError> {
    let mut reader = Reader::from_reader(body);
    let mut buf = Vec::new();
    let mut is_error_root = false;
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                is_error_root = e.local_name().as_ref() == b"Error";
                break;
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(_) => return None,
        }
        buf.clear();
    }
    if !is_error_root {
        return None;
    }
    let (code, message) = parse_xml_error_fields(body)?;
    Some(AwsError::ServiceError {
        status,
        code,
        message,
    })
}

pub(crate) fn parse_xml_error_fields(body: &[u8]) -> Option<(Option<String>, Option<String>)> {
    if body.is_empty() {
        return None;
    }
    let mut reader = Reader::from_reader(body);
    let mut buf = Vec::new();
    let mut current: Option<&'static str> = None;
    let mut code: Option<String> = None;
    let mut message: Option<String> = None;
    let mut saw_error = false;
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => match e.local_name().as_ref() {
                b"Error" => saw_error = true,
                b"Code" if saw_error => current = Some("code"),
                b"Message" if saw_error => current = Some("message"),
                _ => {}
            },
            Ok(Event::End(_)) => current = None,
            Ok(Event::Text(e)) => {
                if let Some(field) = current
                    && let Ok(text) = e.decode()
                {
                    let unescaped = quick_xml::escape::unescape(&text)
                        .map(|cow| cow.into_owned())
                        .unwrap_or_else(|_| text.into_owned());
                    match field {
                        "code" => code.get_or_insert_with(String::new).push_str(&unescaped),
                        "message" => message.get_or_insert_with(String::new).push_str(&unescaped),
                        _ => {}
                    }
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(_) => return None,
        }
        buf.clear();
    }
    saw_error.then_some((code, message))
}

fn parse_single_xml_element(body: &[u8], tag: &[u8]) -> Option<String> {
    let mut reader = Reader::from_reader(body);
    let mut buf = Vec::new();
    let mut in_tag = false;
    let mut value = String::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) if e.local_name().as_ref() == tag => in_tag = true,
            Ok(Event::End(e)) if e.local_name().as_ref() == tag => {
                return Some(value);
            }
            Ok(Event::Text(e)) if in_tag => {
                if let Ok(text) = e.decode() {
                    let unescaped = quick_xml::escape::unescape(&text)
                        .map(|cow| cow.into_owned())
                        .unwrap_or_else(|_| text.into_owned());
                    value.push_str(&unescaped);
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(_) => return None,
        }
        buf.clear();
    }
    None
}

fn parse_list_objects_v2_xml(status: u16, body: &[u8]) -> Result<ListObjectsV2Output, AwsError> {
    let mut reader = Reader::from_reader(body);
    let mut buf = Vec::new();
    let mut output = ListObjectsV2Output::default();
    let mut in_contents = false;
    let mut current_object = ListedObject::default();
    let mut current_field: Option<&'static str> = None;
    let mut text_acc = String::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let name = e.local_name();
                match name.as_ref() {
                    b"Contents" => {
                        in_contents = true;
                        current_object = ListedObject::default();
                    }
                    b"IsTruncated" if !in_contents => {
                        current_field = Some("is_truncated");
                        text_acc.clear();
                    }
                    b"Key" if in_contents => {
                        current_field = Some("key");
                        text_acc.clear();
                    }
                    b"ETag" if in_contents => {
                        current_field = Some("etag");
                        text_acc.clear();
                    }
                    b"Size" if in_contents => {
                        current_field = Some("size");
                        text_acc.clear();
                    }
                    _ => {}
                }
            }
            Ok(Event::End(e)) => {
                let name = e.local_name();
                if name.as_ref() == b"Contents" && in_contents {
                    in_contents = false;
                    output.contents.push(std::mem::take(&mut current_object));
                } else if let Some(field) = current_field.take() {
                    match field {
                        "is_truncated" => output.is_truncated = text_acc.trim() == "true",
                        "key" => current_object.key = Some(std::mem::take(&mut text_acc)),
                        "etag" => current_object.etag = Some(std::mem::take(&mut text_acc)),
                        "size" => current_object.size = text_acc.trim().parse::<u64>().ok(),
                        _ => {}
                    }
                    text_acc.clear();
                }
            }
            Ok(Event::Text(e)) if current_field.is_some() => {
                let decoded = e.decode().map_err(|err| AwsError::ResponseError {
                    status,
                    message: format!("invalid UTF-8 in ListObjectsV2 XML: {err}"),
                })?;
                let unescaped = quick_xml::escape::unescape(&decoded).map_err(|err| {
                    AwsError::ResponseError {
                        status,
                        message: format!("invalid XML entity in ListObjectsV2: {err}"),
                    }
                })?;
                if contains_xml_1_0_illegal_control_char(&unescaped) {
                    return Err(AwsError::ResponseError {
                        status,
                        message: "illegal XML 1.0 control character in ListObjectsV2 XML"
                            .to_string(),
                    });
                }
                text_acc.push_str(&unescaped);
            }
            Ok(Event::GeneralRef(e)) if current_field.is_some() => {
                let raw = e.decode().map_err(|err| AwsError::ResponseError {
                    status,
                    message: format!("invalid XML entity in ListObjectsV2: {err}"),
                })?;
                append_xml_entity(&mut text_acc, &raw, status)?;
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(err) => {
                return Err(AwsError::ResponseError {
                    status,
                    message: format!("failed to parse ListObjectsV2 XML: {err}"),
                });
            }
        }
        buf.clear();
    }

    Ok(output)
}

fn parse_delete_objects_xml(status: u16, body: &[u8]) -> Result<DeleteObjectsOutput, AwsError> {
    let mut reader = Reader::from_reader(body);
    let mut buf = Vec::new();
    let mut output = DeleteObjectsOutput::default();
    let mut in_error = false;
    let mut current = DeleteErrorEntry {
        key: None,
        code: None,
        message: None,
    };
    let mut field: Option<&'static str> = None;
    let mut text_acc = String::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => match e.local_name().as_ref() {
                b"Error" => {
                    in_error = true;
                    current = DeleteErrorEntry {
                        key: None,
                        code: None,
                        message: None,
                    };
                }
                b"Key" if in_error => {
                    field = Some("key");
                    text_acc.clear();
                }
                b"Code" if in_error => {
                    field = Some("code");
                    text_acc.clear();
                }
                b"Message" if in_error => {
                    field = Some("message");
                    text_acc.clear();
                }
                _ => {}
            },
            Ok(Event::End(e)) => {
                if e.local_name().as_ref() == b"Error" && in_error {
                    in_error = false;
                    output.errors.push(current);
                    current = DeleteErrorEntry {
                        key: None,
                        code: None,
                        message: None,
                    };
                } else if let Some(active) = field.take() {
                    match active {
                        "key" => current.key = Some(std::mem::take(&mut text_acc)),
                        "code" => current.code = Some(std::mem::take(&mut text_acc)),
                        "message" => current.message = Some(std::mem::take(&mut text_acc)),
                        _ => {}
                    }
                    text_acc.clear();
                }
            }
            Ok(Event::Text(e)) if field.is_some() => {
                if let Ok(decoded) = e.decode() {
                    let unescaped = quick_xml::escape::unescape(&decoded)
                        .map(|cow| cow.into_owned())
                        .unwrap_or_else(|_| decoded.into_owned());
                    text_acc.push_str(&unescaped);
                }
            }
            Ok(Event::GeneralRef(e)) if field.is_some() => {
                let raw = e.decode().map_err(|err| AwsError::ResponseError {
                    status,
                    message: format!("invalid XML entity in DeleteObjects: {err}"),
                })?;
                append_xml_entity(&mut text_acc, &raw, status)?;
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(err) => {
                return Err(AwsError::ResponseError {
                    status,
                    message: format!("failed to parse DeleteObjects XML: {err}"),
                });
            }
        }
        buf.clear();
    }

    Ok(output)
}

fn parse_bucket_tagging_xml(status: u16, body: &[u8]) -> Result<Vec<String>, AwsError> {
    let mut reader = Reader::from_reader(body);
    let mut buf = Vec::new();
    let mut keys = Vec::new();
    let mut in_tag = false;
    let mut in_key = false;
    let mut text_acc = String::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => match e.local_name().as_ref() {
                b"Tag" => in_tag = true,
                b"Key" if in_tag => {
                    in_key = true;
                    text_acc.clear();
                }
                _ => {}
            },
            Ok(Event::End(e)) => match e.local_name().as_ref() {
                b"Tag" => in_tag = false,
                b"Key" if in_key => {
                    in_key = false;
                    keys.push(std::mem::take(&mut text_acc));
                }
                _ => {}
            },
            Ok(Event::Text(e)) if in_key => {
                if let Ok(decoded) = e.decode() {
                    let unescaped = quick_xml::escape::unescape(&decoded)
                        .map(|cow| cow.into_owned())
                        .unwrap_or_else(|_| decoded.into_owned());
                    text_acc.push_str(&unescaped);
                }
            }
            Ok(Event::GeneralRef(e)) if in_key => {
                let raw = e.decode().map_err(|err| AwsError::ResponseError {
                    status,
                    message: format!("invalid XML entity in GetBucketTagging: {err}"),
                })?;
                append_xml_entity(&mut text_acc, &raw, status)?;
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(err) => {
                return Err(AwsError::ResponseError {
                    status,
                    message: format!("failed to parse GetBucketTagging XML: {err}"),
                });
            }
        }
        buf.clear();
    }

    Ok(keys)
}

pub(crate) fn push_xml_escaped(output: &mut String, input: &str) {
    for ch in input.chars() {
        match ch {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&apos;"),
            '\r' => output.push_str("&#xD;"),
            '\n' => output.push_str("&#xA;"),
            _ => output.push(ch),
        }
    }
}

fn append_xml_entity(output: &mut String, entity: &str, status: u16) -> Result<(), AwsError> {
    match entity {
        "amp" => output.push('&'),
        "lt" => output.push('<'),
        "gt" => output.push('>'),
        "quot" => output.push('"'),
        "apos" => output.push('\''),
        numeric if numeric.starts_with('#') => {
            let code_point = if let Some(hex) = numeric
                .strip_prefix("#x")
                .or_else(|| numeric.strip_prefix("#X"))
            {
                u32::from_str_radix(hex, 16).ok()
            } else {
                numeric[1..].parse::<u32>().ok()
            };
            let ch =
                code_point
                    .and_then(char::from_u32)
                    .ok_or_else(|| AwsError::ResponseError {
                        status,
                        message: format!("invalid numeric XML character reference `&{entity};`"),
                    })?;
            output.push(ch);
        }
        _ => {
            return Err(AwsError::ResponseError {
                status,
                message: format!("unknown XML entity `&{entity};`"),
            });
        }
    }
    Ok(())
}

/// Returns true when `key` contains a character forbidden in XML 1.0 payloads (`DeleteObjects`).
pub(crate) fn contains_xml_1_0_illegal_control_char(key: &str) -> bool {
    key.chars().any(|ch| {
        let code = ch as u32;
        (code <= 0x1f && !matches!(code, 0x09 | 0x0a | 0x0d)) || matches!(code, 0xfffe | 0xffff)
    })
}

pub(crate) fn md5_hex_to_base64(hex: &str) -> Option<String> {
    if hex.len() != 32 {
        return None;
    }
    let mut raw = [0_u8; 16];
    for (index, byte) in raw.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).ok()?;
    }
    Some(BASE64_STANDARD.encode(raw))
}

pub(crate) fn crc32_to_base64(crc32: u32) -> String {
    BASE64_STANDARD.encode(crc32.to_be_bytes())
}
