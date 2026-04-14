//! Organization (tenant) models.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::types::{Address, ListParams, Metadata};

/// An organisation (tenant) in the Commerce platform.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Organization {
    /// Unique organisation identifier.
    pub id: String,
    /// Human-readable name.
    pub name: String,
    /// URL-safe slug.
    pub slug: String,
    /// Optional logo URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    /// Optional website URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    /// Billing contact email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing_email: Option<String>,
    /// Free-form billing address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing_address: Option<Address>,
    /// Tax identifier (GSTIN, VAT, EIN, etc.).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    /// ISO 4217 currency code used for invoices.
    pub currency: String,
    /// IANA timezone string.
    pub timezone: String,
    /// Lifecycle status.
    pub status: String,
    /// Organisation-level settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<Metadata>,
    /// Free-form metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    /// Creation timestamp.
    pub created_at: DateTime<Utc>,
    /// Last-updated timestamp.
    pub updated_at: DateTime<Utc>,
}

/// Parameters for creating an organisation.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrganizationCreateParams {
    /// Human-readable name.
    pub name: String,
    /// URL-safe slug.
    pub slug: String,
    /// Optional logo URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    /// Optional website URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    /// Billing contact email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_email: Option<String>,
    /// Free-form billing address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address: Option<Address>,
    /// Tax identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    /// ISO 4217 currency code.
    pub currency: String,
    /// IANA timezone string.
    pub timezone: String,
    /// Organisation-level settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<Metadata>,
    /// Free-form metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

/// Parameters for updating an organisation. All fields optional; unset
/// fields are left untouched on the server.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrganizationUpdateParams {
    /// New name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New slug.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    /// New logo URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo_url: Option<String>,
    /// New website URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    /// New billing email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_email: Option<String>,
    /// New billing address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_address: Option<Address>,
    /// New tax id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_id: Option<String>,
    /// New currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// New timezone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// New status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// New settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<Metadata>,
    /// New metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

/// Filter parameters for listing organisations.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrganizationListParams {
    /// Shared pagination / filter fields.
    #[serde(flatten)]
    pub base: ListParams,
}
