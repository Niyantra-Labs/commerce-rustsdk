//! Subscription lifecycle example: create → pause → resume → change
//! plan → cancel.
//!
//! ```bash
//! cargo run --example subscription_lifecycle
//! ```

use std::env;

use commerce::models::{
    SubscriptionCancelParams, SubscriptionChangePlanParams, SubscriptionCreateParams,
    SubscriptionPauseParams, SubscriptionResumeParams,
};
use commerce::Client;

#[tokio::main]
async fn main() -> commerce::Result<()> {
    let api_key = env::var("COMMERCE_API_KEY").expect("COMMERCE_API_KEY");
    let base_url = env::var("COMMERCE_BASE_URL").unwrap_or_else(|_| "http://localhost:9094".into());
    let org_id = env::var("COMMERCE_ORG_ID").expect("COMMERCE_ORG_ID");
    let customer_id = env::var("CUSTOMER_ID").expect("CUSTOMER_ID");
    let product_id = env::var("PRODUCT_ID").expect("PRODUCT_ID");
    let plan_id = env::var("PLAN_ID").expect("PLAN_ID");
    let upgrade_plan_id = env::var("UPGRADE_PLAN_ID").expect("UPGRADE_PLAN_ID");

    let client = Client::builder(api_key)
        .base_url(base_url)
        .org_id(org_id)
        .build()?;

    // Create.
    let sub = client
        .subscriptions()
        .create(&SubscriptionCreateParams {
            customer_id,
            product_id,
            plan_id,
            quantity: Some(3),
            trial_days: Some(14),
            ..Default::default()
        })
        .await?;
    println!("created subscription {}", sub.id);

    // Pause (e.g. customer requests a hold).
    client
        .subscriptions()
        .pause(
            &sub.id,
            &SubscriptionPauseParams {
                reason: Some("customer request".into()),
            },
        )
        .await?;
    println!("paused");

    // Resume a week later.
    client
        .subscriptions()
        .resume(&sub.id, &SubscriptionResumeParams::default())
        .await?;
    println!("resumed");

    // Change to a higher plan with prorated upgrade billing.
    client
        .subscriptions()
        .change_plan(
            &sub.id,
            &SubscriptionChangePlanParams {
                plan_id: upgrade_plan_id,
                proration_behavior: Some("create_prorations".into()),
                ..Default::default()
            },
        )
        .await?;
    println!("changed plan");

    // Cancel at end of period.
    client
        .subscriptions()
        .cancel(
            &sub.id,
            &SubscriptionCancelParams {
                at_period_end: true,
                reason: Some("demo complete".into()),
            },
        )
        .await?;
    println!("canceled at period end");

    Ok(())
}
