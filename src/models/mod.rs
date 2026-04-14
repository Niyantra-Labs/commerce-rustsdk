//! Domain models. Every struct mirrors its Go SDK counterpart field-for-field
//! so wire-level responses round-trip unchanged between the two SDKs.
//!
//! Naming conventions:
//!
//! * Struct names match the Go SDK (`Organization`, `Product`, `Plan`, ...).
//! * Field names are `snake_case` to match the JSON wire format; Rust
//!   rewrites the Go `camelCase` identifiers but the `serde` rename tags
//!   preserve the on-wire keys.
//! * Optional request fields use `Option<T>` with
//!   `#[serde(skip_serializing_if = "Option::is_none")]` so omitted fields
//!   never serialise as `null`.
//! * Timestamps are `chrono::DateTime<chrono::Utc>` when the server sends
//!   true ISO-8601 timestamps, and `Option<String>` where the Go SDK
//!   already uses `*string` — preserving exact wire semantics.

// The field-level documentation on every model would quadruple the file
// sizes without adding signal; the JSON schema is the wire contract and
// is documented centrally in the crate README and the Go SDK doc comments.
#![allow(missing_docs)]

pub mod activation;
pub mod addon;
pub mod affiliate;
pub mod application;
pub mod audit;
pub mod customer;
pub mod entitlement;
pub mod invoice;
pub mod license;
pub mod machine;
pub mod offline_certificate;
pub mod order;
pub mod organization;
pub mod payment;
pub mod plan;
pub mod product;
pub mod referral;
pub mod subscription;
pub mod system;
pub mod usage;
pub mod webhook;

pub use activation::*;
pub use addon::*;
pub use affiliate::*;
pub use application::*;
pub use audit::*;
pub use customer::*;
pub use entitlement::*;
pub use invoice::*;
pub use license::*;
pub use machine::*;
pub use offline_certificate::*;
pub use order::*;
pub use organization::*;
pub use payment::*;
pub use plan::*;
pub use product::*;
pub use referral::*;
pub use subscription::*;
pub use system::*;
pub use usage::*;
pub use webhook::*;
