//! Ed25519 offline license verification.
//!
//! Clients with long-lived licenses can fetch an offline certificate
//! once (over the network) and then verify it locally on every run
//! without calling the server. The certificate is an Ed25519-signed
//! payload encoded as `base64(payload).base64(signature)`, and the
//! signing public key is available from
//! [`SystemService::signing_key`](crate::services::SystemService::signing_key).
//!
//! # Example
//!
//! ```no_run
//! use commerce::{Client, OfflineVerifier};
//!
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! // Fetch the signing key once and cache it on disk.
//! let client = Client::builder("sk_live").build()?;
//! let resp = client.system().signing_key().await?;
//!
//! // Later, in offline mode, verify without a network call.
//! let verifier = OfflineVerifier::from_base64(&resp.public_key)?;
//! let payload = verifier.verify(&cert_string, Some("machine-fingerprint"))?;
//! println!("valid until: {}", payload.expires_at);
//! # Ok(())
//! # }
//! # fn stub() -> String { String::new() }
//! # const cert_string: &str = "";
//! ```

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use chrono::{DateTime, Utc};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};

use crate::types::Metadata;

/// Errors specific to offline certificate verification.
#[derive(Debug, thiserror::Error)]
pub enum OfflineVerifyError {
    /// The certificate's Ed25519 signature did not validate.
    #[error("offline: invalid certificate signature")]
    InvalidSignature,
    /// The certificate has expired (past grace window).
    #[error("offline: certificate expired")]
    CertificateExpired,
    /// The machine fingerprint in the certificate did not match the
    /// caller-supplied fingerprint.
    #[error("offline: machine fingerprint mismatch")]
    MachineNotMatch,
    /// The license in the certificate is revoked.
    #[error("offline: license is revoked")]
    LicenseRevoked,
    /// The certificate string is malformed (missing separator, bad
    /// base64, etc.).
    #[error("offline: malformed certificate: {0}")]
    Malformed(String),
    /// The embedded payload could not be parsed as JSON.
    #[error("offline: invalid payload: {0}")]
    InvalidPayload(#[from] serde_json::Error),
    /// The public key was not a valid 32-byte Ed25519 encoding.
    #[error("offline: invalid public key: {0}")]
    InvalidKey(String),
}

/// Decoded and validated offline certificate payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfflineCertificatePayload {
    /// License identifier.
    pub license_id: String,
    /// Human-readable license key.
    pub license_key: String,
    /// Product the license was issued for.
    pub product_id: String,
    /// Customer who owns the license.
    pub customer_id: String,
    /// Machine identifier the certificate was pinned to.
    pub machine_id: String,
    /// Machine fingerprint the certificate was pinned to.
    pub fingerprint: String,
    /// License type (`perpetual`, `subscription`, etc.).
    pub license_type: String,
    /// Lifecycle status at issuance time.
    pub status: String,
    /// Feature map active at issuance time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub features: Option<Metadata>,
    /// When the certificate was issued.
    pub issued_at: DateTime<Utc>,
    /// When the certificate expires.
    pub expires_at: DateTime<Utc>,
    /// End of the grace period after `expires_at`; inside the grace
    /// window licenses continue to work but clients should refresh.
    pub grace_end_at: DateTime<Utc>,
}

/// Offline certificate verifier bound to a specific Ed25519 public key.
pub struct OfflineVerifier {
    public_key: VerifyingKey,
}

impl OfflineVerifier {
    /// Load a verifier from a base64-encoded Ed25519 public key. The
    /// string is the `public_key` field returned by
    /// [`SystemService::signing_key`](crate::services::SystemService::signing_key).
    pub fn from_base64(base64_key: &str) -> Result<Self, OfflineVerifyError> {
        let decoded = BASE64
            .decode(base64_key.trim())
            .map_err(|e| OfflineVerifyError::InvalidKey(format!("base64: {e}")))?;
        Self::from_bytes(&decoded)
    }

    /// Load a verifier from raw 32-byte Ed25519 public key material.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, OfflineVerifyError> {
        let arr: [u8; 32] = bytes.try_into().map_err(|_| {
            OfflineVerifyError::InvalidKey(format!("expected 32 bytes, got {}", bytes.len()))
        })?;
        let public_key = VerifyingKey::from_bytes(&arr)
            .map_err(|e| OfflineVerifyError::InvalidKey(format!("ed25519: {e}")))?;
        Ok(Self { public_key })
    }

    /// Verify a certificate string against the configured public key.
    ///
    /// `certificate` is `base64(payload).base64(signature)`.
    /// `machine_fingerprint`, when supplied, must match the fingerprint
    /// embedded in the payload — pin the certificate to a specific
    /// machine to prevent sharing.
    pub fn verify(
        &self,
        certificate: &str,
        machine_fingerprint: Option<&str>,
    ) -> Result<OfflineCertificatePayload, OfflineVerifyError> {
        let (payload_b64, sig_b64) = split_certificate(certificate)?;
        let payload_bytes = BASE64
            .decode(payload_b64)
            .map_err(|e| OfflineVerifyError::Malformed(format!("decode payload: {e}")))?;
        let sig_bytes = BASE64
            .decode(sig_b64)
            .map_err(|e| OfflineVerifyError::Malformed(format!("decode signature: {e}")))?;

        let sig_arr: [u8; 64] = sig_bytes
            .as_slice()
            .try_into()
            .map_err(|_| OfflineVerifyError::InvalidSignature)?;
        let signature = Signature::from_bytes(&sig_arr);

        self.public_key
            .verify(&payload_bytes, &signature)
            .map_err(|_| OfflineVerifyError::InvalidSignature)?;

        let payload: OfflineCertificatePayload = serde_json::from_slice(&payload_bytes)?;

        if payload.status == "revoked" {
            return Err(OfflineVerifyError::LicenseRevoked);
        }

        let now = Utc::now();
        if now > payload.grace_end_at {
            return Err(OfflineVerifyError::CertificateExpired);
        }

        if let Some(fp) = machine_fingerprint {
            if !fp.is_empty() && payload.fingerprint != fp {
                return Err(OfflineVerifyError::MachineNotMatch);
            }
        }

        Ok(payload)
    }

    /// Returns `true` when the certificate is past `expires_at` but
    /// still within the grace window.
    #[must_use]
    pub fn is_in_grace_period(&self, payload: &OfflineCertificatePayload) -> bool {
        let now = Utc::now();
        now > payload.expires_at && now <= payload.grace_end_at
    }

    /// Returns `true` when the certificate is past `expires_at` (grace
    /// period not considered).
    #[must_use]
    pub fn is_expired(&self, payload: &OfflineCertificatePayload) -> bool {
        Utc::now() > payload.expires_at
    }
}

fn split_certificate(cert: &str) -> Result<(&str, &str), OfflineVerifyError> {
    // Split on the LAST '.' — payload is base64 and should not contain
    // a dot, but we mirror the Go SDK's behaviour exactly.
    let idx = cert
        .rfind('.')
        .ok_or_else(|| OfflineVerifyError::Malformed("missing '.' separator".into()))?;
    Ok((&cert[..idx], &cert[idx + 1..]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn issue_cert(signer: &SigningKey, payload: &OfflineCertificatePayload) -> String {
        let bytes = serde_json::to_vec(payload).unwrap();
        let sig = signer.sign(&bytes);
        format!(
            "{}.{}",
            BASE64.encode(&bytes),
            BASE64.encode(sig.to_bytes())
        )
    }

    fn valid_payload() -> OfflineCertificatePayload {
        OfflineCertificatePayload {
            license_id: "lic_1".into(),
            license_key: "XXXX-XXXX-XXXX-XXXX".into(),
            product_id: "prod_1".into(),
            customer_id: "cust_1".into(),
            machine_id: "mac_1".into(),
            fingerprint: "fp".into(),
            license_type: "perpetual".into(),
            status: "active".into(),
            features: None,
            issued_at: Utc::now() - chrono::Duration::hours(1),
            expires_at: Utc::now() + chrono::Duration::days(30),
            grace_end_at: Utc::now() + chrono::Duration::days(37),
        }
    }

    #[test]
    fn verifies_freshly_issued_certificate() {
        let signer = SigningKey::generate(&mut rand_core::OsRng);
        let verifier = OfflineVerifier::from_bytes(signer.verifying_key().as_bytes()).unwrap();
        let cert = issue_cert(&signer, &valid_payload());
        let decoded = verifier.verify(&cert, Some("fp")).unwrap();
        assert_eq!(decoded.license_id, "lic_1");
    }

    #[test]
    fn rejects_fingerprint_mismatch() {
        let signer = SigningKey::generate(&mut rand_core::OsRng);
        let verifier = OfflineVerifier::from_bytes(signer.verifying_key().as_bytes()).unwrap();
        let cert = issue_cert(&signer, &valid_payload());
        assert!(matches!(
            verifier.verify(&cert, Some("wrong")),
            Err(OfflineVerifyError::MachineNotMatch)
        ));
    }

    #[test]
    fn rejects_revoked_status() {
        let signer = SigningKey::generate(&mut rand_core::OsRng);
        let verifier = OfflineVerifier::from_bytes(signer.verifying_key().as_bytes()).unwrap();
        let mut payload = valid_payload();
        payload.status = "revoked".into();
        let cert = issue_cert(&signer, &payload);
        assert!(matches!(
            verifier.verify(&cert, Some("fp")),
            Err(OfflineVerifyError::LicenseRevoked)
        ));
    }

    #[test]
    fn rejects_past_grace_window() {
        let signer = SigningKey::generate(&mut rand_core::OsRng);
        let verifier = OfflineVerifier::from_bytes(signer.verifying_key().as_bytes()).unwrap();
        let mut payload = valid_payload();
        payload.expires_at = Utc::now() - chrono::Duration::days(10);
        payload.grace_end_at = Utc::now() - chrono::Duration::days(5);
        let cert = issue_cert(&signer, &payload);
        assert!(matches!(
            verifier.verify(&cert, Some("fp")),
            Err(OfflineVerifyError::CertificateExpired)
        ));
    }

    #[test]
    fn rejects_tampered_signature() {
        let signer = SigningKey::generate(&mut rand_core::OsRng);
        let verifier = OfflineVerifier::from_bytes(signer.verifying_key().as_bytes()).unwrap();
        let mut cert = issue_cert(&signer, &valid_payload());
        // Flip a byte in the signature segment.
        let dot = cert.rfind('.').unwrap();
        let mut bytes: Vec<u8> = cert.as_bytes().to_vec();
        bytes[dot + 3] = if bytes[dot + 3] == b'A' { b'B' } else { b'A' };
        cert = String::from_utf8(bytes).unwrap();
        assert!(matches!(
            verifier.verify(&cert, Some("fp")),
            Err(OfflineVerifyError::InvalidSignature | OfflineVerifyError::Malformed(_))
        ));
    }

    #[test]
    fn rejects_wrong_public_key() {
        let signer_a = SigningKey::generate(&mut rand_core::OsRng);
        let signer_b = SigningKey::generate(&mut rand_core::OsRng);
        let verifier = OfflineVerifier::from_bytes(signer_b.verifying_key().as_bytes()).unwrap();
        let cert = issue_cert(&signer_a, &valid_payload());
        assert!(matches!(
            verifier.verify(&cert, None),
            Err(OfflineVerifyError::InvalidSignature)
        ));
    }

    #[test]
    fn is_in_grace_period_detects_window() {
        let signer = SigningKey::generate(&mut rand_core::OsRng);
        let verifier = OfflineVerifier::from_bytes(signer.verifying_key().as_bytes()).unwrap();
        let mut payload = valid_payload();
        payload.expires_at = Utc::now() - chrono::Duration::hours(1);
        payload.grace_end_at = Utc::now() + chrono::Duration::days(3);
        assert!(verifier.is_in_grace_period(&payload));
        assert!(verifier.is_expired(&payload));
    }
}
