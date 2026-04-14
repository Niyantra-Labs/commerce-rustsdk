//! Offline certificate issuance models.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::types::{ListParams, Metadata};

/// A certificate for offline license verification.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfflineCertificate {
    pub id: String,
    pub license_id: String,
    pub machine_id: String,
    pub certificate: String,
    pub certificate_hash: String,
    pub policy_duration_hours: i64,
    pub grace_hours: i64,
    pub status: String,
    pub issued_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_verified_at: Option<String>,
    pub requires_approval: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revoked_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revoked_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revoke_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OfflineCertificateCreateParams {
    pub license_id: String,
    pub machine_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_duration_hours: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grace_hours: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OfflineCertificateVerifyParams {
    pub certificate: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfflineCertificateVerifyResponse {
    pub valid: bool,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "certificate"
    )]
    pub cert: Option<OfflineCertificate>,
    #[serde(default)]
    pub error: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OfflineCertificateListParams {
    #[serde(flatten)]
    pub base: ListParams,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub machine_id: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OfflineCertificateRevokeParams {
    pub reason: String,
}
