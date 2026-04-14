//! `/api/v1/applications` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{
    Application, ApplicationCreateParams, ApplicationListParams, ApplicationUpdateParams,
};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the applications endpoints.
pub struct ApplicationService<'a> {
    client: &'a Client,
}

impl<'a> ApplicationService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(&self, params: &ApplicationListParams) -> Result<ListResponse<Application>> {
        let mut query = list_params_query(&params.base);
        if let Some(p) = &params.product_id {
            query.push(("product_id", p.clone()));
        }
        self.client
            .execute(Method::GET, "/applications", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &ApplicationCreateParams) -> Result<Application> {
        let resp: DataResponse<Application> = self
            .client
            .execute(Method::POST, "/applications", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<Application> {
        let resp: DataResponse<Application> = self
            .client
            .execute(
                Method::GET,
                &format!("/applications/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn update(&self, id: &str, params: &ApplicationUpdateParams) -> Result<Application> {
        let resp: DataResponse<Application> = self
            .client
            .execute(
                Method::PATCH,
                &format!("/applications/{id}"),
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
                &format!("/applications/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }
}
