//! Unified error type for the SDK.
//!
//! The crate exposes a single [`Error`] enum that callers can match against
//! to distinguish transient transport failures, structured API errors,
//! cryptographic failures, and invalid inputs. [`Result`] is an alias for
//! `std::result::Result<T, Error>` so `?` flows naturally through every
//! service call.

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Convenience `Result` alias used throughout the SDK.
pub type Result<T> = std::result::Result<T, Error>;

/// Top-level error type returned by every SDK operation.
///
/// Variants mirror the failure modes of the Go SDK with a handful of Rust-
/// specific additions (`Crypto`, `InvalidInput`). Callers pattern-match to
/// differentiate between retryable transport errors and permanent API
/// rejections.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Underlying `reqwest` transport error — DNS failure, TLS failure,
    /// connection refused, socket timeout, etc.
    #[error("http transport error: {0}")]
    Http(#[from] reqwest::Error),

    /// Structured error returned by the Commerce API. Contains the
    /// `code`/`message` pair from the server plus the HTTP status code for
    /// quick filtering (for example `status == 404`).
    #[error("api error {status}: {error}")]
    Api {
        /// HTTP status code returned by the server.
        status: u16,
        /// Parsed server error payload.
        error: ApiError,
    },

    /// The server returned 429 Too Many Requests and the SDK exhausted its
    /// retry budget, or a client-side rate limiter rejected the call.
    #[error("rate limited, retry after {retry_after:?}")]
    RateLimited {
        /// Duration the caller should wait before retrying. Extracted from
        /// the `Retry-After` header when present; `None` means no hint.
        retry_after: Option<Duration>,
    },

    /// Failed to deserialize a response body into the expected model. The
    /// server returned JSON that doesn't match the declared schema —
    /// usually a signal of server/SDK version drift.
    #[error("failed to decode response: {0}")]
    Deserialize(#[from] serde_json::Error),

    /// The SDK built an invalid request (bad URL, missing required field,
    /// malformed builder state). This fires *before* any network I/O.
    #[error("invalid input: {0}")]
    InvalidInput(String),

    /// Crypto operation failed: HMAC verification mismatch, Ed25519
    /// signature invalid, base64 decode error, malformed key, etc.
    #[error("crypto error: {0}")]
    Crypto(String),

    /// Request exceeded the configured timeout.
    #[error("request timed out")]
    Timeout,

    /// A request was canceled via its tokio cancellation token or parent
    /// `select!`.
    #[error("request canceled")]
    Canceled,
}

/// Structured error envelope returned by the Commerce API. Matches the
/// `APIError` struct from the Go SDK byte-for-byte so wire-level
/// compatibility is preserved.
#[derive(Debug, Clone, Serialize, Deserialize, thiserror::Error)]
#[error("{code}: {message}")]
pub struct ApiError {
    /// Short machine-readable error code (for example `NOT_FOUND`,
    /// `VALIDATION_ERROR`, `UNAUTHORIZED`).
    pub code: String,
    /// Human-readable explanation of what went wrong.
    pub message: String,
}

/// Wire-format envelope used by the server to wrap errors.
#[derive(Debug, Deserialize)]
pub(crate) struct ErrorResponse {
    pub(crate) error: Option<ApiError>,
}

impl Error {
    /// Build an `Error::Api` from a raw status code and body. When the body
    /// parses as the standard `{"error": {"code", "message"}}` envelope the
    /// fields round-trip; otherwise falls back to a generic error using the
    /// HTTP status text as the code.
    pub(crate) fn from_api_response(status: u16, body: &[u8]) -> Self {
        if let Ok(resp) = serde_json::from_slice::<ErrorResponse>(body) {
            if let Some(err) = resp.error {
                return Error::Api { status, error: err };
            }
        }
        let message = std::str::from_utf8(body).unwrap_or("").to_string();
        Error::Api {
            status,
            error: ApiError {
                code: reqwest::StatusCode::from_u16(status)
                    .ok()
                    .and_then(|s| s.canonical_reason().map(str::to_string))
                    .unwrap_or_else(|| format!("HTTP {status}")),
                message,
            },
        }
    }

    /// Returns `true` when this error is worth retrying (transient
    /// transport failure or 5xx server error). 4xx errors are not
    /// retryable since the request will never succeed without changes.
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        match self {
            Error::Http(e) => e.is_timeout() || e.is_connect() || e.is_request(),
            Error::Api { status, .. } => *status >= 500,
            Error::RateLimited { .. } | Error::Timeout => true,
            _ => false,
        }
    }

    /// Returns `Some(status)` when the error originated from the server.
    #[must_use]
    pub fn status(&self) -> Option<u16> {
        match self {
            Error::Api { status, .. } => Some(*status),
            Error::Http(e) => e.status().map(|s| s.as_u16()),
            _ => None,
        }
    }
}
