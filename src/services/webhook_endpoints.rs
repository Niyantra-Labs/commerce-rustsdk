//! `/api/v1/webhook-endpoints` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{
    WebhookEndpoint, WebhookEndpointCreateParams, WebhookEndpointCreateResult,
    WebhookEndpointListParams, WebhookEndpointUpdateParams,
};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the webhook endpoint registration endpoints.
pub struct WebhookEndpointService<'a> {
    client: &'a Client,
}

impl<'a> WebhookEndpointService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(
        &self,
        params: &WebhookEndpointListParams,
    ) -> Result<ListResponse<WebhookEndpoint>> {
        let query = list_params_query(&params.base);
        self.client
            .execute(Method::GET, "/webhook-endpoints", Some(&query), None::<&()>)
            .await
    }

    /// `POST /api/v1/webhook-endpoints` — the one-time signing secret is
    /// returned in [`WebhookEndpointCreateResult::secret`].
    pub async fn create(
        &self,
        params: &WebhookEndpointCreateParams,
    ) -> Result<WebhookEndpointCreateResult> {
        self.client
            .execute(
                Method::POST,
                "/webhook-endpoints",
                None::<&()>,
                Some(params),
            )
            .await
    }

    pub async fn get(&self, id: &str) -> Result<WebhookEndpoint> {
        let resp: DataResponse<WebhookEndpoint> = self
            .client
            .execute(
                Method::GET,
                &format!("/webhook-endpoints/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn update(
        &self,
        id: &str,
        params: &WebhookEndpointUpdateParams,
    ) -> Result<WebhookEndpoint> {
        let resp: DataResponse<WebhookEndpoint> = self
            .client
            .execute(
                Method::PATCH,
                &format!("/webhook-endpoints/{id}"),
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
                &format!("/webhook-endpoints/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }
}
