//! Automatic pagination with [`commerce::Paginator`].
//!
//! ```bash
//! cargo run --example pagination
//! ```

use std::env;

use commerce::models::LicenseListParams;
use commerce::types::ListParams;
use commerce::{Client, Paginator};

#[tokio::main]
async fn main() -> commerce::Result<()> {
    let api_key = env::var("COMMERCE_API_KEY").expect("COMMERCE_API_KEY");
    let base_url = env::var("COMMERCE_BASE_URL").unwrap_or_else(|_| "http://localhost:9094".into());
    let org_id = env::var("COMMERCE_ORG_ID").expect("COMMERCE_ORG_ID");

    let client = Client::builder(api_key)
        .base_url(base_url)
        .org_id(org_id)
        .build()?;

    // Drive a Paginator over /licenses with pages of 25.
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

    let mut count = 0_usize;
    while let Some(license) = paginator.next_item().await? {
        count += 1;
        if count <= 5 {
            println!("{}: {}", count, license.license_key);
        }
    }
    println!("iterated {count} licenses");

    Ok(())
}
