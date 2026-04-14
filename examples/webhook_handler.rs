//! Minimal webhook verification example — standalone, no framework.
//!
//! Demonstrates how to plug [`commerce::WebhookVerifier`] into any HTTP
//! handler. Drop this into an axum/actix/warp handler by replacing the
//! framework-free `handle` function below with an equivalent that
//! extracts headers + body from your framework's request type.
//!
//! ```bash
//! cargo run --example webhook_handler
//! ```

use std::collections::HashMap;

use commerce::{WebhookVerifier, WebhookVerifyError};

/// Framework-agnostic webhook handler. Return `Ok(())` on valid delivery,
/// `Err` on any signature/timestamp failure.
fn handle(
    verifier: &WebhookVerifier,
    headers: &HashMap<String, String>,
    body: &[u8],
) -> Result<String, WebhookVerifyError> {
    let envelope = verifier.verify_and_parse(headers, body)?;
    // Match on envelope.event_type and dispatch per event. The Go SDK
    // ships type constants in `commerce::models::webhook::event_types`.
    let summary = format!(
        "received event {} (id={}) for org {}",
        envelope.event_type, envelope.id, envelope.org_id
    );
    Ok(summary)
}

fn main() {
    let verifier = WebhookVerifier::new("whsec_example");

    // A real handler would read these from the incoming HTTP request.
    let headers = HashMap::new();
    let body: Vec<u8> = Vec::new();

    match handle(&verifier, &headers, &body) {
        Ok(summary) => println!("{summary}"),
        Err(err) => eprintln!("webhook rejected: {err}"),
    }
}
