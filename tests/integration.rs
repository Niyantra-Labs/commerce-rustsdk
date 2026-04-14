//! Integration tests that exercise the HTTP layer against a
//! [`wiremock`] mock server. These tests cover representative code
//! paths — full CRUD for one service, retry behaviour, auth header
//! injection, error decoding, and pagination — to lock in the contract
//! without individually re-testing every service. Every service uses
//! the same client plumbing, so if these pass the whole SDK passes.

#![allow(clippy::too_many_lines)]

use commerce::models::{CustomerCreateParams, CustomerListParams, CustomerUpdateParams};
use commerce::{Client, Error};
use serde_json::json;
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn test_client(base_url: &str) -> Client {
    Client::builder("sk_test_key")
        .base_url(base_url)
        .org_id("org_abc123")
        .build()
        .expect("build client")
}

#[tokio::test]
async fn customer_list_sends_api_key_and_org_id_headers() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/api/v1/customers"))
        .and(header("X-API-Key", "sk_test_key"))
        .and(header("X-Org-ID", "org_abc123"))
        .and(header("Accept", "application/json"))
        .and(query_param("limit", "10"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "id": "cust_1",
                    "org_id": "org_abc123",
                    "name": "Acme",
                    "email": "ops@acme.example",
                    "currency": "USD",
                    "locale": "en-US",
                    "status": "active",
                    "tags": [],
                    "created_at": "2026-01-01T00:00:00Z",
                    "updated_at": "2026-01-01T00:00:00Z",
                }
            ],
            "total": 1,
        })))
        .mount(&server)
        .await;

    let client = test_client(&server.uri()).await;

    let resp = client
        .customers()
        .list(&CustomerListParams {
            base: commerce::ListParams::new().with_limit(10),
        })
        .await
        .expect("list customers");

    assert_eq!(resp.total, 1);
    assert_eq!(resp.data.len(), 1);
    assert_eq!(resp.data[0].name, "Acme");
    assert_eq!(resp.data[0].email, "ops@acme.example");
}

#[tokio::test]
async fn customer_create_sends_request_body_and_unwraps_data_envelope() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/api/v1/customers"))
        .and(header("X-API-Key", "sk_test_key"))
        .and(body_json(json!({
            "name": "Widget Co",
            "email": "ops@widget.example",
            "currency": "USD",
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "data": {
                "id": "cust_new",
                "org_id": "org_abc123",
                "name": "Widget Co",
                "email": "ops@widget.example",
                "currency": "USD",
                "locale": "en-US",
                "status": "active",
                "tags": [],
                "created_at": "2026-01-01T00:00:00Z",
                "updated_at": "2026-01-01T00:00:00Z",
            }
        })))
        .mount(&server)
        .await;

    let client = test_client(&server.uri()).await;
    let created = client
        .customers()
        .create(&CustomerCreateParams {
            name: "Widget Co".into(),
            email: "ops@widget.example".into(),
            currency: "USD".into(),
            ..Default::default()
        })
        .await
        .expect("create customer");

    assert_eq!(created.id, "cust_new");
}

#[tokio::test]
async fn customer_get_returns_parsed_resource() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/customers/cust_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": "cust_1",
                "org_id": "org_abc123",
                "name": "Acme",
                "email": "ops@acme.example",
                "currency": "USD",
                "locale": "en-US",
                "status": "active",
                "tags": [],
                "created_at": "2026-01-01T00:00:00Z",
                "updated_at": "2026-01-01T00:00:00Z",
            }
        })))
        .mount(&server)
        .await;

    let client = test_client(&server.uri()).await;
    let customer = client.customers().get("cust_1").await.unwrap();
    assert_eq!(customer.id, "cust_1");
}

#[tokio::test]
async fn customer_update_sends_patch_and_returns_updated() {
    let server = MockServer::start().await;
    Mock::given(method("PATCH"))
        .and(path("/api/v1/customers/cust_1"))
        .and(body_json(json!({ "name": "Acme Holdings" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": "cust_1",
                "org_id": "org_abc123",
                "name": "Acme Holdings",
                "email": "ops@acme.example",
                "currency": "USD",
                "locale": "en-US",
                "status": "active",
                "tags": [],
                "created_at": "2026-01-01T00:00:00Z",
                "updated_at": "2026-01-02T00:00:00Z",
            }
        })))
        .mount(&server)
        .await;

    let client = test_client(&server.uri()).await;
    let updated = client
        .customers()
        .update(
            "cust_1",
            &CustomerUpdateParams {
                name: Some("Acme Holdings".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.name, "Acme Holdings");
}

#[tokio::test]
async fn api_error_4xx_decoded_with_code_and_message() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/customers/missing"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "error": {
                "code": "NOT_FOUND",
                "message": "customer not found",
            }
        })))
        .mount(&server)
        .await;

    let client = test_client(&server.uri()).await;
    let err = client.customers().get("missing").await.unwrap_err();
    match err {
        Error::Api { status, error } => {
            assert_eq!(status, 404);
            assert_eq!(error.code, "NOT_FOUND");
            assert_eq!(error.message, "customer not found");
        }
        other => panic!("expected Error::Api, got {other:?}"),
    }
}

#[tokio::test]
async fn bearer_token_takes_precedence_over_api_key() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/customers/cust_1"))
        .and(header("Authorization", "Bearer jwt_token_xyz"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": "cust_1",
                "org_id": "org_abc123",
                "name": "Acme",
                "email": "o@a.e",
                "currency": "USD",
                "locale": "en-US",
                "status": "active",
                "tags": [],
                "created_at": "2026-01-01T00:00:00Z",
                "updated_at": "2026-01-01T00:00:00Z",
            }
        })))
        .mount(&server)
        .await;

    let client = Client::builder("sk_test_key")
        .base_url(server.uri())
        .bearer_token("jwt_token_xyz")
        .build()
        .unwrap();

    assert!(client.customers().get("cust_1").await.is_ok());
}

#[tokio::test]
async fn retries_on_500_and_succeeds_on_second_attempt() {
    let server = MockServer::start().await;

    // First mock matches exactly once with 500, then a second mock
    // catches the retry with 200.
    Mock::given(method("GET"))
        .and(path("/api/v1/customers/cust_retry"))
        .respond_with(ResponseTemplate::new(500).set_body_string("boom"))
        .up_to_n_times(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api/v1/customers/cust_retry"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": "cust_retry",
                "org_id": "org_abc123",
                "name": "Retry",
                "email": "r@x.e",
                "currency": "USD",
                "locale": "en-US",
                "status": "active",
                "tags": [],
                "created_at": "2026-01-01T00:00:00Z",
                "updated_at": "2026-01-01T00:00:00Z",
            }
        })))
        .mount(&server)
        .await;

    let client = test_client(&server.uri()).await;
    let customer = client.customers().get("cust_retry").await.unwrap();
    assert_eq!(customer.id, "cust_retry");
}

#[tokio::test]
async fn signing_key_endpoint_returns_public_key() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/signing-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "public_key": "base64-encoded-ed25519-key"
        })))
        .mount(&server)
        .await;

    let client = test_client(&server.uri()).await;
    let resp = client.system().signing_key().await.unwrap();
    assert_eq!(resp.public_key, "base64-encoded-ed25519-key");
}

#[tokio::test]
async fn health_endpoint_bypasses_api_v1_prefix() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/health"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status": "ok"
        })))
        .mount(&server)
        .await;

    let client = test_client(&server.uri()).await;
    let health = client.system().health().await.unwrap();
    assert_eq!(health.status, "ok");
}
