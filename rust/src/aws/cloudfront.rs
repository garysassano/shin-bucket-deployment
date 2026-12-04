use std::sync::Arc;

use bytes::Bytes;
use http::header::{CONTENT_LENGTH, CONTENT_TYPE, HeaderValue};
use http::{HeaderMap, Method, Request};
use quick_xml::Reader;
use quick_xml::events::Event;

use super::credentials::AwsConfig;
use super::error::AwsError;
use super::http::{HttpBody, HttpClient, build_uri};
use super::s3::{parse_xml_error_fields, push_xml_escaped};
use super::sigv4::{EMPTY_SHA256_HEX, SigV4Signer, sha256_hex, uri_encode};

#[derive(Clone)]
pub(crate) struct CloudFrontClient {
    host: &'static str,
    signer: Arc<SigV4Signer>,
    http: HttpClient,
}

impl CloudFrontClient {
    pub(crate) fn new(config: &AwsConfig, http: HttpClient) -> Self {
        let (host, signing_region) = config.cloudfront_target();
        let signer = Arc::new(SigV4Signer::new(
            config.credentials.clone(),
            signing_region.to_string(),
            "cloudfront",
        ));
        Self { host, signer, http }
    }

    pub(crate) async fn create_invalidation(
        &self,
        distribution_id: &str,
        caller_reference: &str,
        paths: &[String],
    ) -> Result<String, AwsError> {
        let mut xml = String::with_capacity(paths.len() * 32 + 256);
        xml.push_str(
            "<InvalidationBatch xmlns=\"http://cloudfront.amazonaws.com/doc/2020-05-31/\"><Paths><Quantity>",
        );
        xml.push_str(&paths.len().to_string());
        xml.push_str("</Quantity><Items>");
        for path in paths {
            xml.push_str("<Path>");
            push_xml_escaped(&mut xml, path);
            xml.push_str("</Path>");
        }
        xml.push_str("</Items></Paths><CallerReference>");
        push_xml_escaped(&mut xml, caller_reference);
        xml.push_str("</CallerReference></InvalidationBatch>");

        let body_bytes = Bytes::from(xml);
        let payload_hash = sha256_hex(&body_bytes);
        let canonical_uri = format!(
            "/2020-05-31/distribution/{}/invalidation",
            uri_encode(distribution_id, true)
        );
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/xml"));
        headers.insert(
            CONTENT_LENGTH,
            HeaderValue::from_str(&body_bytes.len().to_string()).map_err(|err| {
                AwsError::ConstructionFailure(format!("invalid content-length: {err}"))
            })?,
        );

        let response = self
            .send_signed(
                Method::POST,
                &canonical_uri,
                headers,
                &payload_hash,
                HttpBody::from_bytes(body_bytes),
            )
            .await?;
        let status = response.status().as_u16();
        let body = response
            .into_body()
            .collect_bytes()
            .await
            .unwrap_or_default();
        if !(200..300).contains(&status) {
            return Err(parse_cloudfront_error(status, &body));
        }
        parse_invalidation_field(&body, b"Id").ok_or_else(|| AwsError::ResponseError {
            status,
            message: "CreateInvalidation response did not include an invalidation id".to_string(),
        })
    }

    pub(crate) async fn get_invalidation_status(
        &self,
        distribution_id: &str,
        invalidation_id: &str,
    ) -> Result<String, AwsError> {
        let canonical_uri = format!(
            "/2020-05-31/distribution/{}/invalidation/{}",
            uri_encode(distribution_id, true),
            uri_encode(invalidation_id, true)
        );
        let response = self
            .send_signed(
                Method::GET,
                &canonical_uri,
                HeaderMap::new(),
                EMPTY_SHA256_HEX,
                HttpBody::empty(),
            )
            .await?;
        let status = response.status().as_u16();
        let body = response
            .into_body()
            .collect_bytes()
            .await
            .unwrap_or_default();
        if !(200..300).contains(&status) {
            return Err(parse_cloudfront_error(status, &body));
        }
        parse_invalidation_field(&body, b"Status").ok_or_else(|| AwsError::ResponseError {
            status,
            message: "GetInvalidation response did not include a status".to_string(),
        })
    }

    async fn send_signed(
        &self,
        method: Method,
        canonical_uri: &str,
        mut headers: HeaderMap,
        payload_hash: &str,
        body: HttpBody,
    ) -> Result<http::Response<HttpBody>, AwsError> {
        self.signer.sign_headers(
            &method,
            self.host,
            canonical_uri,
            &[],
            &mut headers,
            payload_hash,
        )?;
        let uri = build_uri("https", self.host, canonical_uri, "")?;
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

fn parse_cloudfront_error(status: u16, body: &[u8]) -> AwsError {
    if let Some((code, message)) = parse_xml_error_fields(body) {
        return AwsError::ServiceError {
            status,
            code,
            message,
        };
    }
    AwsError::ServiceError {
        status,
        code: None,
        message: (!body.is_empty()).then(|| String::from_utf8_lossy(body).into_owned()),
    }
}

fn parse_invalidation_field(body: &[u8], tag: &[u8]) -> Option<String> {
    let mut reader = Reader::from_reader(body);
    let mut buf = Vec::new();
    let mut in_tag = false;
    let mut value = String::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) if e.local_name().as_ref() == tag => in_tag = true,
            Ok(Event::End(e)) if e.local_name().as_ref() == tag => return Some(value),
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
