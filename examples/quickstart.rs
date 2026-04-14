//! End-to-end license lifecycle example.
//!
//! Run with:
//!
//! ```bash
//! cargo run --example quickstart
//! ```
//!
//! Expects these env vars:
//!
//! * `COMMERCE_API_KEY`
//! * `COMMERCE_BASE_URL` (optional, defaults to http://localhost:9094)
//! * `COMMERCE_ORG_ID` (required for org-scoped endpoints)
//! * `PRODUCT_ID`
//! * `CUSTOMER_ID`

use std::env;

use commerce::models::{LicenseCreateParams, LicenseValidateParams};
use commerce::Client;

#[tokio::main]
async fn main() -> commerce::Result<()> {
    let api_key = env::var("COMMERCE_API_KEY").expect("COMMERCE_API_KEY");
    let base_url = env::var("COMMERCE_BASE_URL").unwrap_or_else(|_| "http://localhost:9094".into());
    let org_id = env::var("COMMERCE_ORG_ID").expect("COMMERCE_ORG_ID");
    let product_id = env::var("PRODUCT_ID").expect("PRODUCT_ID");
    let customer_id = env::var("CUSTOMER_ID").expect("CUSTOMER_ID");

    let client = Client::builder(api_key)
        .base_url(base_url)
        .org_id(org_id)
        .build()?;

    // Issue a perpetual license with 5 seats.
    let license = client
        .licenses()
        .create(&LicenseCreateParams {
            product_id,
            customer_id,
            license_type: "perpetual".into(),
            max_activations: Some(5),
            ..Default::default()
        })
        .await?;
    println!("issued license: {}", license.license_key);

    // Validate the key we just issued.
    let validation = client
        .licenses()
        .validate(&LicenseValidateParams {
            license_key: license.license_key.clone(),
            product_version: None,
        })
        .await?;

    println!(
        "valid={}  activations_remaining={}  maintenance_active={}",
        validation.valid, validation.activations_remaining, validation.maintenance_active
    );

    Ok(())
}
