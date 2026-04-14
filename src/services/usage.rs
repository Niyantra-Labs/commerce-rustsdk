//! `/api/v1/usage-adjustments` and `/api/v1/usage-credits` endpoints.

use reqwest::Method;

use crate::client::Client;
use crate::error::Result;
use crate::models::{UsageAdjustment, UsageAdjustmentParams, UsageCredit, UsageCreditParams};
use crate::types::DataResponse;

/// Service wrapper for manual usage adjustments and credit grants.
pub struct UsageService<'a> {
    client: &'a Client,
}

impl<'a> UsageService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// `POST /api/v1/usage-adjustments`.
    pub async fn create_adjustment(
        &self,
        params: &UsageAdjustmentParams,
    ) -> Result<UsageAdjustment> {
        let resp: DataResponse<UsageAdjustment> = self
            .client
            .execute(
                Method::POST,
                "/usage-adjustments",
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    /// `POST /api/v1/usage-credits`.
    pub async fn grant_credits(&self, params: &UsageCreditParams) -> Result<UsageCredit> {
        let resp: DataResponse<UsageCredit> = self
            .client
            .execute(Method::POST, "/usage-credits", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }
}
