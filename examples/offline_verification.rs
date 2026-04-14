//! Ed25519 offline license verification example.
//!
//! Fetches the signing public key once, then verifies a certificate
//! string without any further network activity.
//!
//! ```bash
//! cargo run --example offline_verification
//! ```

use std::env;

use commerce::{Client, OfflineVerifier};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = env::var("COMMERCE_API_KEY").expect("COMMERCE_API_KEY");
    let base_url = env::var("COMMERCE_BASE_URL").unwrap_or_else(|_| "http://localhost:9094".into());
    let certificate = env::var("CERTIFICATE").expect("CERTIFICATE");
    let fingerprint = env::var("MACHINE_FINGERPRINT").ok();

    // Fetch the platform's Ed25519 public key. Cache this value on disk
    // in production; subsequent verifications do not need the network.
    let client = Client::builder(api_key).base_url(base_url).build()?;
    let key = client.system().signing_key().await?;

    // Local verification — no network.
    let verifier = OfflineVerifier::from_base64(&key.public_key)?;
    let payload = verifier.verify(&certificate, fingerprint.as_deref())?;

    println!(
        "license {} valid until {} (grace ends {})",
        payload.license_key, payload.expires_at, payload.grace_end_at
    );

    if verifier.is_in_grace_period(&payload) {
        println!("warning: certificate is in grace period — refresh soon");
    }

    Ok(())
}
