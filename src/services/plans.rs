//! `/api/v1/plans` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{Plan, PlanCompareParams, PlanCreateParams, PlanListParams, PlanUpdateParams};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the plans endpoints.
pub struct PlanService<'a> {
    client: &'a Client,
}

impl<'a> PlanService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(&self, params: &PlanListParams) -> Result<ListResponse<Plan>> {
        let mut query = list_params_query(&params.base);
        if let Some(product_id) = &params.product_id {
            query.push(("product_id", product_id.clone()));
        }
        self.client
            .execute(Method::GET, "/plans", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &PlanCreateParams) -> Result<Plan> {
        let resp: DataResponse<Plan> = self
            .client
            .execute(Method::POST, "/plans", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<Plan> {
        let resp: DataResponse<Plan> = self
            .client
            .execute(
                Method::GET,
                &format!("/plans/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn update(&self, id: &str, params: &PlanUpdateParams) -> Result<Plan> {
        let resp: DataResponse<Plan> = self
            .client
            .execute(
                Method::PATCH,
                &format!("/plans/{id}"),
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
                &format!("/plans/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }

    /// `GET /api/v1/plans/compare?plan_ids=...` — compare multiple plans
    /// side by side.
    pub async fn compare(&self, params: &PlanCompareParams) -> Result<ListResponse<Plan>> {
        let query: Vec<(&str, String)> = params
            .plan_ids
            .iter()
            .map(|id| ("plan_ids", id.clone()))
            .collect();
        self.client
            .execute(Method::GET, "/plans/compare", Some(&query), None::<&()>)
            .await
    }
}
