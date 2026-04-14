//! Shared types used across every model and service.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Free-form key-value bag attached to most resources. Matches the Go SDK's
/// `Metadata = map[string]any` — values are arbitrary JSON.
pub type Metadata = HashMap<String, serde_json::Value>;

/// Billing or shipping address, stored as a free-form map. The server does
/// not enforce a specific schema so callers can include country-specific
/// fields (state, province, postal code) as needed.
pub type Address = HashMap<String, serde_json::Value>;

/// Pagination and filtering parameters shared by every list endpoint.
///
/// Each field is optional; set only what you need. The SDK serialises them
/// as query-string parameters using `limit`, `offset`, `search`, `status`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListParams {
    /// Maximum records per page. Server-side default typically 20-25.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Zero-based offset into the result set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// Full-text search filter when supported by the endpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    /// Status filter (values are endpoint-specific).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

impl ListParams {
    /// Create a new empty `ListParams`. Equivalent to `ListParams::default()`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the page size (server-defined maximum, typically ≤ 100).
    #[must_use]
    pub fn with_limit(mut self, limit: i64) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Set the zero-based offset for the next page.
    #[must_use]
    pub fn with_offset(mut self, offset: i64) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Apply a full-text search filter.
    #[must_use]
    pub fn with_search(mut self, search: impl Into<String>) -> Self {
        self.search = Some(search.into());
        self
    }

    /// Filter by status. Valid values depend on the endpoint (for example
    /// `active`, `suspended`, `revoked`).
    #[must_use]
    pub fn with_status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }
}

/// Wrapper for list endpoints that paginate results. Always contains a
/// `data` page plus a `total` count for the entire result set.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListResponse<T> {
    /// The items on the current page.
    pub data: Vec<T>,
    /// Total count across all pages (for building paginators).
    pub total: i64,
}

/// Wrapper for single-resource endpoints — servers return
/// `{"data": <resource>}` for consistency with list responses.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataResponse<T> {
    /// The wrapped resource.
    pub data: T,
}
