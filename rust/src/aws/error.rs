use std::fmt;

use crate::s3::retry::is_retryable_http_status;
use crate::util::is_throttle_error_code;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DispatchFailureKind {
    Timeout,
    Io,
    User,
    #[allow(dead_code)]
    Other,
}

impl DispatchFailureKind {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Timeout => "timeout",
            Self::Io => "io",
            Self::User => "user",
            Self::Other => "other",
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) enum AwsError {
    ConstructionFailure(String),
    TimeoutError(String),
    DispatchFailure {
        kind: DispatchFailureKind,
        message: String,
    },
    ResponseError {
        status: u16,
        message: String,
    },
    ServiceError {
        status: u16,
        code: Option<String>,
        message: Option<String>,
    },
}

impl AwsError {
    pub(crate) fn service_code(&self) -> Option<&str> {
        match self {
            Self::ServiceError { code, .. } => code.as_deref(),
            _ => None,
        }
    }

    pub(crate) const fn error_kind(&self) -> &'static str {
        match self {
            Self::ConstructionFailure(_) => "ConstructionFailure",
            Self::TimeoutError(_) => "TimeoutError",
            Self::DispatchFailure { .. } => "DispatchFailure",
            Self::ResponseError { .. } => "ResponseError",
            Self::ServiceError { .. } => "ServiceError",
        }
    }

    pub(crate) fn dispatch_failure_kind(&self) -> Option<&'static str> {
        match self {
            Self::DispatchFailure { kind, .. } => Some(kind.as_str()),
            _ => None,
        }
    }

    pub(crate) fn is_retryable_status_or_transport(&self) -> bool {
        match self {
            Self::ServiceError { status, code, .. } => {
                is_retryable_http_status(*status)
                    || code.as_deref().is_some_and(|code| {
                        is_throttle_error_code(code)
                            || matches!(
                                code,
                                "InternalError"
                                    | "RequestTimeout"
                                    | "RequestTimeoutException"
                                    | "ServiceUnavailable"
                            )
                    })
            }
            Self::TimeoutError(_) | Self::DispatchFailure { .. } => true,
            Self::ResponseError { status, .. } => is_retryable_http_status(*status),
            Self::ConstructionFailure(_) => false,
        }
    }
}

impl fmt::Display for AwsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConstructionFailure(msg) => write!(f, "construction failure: {msg}"),
            Self::TimeoutError(msg) => write!(f, "timeout: {msg}"),
            Self::DispatchFailure { kind, message } => {
                write!(f, "dispatch failure ({}): {message}", kind.as_str())
            }
            Self::ResponseError { status, message } => {
                write!(f, "response error (HTTP {status}): {message}")
            }
            Self::ServiceError {
                status,
                code,
                message,
            } => {
                let code = code.as_deref().unwrap_or("UnknownError");
                match message.as_deref() {
                    Some(msg) if !msg.is_empty() => {
                        write!(f, "service error (HTTP {status}, {code}): {msg}")
                    }
                    _ => write!(f, "service error (HTTP {status}, {code})"),
                }
            }
        }
    }
}

impl std::error::Error for AwsError {}
