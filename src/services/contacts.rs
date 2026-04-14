//! `/api/v1/customers/{id}/contacts` endpoints.

use reqwest::Method;

use crate::client::Client;
use crate::error::Result;
use crate::models::{Contact, ContactCreateParams};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the customer-scoped contacts endpoints.
pub struct ContactService<'a> {
    client: &'a Client,
}

impl<'a> ContactService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// `GET /api/v1/customers/{customer_id}/contacts`.
    pub async fn list_contacts(&self, customer_id: &str) -> Result<ListResponse<Contact>> {
        self.client
            .execute(
                Method::GET,
                &format!("/customers/{customer_id}/contacts"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }

    /// `POST /api/v1/customers/{customer_id}/contacts`.
    pub async fn add_contact(
        &self,
        customer_id: &str,
        params: &ContactCreateParams,
    ) -> Result<Contact> {
        let resp: DataResponse<Contact> = self
            .client
            .execute(
                Method::POST,
                &format!("/customers/{customer_id}/contacts"),
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    /// `DELETE /api/v1/contacts/{contact_id}`.
    pub async fn delete_contact(&self, contact_id: &str) -> Result<()> {
        self.client
            .execute_empty(
                Method::DELETE,
                &format!("/contacts/{contact_id}"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }
}
