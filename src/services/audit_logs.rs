//! `/api/v1/audit-logs` endpoints.

use reqwest::Method;

use crate::client::{list_params_query, Client};
use crate::error::Result;
use crate::models::{AuditLog, AuditLogListParams};
use crate::types::ListResponse;

/// Service wrapper for the audit log endpoints.
pub struct AuditLogService<'a> {
    client: &'a Client,
}

impl<'a> AuditLogService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    pub async fn list(&self, params: &AuditLogListParams) -> Result<ListResponse<AuditLog>> {
        let mut query = list_params_query(&params.base);
        if let Some(a) = &params.action {
            query.push(("action", a.clone()));
        }
        if let Some(t) = &params.target_type {
            query.push(("target_type", t.clone()));
        }
        if let Some(i) = &params.target_id {
            query.push(("target_id", i.clone()));
        }
        if let Some(a) = &params.actor_id {
            query.push(("actor_id", a.clone()));
        }
        if let Some(s) = &params.severity {
            query.push(("severity", s.clone()));
        }
        if let Some(c) = &params.category {
            query.push(("category", c.clone()));
        }
        self.client
            .execute(Method::GET, "/audit-logs", Some(&query), None::<&()>)
            .await
    }
}
