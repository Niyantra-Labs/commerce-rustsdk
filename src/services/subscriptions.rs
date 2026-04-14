//! `/api/v1/subscriptions` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{
    Subscription, SubscriptionCancelParams, SubscriptionChangePlanParams, SubscriptionCreateParams,
    SubscriptionListParams, SubscriptionMutationResult, SubscriptionPauseParams,
    SubscriptionRenewParams, SubscriptionResumeParams, SubscriptionSeatParams,
    SubscriptionUpdateParams,
};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the subscriptions endpoints.
pub struct SubscriptionService<'a> {
    client: &'a Client,
}

impl<'a> SubscriptionService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(
        &self,
        params: &SubscriptionListParams,
    ) -> Result<ListResponse<Subscription>> {
        let mut query = list_params_query(&params.base);
        if let Some(c) = &params.customer_id {
            query.push(("customer_id", c.clone()));
        }
        if let Some(p) = &params.product_id {
            query.push(("product_id", p.clone()));
        }
        if let Some(pl) = &params.plan_id {
            query.push(("plan_id", pl.clone()));
        }
        self.client
            .execute(Method::GET, "/subscriptions", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &SubscriptionCreateParams) -> Result<Subscription> {
        let resp: DataResponse<Subscription> = self
            .client
            .execute(Method::POST, "/subscriptions", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<Subscription> {
        let resp: DataResponse<Subscription> = self
            .client
            .execute(
                Method::GET,
                &format!("/subscriptions/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn update(
        &self,
        id: &str,
        params: &SubscriptionUpdateParams,
    ) -> Result<Subscription> {
        let resp: DataResponse<Subscription> = self
            .client
            .execute(
                Method::PATCH,
                &format!("/subscriptions/{id}"),
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn renew(
        &self,
        id: &str,
        params: &SubscriptionRenewParams,
    ) -> Result<SubscriptionMutationResult> {
        self.client
            .execute(
                Method::POST,
                &format!("/subscriptions/{id}/renew"),
                None::<&()>,
                Some(params),
            )
            .await
    }

    pub async fn pause(&self, id: &str, params: &SubscriptionPauseParams) -> Result<Subscription> {
        let resp: DataResponse<Subscription> = self
            .client
            .execute(
                Method::POST,
                &format!("/subscriptions/{id}/pause"),
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn resume(
        &self,
        id: &str,
        params: &SubscriptionResumeParams,
    ) -> Result<Subscription> {
        let resp: DataResponse<Subscription> = self
            .client
            .execute(
                Method::POST,
                &format!("/subscriptions/{id}/resume"),
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn cancel(
        &self,
        id: &str,
        params: &SubscriptionCancelParams,
    ) -> Result<Subscription> {
        let resp: DataResponse<Subscription> = self
            .client
            .execute(
                Method::POST,
                &format!("/subscriptions/{id}/cancel"),
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn change_plan(
        &self,
        id: &str,
        params: &SubscriptionChangePlanParams,
    ) -> Result<SubscriptionMutationResult> {
        self.client
            .execute(
                Method::POST,
                &format!("/subscriptions/{id}/change-plan"),
                None::<&()>,
                Some(params),
            )
            .await
    }

    pub async fn update_seats(
        &self,
        id: &str,
        params: &SubscriptionSeatParams,
    ) -> Result<SubscriptionMutationResult> {
        self.client
            .execute(
                Method::POST,
                &format!("/subscriptions/{id}/seats"),
                None::<&()>,
                Some(params),
            )
            .await
    }
}
