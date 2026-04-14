//! `/api/v1/organizations` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{
    Organization, OrganizationCreateParams, OrganizationListParams, OrganizationUpdateParams,
};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the organizations endpoints.
pub struct OrganizationService<'a> {
    client: &'a Client,
}

impl<'a> OrganizationService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// `GET /api/v1/organizations`.
    pub async fn list(
        &self,
        params: &OrganizationListParams,
    ) -> Result<ListResponse<Organization>> {
        let query = list_params_query(&params.base);
        self.client
            .execute(Method::GET, "/organizations", Some(&query), None::<&()>)
            .await
    }

    /// `POST /api/v1/organizations`.
    pub async fn create(&self, params: &OrganizationCreateParams) -> Result<Organization> {
        let resp: DataResponse<Organization> = self
            .client
            .execute(Method::POST, "/organizations", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    /// `GET /api/v1/organizations/{id}`.
    pub async fn get(&self, id: &str) -> Result<Organization> {
        let resp: DataResponse<Organization> = self
            .client
            .execute(
                Method::GET,
                &format!("/organizations/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    /// `PATCH /api/v1/organizations/{id}`.
    pub async fn update(
        &self,
        id: &str,
        params: &OrganizationUpdateParams,
    ) -> Result<Organization> {
        let resp: DataResponse<Organization> = self
            .client
            .execute(
                Method::PATCH,
                &format!("/organizations/{id}"),
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    /// `DELETE /api/v1/organizations/{id}`.
    pub async fn delete(&self, id: &str) -> Result<()> {
        self.client
            .execute_empty(
                Method::DELETE,
                &format!("/organizations/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }
}
