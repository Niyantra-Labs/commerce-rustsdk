//! System endpoint models.

use serde::{Deserialize, Serialize};

/// Response from `GET /api/v1/signing-key`. The base64-encoded Ed25519
/// public key used by [`crate::OfflineVerifier`] to verify offline
/// certificates.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SigningKeyResponse {
    pub public_key: String,
}

/// Response from the `/health` endpoint.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
}
