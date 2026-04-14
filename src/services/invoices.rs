//! `/api/v1/invoices` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{Invoice, InvoiceListParams};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the invoices endpoints.
pub struct InvoiceService<'a> {
    client: &'a Client,
}

impl<'a> InvoiceService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(&self, params: &InvoiceListParams) -> Result<ListResponse<Invoice>> {
        let mut query = list_params_query(&params.base);
        if let Some(c) = &params.customer_id {
            query.push(("customer_id", c.clone()));
        }
        if let Some(s) = &params.subscription_id {
            query.push(("subscription_id", s.clone()));
        }
        self.client
            .execute(Method::GET, "/invoices", Some(&query), None::<&()>)
            .await
    }

    pub async fn get(&self, id: &str) -> Result<Invoice> {
        let resp: DataResponse<Invoice> = self
            .client
            .execute(
                Method::GET,
                &format!("/invoices/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    /// `POST /api/v1/invoices/{id}/send` — email the invoice to the customer.
    pub async fn send(&self, id: &str) -> Result<()> {
        self.client
            .execute_empty(
                Method::POST,
                &format!("/invoices/{id}/send"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }
}
