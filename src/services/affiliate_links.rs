//! `/api/v1/affiliate-links` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{
    AffiliateLink, AffiliateLinkCreateParams, AffiliateLinkListParams, AffiliateLinkUpdateParams,
};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the affiliate link endpoints.
pub struct AffiliateLinkService<'a> {
    client: &'a Client,
}

impl<'a> AffiliateLinkService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(
        &self,
        params: &AffiliateLinkListParams,
    ) -> Result<ListResponse<AffiliateLink>> {
        let mut query = list_params_query(&params.base);
        if let Some(a) = &params.affiliate_id {
            query.push(("affiliate_id", a.clone()));
        }
        self.client
            .execute(Method::GET, "/affiliate-links", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &AffiliateLinkCreateParams) -> Result<AffiliateLink> {
        let resp: DataResponse<AffiliateLink> = self
            .client
            .execute(Method::POST, "/affiliate-links", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<AffiliateLink> {
        let resp: DataResponse<AffiliateLink> = self
            .client
            .execute(
                Method::GET,
                &format!("/affiliate-links/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn update(
        &self,
        id: &str,
        params: &AffiliateLinkUpdateParams,
    ) -> Result<AffiliateLink> {
        let resp: DataResponse<AffiliateLink> = self
            .client
            .execute(
                Method::PATCH,
                &format!("/affiliate-links/{id}"),
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn disable(&self, id: &str) -> Result<AffiliateLink> {
        let resp: DataResponse<AffiliateLink> = self
            .client
            .execute(
                Method::POST,
                &format!("/affiliate-links/{id}/disable"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }
}
