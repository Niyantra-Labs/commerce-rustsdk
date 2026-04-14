//! Plan models.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::types::{ListParams, Metadata};

/// A pricing plan for a product.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub id: String,
    pub product_id: String,
    pub name: String,
    pub slug: String,
    pub plan_type: String,
    pub billing_interval: String,
    pub price_cents: i64,
    pub currency: String,
    pub setup_fee_cents: i64,
    pub seat_based: bool,
    pub seat_price_cents: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_seats: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_seats: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trial_days: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_activations: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub features: Option<Metadata>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<Metadata>,
    pub is_popular: bool,
    pub sort_order: i64,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlanCreateParams {
    pub product_id: String,
    pub name: String,
    pub slug: String,
    pub plan_type: String,
    pub billing_interval: String,
    pub price_cents: i64,
    pub currency: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub setup_fee_cents: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seat_based: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seat_price_cents: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_seats: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_seats: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_days: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_activations: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Metadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<Metadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_popular: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlanUpdateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_interval: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_cents: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub setup_fee_cents: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seat_based: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seat_price_cents: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_seats: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_seats: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trial_days: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_activations: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Metadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limits: Option<Metadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_popular: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlanListParams {
    #[serde(flatten)]
    pub base: ListParams,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
}

/// Comparison query body — submit as JSON for `POST /plans/compare`, or
/// flattened as query params per Go SDK's `GET /plans/compare?plan_ids=...`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlanCompareParams {
    pub plan_ids: Vec<String>,
}
