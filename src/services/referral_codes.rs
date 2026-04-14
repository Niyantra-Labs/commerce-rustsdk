//! `/api/v1/referral-codes` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{ReferralCode, ReferralCodeCreateParams, ReferralCodeListParams};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the referral code endpoints.
pub struct ReferralCodeService<'a> {
    client: &'a Client,
}

impl<'a> ReferralCodeService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(
        &self,
        params: &ReferralCodeListParams,
    ) -> Result<ListResponse<ReferralCode>> {
        let mut query = list_params_query(&params.base);
        if let Some(p) = &params.program_id {
            query.push(("program_id", p.clone()));
        }
        self.client
            .execute(Method::GET, "/referral-codes", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &ReferralCodeCreateParams) -> Result<ReferralCode> {
        let resp: DataResponse<ReferralCode> = self
            .client
            .execute(Method::POST, "/referral-codes", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<ReferralCode> {
        let resp: DataResponse<ReferralCode> = self
            .client
            .execute(
                Method::GET,
                &format!("/referral-codes/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    /// `POST /api/v1/referral-codes/{id}/disable`.
    pub async fn disable(&self, id: &str) -> Result<ReferralCode> {
        let resp: DataResponse<ReferralCode> = self
            .client
            .execute(
                Method::POST,
                &format!("/referral-codes/{id}/disable"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }
}
