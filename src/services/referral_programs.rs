//! `/api/v1/referral-programs` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{
    ReferralProgram, ReferralProgramCreateParams, ReferralProgramListParams,
    ReferralProgramUpdateParams,
};
use crate::types::{DataResponse, ListResponse};

/// Service wrapper for the referral program endpoints.
pub struct ReferralProgramService<'a> {
    client: &'a Client,
}

impl<'a> ReferralProgramService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(
        &self,
        params: &ReferralProgramListParams,
    ) -> Result<ListResponse<ReferralProgram>> {
        let query = list_params_query(&params.base);
        self.client
            .execute(Method::GET, "/referral-programs", Some(&query), None::<&()>)
            .await
    }

    pub async fn create(&self, params: &ReferralProgramCreateParams) -> Result<ReferralProgram> {
        let resp: DataResponse<ReferralProgram> = self
            .client
            .execute(
                Method::POST,
                "/referral-programs",
                None::<&()>,
                Some(params),
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn get(&self, id: &str) -> Result<ReferralProgram> {
        let resp: DataResponse<ReferralProgram> = self
            .client
            .execute(
                Method::GET,
                &format!("/referral-programs/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await?;
        Ok(resp.data)
    }

    pub async fn update(
        &self,
        id: &str,
        params: &ReferralProgramUpdateParams,
    ) -> Result<ReferralProgram> {
        let resp: DataResponse<ReferralProgram> = self
            .client
            .execute(
                Method::PATCH,
                &format!("/referral-programs/{id}"),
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
                &format!("/referral-programs/{id}"),
                None::<&()>,
                None::<&()>,
            )
            .await
    }
}
