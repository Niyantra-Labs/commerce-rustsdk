//! `/api/v1/offline-certificates` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{
    OfflineCertificate, OfflineCertificateCreateParams, OfflineCertificateListParams,
    OfflineCertificateRevokeParams, OfflineCertificateVerifyParams,
    OfflineCertificateVerifyResponse,
};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the offline certificate issuance endpoints.
pub struct OfflineCertificateService<'a> {
    client: &'a Client,
}

impl<'a> OfflineCertificateService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn issue(
        &self,
        params: &OfflineCertificateCreateParams,
    ) -> Result<OfflineCertificate> {
        let resp: DataResponse<OfflineCertificate> = self
            .client
            .execute(
                Method::POST,
                "/offline-certificates",
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    /// `POST /api/v1/offline-certificates/verify` — server-side verification.
    /// For no-network verification see [`crate::OfflineVerifier`].
    pub async fn verify(
        &self,
        params: &OfflineCertificateVerifyParams,
    ) -> Result<OfflineCertificateVerifyResponse> {
        self.client
            .execute(
                Method::POST,
                "/offline-certificates/verify",
                None::<&()>,
                Some(params),
            )
            .await
    }

    pub async fn list(
        &self,
        params: &OfflineCertificateListParams,
    ) -> Result<ListResponse<OfflineCertificate>> {
        let mut query = list_params_query(&params.base);
        if let Some(l) = &params.license_id {
            query.push(("license_id", l.clone()));
        }
        if let Some(m) = &params.machine_id {
            query.push(("machine_id", m.clone()));
        }
        self.client
            .execute(
                Method::GET,
                "/offline-certificates",
                Some(&query),
                None::<&()>,
            )
            .await
    }

    pub async fn get(&self, id: &str) -> Result<OfflineCertificate> {
        let resp: DataResponse<OfflineCertificate> = self
            .client
            .execute(
                Method::GET,
                &format!("/offline-certificates/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn approve(&self, id: &str) -> Result<OfflineCertificate> {
        let resp: DataResponse<OfflineCertificate> = self
            .client
            .execute(
                Method::POST,
                &format!("/offline-certificates/{id}/approve"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn revoke(
        &self,
        id: &str,
        params: &OfflineCertificateRevokeParams,
    ) -> Result<OfflineCertificate> {
        let resp: DataResponse<OfflineCertificate> = self
            .client
            .execute(
                Method::POST,
                &format!("/offline-certificates/{id}/revoke"),
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn reissue(&self, id: &str) -> Result<OfflineCertificate> {
        let resp: DataResponse<OfflineCertificate> = self
            .client
            .execute(
                Method::POST,
                &format!("/offline-certificates/{id}/reissue"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }
}
