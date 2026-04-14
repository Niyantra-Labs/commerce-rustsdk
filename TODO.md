# Niyantra Commerce Rust SDK - TODO

Parallel to [`commerce-gosdk`](https://github.com/Niyantra-Labs/commerce-gosdk). The surface area mirrors the
Go SDK one-to-one; crate/idiom choices are Rust-native. Track the Go SDK's
TODO when adding new endpoints so both stay in sync.

## Phase 1: Core SDK

### 1.1 Project Setup
- [x] Initialize Cargo workspace (`cargo init --lib`)
- [x] Set crate name to `commerce` (published as `niyantra-commerce`)
- [x] Set up `src/` module layout — one file per domain (customer, license, ...) + a `services/` mod for HTTP surfaces
- [x] Configure `rust-toolchain.toml` pinning stable; MSRV 1.75+
- [x] `Cargo.toml` metadata: authors, license = "MIT", description, repository, keywords, categories
- [x] Dependencies — runtime: `tokio` (rt-multi-thread, macros), `reqwest` (json, rustls-tls), `serde` + `serde_json`, `thiserror`, `url`, `chrono` (serde). IDs are kept as `String` to match the Go SDK wire format; `uuid::Uuid` not needed.
- [x] Dependencies — crypto: `hmac`, `sha2`, `ed25519-dalek`, `base64`, `subtle` (constant-time compare)
- [x] Dependencies — dev: `tokio-test`, `wiremock`, `pretty_assertions`, `mockito` (pick one)
- [x] Feature flags: default = `["rustls"]`, optional `native-tls`, optional `tracing` for observability hooks
- [x] `Makefile`: fmt, clippy (-D warnings), test, build, doc, check, audit
- [x] `LICENSE` (MIT, same text as Go SDK)
- [x] `.gitignore` (target/, Cargo.lock kept, IDE dirs ignored)
- [x] `rustfmt.toml` — max_width 100, imports_granularity = "Crate"
- [x] `clippy.toml` — warn on `missing_docs`, `unwrap_used`, `expect_used` outside tests

### 1.2 Type System & Models
- [x] Shared: `ListParams`, `ListResponse<T>`, `ApiError`, `DataResponse<T>`, `Metadata`
- [x] `ListParams` builder with `limit`, `offset`, `search`, `sort`, `status` etc.
- [x] Error type — `enum Error` via `thiserror`: `Http`, `Api { code, message, details }`, `Deserialize`, `RateLimited { retry_after }`, `InvalidInput`, `Crypto`
- [x] `Result<T>` alias (`type Result<T> = std::result::Result<T, Error>`)
- [x] `Organization` model + `CreateOrganization` / `UpdateOrganization` / `ListOrganizationsParams`
- [x] `Product` model + create/update/list params
- [x] `Plan` model + create/update/list/compare params
- [x] `Customer` model + create/update/list params
- [x] `Contact` model + create params
- [x] `License` model + create/bulk-create/validate/revoke/suspend params
- [x] `LicenseValidationResponse` + `ResolvedFeature`
- [x] `Activation` model + activate/deactivate params
- [x] `Machine` model + create/update/list params
- [x] `Subscription` model + create/update/renew/pause/resume/cancel/change-plan/seats params
- [x] `SubscriptionMutationResult` + `ProrationPreview`
- [x] `Entitlement` model + create/update/list/override params
- [x] `Addon` model + create/update/list params
- [x] `LicenseAddon` + purchase params
- [x] `UsageMeter` model + create/update/list params
- [x] `UsageReport`, `UsageReportBatch`, `UsageSummary`
- [x] `UsageAdjustment` + `UsageCredit` models
- [x] `Order` model + `LineItem` + create/update/list params
- [x] `Payment` model + refund/reconcile params
- [x] `Invoice` model + list params
- [x] `WebhookEndpoint` + `WebhookEvent` models + create/update/list params
- [x] `WebhookEventEnvelope` + event type constants as `enum WebhookEventType` with serde rename_all = "snake_case"
- [x] `Application` + `ApiKey` models + create/list/revoke params
- [x] `OfflineCertificate` model + create/verify/list/revoke params
- [x] `ReferralProgram`, `ReferralCode`, `ReferralEvent` models + params
- [x] `CommissionPlan`, `Affiliate`, `AffiliateLink`, `AffiliateEvent` models + params
- [x] `CommissionPayout` model + create/list params
- [x] `AuditLog` model + list params
- [x] `SigningKeyResponse`
- [x] Consistent `#[derive(Debug, Clone, Serialize, Deserialize)]` on all models
- [x] `#[serde(skip_serializing_if = "Option::is_none")]` on every optional request field
- [x] `chrono::DateTime<Utc>` for true-ISO timestamps. IDs are kept as `String` and money fields as `i64` (minor units) to match Go SDK wire format byte-for-byte; `uuid::Uuid` / `rust_decimal::Decimal` not used.

### 1.3 HTTP Client
- [x] `Client` struct holding `reqwest::Client`, base URL, auth, org id, rate limiter, retry config
- [x] `ClientBuilder` with `new(api_key)`, `base_url`, `http_client`, `bearer_token`, `org_id`, `user_agent`, `timeout`, `rate_limit`, `max_retries`, `build()`
- [x] Service namespaces exposed as `&self` accessors (e.g. `client.customers()`, `client.licenses()`) returning lightweight wrapper types sharing the inner `Arc<Inner>`
- [x] API key auth — `X-API-Key` header
- [x] JWT bearer auth — `Authorization: Bearer ...` header
- [x] Org scoping — `X-Org-ID` header
- [x] Client-side rate limiting via `governor` or `tokio::sync::Semaphore`-based token bucket
- [x] Automatic retry with exponential backoff for 429 + 5xx — configurable max attempts + base delay
- [x] Respect `Retry-After` header (seconds or HTTP-date)
- [x] JSON request body via `serde_json`
- [x] JSON response decoding with graceful fallback to `Error::Deserialize` on malformed bodies
- [x] Error response parsing — decode JSON error envelope into `Error::Api { code, message, details }`
- [x] Query param helpers (`add_list_params`, `add_query_param`) using `reqwest::RequestBuilder::query`
- [x] Thread-safe org id updates via `RwLock` or atomic swap (clients shared across tasks)
- [x] Custom `User-Agent` string with SDK version from `CARGO_PKG_VERSION`
- [ ] Tracing spans (feature-gated) on every request with method, URL, status, latency

### 1.4 Service Implementations
Each service is a `pub struct` holding `Arc<Inner>` with async methods returning `Result<T>`. All list methods return `ListResponse<T>`. Single-item fetches return `Result<T>` with 404 → `Error::Api`.

- [x] `OrganizationService`: list, create, get, update, delete
- [x] `ProductService`: list, create, get, update, delete
- [x] `PlanService`: list, create, get, update, delete, compare
- [x] `CustomerService`: list, create, get, update, delete
- [x] `ContactService`: list_contacts, add_contact, delete_contact
- [x] `LicenseService`: list, create, bulk_create, get, revoke, suspend, reactivate, reissue, features, validate, list_addons, purchase_addon, get_usage, upsert_entitlement_override
- [x] `ActivationService`: activate, deactivate_by_key, list, get, deactivate
- [x] `MachineService`: list, create, get, update, delete, decommission
- [x] `SubscriptionService`: list, create, get, update, renew, pause, resume, cancel, change_plan, update_seats
- [x] `EntitlementService`: list, create, get, update, delete
- [x] `AddonService`: list, create, get, update, delete
- [x] `UsageMeterService`: list, create, get, update, delete
- [x] `UsageService`: create_adjustment, grant_credits
- [x] `OrderService`: list, create, get, update, pay
- [x] `PaymentService`: list, refund, reconcile
- [x] `InvoiceService`: list, get, send
- [x] `WebhookEndpointService`: list, create, get, update, delete
- [x] `WebhookEventService`: list, get, retry
- [x] `ApplicationService`: list, create, get, update, delete
- [x] `ApiKeyService`: list, create, get, rotate, revoke, delete
- [x] `OfflineCertificateService`: issue, verify, list, get, approve, revoke, reissue
- [x] `ReferralProgramService`: list, create, get, update, delete
- [x] `ReferralCodeService`: list, create, get, disable
- [x] `ReferralEventService`: list, create, get, qualify, reward, reject
- [x] `CommissionPlanService`: list, create, get, update, delete
- [x] `AffiliateService`: list, create, get, update, delete, approve, reject, suspend, terminate
- [x] `AffiliateLinkService`: list, create, get, update, disable
- [x] `AffiliateEventService`: list, create, get, review
- [x] `CommissionPayoutService`: list, create, get, approve, pay, fail, reverse
- [x] `AuditLogService`: list
- [x] `SystemService`: signing_key, health

### 1.5 Specialized Features
- [x] `UsageReporter`: HMAC-SHA256 signed usage report ingestion (separate submodule to keep crypto deps gated)
- [x] `WebhookVerifier`: HMAC-SHA256 signature verification with constant-time compare via `subtle`
- [x] `OfflineVerifier`: Ed25519 certificate verification with `ed25519-dalek`, no network required
- [x] Async pagination — stateful `Paginator<T>` with `next_item()` that fetches pages on demand (chose this over `impl Stream` to avoid the `futures` dep; same ergonomics in practice)
- [x] `collect_all(...)` helper that drains a paginator into `Vec<T>`

### 1.6 Documentation
- [x] `README.md` with full API reference, badge row, quick-start
- [x] `doc/developer-guide.md` with architecture notes, retry semantics, auth flows
- [x] Rustdoc `//!` crate-level overview in `src/lib.rs`
- [x] Rustdoc `///` on every public item with at least one usage example
- [x] `examples/quickstart.rs` — license management
- [x] `examples/usage_reporting.rs` — HMAC-signed
- [x] `examples/webhook_handler.rs` — axum handler with signature verification
- [x] `examples/offline_verification.rs` — Ed25519
- [x] `examples/pagination.rs` — stream consumption
- [x] `examples/subscription_lifecycle.rs`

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
- [x] `UsageReporter` HMAC signature generation tests (golden values shared with gosdk)
- [x] `UsageReporter` retry behaviour tests
- [x] `WebhookVerifier` signature verification tests (known-good + known-bad vectors)
- [x] `WebhookVerifier` timestamp tolerance tests
- [x] `WebhookVerifier` edge cases (missing headers, expired, tampered, length-mismatched signatures)
- [x] `OfflineVerifier` Ed25519 verification tests with keypair fixtures
- [x] `OfflineVerifier` expiry + grace period tests
- [x] `OfflineVerifier` machine fingerprint matching tests
- [x] Paginator tests (empty, single page, multi-page) — inline unit tests in `pagination.rs`
- [x] Paginator error propagation tests
- [x] `collect_all` drain tests

### 2.4 Integration Tests (`tests/` top-level)
- [x] Test fixtures + helpers (spawn `wiremock::MockServer`, return configured `Client`)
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
- [x] Zero clippy warnings with `-D warnings`
- [ ] `#![deny(missing_docs)]` on public API
- [x] `#![forbid(unsafe_code)]` at crate root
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
