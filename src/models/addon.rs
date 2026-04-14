//! Add-on models (purchasable product extensions).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::types::{ListParams, Metadata};

/// A purchasable add-on for a product.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Addon {
    pub id: String,
    pub product_id: String,
    pub name: String,
    pub slug: String,
    pub price_cents: i64,
    pub currency: String,
    pub addon_type: String,
    pub billing_mode: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entitlements: Option<Metadata>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub compatible_plan_ids: Vec<String>,
    pub sort_order: i64,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AddonCreateParams {
    pub product_id: String,
    pub name: String,
    pub slug: String,
    pub price_cents: i64,
    pub currency: String,
    pub addon_type: String,
    pub billing_mode: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entitlements: Option<Metadata>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub compatible_plan_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AddonUpdateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price_cents: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addon_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entitlements: Option<Metadata>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub compatible_plan_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AddonListParams {
    #[serde(flatten)]
    pub base: ListParams,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_id: Option<String>,
}

/// A purchased add-on attached to a license.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicenseAddon {
    pub id: String,
    pub license_id: String,
    pub addon_id: String,
    pub purchased_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LicenseAddonPurchaseParams {
    pub addon_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}
