//! Usage metering models.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::types::ListParams;

/// A metered feature definition for consumption tracking.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageMeter {
    pub id: String,
    pub product_id: String,
    pub feature_key: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub meter_type: String,
    pub unit_name: String,
    pub reset_period: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub soft_limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hard_limit: Option<i64>,
    pub overage_allowed: bool,
    pub overage_rate_cents: i64,
    pub overage_currency: String,
    pub billing_model: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UsageMeterCreateParams {
    pub product_id: String,
    pub feature_key: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub meter_type: String,
    pub unit_name: String,
    pub reset_period: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soft_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hard_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overage_allowed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overage_rate_cents: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overage_currency: Option<String>,
    pub billing_model: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UsageMeterUpdateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soft_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hard_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overage_allowed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overage_rate_cents: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overage_currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UsageMeterListParams {
    #[serde(flatten)]
    pub base: ListParams,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_period: Option<String>,
}

/// A single usage report entry for HMAC-signed ingestion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageReport {
    pub license_key: String,
    pub feature_key: String,
    pub quantity: i64,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub idempotency_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_version: Option<String>,
}

/// Batch envelope for `POST /usage/reports`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UsageReportBatch {
    pub reports: Vec<UsageReport>,
}

/// Aggregated usage summary for a license + meter pair.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageSummary {
    pub license_id: String,
    pub license_key: String,
    pub product_id: String,
    pub meter: Option<UsageMeter>,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub aggregate_total: i64,
    pub adjustment_total: i64,
    pub effective_total: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining_balance: Option<i64>,
    pub soft_limit_state: String,
    pub hard_limit_state: String,
    pub overage_quantity: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_report_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UsageAdjustmentParams {
    pub license_id: String,
    pub meter_id: String,
    pub period_start: DateTime<Utc>,
    pub quantity_delta: i64,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageAdjustment {
    pub id: String,
    pub license_id: String,
    pub meter_id: String,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub quantity_delta: i64,
    pub reason: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UsageCreditParams {
    pub license_id: String,
    pub meter_id: String,
    pub quantity: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageCredit {
    pub id: String,
    pub license_id: String,
    pub meter_id: String,
    pub entry_type: String,
    pub quantity: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}
