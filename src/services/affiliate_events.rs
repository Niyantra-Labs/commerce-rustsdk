//! `/api/v1/affiliate-events` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{AffiliateEvent, AffiliateEventCreateParams, AffiliateEventListParams};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the affiliate event endpoints.
pub struct AffiliateEventService<'a> {
    client: &'a Client,
}

impl<'a> AffiliateEventService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(
        &self,
        params: &AffiliateEventListParams,
    ) -> Result<ListResponse<AffiliateEvent>> {
        let mut query = list_params_query(&params.base);
        if let Some(a) = &params.affiliate_id {
            query.push(("affiliate_id", a.clone()));
        }
        if let Some(l) = &params.link_id {
            query.push(("link_id", l.clone()));
        }
        if let Some(t) = &params.event_type {
            query.push(("event_type", t.clone()));
        }
        self.client
            .execute(Method::GET, "/affiliate-events", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &AffiliateEventCreateParams) -> Result<AffiliateEvent> {
        let resp: DataResponse<AffiliateEvent> = self
            .client
            .execute(Method::POST, "/affiliate-events", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<AffiliateEvent> {
        let resp: DataResponse<AffiliateEvent> = self
            .client
            .execute(
                Method::GET,
                &format!("/affiliate-events/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    /// `POST /api/v1/affiliate-events/{id}/review`.
    pub async fn review(&self, id: &str) -> Result<AffiliateEvent> {
        let resp: DataResponse<AffiliateEvent> = self
            .client
            .execute(
                Method::POST,
                &format!("/affiliate-events/{id}/review"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }
}
