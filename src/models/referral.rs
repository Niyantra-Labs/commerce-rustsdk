//! Referral program, code, and event models.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::types::{ListParams, Metadata};

/// Referral program configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferralProgram {
    pub id: String,
    pub org_id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub reward_type: String,
    pub reward_value: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reward_currency: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub referrer_reward_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub referrer_reward_value: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_uses_per_referrer: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_total_uses: Option<i64>,
    pub total_uses: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applicable_products: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_order_cents: Option<i64>,
    pub require_purchase: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cooldown_days: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<Metadata>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_until: Option<String>,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReferralProgramCreateParams {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub reward_type: String,
    pub reward_value: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referrer_reward_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referrer_reward_value: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_uses_per_referrer: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_total_uses: Option<i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applicable_products: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_order_cents: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_purchase: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cooldown_days: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rules: Option<Metadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_until: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReferralProgramUpdateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reward_value: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referrer_reward_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referrer_reward_value: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_uses_per_referrer: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_total_uses: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReferralProgramListParams {
    #[serde(flatten)]
    pub base: ListParams,
}

/// A referral code tied to a referrer.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferralCode {
    pub id: String,
    pub program_id: String,
    pub referrer_id: String,
    pub referrer_type: String,
    pub code: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub landing_url: Option<String>,
    pub uses_count: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_uses: Option<i64>,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReferralCodeCreateParams {
    pub program_id: String,
    pub referrer_id: String,
    pub referrer_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub landing_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_uses: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReferralCodeListParams {
    #[serde(flatten)]
    pub base: ListParams,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program_id: Option<String>,
}

/// A referral event (signup, purchase, etc.).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferralEvent {
    pub id: String,
    pub code_id: String,
    pub referred_customer_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributed_order_id: Option<String>,
    pub status: String,
    pub referrer_reward_issued: bool,
    pub referred_reward_issued: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reward_amount_cents: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qualified_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rewarded_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rejected_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rejection_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReferralEventCreateParams {
    pub code_id: String,
    pub referred_customer_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReferralEventListParams {
    #[serde(flatten)]
    pub base: ListParams,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_id: Option<String>,
}
