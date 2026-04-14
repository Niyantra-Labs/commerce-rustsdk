//! Service namespaces that map domain operations to HTTP calls.
//!
//! Each service is a lightweight wrapper around a borrowed [`crate::Client`].
//! The wrappers are constructed via the client's accessor methods
//! (`client.licenses()`, `client.customers()`, ...) and discarded after
//! use — they hold no state beyond the reference.
//!
//! The module layout and method names mirror the
//! [Go SDK's `service_*.go` files](https://github.com/Niyantra-Labs/commerce-gosdk)
//! exactly, so users can translate examples between languages without
//! renaming anything.

mod activations;
mod addons;
mod affiliate_events;
mod affiliate_links;
mod affiliates;
mod api_keys;
mod applications;
mod audit_logs;
mod commission_payouts;
mod commission_plans;
mod contacts;
mod customers;
mod entitlements;
mod invoices;
mod licenses;
mod machines;
mod offline_certificates;
mod orders;
mod organizations;
mod payments;
mod plans;
mod products;
mod referral_codes;
mod referral_events;
mod referral_programs;
mod subscriptions;
mod system;
mod usage;
mod usage_meters;
mod webhook_endpoints;
mod webhook_events;

pub use activations::ActivationService;
pub use addons::AddonService;
pub use affiliate_events::AffiliateEventService;
pub use affiliate_links::AffiliateLinkService;
pub use affiliates::AffiliateService;
pub use api_keys::ApiKeyService;
pub use applications::ApplicationService;
pub use audit_logs::AuditLogService;
pub use commission_payouts::CommissionPayoutService;
pub use commission_plans::CommissionPlanService;
pub use contacts::ContactService;
pub use customers::CustomerService;
pub use entitlements::EntitlementService;
pub use invoices::InvoiceService;
pub use licenses::LicenseService;
pub use machines::MachineService;
pub use offline_certificates::OfflineCertificateService;
pub use orders::OrderService;
pub use organizations::OrganizationService;
pub use payments::PaymentService;
pub use plans::PlanService;
pub use products::ProductService;
pub use referral_codes::ReferralCodeService;
pub use referral_events::ReferralEventService;
pub use referral_programs::ReferralProgramService;
pub use subscriptions::SubscriptionService;
pub use system::SystemService;
pub use usage::UsageService;
pub use usage_meters::UsageMeterService;
pub use webhook_endpoints::WebhookEndpointService;
pub use webhook_events::WebhookEventService;
