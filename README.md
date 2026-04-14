# Niyantra Commerce Rust SDK

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

The official Rust client SDK for [Niyantra Commerce](https://github.com/Niyantra-Labs/commerce) — a self-hostable licensing, billing, and distribution platform for software vendors.

This SDK is the Rust port of [`commerce-gosdk`](https://github.com/Niyantra-Labs/commerce-gosdk). Every model, service, and specialised helper mirrors the Go SDK one-to-one, so examples translate between the two languages without renaming.

## Features

- Full coverage of every Commerce v1 REST endpoint (31 services, 127+ methods)
- Strongly typed request/response models via `serde`
- `async`/`await` throughout, built on `tokio` + `reqwest`
- Automatic retry with exponential backoff on 429 and 5xx
- Client-side token-bucket rate limiting
- HMAC-SHA256 signed usage report ingestion
- Webhook signature verification with constant-time compare
- Ed25519 offline license verification (no network required)
- Async pagination helper for listing endpoints
- `#![forbid(unsafe_code)]` + clippy::pedantic clean
- TLS via `rustls` (default) or `native-tls` (opt-in)

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
commerce = { git = "https://github.com/Niyantra-Labs/commerce-rustsdk" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

**MSRV: Rust 1.75+** (required for `async fn` in traits).

## Quick Start

```rust,no_run
use commerce::models::{LicenseCreateParams, LicenseValidateParams};
use commerce::Client;

#[tokio::main]
async fn main() -> commerce::Result<()> {
    let client = Client::builder("sk_live_your_secret_key")
        .base_url("https://commerce.example.com")
        .org_id("org_abc123")
        .build()?;

    // Issue a license.
    let license = client
        .licenses()
        .create(&LicenseCreateParams {
            product_id: "prod_abc".into(),
            customer_id: "cust_xyz".into(),
            license_type: "perpetual".into(),
            max_activations: Some(5),
            ..Default::default()
        })
        .await?;
    println!("license key: {}", license.license_key);

    // Validate it.
    let validation = client
        .licenses()
        .validate(&LicenseValidateParams {
            license_key: license.license_key.clone(),
            product_version: None,
        })
        .await?;
    println!(
        "valid={}, activations_remaining={}",
        validation.valid, validation.activations_remaining
    );

    Ok(())
}
```

## Authentication

### API key (recommended)

```rust,no_run
# use commerce::Client;
let client = Client::builder("sk_live_your_secret_key").build()?;
# Ok::<(), commerce::Error>(())
```

### JWT bearer token

```rust,no_run
# use commerce::Client;
let client = Client::builder("")
    .bearer_token("eyJhbG...")
    .build()?;
# Ok::<(), commerce::Error>(())
```

Bearer tokens take precedence over API keys when both are set.

### Organization scoping

```rust,no_run
# use commerce::Client;
let client = Client::builder("sk_live").org_id("org_abc123").build()?;

// Swap at runtime (thread-safe):
client.set_org_id("org_xyz789");
# Ok::<(), commerce::Error>(())
```

## Client configuration

```rust,no_run
# use commerce::{Client, retry::RetryPolicy};
# use std::time::Duration;
let client = Client::builder("sk_live")
    .base_url("https://commerce.example.com") // API base URL
    .org_id("org_abc123")                     // Organization scope
    .timeout(Duration::from_secs(30))         // Per-request timeout
    .rate_limit(10.0)                         // 10 req/s token bucket
    .user_agent("my-app/1.0")                 // Custom User-Agent
    .retry_policy(RetryPolicy::default())     // Retry 3x with exp backoff
    .build()?;
# Ok::<(), commerce::Error>(())
```

## Feature flags

| Feature       | Default | Purpose                              |
| ------------- | ------- | ------------------------------------ |
| `rustls`      | yes     | TLS via `rustls`                     |
| `native-tls`  | no      | TLS via the host system TLS stack    |

To use `native-tls`:

```toml
commerce = { git = "...", default-features = false, features = ["native-tls"] }
```

## API services

All endpoints are accessed through service namespaces on the client. Every service method maps to a specific HTTP route.

| Service              | Accessor                      | Base path                       |
| -------------------- | ----------------------------- | ------------------------------- |
| Organizations        | `client.organizations()`      | `/api/v1/organizations`         |
| Products             | `client.products()`           | `/api/v1/products`              |
| Plans                | `client.plans()`              | `/api/v1/plans`                 |
| Customers            | `client.customers()`          | `/api/v1/customers`             |
| Contacts             | `client.contacts()`           | `/api/v1/customers/{id}/contacts` |
| Licenses             | `client.licenses()`           | `/api/v1/licenses`              |
| Activations          | `client.activations()`        | `/api/v1/activations`           |
| Machines             | `client.machines()`           | `/api/v1/machines`              |
| Subscriptions        | `client.subscriptions()`      | `/api/v1/subscriptions`         |
| Entitlements         | `client.entitlements()`       | `/api/v1/entitlements`          |
| Add-ons              | `client.addons()`             | `/api/v1/addons`                |
| Usage meters         | `client.usage_meters()`       | `/api/v1/usage-meters`          |
| Usage adjustments    | `client.usage()`              | `/api/v1/usage-adjustments`     |
| Orders               | `client.orders()`             | `/api/v1/orders`                |
| Payments             | `client.payments()`           | `/api/v1/payments`              |
| Invoices             | `client.invoices()`           | `/api/v1/invoices`              |
| Webhook endpoints    | `client.webhook_endpoints()`  | `/api/v1/webhook-endpoints`     |
| Webhook events       | `client.webhook_events()`     | `/api/v1/webhook-events`        |
| Applications         | `client.applications()`       | `/api/v1/applications`          |
| API keys             | `client.api_keys()`           | `/api/v1/api-keys`              |
| Offline certificates | `client.offline_certificates()` | `/api/v1/offline-certificates` |
| Referral programs    | `client.referral_programs()`  | `/api/v1/referral-programs`     |
| Referral codes       | `client.referral_codes()`     | `/api/v1/referral-codes`        |
| Referral events      | `client.referral_events()`    | `/api/v1/referral-events`       |
| Commission plans     | `client.commission_plans()`   | `/api/v1/commission-plans`      |
| Affiliates           | `client.affiliates()`         | `/api/v1/affiliates`            |
| Affiliate links      | `client.affiliate_links()`    | `/api/v1/affiliate-links`       |
| Affiliate events     | `client.affiliate_events()`   | `/api/v1/affiliate-events`      |
| Commission payouts   | `client.commission_payouts()` | `/api/v1/commission-payouts`    |
| Audit logs           | `client.audit_logs()`         | `/api/v1/audit-logs`            |
| System               | `client.system()`             | `/api/v1/signing-key`, `/health` |

See the [developer guide](doc/developer-guide.md) for a full method-by-method reference.

## Specialised helpers

### Usage reporting

```rust,no_run
use chrono::Utc;
use commerce::models::{UsageReport, UsageReportBatch};
use commerce::{Client, UsageReporter};

# async fn run() -> commerce::Result<()> {
let client = Client::builder("sk_live_api").build()?;
let reporter = UsageReporter::new(client, "sk_usage_signing_secret");

reporter
    .report(&UsageReportBatch {
        reports: vec![UsageReport {
            license_key: "XXXX-XXXX-XXXX-XXXX".into(),
            feature_key: "api_calls".into(),
            quantity: 1_500,
            period_start: Utc::now(),
            period_end: Utc::now(),
            idempotency_key: "unique-key-123".into(),
            client_version: None,
        }],
    })
    .await?;
# Ok(())
# }
```

### Webhook verification

```rust,no_run
use std::collections::HashMap;
use commerce::WebhookVerifier;

# fn run(headers: HashMap<String, String>, body: Vec<u8>) -> Result<(), Box<dyn std::error::Error>> {
let verifier = WebhookVerifier::new("whsec_your_webhook_secret");
let envelope = verifier.verify_and_parse(&headers, &body)?;
println!("event type: {}", envelope.event_type);
# Ok(())
# }
```

### Offline license verification (Ed25519)

```rust,no_run
use commerce::{Client, OfflineVerifier};

# async fn run(cert: String, fingerprint: String) -> Result<(), Box<dyn std::error::Error>> {
// Fetch the public key once (cache on disk in production).
let client = Client::builder("sk_live").build()?;
let key = client.system().signing_key().await?;

// Verify locally — no further network calls needed.
let verifier = OfflineVerifier::from_base64(&key.public_key)?;
let payload = verifier.verify(&cert, Some(&fingerprint))?;
println!("valid until {}", payload.expires_at);
# Ok(())
# }
```

### Pagination

```rust,no_run
use commerce::models::LicenseListParams;
use commerce::types::ListParams;
use commerce::{Client, Paginator};

# async fn run() -> commerce::Result<()> {
let client = Client::builder("sk_live").build()?;

let mut paginator = Paginator::new(25, move |offset, limit| {
    let client = client.clone();
    Box::pin(async move {
        let params = LicenseListParams {
            base: ListParams::new().with_offset(offset).with_limit(limit),
            ..Default::default()
        };
        let page = client.licenses().list(&params).await?;
        Ok((page.data, page.total))
    })
});

while let Some(license) = paginator.next_item().await? {
    println!("{}", license.license_key);
}
# Ok(())
# }
```

## Error handling

All fallible methods return `commerce::Result<T>` which is `Result<T, commerce::Error>`. Pattern match on [`Error`](src/error.rs) variants:

```rust,no_run
use commerce::{Client, Error};

# async fn run() -> commerce::Result<()> {
let client = Client::builder("sk_live").build()?;
match client.customers().get("cust_missing").await {
    Ok(customer) => println!("got {}", customer.name),
    Err(Error::Api { status: 404, .. }) => println!("not found"),
    Err(Error::RateLimited { retry_after }) => println!("slow down: {retry_after:?}"),
    Err(Error::Http(e)) if e.is_timeout() => println!("timeout"),
    Err(err) => return Err(err),
}
# Ok(())
# }
```

The `Error::is_retryable()` helper is useful for building custom retry wrappers on top of the built-in retry policy.

## Examples

The [`examples/`](examples/) directory contains runnable programs for each headline feature:

| Example                                          | Covers                                        |
| ------------------------------------------------ | --------------------------------------------- |
| [`quickstart`](examples/quickstart.rs)           | Issue + validate a license                    |
| [`usage_reporting`](examples/usage_reporting.rs) | HMAC-signed metering batches                  |
| [`webhook_handler`](examples/webhook_handler.rs) | Verify incoming webhook signatures            |
| [`offline_verification`](examples/offline_verification.rs) | Ed25519 offline certificate verify |
| [`pagination`](examples/pagination.rs)           | `Paginator` walking the licenses endpoint     |
| [`subscription_lifecycle`](examples/subscription_lifecycle.rs) | Full create → pause → resume → change plan → cancel flow |

Run any example:

```bash
cargo run --example quickstart
```

## Development

```bash
make test       # cargo test --all-features
make clippy     # cargo clippy --all-targets --all-features -- -D warnings
make check      # fmt-check + clippy + build + test (pre-commit gate)
make doc        # build and open rustdoc
```

See the [developer guide](doc/developer-guide.md) for architecture notes and contribution conventions.

## Versioning

Pre-1.0. The API may change between minor versions as the server API evolves. Once the server API stabilises we'll cut a 1.0 with semver guarantees.

## License

MIT. See [LICENSE](LICENSE).
