mod aws;
mod cloudformation;
mod cloudfront;
mod deadline;
mod deployment;
mod diagnostics;
mod lifecycle;
mod namespace;
mod replace;
mod request;
mod s3;
mod state;
mod util;
#[cfg(test)]
mod wire_contract;

use std::sync::Arc;

use lambda_runtime::{Error, service_fn};
use tracing_subscriber::EnvFilter;

use crate::aws::{AwsConfig, CloudFrontClient, HttpClient, S3Client};
use crate::cloudformation::handle_event;
use crate::state::{AppState, detailed_failure_diagnostics_from_env};

const CALLBACK_SENSITIVE_LOG_TARGETS: &[&str] = &[
    "aws_config",
    "aws_credential_types",
    "aws_runtime",
    "aws_sdk",
    "aws_sigv4",
    "aws_smithy",
    "aws_types",
    "lambda_runtime",
    "lambda_runtime_api_client",
    "reqwest",
    "hyper",
    "hyper_util",
    "h2",
    "rustls",
    "hyper_rustls",
    "tower",
    "tower_http",
];

fn main() -> Result<(), Error> {
    let runtime = build_tokio_runtime()?;
    runtime.block_on(async_main())
}

/// Uses a single-threaded Tokio runtime on fractional-vCPU Lambda tiers (<= 1024 MiB)
/// to avoid cross-thread scheduling and mutex bounce, and a multi-threaded runtime on
/// larger tiers where multiple vCPUs overlap TLS, inflate, and S3 I/O.
fn build_tokio_runtime() -> std::io::Result<tokio::runtime::Runtime> {
    let memory_mb = std::env::var("AWS_LAMBDA_FUNCTION_MEMORY_SIZE")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(2048);
    if memory_mb <= 1024 {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
    } else {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
    }
}

async fn async_main() -> Result<(), Error> {
    tracing_subscriber::fmt()
        .with_env_filter(callback_safe_log_filter()?)
        .without_time()
        .with_ansi(false)
        .init();

    let config = Arc::new(AwsConfig::from_env()?);
    let http = HttpClient::new_live()?;
    let s3 = S3Client::new(Arc::clone(&config), http.clone());
    let cloudfront = CloudFrontClient::new(&config, http.clone());

    let state = Arc::new(AppState {
        source_s3: s3.clone(),
        destination_s3: s3,
        cloudfront,
        http,
        detailed_failure_diagnostics: detailed_failure_diagnostics_from_env()?,
    });

    lambda_runtime::run(service_fn(move |event| {
        let state = state.clone();
        async move { handle_event(state, event).await }
    }))
    .await?;

    Ok(())
}

fn callback_safe_log_filter() -> Result<EnvFilter, tracing_subscriber::filter::ParseError> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    harden_callback_log_targets(filter)
}

fn harden_callback_log_targets(
    mut filter: EnvFilter,
) -> Result<EnvFilter, tracing_subscriber::filter::ParseError> {
    for target in CALLBACK_SENSITIVE_LOG_TARGETS {
        filter = filter.add_directive(format!("{target}=info").parse()?);
    }
    Ok(filter)
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::sync::{Arc, Mutex};

    use tracing_subscriber::EnvFilter;
    use tracing_subscriber::fmt::MakeWriter;
    use tracing_subscriber::layer::SubscriberExt;

    use super::{CALLBACK_SENSITIVE_LOG_TARGETS, harden_callback_log_targets};

    #[derive(Clone, Default)]
    struct TestWriter(Arc<Mutex<Vec<u8>>>);

    struct TestWriterGuard(Arc<Mutex<Vec<u8>>>);

    impl Write for TestWriterGuard {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0
                .lock()
                .expect("test log buffer")
                .extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl<'writer> MakeWriter<'writer> for TestWriter {
        type Writer = TestWriterGuard;

        fn make_writer(&'writer self) -> Self::Writer {
            TestWriterGuard(Arc::clone(&self.0))
        }
    }

    #[test]
    fn production_log_format_has_no_ansi_escapes() {
        let writer = TestWriter::default();
        let subscriber = tracing_subscriber::fmt()
            .with_env_filter(EnvFilter::new("info"))
            .without_time()
            .with_ansi(false)
            .with_writer(writer.clone())
            .finish();

        tracing::subscriber::with_default(subscriber, || {
            tracing::info!(
                summary = "{\"deploymentStatus\":\"success\"}",
                "shin deployment summary"
            );
        });

        let output = writer.0.lock().expect("test log buffer");
        assert!(
            !output.contains(&0x1b),
            "logs must not contain ANSI escapes"
        );
        let output = String::from_utf8(output.clone()).expect("UTF-8 log output");
        assert!(output.contains("shin deployment summary"));
        assert!(output.contains("deploymentStatus"));
    }

    #[test]
    fn ambient_trace_cannot_enable_callback_sensitive_targets() {
        const SECRET: &str = "X-Amz-Signature=callback-secret";
        let writer = TestWriter::default();
        let subscriber = tracing_subscriber::registry()
            .with(
                harden_callback_log_targets(EnvFilter::new(
                    "trace,aws_config=trace,aws_runtime=trace,aws_sdk=trace,aws_smithy=trace,lambda_runtime=trace,reqwest=trace,hyper=trace,hyper_util=trace",
                ))
                .expect("callback-sensitive directives must parse"),
            )
            .with(
                tracing_subscriber::fmt::layer()
                    .without_time()
                    .with_ansi(false)
                    .with_writer(writer.clone()),
            );

        tracing::subscriber::with_default(subscriber, || {
            tracing::trace!(target: "lambda_runtime::runtime", response_url = SECRET, "raw event");
            tracing::trace!(target: "hyper::client", url = SECRET, "HTTP request");
            tracing::trace!(target: "hyper_util::client", response_url = SECRET, "HTTP pool");
            tracing::trace!(target: "shin_bucket_deployment_handler", "provider trace retained");
        });

        let output = String::from_utf8(writer.0.lock().expect("test log buffer").clone())
            .expect("UTF-8 trace output");
        assert!(!output.contains(SECRET));
        assert!(!output.contains("raw event"));
        assert!(!output.contains("HTTP request"));
        assert!(!output.contains("HTTP pool"));
        assert!(output.contains("provider trace retained"));
    }

    #[test]
    fn callback_sensitive_log_targets_form_valid_directives() {
        for target in CALLBACK_SENSITIVE_LOG_TARGETS {
            assert!(
                format!("{target}=info")
                    .parse::<tracing_subscriber::filter::Directive>()
                    .is_ok(),
                "invalid callback-sensitive tracing target: {target}"
            );
        }
    }
}
