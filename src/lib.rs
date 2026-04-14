//! Official Rust client SDK for [Niyantra Commerce](https://github.com/Niyantra-Labs/commerce),
//! a self-hostable licensing, billing, and distribution platform for software
//! vendors.
//!
//! The SDK covers every REST endpoint exposed by the Commerce v1 API plus three
//! specialised helpers that run crypto client-side: HMAC-signed usage reporting,
//! webhook signature verification, and Ed25519 offline license verification.
//!
//! # Quick start
//!
//! ```no_run
//! use commerce::{Client, models::LicenseCreateParams};
//!
//! # async fn run() -> commerce::Result<()> {
//! let client = Client::builder("sk_live_your_secret_key")
//!     .base_url("https://commerce.example.com")
//!     .org_id("org_abc123")
//!     .build()?;
//!
//! // Issue a license.
//! let license = client
//!     .licenses()
//!     .create(&LicenseCreateParams {
//!         product_id: "prod_abc".into(),
//!         customer_id: "cust_xyz".into(),
//!         license_type: "perpetual".into(),
//!         max_activations: Some(5),
//!         ..Default::default()
//!     })
//!     .await?;
//!
//! println!("issued {}", license.license_key);
//! # Ok(())
//! # }
//! ```
//!
//! # Authentication
//!
//! The SDK supports two authentication schemes, matching the Go SDK's
//! behaviour one-to-one:
//!
//! * **API key** (default) — passed to [`Client::builder`] and sent as the
//!   `X-API-Key` header on every request.
//! * **JWT bearer token** — supplied via
//!   [`ClientBuilder::bearer_token`](crate::client::ClientBuilder::bearer_token).
//!   The bearer token, when set, takes precedence over the API key.
//!
//! Organisation-scoped endpoints read the `X-Org-ID` header which can be set
//! globally via [`ClientBuilder::org_id`] or swapped at runtime via
//! [`Client::set_org_id`].
//!
//! # Feature flags
//!
//! * `rustls` *(default)* — TLS via [`rustls`](https://crates.io/crates/rustls).
//! * `native-tls` — use the host system TLS stack. Mutually exclusive with
//!   `rustls`; disable default features when enabling.
//!
//! # Parity with the Go SDK
//!
//! Every type and service mirrors
//! [`commerce-gosdk`](https://github.com/Niyantra-Labs/commerce-gosdk). Model
//! fields preserve the exact JSON names and shapes so responses round-trip
//! between the two SDKs without translation.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::module_name_repetitions)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::must_use_candidate)]
#![allow(clippy::too_many_lines)]
#![allow(clippy::needless_pass_by_value)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::cast_possible_wrap)]
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::cast_sign_loss)]
#![allow(clippy::missing_panics_doc)]
// Service methods are thin HTTP wrappers — their names + types +
// the endpoint table in README.md document them completely. We
// don't require per-method doc comments in the services tree.
#![cfg_attr(not(doc), allow(missing_docs))]

pub mod client;
pub mod error;
pub mod models;
pub mod offline_verify;
pub mod pagination;
pub mod rate_limit;
pub mod retry;
pub mod services;
pub mod types;
pub mod usage_reporter;
pub mod webhook_verify;

pub use client::{Client, ClientBuilder};
pub use error::{ApiError, Error, Result};
pub use offline_verify::{OfflineCertificatePayload, OfflineVerifier, OfflineVerifyError};
pub use pagination::Paginator;
pub use types::{Address, DataResponse, ListParams, ListResponse, Metadata};
pub use usage_reporter::UsageReporter;
pub use webhook_verify::{WebhookVerifier, WebhookVerifyError};

/// SDK version string, matched to the Cargo package version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Default API base URL. Override per-client via
/// [`ClientBuilder::base_url`](crate::client::ClientBuilder::base_url).
pub const DEFAULT_BASE_URL: &str = "http://localhost:9094";

/// Versioned API path prefix (v1).
pub const API_V1_PATH: &str = "/api/v1";
