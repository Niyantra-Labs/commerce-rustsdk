//! `/api/v1/commission-payouts` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{CommissionPayout, CommissionPayoutCreateParams, CommissionPayoutListParams};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the commission payout endpoints.
pub struct CommissionPayoutService<'a> {
    client: &'a Client,
}

impl<'a> CommissionPayoutService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(
        &self,
        params: &CommissionPayoutListParams,
    ) -> Result<ListResponse<CommissionPayout>> {
        let mut query = list_params_query(&params.base);
        if let Some(t) = &params.payee_type {
            query.push(("payee_type", t.clone()));
        }
        if let Some(i) = &params.payee_id {
            query.push(("payee_id", i.clone()));
        }
        self.client
            .execute(
                Method::GET,
                "/commission-payouts",
                Some(&query),
                None::<&()>,
            )
            .await
    }

    pub async fn create(&self, params: &CommissionPayoutCreateParams) -> Result<CommissionPayout> {
        let resp: DataResponse<CommissionPayout> = self
            .client
            .execute(
                Method::POST,
                "/commission-payouts",
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<CommissionPayout> {
        let resp: DataResponse<CommissionPayout> = self
            .client
            .execute(
                Method::GET,
                &format!("/commission-payouts/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn approve(&self, id: &str) -> Result<CommissionPayout> {
        let resp: DataResponse<CommissionPayout> = self
            .client
            .execute(
                Method::POST,
                &format!("/commission-payouts/{id}/approve"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn pay(&self, id: &str) -> Result<CommissionPayout> {
        let resp: DataResponse<CommissionPayout> = self
            .client
            .execute(
                Method::POST,
                &format!("/commission-payouts/{id}/pay"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn fail(&self, id: &str) -> Result<CommissionPayout> {
        let resp: DataResponse<CommissionPayout> = self
            .client
            .execute(
                Method::POST,
                &format!("/commission-payouts/{id}/fail"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn reverse(&self, id: &str) -> Result<CommissionPayout> {
        let resp: DataResponse<CommissionPayout> = self
            .client
            .execute(
                Method::POST,
                &format!("/commission-payouts/{id}/reverse"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }
}
