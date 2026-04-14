//! `/api/v1/licenses` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{
    Entitlement, EntitlementOverrideParams, License, LicenseAddon, LicenseAddonPurchaseParams,
    LicenseBulkCreateParams, LicenseBulkCreateResponse, LicenseCreateParams, LicenseListParams,
    LicenseRevokeParams, LicenseSuspendParams, LicenseValidateParams, LicenseValidationResponse,
    UsageSummary,
};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the licenses endpoints.
pub struct LicenseService<'a> {
    client: &'a Client,
}

impl<'a> LicenseService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(&self, params: &LicenseListParams) -> Result<ListResponse<License>> {
        let mut query = list_params_query(&params.base);
        if let Some(p) = &params.product_id {
            query.push(("product_id", p.clone()));
        }
        if let Some(c) = &params.customer_id {
            query.push(("customer_id", c.clone()));
        }
        self.client
            .execute(Method::GET, "/licenses", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &LicenseCreateParams) -> Result<License> {
        let resp: DataResponse<License> = self
            .client
            .execute(Method::POST, "/licenses", None::<&()>, Some(params))
            .await?;
        Ok(resp.data)
    }

    /// `POST /api/v1/licenses/bulk` — issue `count` identical licenses in
    /// one call.
    pub async fn bulk_create(
        &self,
        params: &LicenseBulkCreateParams,
    ) -> Result<LicenseBulkCreateResponse> {
        self.client
            .execute(Method::POST, "/licenses/bulk", None::<&()>, Some(params))
            .await
    }

    pub async fn get(&self, id: &str) -> Result<License> {
        let resp: DataResponse<License> = self
            .client
            .execute(
                Method::GET,
                &format!("/licenses/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn revoke(&self, id: &str, params: &LicenseRevokeParams) -> Result<License> {
        let resp: DataResponse<License> = self
            .client
            .execute(
                Method::POST,
                &format!("/licenses/{id}/revoke"),
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn suspend(&self, id: &str, params: &LicenseSuspendParams) -> Result<License> {
        let resp: DataResponse<License> = self
            .client
            .execute(
                Method::POST,
                &format!("/licenses/{id}/suspend"),
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn reactivate(&self, id: &str) -> Result<License> {
        let resp: DataResponse<License> = self
            .client
            .execute(
                Method::POST,
                &format!("/licenses/{id}/reactivate"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn reissue(&self, id: &str) -> Result<License> {
        let resp: DataResponse<License> = self
            .client
            .execute(
                Method::POST,
                &format!("/licenses/{id}/reissue"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    /// `GET /api/v1/licenses/{id}/features` — resolved feature map.
    pub async fn features(&self, id: &str) -> Result<serde_json::Value> {
        self.client
            .execute(
                Method::GET,
                &format!("/licenses/{id}/features"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }

    /// `POST /api/v1/licenses/validate` — validate a license key against a
    /// product version.
    pub async fn validate(
        &self,
        params: &LicenseValidateParams,
    ) -> Result<LicenseValidationResponse> {
        self.client
            .execute(
                Method::POST,
                "/licenses/validate",
                None::<&()>,
                Some(params),
            )
            .await
    }

    /// `GET /api/v1/licenses/{license_id}/addons`.
    pub async fn list_addons(&self, license_id: &str) -> Result<ListResponse<LicenseAddon>> {
        self.client
            .execute(
                Method::GET,
                &format!("/licenses/{license_id}/addons"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }

    /// `POST /api/v1/licenses/{license_id}/addons/purchase`.
    pub async fn purchase_addon(
        &self,
        license_id: &str,
        params: &LicenseAddonPurchaseParams,
    ) -> Result<LicenseAddon> {
        let resp: DataResponse<LicenseAddon> = self
            .client
            .execute(
                Method::POST,
                &format!("/licenses/{license_id}/addons/purchase"),
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    /// `GET /api/v1/licenses/{license_id}/usage`.
    pub async fn get_usage(&self, license_id: &str) -> Result<ListResponse<UsageSummary>> {
        self.client
            .execute(
                Method::GET,
                &format!("/licenses/{license_id}/usage"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }

    /// `POST /api/v1/licenses/{license_id}/entitlement-overrides`.
    pub async fn upsert_entitlement_override(
        &self,
        license_id: &str,
        params: &EntitlementOverrideParams,
    ) -> Result<Entitlement> {
        let resp: DataResponse<Entitlement> = self
            .client
            .execute(
                Method::POST,
                &format!("/licenses/{license_id}/entitlement-overrides"),
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }
}
