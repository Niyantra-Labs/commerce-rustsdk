//! `/api/v1/commission-plans` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{
    CommissionPlan, CommissionPlanCreateParams, CommissionPlanListParams,
    CommissionPlanUpdateParams,
};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the commission plan endpoints.
pub struct CommissionPlanService<'a> {
    client: &'a Client,
}

impl<'a> CommissionPlanService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(
        &self,
        params: &CommissionPlanListParams,
    ) -> Result<ListResponse<CommissionPlan>> {
        let query = list_params_query(&params.base);
        self.client
            .execute(Method::GET, "/commission-plans", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &CommissionPlanCreateParams) -> Result<CommissionPlan> {
        let resp: DataResponse<CommissionPlan> = self
            .client
            .execute(Method::POST, "/commission-plans", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<CommissionPlan> {
        let resp: DataResponse<CommissionPlan> = self
            .client
            .execute(
                Method::GET,
                &format!("/commission-plans/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn update(
        &self,
        id: &str,
        params: &CommissionPlanUpdateParams,
    ) -> Result<CommissionPlan> {
        let resp: DataResponse<CommissionPlan> = self
            .client
            .execute(
                Method::PATCH,
                &format!("/commission-plans/{id}"),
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
                &format!("/commission-plans/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }
}
