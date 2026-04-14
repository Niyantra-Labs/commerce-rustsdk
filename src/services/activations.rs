//! `/api/v1/activations` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{
    ActivateParams, ActivateResponse, Activation, ActivationListParams, DeactivateByKeyParams,
};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the activations endpoints.
pub struct ActivationService<'a> {
    client: &'a Client,
}

impl<'a> ActivationService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// `POST /api/v1/activations` — activate a license on a machine.
    pub async fn activate(&self, params: &ActivateParams) -> Result<ActivateResponse> {
        self.client
            .execute(Method::POST, "/activations", None::<&()>, Some(params))
            .await
    }

    /// `POST /api/v1/activations/deactivate` — deactivate by license key +
    /// machine fingerprint.
    pub async fn deactivate_by_key(&self, params: &DeactivateByKeyParams) -> Result<()> {
        self.client
            .execute_empty(
                Method::POST,
                "/activations/deactivate",
                None::<&()>,
                Some(params),
            )
            .await
    }

    pub async fn list(&self, params: &ActivationListParams) -> Result<ListResponse<Activation>> {
        let mut query = list_params_query(&params.base);
        if let Some(l) = &params.license_id {
            query.push(("license_id", l.clone()));
        }
        if let Some(m) = &params.machine_id {
            query.push(("machine_id", m.clone()));
        }
        self.client
            .execute(Method::GET, "/activations", Some(&query), None::<&()>)
            .await
    }

    pub async fn get(&self, id: &str) -> Result<Activation> {
        let resp: DataResponse<Activation> = self
            .client
            .execute(
                Method::GET,
                &format!("/activations/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    /// `POST /api/v1/activations/{id}/deactivate`.
    pub async fn deactivate(&self, id: &str) -> Result<()> {
        self.client
            .execute_empty(
                Method::POST,
                &format!("/activations/{id}/deactivate"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }
}
