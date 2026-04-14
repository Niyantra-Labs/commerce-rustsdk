//! HMAC-signed usage reporting example.
//!
//! ```bash
//! cargo run --example usage_reporting
//! ```

use std::env;

use chrono::Utc;
use commerce::models::{UsageReport, UsageReportBatch};
use commerce::{Client, UsageReporter};

#[tokio::main]
async fn main() -> commerce::Result<()> {
    let api_key = env::var("COMMERCE_API_KEY").expect("COMMERCE_API_KEY");
    let secret = env::var("COMMERCE_USAGE_SECRET").expect("COMMERCE_USAGE_SECRET");
    let base_url = env::var("COMMERCE_BASE_URL").unwrap_or_else(|_| "http://localhost:9094".into());
    let license_key = env::var("LICENSE_KEY").expect("LICENSE_KEY");

    let client = Client::builder(api_key).base_url(base_url).build()?;
    let reporter = UsageReporter::new(client, secret);

    reporter
        .report(&UsageReportBatch {
            reports: vec![UsageReport {
                license_key,
                feature_key: "api_calls".into(),
                quantity: 1_500,
                period_start: Utc::now() - chrono::Duration::hours(1),
                period_end: Utc::now(),
                idempotency_key: format!("batch-{}", Utc::now().timestamp()),
                client_version: Some("commerce-rust/0.1".into()),
            }],
        })
        .await?;

    println!("usage report accepted");
    Ok(())
}
