//! `/api/v1/webhook-events` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{WebhookEvent, WebhookEventListParams};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the webhook event delivery history endpoints.
pub struct WebhookEventService<'a> {
    client: &'a Client,
}

impl<'a> WebhookEventService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(
        &self,
        params: &WebhookEventListParams,
    ) -> Result<ListResponse<WebhookEvent>> {
        let mut query = list_params_query(&params.base);
        if let Some(e) = &params.endpoint_id {
            query.push(("endpoint_id", e.clone()));
        }
        if let Some(t) = &params.event_type {
            query.push(("event_type", t.clone()));
        }
        self.client
            .execute(Method::GET, "/webhook-events", Some(&query), None::<&()>)
            .await
    }

    pub async fn get(&self, id: &str) -> Result<WebhookEvent> {
        let resp: DataResponse<WebhookEvent> = self
            .client
            .execute(
                Method::GET,
                &format!("/webhook-events/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    /// `POST /api/v1/webhook-events/{id}/retry` — re-deliver a failed event.
    pub async fn retry(&self, id: &str) -> Result<WebhookEvent> {
        let resp: DataResponse<WebhookEvent> = self
            .client
            .execute(
                Method::POST,
                &format!("/webhook-events/{id}/retry"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }
}
