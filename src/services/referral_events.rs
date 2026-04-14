//! `/api/v1/referral-events` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{ReferralEvent, ReferralEventCreateParams, ReferralEventListParams};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the referral event endpoints.
pub struct ReferralEventService<'a> {
    client: &'a Client,
}

impl<'a> ReferralEventService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(
        &self,
        params: &ReferralEventListParams,
    ) -> Result<ListResponse<ReferralEvent>> {
        let mut query = list_params_query(&params.base);
        if let Some(c) = &params.code_id {
            query.push(("code_id", c.clone()));
        }
        self.client
            .execute(Method::GET, "/referral-events", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &ReferralEventCreateParams) -> Result<ReferralEvent> {
        let resp: DataResponse<ReferralEvent> = self
            .client
            .execute(Method::POST, "/referral-events", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<ReferralEvent> {
        let resp: DataResponse<ReferralEvent> = self
            .client
            .execute(
                Method::GET,
                &format!("/referral-events/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn qualify(&self, id: &str) -> Result<ReferralEvent> {
        let resp: DataResponse<ReferralEvent> = self
            .client
            .execute(
                Method::POST,
                &format!("/referral-events/{id}/qualify"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn reward(&self, id: &str) -> Result<ReferralEvent> {
        let resp: DataResponse<ReferralEvent> = self
            .client
            .execute(
                Method::POST,
                &format!("/referral-events/{id}/reward"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn reject(&self, id: &str) -> Result<ReferralEvent> {
        let resp: DataResponse<ReferralEvent> = self
            .client
            .execute(
                Method::POST,
                &format!("/referral-events/{id}/reject"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }
}
