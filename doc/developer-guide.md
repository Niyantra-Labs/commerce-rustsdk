# Developer Guide

Deep dive into the architecture, conventions, and contribution workflow
for `commerce-rustsdk`. Pairs with the top-level
[README](../README.md) which covers usage.

## Goals

1. **Go SDK parity.** Every model field, service method, URL, and HTTP
   verb mirrors [`commerce-gosdk`](https://github.com/Niyantra-Labs/commerce-gosdk)
   exactly. Responses round-trip between the two SDKs byte-for-byte.
2. **Idiomatic Rust.** Go patterns are translated to Rust conventions:
   pointer helpers become `Option<T>`, `context.Context` becomes
   `tokio::time::timeout` / `select!`, iterators become async
   paginators, and the error enum replaces string wrapping.
3. **Safe by default.** `#![forbid(unsafe_code)]`, constant-time HMAC
   compare, `subtle::ConstantTimeEq`, `rustls` default TLS, no
   panicking in public APIs.

## Module layout

```
src/
├── lib.rs                  crate root + re-exports + feature-gated docs
├── error.rs                Error enum (Http, Api, Deserialize, RateLimited, ...)
├── client.rs               Client, ClientBuilder, execute() plumbing
├── retry.rs                RetryPolicy with exponential backoff
├── rate_limit.rs           Token-bucket RateLimiter
├── types.rs                ListParams, ListResponse, DataResponse, Metadata, Address
├── pagination.rs           Paginator with next_item() / collect_all()
├── models/                 All domain structs, one file per domain
├── services/               HTTP service namespaces, one file per resource
├── usage_reporter.rs       HMAC-SHA256 usage ingestion
├── webhook_verify.rs       HMAC-SHA256 webhook verification
└── offline_verify.rs       Ed25519 offline license verification
```

Each file is short enough to hold in your head. The `client.rs` and
`services/*.rs` files are the only ones that do I/O.

## Request lifecycle

```
Client.customers().get("cust_1")
          │
          ▼
CustomerService::get(id)
          │
          ▼
Client::execute(GET, "/customers/cust_1", None, None)
          │
          ▼
Client::execute_raw(api_v1_prefix=true, …)
    │
    ├── rate_limiter.acquire()     (if configured)
    ├── build URL                  base_url + "/api/v1" + path
    ├── build headers              Content-Type, Accept, User-Agent,
    │                              auth (X-API-Key | Authorization: Bearer),
    │                              X-Org-ID
    ├── retry loop (0..=max_retries)
    │   ├── HTTP send via reqwest::Client
    │   ├── on transport error    → classify, retry if retryable
    │   ├── on 429 / 5xx          → read Retry-After, back off, retry
    │   ├── on 2xx / 204          → return body bytes
    │   └── on 4xx                → Error::from_api_response(status, body)
    └── return Vec<u8>
          │
          ▼
serde_json::from_slice(&bytes)  → DataResponse<Customer>
          │
          ▼
resp.data  → Customer
```

The retry loop lives in `client.rs::Client::execute_raw`. It clones
headers and body bytes on every attempt so the request is idempotent at
the byte level.

## Model conventions

All domain structs derive `Debug, Clone, Serialize, Deserialize`. Param
structs additionally derive `Default` so callers can use the
spread-update pattern:

```rust
CustomerCreateParams {
    name: "Acme".into(),
    email: "o@a.e".into(),
    currency: "USD".into(),
    ..Default::default()
}
```

* **Optional request fields** use `Option<T>` with
  `#[serde(skip_serializing_if = "Option::is_none")]` so unset fields
  never serialise as `null`.
* **Optional response fields** use `Option<T>` with `#[serde(default)]`
  to tolerate missing fields from older servers.
* **Timestamps** are `chrono::DateTime<chrono::Utc>` for true ISO-8601
  timestamps, and `Option<String>` for fields where the Go SDK uses
  `*string` (usually nullable DB columns that the server returns as
  pre-formatted strings). This preserves byte-for-byte wire parity.
* **Metadata maps** are `HashMap<String, serde_json::Value>` — keep
  them free-form; callers who need typed metadata should deserialise
  them into their own struct.
* **Field renames** use `#[serde(rename = "type")]` for `type` and
  other reserved words, or `#[serde(rename_all = "snake_case")]` for
  bulk renames.
* **Embedded base params** (equivalent to Go's embedded struct) use
  `#[serde(flatten)] pub base: ListParams`.

When adding a new model, open the matching file in `commerce-gosdk`
(`organization.go`, `plan.go`, etc.) and translate field by field.

## Service conventions

Every service is a zero-cost wrapper around a borrowed `Client`:

```rust
pub struct CustomerService<'a> {
    client: &'a Client,
}

impl<'a> CustomerService<'a> {
    pub(crate) fn new(client: &'a Client) -> Self { Self { client } }

    pub async fn list(&self, params: &CustomerListParams) -> Result<ListResponse<Customer>> { … }
    pub async fn create(&self, params: &CustomerCreateParams) -> Result<Customer> { … }
    // …
}
```

Constructors are `pub(crate)` — callers go through `Client::customers()`.

### List endpoints

List endpoints return `ListResponse<T>` directly (the server already
wraps in `{"data": [...], "total": N}`). Query params are built by
extending `list_params_query()` with endpoint-specific filters:

```rust
let mut query = list_params_query(&params.base);
if let Some(p) = &params.product_id {
    query.push(("product_id", p.clone()));
}
self.client
    .execute(Method::GET, "/licenses", Some(&query), None::<&()>)
    .await
```

### Single-resource endpoints

These return a `DataResponse<T>` wrapper on the wire, which the service
unwraps before returning:

```rust
let resp: DataResponse<Customer> = self.client
    .execute(Method::GET, &format!("/customers/{id}"), None::<&()>, None::<&()>)
    .await?;
Ok(resp.data)
```

### Action endpoints (POST without a body)

Use `execute_empty` when the server returns no body, or pass
`None::<&()>` as the body parameter for POST actions that only need the
URL path (e.g. `/licenses/{id}/reactivate`).

## Error taxonomy

```rust
pub enum Error {
    Http(reqwest::Error),
    Api { status: u16, error: ApiError },
    RateLimited { retry_after: Option<Duration> },
    Deserialize(serde_json::Error),
    InvalidInput(String),
    Crypto(String),
    Timeout,
    Canceled,
}
```

Match on the variant you care about and use `.into()` or `?` elsewhere.
`Error::is_retryable()` returns `true` for transport errors, 5xx, and
rate-limited cases — useful for building custom retry wrappers.

`Error::from_api_response(status, body)` decodes the server's standard
error envelope (`{"error": {"code", "message"}}`) and falls back to a
generic `ApiError` when the body is unstructured.

## Retry policy

Default: 3 retries, 500ms initial backoff, multiplier 2, cap 60s. The
policy is queried before each retry via `backoff_for_attempt(n)` which
returns `None` when retries are exhausted.

The `Retry-After` header on 429 / 503 overrides the exponential
schedule but is still clamped to `max_backoff`.

Override per-client:

```rust
let client = Client::builder("sk")
    .retry_policy(RetryPolicy {
        max_retries: 5,
        initial_backoff: Duration::from_millis(200),
        backoff_multiplier: 1.5,
        max_backoff: Duration::from_secs(30),
    })
    .build()?;
```

## Rate limiting

The token bucket in `rate_limit.rs` is sized `rps + 1` (matching the
Go SDK). Calling `acquire().await` blocks until a token is available.
The bucket refills continuously, not on a fixed tick, so burst-then-
sustained traffic is handled smoothly.

Not a substitute for server-side limits — it just keeps you from
hammering the server when your own workload is self-inflicted bursty.

## Crypto notes

### HMAC-SHA256 (usage reporting + webhook verification)

* `hmac` + `sha2` crates (RustCrypto family).
* Constant-time compare via `subtle::ConstantTimeEq` to defeat timing
  attacks on webhook verification.
* Signing payload format for usage reports is
  `{api_key}|{timestamp}|POST|/api/v1/usage/reports|{body}` —
  byte-identical to the Go SDK so either SDK can verify batches
  signed by the other.

### Ed25519 (offline verification)

* `ed25519-dalek` v2 with `rand_core` for tests.
* Public keys are 32 bytes, signatures 64 bytes.
* Certificate format is `base64(payload).base64(signature)` with the
  last `.` as the separator.
* Verifier rejects revoked status, past-grace expiry, and fingerprint
  mismatches before returning the payload.

## Testing

| Kind         | Location            | Coverage                                                        |
| ------------ | ------------------- | --------------------------------------------------------------- |
| Unit         | inline `mod tests`  | client builder, retry backoff, rate limit, HMAC, Ed25519, paginator |
| Doctests     | `//!` + `///` blocks | crate-level snippets in every specialised module                |
| Integration  | `tests/integration.rs` | wiremock-driven CRUD + retry + auth + error decoding          |

Run everything:

```bash
cargo test --all-features
```

Cover all three targets when making structural changes. The integration
suite exercises the HTTP plumbing — if you add a new path or header,
extend a matching wiremock test in `tests/integration.rs`.

## Adding a new service

When the Commerce server adds a new resource, follow these steps:

1. **Add the model file** under `src/models/`. Translate the Go SDK's
   matching file field-for-field.
2. **Add re-exports** to `src/models/mod.rs`.
3. **Add the service file** under `src/services/`. Build the method
   shapes from the Go SDK's `service_*.go` file.
4. **Add the service to `src/services/mod.rs`** as both a `mod` and
   `pub use`.
5. **Add the accessor** on `Client` in `src/client.rs` — one line:
   `pub fn widgets(&self) -> services::WidgetService<'_> { ... }`.
6. **Add a wiremock test** in `tests/integration.rs` for one CRUD
   method to lock in the URL + payload shape.
7. **Update the endpoint table** in `README.md`.
8. **Mark the checkbox** in `TODO.md`.

A new service typically lands in ~150 LOC across those six files.

## Contribution workflow

```bash
# 1. Format + lint + test
make check

# 2. Build + open docs
make doc

# 3. Security audit
make audit
```

PRs must pass `make check`. All new public APIs need at least one
doctest or wiremock test. Crypto changes require an extra reviewer.

## Parity maintenance

The primary rule: **no SDK-specific extensions**. Every field and
method mirrors the Go SDK. When a new endpoint lands on the server:

1. Update `commerce-gosdk` first.
2. Update `commerce-rustsdk` as a separate PR that ports the exact
   shape, preserving JSON key names and HTTP semantics.
3. Both SDK `TODO.md` files get a matching checkbox in the same PR so
   they never drift.

If the Rust SDK needs an ergonomic wrapper the Go SDK doesn't have —
e.g. a builder, a helper trait — add it as a **separate module**
outside `services/` and `models/`, and never let it change the wire
format or service method signatures. Parity is more important than
ergonomics.
