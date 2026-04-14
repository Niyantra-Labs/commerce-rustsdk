//! `/api/v1/affiliates` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{Affiliate, AffiliateCreateParams, AffiliateListParams, AffiliateUpdateParams};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the affiliates endpoints.
pub struct AffiliateService<'a> {
    client: &'a Client,
}

impl<'a> AffiliateService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(&self, params: &AffiliateListParams) -> Result<ListResponse<Affiliate>> {
        let query = list_params_query(&params.base);
        self.client
            .execute(Method::GET, "/affiliates", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &AffiliateCreateParams) -> Result<Affiliate> {
        let resp: DataResponse<Affiliate> = self
            .client
            .execute(Method::POST, "/affiliates", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<Affiliate> {
        let resp: DataResponse<Affiliate> = self
            .client
            .execute(
                Method::GET,
                &format!("/affiliates/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn update(&self, id: &str, params: &AffiliateUpdateParams) -> Result<Affiliate> {
        let resp: DataResponse<Affiliate> = self
            .client
            .execute(
                Method::PATCH,
                &format!("/affiliates/{id}"),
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
                &format!("/affiliates/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }

    pub async fn approve(&self, id: &str) -> Result<Affiliate> {
        let resp: DataResponse<Affiliate> = self
            .client
            .execute(
                Method::POST,
                &format!("/affiliates/{id}/approve"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn reject(&self, id: &str) -> Result<Affiliate> {
        let resp: DataResponse<Affiliate> = self
            .client
            .execute(
                Method::POST,
                &format!("/affiliates/{id}/reject"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn suspend(&self, id: &str) -> Result<Affiliate> {
        let resp: DataResponse<Affiliate> = self
            .client
            .execute(
                Method::POST,
                &format!("/affiliates/{id}/suspend"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn terminate(&self, id: &str) -> Result<Affiliate> {
        let resp: DataResponse<Affiliate> = self
            .client
            .execute(
                Method::POST,
                &format!("/affiliates/{id}/terminate"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }
}
