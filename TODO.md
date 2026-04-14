# Niyantra Commerce Rust SDK - TODO

Parallel to [`commerce-gosdk`](https://github.com/Niyantra-Labs/commerce-gosdk). The surface area mirrors the
Go SDK one-to-one; crate/idiom choices are Rust-native. Track the Go SDK's
TODO when adding new endpoints so both stay in sync.

## Phase 1: Core SDK

### 1.1 Project Setup
- [ ] Initialize Cargo workspace (`cargo init --lib`)
- [ ] Set crate name to `commerce` (published as `niyantra-commerce`)
- [ ] Set up `src/` module layout — one file per domain (customer, license, ...) + a `services/` mod for HTTP surfaces
- [ ] Configure `rust-toolchain.toml` pinning stable; MSRV 1.75+
- [ ] `Cargo.toml` metadata: authors, license = "MIT", description, repository, keywords, categories
- [ ] Dependencies — runtime: `tokio` (rt-multi-thread, macros), `reqwest` (json, rustls-tls), `serde` + `serde_json`, `thiserror`, `url`, `chrono` (serde), `uuid` (serde)
- [ ] Dependencies — crypto: `hmac`, `sha2`, `ed25519-dalek`, `base64`, `subtle` (constant-time compare)
- [ ] Dependencies — dev: `tokio-test`, `wiremock`, `pretty_assertions`, `mockito` (pick one)
- [ ] Feature flags: default = `["rustls"]`, optional `native-tls`, optional `tracing` for observability hooks
- [ ] `Makefile`: fmt, clippy (-D warnings), test, build, doc, check, audit
- [ ] `LICENSE` (MIT, same text as Go SDK)
- [ ] `.gitignore` (target/, Cargo.lock kept, IDE dirs ignored)
- [ ] `rustfmt.toml` — max_width 100, imports_granularity = "Crate"
- [ ] `clippy.toml` — warn on `missing_docs`, `unwrap_used`, `expect_used` outside tests

### 1.2 Type System & Models
- [ ] Shared: `ListParams`, `ListResponse<T>`, `ApiError`, `DataResponse<T>`, `Metadata`
- [ ] `ListParams` builder with `limit`, `offset`, `search`, `sort`, `status` etc.
- [ ] Error type — `enum Error` via `thiserror`: `Http`, `Api { code, message, details }`, `Deserialize`, `RateLimited { retry_after }`, `InvalidInput`, `Crypto`
- [ ] `Result<T>` alias (`type Result<T> = std::result::Result<T, Error>`)
- [ ] `Organization` model + `CreateOrganization` / `UpdateOrganization` / `ListOrganizationsParams`
- [ ] `Product` model + create/update/list params
- [ ] `Plan` model + create/update/list/compare params
- [ ] `Customer` model + create/update/list params
- [ ] `Contact` model + create params
- [ ] `License` model + create/bulk-create/validate/revoke/suspend params
- [ ] `LicenseValidationResponse` + `ResolvedFeature`
- [ ] `Activation` model + activate/deactivate params
- [ ] `Machine` model + create/update/list params
- [ ] `Subscription` model + create/update/renew/pause/resume/cancel/change-plan/seats params
- [ ] `SubscriptionMutationResult` + `ProrationPreview`
- [ ] `Entitlement` model + create/update/list/override params
- [ ] `Addon` model + create/update/list params
- [ ] `LicenseAddon` + purchase params
- [ ] `UsageMeter` model + create/update/list params
- [ ] `UsageReport`, `UsageReportBatch`, `UsageSummary`
- [ ] `UsageAdjustment` + `UsageCredit` models
- [ ] `Order` model + `LineItem` + create/update/list params
- [ ] `Payment` model + refund/reconcile params
- [ ] `Invoice` model + list params
- [ ] `WebhookEndpoint` + `WebhookEvent` models + create/update/list params
- [ ] `WebhookEventEnvelope` + event type constants as `enum WebhookEventType` with serde rename_all = "snake_case"
- [ ] `Application` + `ApiKey` models + create/list/revoke params
- [ ] `OfflineCertificate` model + create/verify/list/revoke params
- [ ] `ReferralProgram`, `ReferralCode`, `ReferralEvent` models + params
- [ ] `CommissionPlan`, `Affiliate`, `AffiliateLink`, `AffiliateEvent` models + params
- [ ] `CommissionPayout` model + create/list params
- [ ] `AuditLog` model + list params
- [ ] `SigningKeyResponse`
- [ ] Consistent `#[derive(Debug, Clone, Serialize, Deserialize)]` on all models
- [ ] `#[serde(skip_serializing_if = "Option::is_none")]` on every optional request field
- [ ] `chrono::DateTime<Utc>` for timestamps; `uuid::Uuid` for IDs; `rust_decimal::Decimal` for money fields

### 1.3 HTTP Client
- [ ] `Client` struct holding `reqwest::Client`, base URL, auth, org id, rate limiter, retry config
- [ ] `ClientBuilder` with `new(api_key)`, `base_url`, `http_client`, `bearer_token`, `org_id`, `user_agent`, `timeout`, `rate_limit`, `max_retries`, `build()`
- [ ] Service namespaces exposed as `&self` accessors (e.g. `client.customers()`, `client.licenses()`) returning lightweight wrapper types sharing the inner `Arc<Inner>`
- [ ] API key auth — `X-API-Key` header
- [ ] JWT bearer auth — `Authorization: Bearer ...` header
- [ ] Org scoping — `X-Org-ID` header
- [ ] Client-side rate limiting via `governor` or `tokio::sync::Semaphore`-based token bucket
- [ ] Automatic retry with exponential backoff for 429 + 5xx — configurable max attempts + base delay
- [ ] Respect `Retry-After` header (seconds or HTTP-date)
- [ ] JSON request body via `serde_json`
- [ ] JSON response decoding with graceful fallback to `Error::Deserialize` on malformed bodies
- [ ] Error response parsing — decode JSON error envelope into `Error::Api { code, message, details }`
- [ ] Query param helpers (`add_list_params`, `add_query_param`) using `reqwest::RequestBuilder::query`
- [ ] Thread-safe org id updates via `RwLock` or atomic swap (clients shared across tasks)
- [ ] Custom `User-Agent` string with SDK version from `CARGO_PKG_VERSION`
- [ ] Tracing spans (feature-gated) on every request with method, URL, status, latency

### 1.4 Service Implementations
Each service is a `pub struct` holding `Arc<Inner>` with async methods returning `Result<T>`. All list methods return `ListResponse<T>`. Single-item fetches return `Result<T>` with 404 → `Error::Api`.

- [ ] `OrganizationService`: list, create, get, update, delete
- [ ] `ProductService`: list, create, get, update, delete
- [ ] `PlanService`: list, create, get, update, delete, compare
- [ ] `CustomerService`: list, create, get, update, delete
- [ ] `ContactService`: list_contacts, add_contact, delete_contact
- [ ] `LicenseService`: list, create, bulk_create, get, revoke, suspend, reactivate, reissue, features, validate, list_addons, purchase_addon, get_usage, upsert_entitlement_override
- [ ] `ActivationService`: activate, deactivate_by_key, list, get, deactivate
- [ ] `MachineService`: list, create, get, update, delete, decommission
- [ ] `SubscriptionService`: list, create, get, update, renew, pause, resume, cancel, change_plan, update_seats
- [ ] `EntitlementService`: list, create, get, update, delete
- [ ] `AddonService`: list, create, get, update, delete
- [ ] `UsageMeterService`: list, create, get, update, delete
- [ ] `UsageService`: create_adjustment, grant_credits
- [ ] `OrderService`: list, create, get, update, pay
- [ ] `PaymentService`: list, refund, reconcile
- [ ] `InvoiceService`: list, get, send
- [ ] `WebhookEndpointService`: list, create, get, update, delete
- [ ] `WebhookEventService`: list, get, retry
- [ ] `ApplicationService`: list, create, get, update, delete
- [ ] `ApiKeyService`: list, create, get, rotate, revoke, delete
- [ ] `OfflineCertificateService`: issue, verify, list, get, approve, revoke, reissue
- [ ] `ReferralProgramService`: list, create, get, update, delete
- [ ] `ReferralCodeService`: list, create, get, disable
- [ ] `ReferralEventService`: list, create, get, qualify, reward, reject
- [ ] `CommissionPlanService`: list, create, get, update, delete
- [ ] `AffiliateService`: list, create, get, update, delete, approve, reject, suspend, terminate
- [ ] `AffiliateLinkService`: list, create, get, update, disable
- [ ] `AffiliateEventService`: list, create, get, review
- [ ] `CommissionPayoutService`: list, create, get, approve, pay, fail, reverse
- [ ] `AuditLogService`: list
- [ ] `SystemService`: signing_key, health

### 1.5 Specialized Features
- [ ] `UsageReporter`: HMAC-SHA256 signed usage report ingestion (separate submodule to keep crypto deps gated)
- [ ] `WebhookVerifier`: HMAC-SHA256 signature verification with constant-time compare via `subtle`
- [ ] `OfflineVerifier`: Ed25519 certificate verification with `ed25519-dalek`, no network required
- [ ] Async pagination via `futures::stream::Stream` — `list_all(...)` returns `impl Stream<Item = Result<T>>`
- [ ] `collect_all(...)` helper that drains a stream into `Vec<T>` with a cap

### 1.6 Documentation
- [ ] `README.md` with full API reference, badge row, quick-start
- [ ] `doc/developer-guide.md` with architecture notes, retry semantics, auth flows
- [ ] Rustdoc `//!` crate-level overview in `src/lib.rs`
- [ ] Rustdoc `///` on every public item with at least one usage example
- [ ] `examples/quickstart.rs` — license management
- [ ] `examples/usage_reporting.rs` — HMAC-signed
- [ ] `examples/webhook_handler.rs` — axum handler with signature verification
- [ ] `examples/offline_verification.rs` — Ed25519
- [ ] `examples/pagination.rs` — stream consumption
- [ ] `examples/subscription_lifecycle.rs`

---

## Phase 2: Testing

### 2.1 Unit Tests
- [ ] Client construction and builder tests
- [ ] Request building tests (headers, auth, URL construction) using `reqwest::RequestBuilder` inspection
- [ ] Error decoding tests (malformed JSON, missing fields, non-JSON bodies)
- [ ] Retry logic tests — fake transport returning 429, 500, then 200; assert attempt count + backoff delays
- [ ] Rate limiter tests — ensure requests are spaced, burst allowance, fairness
- [ ] Query parameter building tests
- [ ] `Option<T>` helper ergonomics tests

### 2.2 Service Tests (with `wiremock`)
- [ ] Organization CRUD
- [ ] Product CRUD
- [ ] Plan CRUD + Compare
- [ ] Customer CRUD + Contact
- [ ] License CRUD + Validate + BulkCreate
- [ ] Activation Activate/Deactivate
- [ ] Machine CRUD + Decommission
- [ ] Subscription lifecycle (create, renew, pause, resume, cancel, change-plan, seats)
- [ ] Entitlement CRUD + Override
- [ ] Addon CRUD + Purchase
- [ ] UsageMeter CRUD
- [ ] Usage Adjustment + Credit
- [ ] Order CRUD + Pay
- [ ] Payment List + Refund + Reconcile
- [ ] Invoice List + Get + Send
- [ ] Webhook Endpoint CRUD
- [ ] Webhook Event List + Get + Retry
- [ ] Application + ApiKey CRUD
- [ ] OfflineCertificate lifecycle
- [ ] Referral Program/Code/Event
- [ ] Affiliate/Link/Event/Payout
- [ ] AuditLog List
- [ ] System SigningKey + Health

### 2.3 Specialized Feature Tests
- [ ] `UsageReporter` HMAC signature generation tests (golden values shared with gosdk)
- [ ] `UsageReporter` retry behaviour tests
- [ ] `WebhookVerifier` signature verification tests (known-good + known-bad vectors)
- [ ] `WebhookVerifier` timestamp tolerance tests
- [ ] `WebhookVerifier` edge cases (missing headers, expired, tampered, length-mismatched signatures)
- [ ] `OfflineVerifier` Ed25519 verification tests with keypair fixtures
- [ ] `OfflineVerifier` expiry + grace period tests
- [ ] `OfflineVerifier` machine fingerprint matching tests
- [ ] Stream pagination tests (empty, single page, multi-page) using `wiremock::MockServer::set_response`
- [ ] Stream error propagation tests
- [ ] `collect_all` cap tests

### 2.4 Integration Tests (`tests/` top-level)
- [ ] Test fixtures + helpers (spawn `wiremock::MockServer`, return configured `Client`)
- [ ] End-to-end license lifecycle (create → validate → activate → deactivate)
- [ ] End-to-end subscription lifecycle
- [ ] End-to-end usage reporting
- [ ] End-to-end webhook delivery

---

## Phase 3: Enhancements

### 3.1 Observability
- [ ] `tracing` feature flag — instrument every request with a span
- [ ] Request/response debug events (body capture gated behind `debug` feature)
- [ ] Request timing metrics emitted as `tracing` fields
- [ ] Retry attempt events
- [ ] OpenTelemetry integration via `tracing-opentelemetry`

### 3.2 Advanced Client Features
- [ ] Request middleware — `tower::Service`-shaped interceptor interface
- [ ] Custom header injection per-request via `RequestBuilder` extension
- [ ] Proxy support via `reqwest::Proxy` — honor `HTTP_PROXY` / `HTTPS_PROXY`
- [ ] Connection pool tuning (max idle per host, idle timeout)
- [ ] Configurable max retries + backoff multiplier + jitter
- [ ] Idempotency-Key auto-generation for POST (UUID v4)
- [ ] Request ID propagation (`X-Request-ID` in + out)

### 3.3 Developer Experience
- [ ] Rustdoc examples for all major types and methods
- [ ] Typed webhook event handling — `match envelope.event_type { WebhookEventType::LicenseIssued => ... }` with payload deserialization
- [ ] Builder pattern for complex params via `bon` or hand-written builders
- [ ] Batch operation helpers (parallel license creation via `futures::stream::FuturesUnordered`)
- [ ] CLI tool binary (`cargo run -p commerce-cli`) for SDK testing/exploration
- [ ] `CONTRIBUTING.md` with setup + PR guidelines

### 3.4 Additional Helpers
- [ ] Machine fingerprint generation utility (cross-platform — sysinfo crate + hash)
- [ ] License key format validator (regex)
- [ ] Offline certificate caching/storage helper (filesystem + sqlite optional)
- [ ] Webhook event router (type-safe dispatch table)
- [ ] Subscription proration calculator (client-side preview)

---

## Phase 4: CI/CD & Release

### 4.1 CI Pipeline
- [ ] GitHub Actions workflow: fmt check, clippy, test, build on stable + MSRV
- [ ] Test coverage reporting via `cargo-llvm-cov` + codecov
- [ ] `cargo audit` dependency vulnerability scan on every PR
- [ ] `cargo deny` license + advisory enforcement
- [ ] Cross-platform matrix: linux, macOS, windows

### 4.2 Release Management
- [ ] Semantic versioning with git tags
- [ ] `CHANGELOG.md` (keepachangelog format)
- [ ] `cargo release` automation
- [ ] `crates.io` publishing pipeline (with `CARGO_REGISTRY_TOKEN` secret)
- [ ] `docs.rs` verification after each release

### 4.3 Quality Gates
- [ ] Minimum 80% test coverage
- [ ] Zero clippy warnings with `-D warnings`
- [ ] `#![deny(missing_docs)]` on public API
- [ ] `#![forbid(unsafe_code)]` at crate root
- [ ] Semver-check between releases (`cargo semver-checks`)
- [ ] Security audit of crypto operations (review HMAC, Ed25519 usage)

---

## Phase 5: Advanced Features

### 5.1 Code Generation
- [ ] OpenAPI spec-driven code generation (either `progenitor` or custom pipeline)
- [ ] Auto-generate models from Commerce server's Go types via shared OpenAPI schema
- [ ] Sync SDK types with server schema changes
- [ ] Generated mocks for testing

### 5.2 Performance
- [ ] Connection pooling benchmarks (`criterion`)
- [ ] Concurrent request throughput benchmarks
- [ ] Memory allocation profiling (`dhat`)
- [ ] Large batch operation optimization
- [ ] Response streaming for large lists via `reqwest::Response::bytes_stream`

### 5.3 Ecosystem
- [ ] gRPC client support via `tonic` (when Commerce adds gRPC)
- [ ] GraphQL client support (when Commerce adds GraphQL)
- [ ] SSE / event streaming client for real-time updates
- [ ] Multi-region client with failover
- [ ] Admin SDK variant (higher-level abstractions)
- [ ] WASM target (`wasm32-unknown-unknown`) for browser / edge runtimes — reqwest has a wasm path
- [ ] `no_std` core types crate for embedded / constrained environments (stretch goal)

---

## Rust-specific notes

**Parity policy**: every checkbox in the Go SDK's `TODO.md` must have an equivalent here. When adding new domains to the Commerce server, update both TODOs simultaneously so the SDKs don't drift.

**Idiom translations**:
- Go's `*T` optional request fields → Rust's `Option<T>` with `#[serde(skip_serializing_if = "Option::is_none")]`
- Go's pointer helpers (`String(s)`, `Int(i)`) → unnecessary in Rust; use `Some("...".to_string())` directly
- Go's `context.Context` → methods take no context; cancellation is via `tokio::select!` at the caller or `tokio::time::timeout`
- Go's `ListResponse[T]` generic → Rust's `ListResponse<T>` with the same shape
- Go's iterator struct → `impl Stream<Item = Result<T>>` (requires `futures` or `async-stream`)
- Go's `errors.Is` / `errors.As` → Rust's `matches!(err, Error::Api { .. })` or pattern matching
- Go's `time.Time` → `chrono::DateTime<Utc>`
- Go's `json.RawMessage` metadata → `serde_json::Value`
- Go's `sync.Mutex` for org-id swap → Rust's `RwLock` or `arc-swap`
- Go's `httptest` → `wiremock`

**Error design**: a single `Error` enum with distinct variants so callers can pattern-match cleanly. Avoid boxing `dyn Error` in the public API; keep variants specific so `?` flows naturally and no downcasting is needed.

**Async runtime**: pin to `tokio` for the first release. Cross-runtime support (async-std, smol) is out of scope — see how `reqwest` handles it for a reference if ever needed.

**MSRV**: declare 1.75+ to get `async fn` in traits. Review every six months.
