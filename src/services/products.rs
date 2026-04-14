//! `/api/v1/products` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{Product, ProductCreateParams, ProductListParams, ProductUpdateParams};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the products endpoints.
pub struct ProductService<'a> {
    client: &'a Client,
}

impl<'a> ProductService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(&self, params: &ProductListParams) -> Result<ListResponse<Product>> {
        let query = list_params_query(&params.base);
        self.client
            .execute(Method::GET, "/products", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &ProductCreateParams) -> Result<Product> {
        let resp: DataResponse<Product> = self
            .client
            .execute(Method::POST, "/products", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<Product> {
        let resp: DataResponse<Product> = self
            .client
            .execute(
                Method::GET,
                &format!("/products/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn update(&self, id: &str, params: &ProductUpdateParams) -> Result<Product> {
        let resp: DataResponse<Product> = self
            .client
            .execute(
                Method::PATCH,
                &format!("/products/{id}"),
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
                &format!("/products/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }
}
