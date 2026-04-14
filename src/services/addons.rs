//! `/api/v1/addons` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{Addon, AddonCreateParams, AddonListParams, AddonUpdateParams};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the add-ons endpoints.
pub struct AddonService<'a> {
    client: &'a Client,
}

impl<'a> AddonService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(&self, params: &AddonListParams) -> Result<ListResponse<Addon>> {
        let mut query = list_params_query(&params.base);
        if let Some(p) = &params.product_id {
            query.push(("product_id", p.clone()));
        }
        self.client
            .execute(Method::GET, "/addons", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &AddonCreateParams) -> Result<Addon> {
        let resp: DataResponse<Addon> = self
            .client
            .execute(Method::POST, "/addons", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<Addon> {
        let resp: DataResponse<Addon> = self
            .client
            .execute(
                Method::GET,
                &format!("/addons/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn update(&self, id: &str, params: &AddonUpdateParams) -> Result<Addon> {
        let resp: DataResponse<Addon> = self
            .client
            .execute(
                Method::PATCH,
                &format!("/addons/{id}"),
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
                &format!("/addons/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }
}
