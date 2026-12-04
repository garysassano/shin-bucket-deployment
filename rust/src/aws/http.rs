use std::collections::HashMap;
#[cfg(any(test, feature = "bench-internals"))]
use std::collections::VecDeque;
use std::error::Error as StdError;
use std::future::Future;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use bytes::Bytes;
use http::{Request, Response, Uri};
use http_body::{Body, Frame, SizeHint};
use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt, Empty, Full};
use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::Client as HyperClient;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::client::legacy::connect::dns::Name;
use hyper_util::rt::TokioExecutor;
use rustls::client::Resumption;
use tower_service::Service;

use super::error::{AwsError, DispatchFailureKind};

pub(crate) type BoxError = Box<dyn StdError + Send + Sync>;

const DNS_CACHE_TTL: Duration = Duration::from_secs(5);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const POOL_IDLE_TIMEOUT: Duration = Duration::from_secs(90);
const POOL_MAX_IDLE_PER_HOST: usize = 256;

/// Unified HTTP body supporting zero-overhead in-memory `Bytes` payloads (`Full<Bytes>`)
/// and arbitrary streaming `http_body::Body` implementations.
pub(crate) struct HttpBody {
    inner: BoxBody<Bytes, BoxError>,
}

impl HttpBody {
    pub(crate) fn empty() -> Self {
        Self {
            inner: BoxBody::new(Empty::new().map_err(|never| match never {})),
        }
    }

    pub(crate) fn from_bytes(bytes: impl Into<Bytes>) -> Self {
        let bytes: Bytes = bytes.into();
        if bytes.is_empty() {
            return Self::empty();
        }
        Self {
            inner: BoxBody::new(Full::new(bytes).map_err(|never| match never {})),
        }
    }

    pub(crate) fn from_body<B>(body: B) -> Self
    where
        B: Body<Data = Bytes> + Send + Sync + 'static,
        B::Error: Into<BoxError>,
    {
        Self {
            inner: BoxBody::new(body.map_err(Into::into)),
        }
    }

    pub(crate) async fn collect_bytes(self) -> Result<Bytes, BoxError> {
        self.inner
            .collect()
            .await
            .map(http_body_util::Collected::to_bytes)
    }
}

impl From<Bytes> for HttpBody {
    fn from(bytes: Bytes) -> Self {
        Self::from_bytes(bytes)
    }
}

impl From<Vec<u8>> for HttpBody {
    fn from(bytes: Vec<u8>) -> Self {
        Self::from_bytes(bytes)
    }
}

impl From<&'static [u8]> for HttpBody {
    fn from(bytes: &'static [u8]) -> Self {
        Self::from_bytes(Bytes::from_static(bytes))
    }
}

impl From<&'static str> for HttpBody {
    fn from(value: &'static str) -> Self {
        Self::from_bytes(Bytes::from_static(value.as_bytes()))
    }
}

impl From<String> for HttpBody {
    fn from(value: String) -> Self {
        Self::from_bytes(Bytes::from(value))
    }
}

impl Body for HttpBody {
    type Data = Bytes;
    type Error = BoxError;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        Pin::new(&mut self.inner).poll_frame(cx)
    }

    fn is_end_stream(&self) -> bool {
        self.inner.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.inner.size_hint()
    }
}

/// DNS resolver that caches host lookups for 5 seconds and rotates returned IPs across
/// connections so parallel S3 transfers spread across all front-end servers instead of
/// pinning to the first DNS record.
#[derive(Clone, Default)]
struct MultiIpResolver {
    cache: Arc<Mutex<HashMap<String, CachedAddrs>>>,
}

struct CachedAddrs {
    addrs: Vec<SocketAddr>,
    fetched_at: Instant,
    next: AtomicUsize,
}

impl Service<Name> for MultiIpResolver {
    type Response = std::vec::IntoIter<SocketAddr>;
    type Error = std::io::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, name: Name) -> Self::Future {
        let host = name.as_str().to_string();
        let cache = Arc::clone(&self.cache);
        Box::pin(async move {
            {
                let guard = cache
                    .lock()
                    .expect("DNS cache mutex should not be poisoned");
                if let Some(entry) = guard.get(&host)
                    && entry.fetched_at.elapsed() < DNS_CACHE_TTL
                    && !entry.addrs.is_empty()
                {
                    let offset = entry.next.fetch_add(1, Ordering::Relaxed) % entry.addrs.len();
                    let mut rotated = Vec::with_capacity(entry.addrs.len());
                    rotated.extend_from_slice(&entry.addrs[offset..]);
                    rotated.extend_from_slice(&entry.addrs[..offset]);
                    return Ok(rotated.into_iter());
                }
            }

            let resolved: Vec<SocketAddr> =
                tokio::net::lookup_host((host.as_str(), 0)).await?.collect();
            if resolved.is_empty() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    format!("DNS lookup returned no addresses for {host}"),
                ));
            }
            let start = fastrand::usize(..resolved.len());
            let mut rotated = Vec::with_capacity(resolved.len());
            rotated.extend_from_slice(&resolved[start..]);
            rotated.extend_from_slice(&resolved[..start]);

            let mut guard = cache
                .lock()
                .expect("DNS cache mutex should not be poisoned");
            guard.insert(
                host,
                CachedAddrs {
                    addrs: resolved,
                    fetched_at: Instant::now(),
                    next: AtomicUsize::new(start.wrapping_add(1)),
                },
            );
            Ok(rotated.into_iter())
        })
    }
}

#[derive(Clone)]
pub(crate) struct HttpClient {
    inner: HttpClientInner,
}

#[cfg(any(test, feature = "bench-internals"))]
type RequestHandler = Arc<dyn Fn(&RecordedRequest) -> Response<HttpBody> + Send + Sync>;

#[derive(Clone)]
enum HttpClientInner {
    Live(HyperClient<HttpsConnector<HttpConnector<MultiIpResolver>>, HttpBody>),
    #[cfg(any(test, feature = "bench-internals"))]
    Replay(StaticReplayClient),
    #[cfg(any(test, feature = "bench-internals"))]
    Handler(RequestHandler),
}

impl HttpClient {
    pub(crate) fn new_live() -> Result<Self, AwsError> {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let root_store =
            rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let mut tls_config = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|err| {
                AwsError::ConstructionFailure(format!("failed to configure TLS versions: {err}"))
            })?
            .with_root_certificates(root_store)
            .with_no_client_auth();
        // Share TLS 1.3 session tickets across parallel connections to avoid 64+ full
        // ECDHE handshakes on cold-start transfer bursts.
        tls_config.resumption = Resumption::in_memory_sessions(512);

        let mut http = HttpConnector::new_with_resolver(MultiIpResolver::default());
        http.enforce_http(false);
        http.set_nodelay(true);
        http.set_connect_timeout(Some(CONNECT_TIMEOUT));

        let https = hyper_rustls::HttpsConnectorBuilder::new()
            .with_tls_config(tls_config)
            .https_or_http()
            .enable_http1()
            .wrap_connector(http);

        let client = HyperClient::builder(TokioExecutor::new())
            .pool_idle_timeout(POOL_IDLE_TIMEOUT)
            .pool_max_idle_per_host(POOL_MAX_IDLE_PER_HOST)
            .build(https);

        Ok(Self {
            inner: HttpClientInner::Live(client),
        })
    }

    #[cfg(any(test, feature = "bench-internals"))]
    pub(crate) fn from_replay(replay: StaticReplayClient) -> Self {
        Self {
            inner: HttpClientInner::Replay(replay),
        }
    }

    #[cfg(any(test, feature = "bench-internals"))]
    pub(crate) fn from_handler<F>(handler: F) -> Self
    where
        F: Fn(&RecordedRequest) -> Response<HttpBody> + Send + Sync + 'static,
    {
        Self {
            inner: HttpClientInner::Handler(Arc::new(handler)),
        }
    }

    pub(crate) async fn send(
        &self,
        request: Request<HttpBody>,
    ) -> Result<Response<HttpBody>, AwsError> {
        match &self.inner {
            HttpClientInner::Live(client) => {
                let response = client
                    .request(request)
                    .await
                    .map_err(classify_hyper_error)?;
                Ok(response.map(HttpBody::from_body))
            }
            #[cfg(any(test, feature = "bench-internals"))]
            HttpClientInner::Replay(replay) => replay.send(request).await,
            #[cfg(any(test, feature = "bench-internals"))]
            HttpClientInner::Handler(handler) => {
                let (parts, body) = request.into_parts();
                let collected =
                    body.collect_bytes()
                        .await
                        .map_err(|err| AwsError::DispatchFailure {
                            kind: DispatchFailureKind::User,
                            message: err.to_string(),
                        })?;
                let recorded = RecordedRequest {
                    method: parts.method,
                    uri: parts.uri,
                    headers: parts.headers,
                    body: collected,
                };
                Ok(handler(&recorded))
            }
        }
    }

    pub(crate) async fn send_with_timeout(
        &self,
        request: Request<HttpBody>,
        timeout: Duration,
    ) -> Result<Response<HttpBody>, AwsError> {
        match tokio::time::timeout(timeout, self.send(request)).await {
            Ok(result) => result,
            Err(_) => Err(AwsError::TimeoutError(format!(
                "HTTP request timed out after {} ms",
                timeout.as_millis()
            ))),
        }
    }
}

fn classify_hyper_error(error: hyper_util::client::legacy::Error) -> AwsError {
    let message = sanitize_hyper_error_message(&error);
    if error.is_connect() {
        let is_timeout = error
            .source()
            .is_some_and(|src| src.to_string().to_ascii_lowercase().contains("timed out"));
        return AwsError::DispatchFailure {
            kind: if is_timeout {
                DispatchFailureKind::Timeout
            } else {
                DispatchFailureKind::Io
            },
            message,
        };
    }
    if error
        .source()
        .and_then(|src| src.downcast_ref::<hyper::Error>())
        .is_some_and(|err| err.is_body_write_aborted() || err.is_user())
    {
        return AwsError::DispatchFailure {
            kind: DispatchFailureKind::User,
            message,
        };
    }
    AwsError::DispatchFailure {
        kind: DispatchFailureKind::Io,
        message,
    }
}

/// Formats a hyper client error while stripping any URL query parameters that might hold
/// presigned callback signatures.
fn sanitize_hyper_error_message(error: &hyper_util::client::legacy::Error) -> String {
    let mut parts = vec![error.to_string()];
    let mut current: Option<&dyn StdError> = error.source();
    while let Some(source) = current {
        let text = source.to_string();
        if !text.contains("X-Amz-Signature") && !text.contains("Signature=") {
            parts.push(text);
        }
        current = source.source();
    }
    parts.join(": ")
}

pub(crate) fn build_uri(
    scheme: &str,
    authority: &str,
    canonical_uri: &str,
    canonical_query: &str,
) -> Result<Uri, AwsError> {
    let raw = if canonical_query.is_empty() {
        format!("{scheme}://{authority}{canonical_uri}")
    } else {
        format!("{scheme}://{authority}{canonical_uri}?{canonical_query}")
    };
    raw.parse::<Uri>()
        .map_err(|err| AwsError::ConstructionFailure(format!("invalid request URI: {err}")))
}

#[cfg(any(test, feature = "bench-internals"))]
#[allow(dead_code)]
pub(crate) struct ReplayEvent {
    outcome: ReplayOutcome,
}

#[cfg(any(test, feature = "bench-internals"))]
#[allow(dead_code)]
enum ReplayOutcome {
    Response(Response<HttpBody>),
    Error(AwsError),
}

#[cfg(any(test, feature = "bench-internals"))]
#[allow(dead_code)]
impl ReplayEvent {
    pub(crate) fn new(_expected_request: Request<HttpBody>, response: Response<HttpBody>) -> Self {
        Self {
            outcome: ReplayOutcome::Response(response),
        }
    }

    pub(crate) fn error(error: AwsError) -> Self {
        Self {
            outcome: ReplayOutcome::Error(error),
        }
    }
}

#[cfg(any(test, feature = "bench-internals"))]
#[derive(Clone)]
pub(crate) struct StaticReplayClient {
    state: Arc<Mutex<ReplayState>>,
}

#[cfg(any(test, feature = "bench-internals"))]
struct ReplayState {
    events: VecDeque<ReplayEvent>,
    recorded: Vec<RecordedRequest>,
}

#[cfg(any(test, feature = "bench-internals"))]
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub(crate) struct RecordedRequest {
    method: http::Method,
    uri: Uri,
    headers: http::HeaderMap,
    body: Bytes,
}

#[cfg(any(test, feature = "bench-internals"))]
#[derive(Clone, Copy)]
pub(crate) struct RecordedHeaders<'a>(&'a http::HeaderMap);

#[cfg(any(test, feature = "bench-internals"))]
#[allow(dead_code)]
impl<'a> RecordedHeaders<'a> {
    pub(crate) fn get(&self, name: impl AsRef<str>) -> Option<&'a str> {
        self.0
            .get(name.as_ref())
            .and_then(|value| value.to_str().ok())
    }

    pub(crate) fn contains_key(&self, name: impl AsRef<str>) -> bool {
        self.0.contains_key(name.as_ref())
    }
}

#[cfg(any(test, feature = "bench-internals"))]
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub(crate) struct RecordedBody<'a>(&'a [u8]);

#[cfg(any(test, feature = "bench-internals"))]
#[allow(dead_code)]
impl<'a> RecordedBody<'a> {
    pub(crate) fn bytes(&self) -> Option<&'a [u8]> {
        Some(self.0)
    }
}

#[cfg(any(test, feature = "bench-internals"))]
#[allow(dead_code)]
impl RecordedRequest {
    pub(crate) fn method(&self) -> &str {
        self.method.as_str()
    }

    pub(crate) fn uri(&self) -> String {
        self.uri.to_string()
    }

    pub(crate) fn headers(&self) -> RecordedHeaders<'_> {
        RecordedHeaders(&self.headers)
    }

    pub(crate) fn body(&self) -> RecordedBody<'_> {
        RecordedBody(self.body.as_ref())
    }

    pub(crate) fn body_bytes(&self) -> &Bytes {
        &self.body
    }
}

#[cfg(any(test, feature = "bench-internals"))]
#[allow(dead_code)]
impl StaticReplayClient {
    pub(crate) fn new(events: Vec<ReplayEvent>) -> Self {
        Self {
            state: Arc::new(Mutex::new(ReplayState {
                events: events.into(),
                recorded: Vec::new(),
            })),
        }
    }

    pub(crate) fn actual_requests(&self) -> std::vec::IntoIter<RecordedRequest> {
        self.state
            .lock()
            .expect("replay client mutex should not be poisoned")
            .recorded
            .clone()
            .into_iter()
    }

    async fn send(&self, request: Request<HttpBody>) -> Result<Response<HttpBody>, AwsError> {
        let (parts, body) = request.into_parts();
        let collected = body
            .collect_bytes()
            .await
            .map_err(|err| AwsError::DispatchFailure {
                kind: DispatchFailureKind::User,
                message: err.to_string(),
            })?;
        let next = {
            let mut state = self
                .state
                .lock()
                .expect("replay client mutex should not be poisoned");
            state.recorded.push(RecordedRequest {
                method: parts.method,
                uri: parts.uri,
                headers: parts.headers,
                body: collected,
            });
            state.events.pop_front()
        };
        match next {
            Some(event) => match event.outcome {
                ReplayOutcome::Response(response) => Ok(response),
                ReplayOutcome::Error(error) => Err(error),
            },
            None => Err(AwsError::DispatchFailure {
                kind: DispatchFailureKind::Other,
                message: "static replay client ran out of scripted responses".to_string(),
            }),
        }
    }
}
