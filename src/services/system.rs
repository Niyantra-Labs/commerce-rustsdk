//! System endpoints (health + signing key export).

use reqwest::Method;

use crate::client::Client;
use crate::error::Result;
use crate::models::{HealthResponse, SigningKeyResponse};

/// Service wrapper for the system endpoints.
pub struct SystemService<'a> {
    client: &'a Client,
}

impl<'a> SystemService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// `GET /api/v1/signing-key` — base64 Ed25519 public key used to
    /// verify offline license certificates.
    pub async fn signing_key(&self) -> Result<SigningKeyResponse> {
        self.client
            .execute(Method::GET, "/signing-key", None::<&()>, None::<&()>)
            .await
    }

    /// `GET /health` — liveness probe. Note: this endpoint lives outside
    /// the `/api/v1` prefix.
    pub async fn health(&self) -> Result<HealthResponse> {
        self.client.execute_unprefixed(Method::GET, "/health").await
    }
}
