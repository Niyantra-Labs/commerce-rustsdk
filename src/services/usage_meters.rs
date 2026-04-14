//! `/api/v1/usage-meters` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{
    UsageMeter, UsageMeterCreateParams, UsageMeterListParams, UsageMeterUpdateParams,
};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the usage meter definitions endpoints.
pub struct UsageMeterService<'a> {
    client: &'a Client,
}

impl<'a> UsageMeterService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(&self, params: &UsageMeterListParams) -> Result<ListResponse<UsageMeter>> {
        let mut query = list_params_query(&params.base);
        if let Some(p) = &params.product_id {
            query.push(("product_id", p.clone()));
        }
        if let Some(b) = &params.billing_model {
            query.push(("billing_model", b.clone()));
        }
        if let Some(r) = &params.reset_period {
            query.push(("reset_period", r.clone()));
        }
        self.client
            .execute(Method::GET, "/usage-meters", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &UsageMeterCreateParams) -> Result<UsageMeter> {
        let resp: DataResponse<UsageMeter> = self
            .client
            .execute(Method::POST, "/usage-meters", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<UsageMeter> {
        let resp: DataResponse<UsageMeter> = self
            .client
            .execute(
                Method::GET,
                &format!("/usage-meters/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn update(&self, id: &str, params: &UsageMeterUpdateParams) -> Result<UsageMeter> {
        let resp: DataResponse<UsageMeter> = self
            .client
            .execute(
                Method::PATCH,
                &format!("/usage-meters/{id}"),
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
                &format!("/usage-meters/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }
}
