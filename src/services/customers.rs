//! `/api/v1/customers` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{Customer, CustomerCreateParams, CustomerListParams, CustomerUpdateParams};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the customers endpoints.
pub struct CustomerService<'a> {
    client: &'a Client,
}

impl<'a> CustomerService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(&self, params: &CustomerListParams) -> Result<ListResponse<Customer>> {
        let query = list_params_query(&params.base);
        self.client
            .execute(Method::GET, "/customers", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &CustomerCreateParams) -> Result<Customer> {
        let resp: DataResponse<Customer> = self
            .client
            .execute(Method::POST, "/customers", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<Customer> {
        let resp: DataResponse<Customer> = self
            .client
            .execute(
                Method::GET,
                &format!("/customers/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn update(&self, id: &str, params: &CustomerUpdateParams) -> Result<Customer> {
        let resp: DataResponse<Customer> = self
            .client
            .execute(
                Method::PATCH,
                &format!("/customers/{id}"),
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
                &format!("/customers/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }
}
