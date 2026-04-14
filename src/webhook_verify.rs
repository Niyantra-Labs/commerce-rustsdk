//! HMAC-SHA256 webhook signature verification.
//!
//! Matches the Go SDK semantics:
//!
//! 1. Require both `X-Webhook-Signature` and `X-Webhook-Timestamp` headers.
//! 2. Parse the timestamp as Unix seconds and reject if the absolute
//!    difference from now exceeds the configured tolerance (default 5
//!    minutes) to defeat replay attacks.
//! 3. Strip the optional `sha256=` prefix on the signature.
//! 4. Compute HMAC-SHA256 over `<timestamp>.<raw_body>` with the shared
//!    webhook secret.
//! 5. Compare the computed signature to the supplied one in constant
//!    time via the `subtle` crate.
//!
//! # Example
//!
//! ```no_run
//! use commerce::WebhookVerifier;
//!
//! # fn run(headers: std::collections::HashMap<String, String>, body: Vec<u8>) -> Result<(), Box<dyn std::error::Error>> {
//! let verifier = WebhookVerifier::new("whsec_your_webhook_secret");
//! let envelope = verifier.verify_and_parse(&headers, &body)?;
//! println!("event type: {}", envelope.event_type);
//! # Ok(())
//! # }
//! ```

use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hmac::{Hmac, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

use crate::models::WebhookEventEnvelope;

type HmacSha256 = Hmac<Sha256>;

const SIGNATURE_HEADER: &str = "X-Webhook-Signature";
const TIMESTAMP_HEADER: &str = "X-Webhook-Timestamp";

/// Default tolerance for the `X-Webhook-Timestamp` header.
pub const DEFAULT_WEBHOOK_TOLERANCE: Duration = Duration::from_secs(5 * 60);

/// Errors specific to webhook signature verification.
#[derive(Debug, thiserror::Error)]
pub enum WebhookVerifyError {
    /// The `X-Webhook-Signature` header is missing.
    #[error("webhook: missing X-Webhook-Signature header")]
    MissingSignature,
    /// The `X-Webhook-Timestamp` header is missing.
    #[error("webhook: missing X-Webhook-Timestamp header")]
    MissingTimestamp,
    /// The signature did not match the computed HMAC.
    #[error("webhook: invalid signature")]
    InvalidSignature,
    /// The timestamp is outside the allowed tolerance window.
    #[error("webhook: timestamp outside tolerance window")]
    TimestampExpired,
    /// The timestamp header could not be parsed as Unix seconds.
    #[error("webhook: malformed timestamp")]
    MalformedTimestamp,
    /// The payload could not be parsed as a webhook envelope.
    #[error("webhook: invalid payload: {0}")]
    InvalidPayload(#[from] serde_json::Error),
    /// The HMAC key was invalid (should not happen for valid secrets).
    #[error("webhook: invalid HMAC key")]
    InvalidKey,
}

/// Verifier for incoming webhook deliveries.
pub struct WebhookVerifier {
    secret: String,
    tolerance: Duration,
}

impl WebhookVerifier {
    /// Create a verifier bound to a shared signing secret.
    #[must_use]
    pub fn new(secret: impl Into<String>) -> Self {
        Self {
            secret: secret.into(),
            tolerance: DEFAULT_WEBHOOK_TOLERANCE,
        }
    }

    /// Override the replay-protection window. Smaller windows reduce
    /// replay risk at the cost of stricter clock skew tolerance.
    #[must_use]
    pub fn with_tolerance(mut self, tolerance: Duration) -> Self {
        self.tolerance = tolerance;
        self
    }

    /// Verify a webhook request and return the parsed envelope. Any
    /// signature mismatch, missing header, expired timestamp, or
    /// malformed body surfaces as a [`WebhookVerifyError`].
    ///
    /// Headers should be passed as a `HashMap<String, String>` —
    /// framework-agnostic. Build it from your HTTP framework's header
    /// API before calling.
    pub fn verify_and_parse(
        &self,
        headers: &HashMap<String, String>,
        body: &[u8],
    ) -> Result<WebhookEventEnvelope, WebhookVerifyError> {
        self.verify(headers, body)?;
        let envelope = serde_json::from_slice::<WebhookEventEnvelope>(body)?;
        Ok(envelope)
    }

    /// Verify headers + body without parsing the payload. Useful when
    /// the caller wants to decode the body into a custom shape.
    pub fn verify(
        &self,
        headers: &HashMap<String, String>,
        body: &[u8],
    ) -> Result<(), WebhookVerifyError> {
        let sig_header =
            header_ci(headers, SIGNATURE_HEADER).ok_or(WebhookVerifyError::MissingSignature)?;
        let ts_header =
            header_ci(headers, TIMESTAMP_HEADER).ok_or(WebhookVerifyError::MissingTimestamp)?;

        let ts: i64 = ts_header
            .parse()
            .map_err(|_| WebhookVerifyError::MalformedTimestamp)?;

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| WebhookVerifyError::MalformedTimestamp)?
            .as_secs() as i64;

        let diff = (now - ts).unsigned_abs();
        if diff > self.tolerance.as_secs() {
            return Err(WebhookVerifyError::TimestampExpired);
        }

        let sig_hex = sig_header
            .strip_prefix("sha256=")
            .unwrap_or(sig_header.as_str());

        let expected = compute_signature(&self.secret, ts_header.as_str(), body)?;

        // Constant-time comparison of hex strings.
        if sig_hex.as_bytes().ct_eq(expected.as_bytes()).unwrap_u8() == 1 {
            Ok(())
        } else {
            Err(WebhookVerifyError::InvalidSignature)
        }
    }
}

fn header_ci(headers: &HashMap<String, String>, key: &str) -> Option<String> {
    headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v.clone())
}

pub(crate) fn compute_signature(
    secret: &str,
    timestamp: &str,
    body: &[u8],
) -> Result<String, WebhookVerifyError> {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|_| WebhookVerifyError::InvalidKey)?;
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(body);
    Ok(hex::encode(mac.finalize().into_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_headers(sig: &str, ts: &str) -> HashMap<String, String> {
        let mut h = HashMap::new();
        h.insert("X-Webhook-Signature".into(), sig.into());
        h.insert("X-Webhook-Timestamp".into(), ts.into());
        h
    }

    #[test]
    fn verifies_valid_signature_with_current_timestamp() {
        let secret = "whsec_unit_test";
        let body = br#"{"id":"evt_1","type":"license.issued"}"#;
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            .to_string();
        let sig = compute_signature(secret, &ts, body).unwrap();

        let verifier = WebhookVerifier::new(secret);
        let headers = make_headers(&format!("sha256={sig}"), &ts);
        assert!(verifier.verify(&headers, body).is_ok());
    }

    #[test]
    fn rejects_tampered_body() {
        let secret = "whsec_unit_test";
        let body_signed = b"original body";
        let body_received = b"tampered body";
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            .to_string();
        let sig = compute_signature(secret, &ts, body_signed).unwrap();

        let verifier = WebhookVerifier::new(secret);
        let headers = make_headers(&sig, &ts);
        assert!(matches!(
            verifier.verify(&headers, body_received),
            Err(WebhookVerifyError::InvalidSignature)
        ));
    }

    #[test]
    fn rejects_expired_timestamp() {
        let secret = "whsec_unit_test";
        let body = b"{}";
        // 10 minutes ago — outside the 5min default tolerance.
        let ts = (SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            - 600)
            .to_string();
        let sig = compute_signature(secret, &ts, body).unwrap();
        let verifier = WebhookVerifier::new(secret);
        let headers = make_headers(&sig, &ts);
        assert!(matches!(
            verifier.verify(&headers, body),
            Err(WebhookVerifyError::TimestampExpired)
        ));
    }

    #[test]
    fn rejects_missing_headers() {
        let verifier = WebhookVerifier::new("s");
        let headers = HashMap::new();
        assert!(matches!(
            verifier.verify(&headers, b"{}"),
            Err(WebhookVerifyError::MissingSignature)
        ));
    }

    #[test]
    fn rejects_malformed_timestamp() {
        let verifier = WebhookVerifier::new("s");
        let headers = make_headers("abc", "not-a-number");
        assert!(matches!(
            verifier.verify(&headers, b"{}"),
            Err(WebhookVerifyError::MalformedTimestamp)
        ));
    }

    #[test]
    fn case_insensitive_header_lookup() {
        let secret = "s";
        let body = b"{}";
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            .to_string();
        let sig = compute_signature(secret, &ts, body).unwrap();
        let mut headers = HashMap::new();
        headers.insert("x-webhook-signature".into(), sig);
        headers.insert("x-webhook-timestamp".into(), ts);
        assert!(WebhookVerifier::new(secret).verify(&headers, body).is_ok());
    }
}
