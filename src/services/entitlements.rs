//! `/api/v1/entitlements` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{
    Entitlement, EntitlementCreateParams, EntitlementListParams, EntitlementUpdateParams,
};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the entitlements endpoints.
pub struct EntitlementService<'a> {
    client: &'a Client,
}

impl<'a> EntitlementService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(&self, params: &EntitlementListParams) -> Result<ListResponse<Entitlement>> {
        let mut query = list_params_query(&params.base);
        if let Some(p) = &params.product_id {
            query.push(("product_id", p.clone()));
        }
        if let Some(pl) = &params.plan_id {
            query.push(("plan_id", pl.clone()));
        }
        self.client
            .execute(Method::GET, "/entitlements", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &EntitlementCreateParams) -> Result<Entitlement> {
        let resp: DataResponse<Entitlement> = self
            .client
            .execute(Method::POST, "/entitlements", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<Entitlement> {
        let resp: DataResponse<Entitlement> = self
            .client
            .execute(
                Method::GET,
                &format!("/entitlements/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn update(&self, id: &str, params: &EntitlementUpdateParams) -> Result<Entitlement> {
        let resp: DataResponse<Entitlement> = self
            .client
            .execute(
                Method::PATCH,
                &format!("/entitlements/{id}"),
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
                &format!("/entitlements/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }
}
