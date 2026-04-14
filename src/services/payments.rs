//! `/api/v1/payments` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{Payment, PaymentListParams, PaymentReconcileParams, PaymentRefundParams};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the payments endpoints.
pub struct PaymentService<'a> {
    client: &'a Client,
}

impl<'a> PaymentService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(&self, params: &PaymentListParams) -> Result<ListResponse<Payment>> {
        let mut query = list_params_query(&params.base);
        if let Some(o) = &params.order_id {
            query.push(("order_id", o.clone()));
        }
        self.client
            .execute(Method::GET, "/payments", Some(&query), None::<&()>)
            .await
    }

    /// `POST /api/v1/payments/{id}/refund`.
    pub async fn refund(&self, id: &str, params: &PaymentRefundParams) -> Result<Payment> {
        let resp: DataResponse<Payment> = self
            .client
            .execute(
                Method::POST,
                &format!("/payments/{id}/refund"),
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    /// `POST /api/v1/payments/{id}/reconcile` — manual reconciliation.
    pub async fn reconcile(&self, id: &str, params: &PaymentReconcileParams) -> Result<Payment> {
        let resp: DataResponse<Payment> = self
            .client
            .execute(
                Method::POST,
                &format!("/payments/{id}/reconcile"),
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }
}
