//! `/api/v1/machines` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{Machine, MachineCreateParams, MachineListParams, MachineUpdateParams};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the machines endpoints.
pub struct MachineService<'a> {
    client: &'a Client,
}

impl<'a> MachineService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(&self, params: &MachineListParams) -> Result<ListResponse<Machine>> {
        let query = list_params_query(&params.base);
        self.client
            .execute(Method::GET, "/machines", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &MachineCreateParams) -> Result<Machine> {
        let resp: DataResponse<Machine> = self
            .client
            .execute(Method::POST, "/machines", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<Machine> {
        let resp: DataResponse<Machine> = self
            .client
            .execute(
                Method::GET,
                &format!("/machines/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn update(&self, id: &str, params: &MachineUpdateParams) -> Result<Machine> {
        let resp: DataResponse<Machine> = self
            .client
            .execute(
                Method::PATCH,
                &format!("/machines/{id}"),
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
                &format!("/machines/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }

    /// `POST /api/v1/machines/{id}/decommission`.
    pub async fn decommission(&self, id: &str) -> Result<()> {
        self.client
            .execute_empty(
                Method::POST,
                &format!("/machines/{id}/decommission"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }
}
