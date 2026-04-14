//! `/api/v1/orders` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{Order, OrderCreateParams, OrderListParams, OrderUpdateParams};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the orders endpoints.
pub struct OrderService<'a> {
    client: &'a Client,
}

impl<'a> OrderService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(&self, params: &OrderListParams) -> Result<ListResponse<Order>> {
        let mut query = list_params_query(&params.base);
        if let Some(c) = &params.customer_id {
            query.push(("customer_id", c.clone()));
        }
        if let Some(p) = &params.product_id {
            query.push(("product_id", p.clone()));
        }
        self.client
            .execute(Method::GET, "/orders", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &OrderCreateParams) -> Result<Order> {
        let resp: DataResponse<Order> = self
            .client
            .execute(Method::POST, "/orders", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<Order> {
        let resp: DataResponse<Order> = self
            .client
            .execute(
                Method::GET,
                &format!("/orders/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn update(&self, id: &str, params: &OrderUpdateParams) -> Result<Order> {
        let resp: DataResponse<Order> = self
            .client
            .execute(
                Method::PATCH,
                &format!("/orders/{id}"),
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    /// `POST /api/v1/orders/{id}/pay` — trigger gateway payment.
    pub async fn pay(&self, id: &str) -> Result<Order> {
        let resp: DataResponse<Order> = self
            .client
            .execute(
                Method::POST,
                &format!("/orders/{id}/pay"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }
}
