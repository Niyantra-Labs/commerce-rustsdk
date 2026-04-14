//! `/api/v1/api-keys` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{
    ApiKey, ApiKeyCreateParams, ApiKeyCreateResult, ApiKeyListParams, ApiKeyRevokeParams,
};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the API key endpoints.
pub struct ApiKeyService<'a> {
    client: &'a Client,
}

impl<'a> ApiKeyService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(&self, params: &ApiKeyListParams) -> Result<ListResponse<ApiKey>> {
        let mut query = list_params_query(&params.base);
        if let Some(a) = &params.application_id {
            query.push(("application_id", a.clone()));
        }
        self.client
            .execute(Method::GET, "/api-keys", Some(&query), None::<&()>)
            .await
    }

    /// `POST /api/v1/api-keys` — the one-time secret is returned in
    /// [`ApiKeyCreateResult::secret_key`]; store it immediately.
    pub async fn create(&self, params: &ApiKeyCreateParams) -> Result<ApiKeyCreateResult> {
        self.client
            .execute(Method::POST, "/api-keys", None::<&()>, Some(params))
            .await
    }

    pub async fn get(&self, id: &str) -> Result<ApiKey> {
        let resp: DataResponse<ApiKey> = self
            .client
            .execute(
                Method::GET,
                &format!("/api-keys/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    /// `POST /api/v1/api-keys/{id}/rotate` — returns a new secret.
    pub async fn rotate(&self, id: &str) -> Result<ApiKeyCreateResult> {
        self.client
            .execute(
                Method::POST,
                &format!("/api-keys/{id}/rotate"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }

    /// `POST /api/v1/api-keys/{id}/revoke`.
    pub async fn revoke(&self, id: &str, params: &ApiKeyRevokeParams) -> Result<ApiKey> {
        let resp: DataResponse<ApiKey> = self
            .client
            .execute(
                Method::POST,
                &format!("/api-keys/{id}/revoke"),
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn delete(&self, id: &str) -> Result<()> {
        self.client
            .execute_empty(
                Method::DELETE,
                &format!("/api-keys/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }
}
