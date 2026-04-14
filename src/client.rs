//! HTTP client, builder, and shared request plumbing.
//!
//! Callers construct a [`Client`] via [`Client::builder`], then access the
//! various service namespaces (`client.licenses()`, `client.customers()`,
//! etc.). The client owns the underlying [`reqwest::Client`], retry policy,
//! auth state, and an optional rate limiter. All services share a single
//! [`Arc`]-wrapped inner struct so `Client` is cheap to clone.

use std::sync::{Arc, RwLock};
use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, AUTHORIZATION, CONTENT_TYPE, USER_AGENT};
use reqwest::{Method, StatusCode};
use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::error::{Error, Result};
use crate::rate_limit::RateLimiter;
use crate::retry::RetryPolicy;
use crate::services;
use crate::types::ListParams;
use crate::{API_V1_PATH, DEFAULT_BASE_URL, VERSION};

const API_KEY_HEADER: &str = "X-API-Key";
const ORG_ID_HEADER: &str = "X-Org-ID";

/// Shared client state held behind an `Arc` so every service can reference
/// the same connection pool, auth context, and limiter without cloning.
#[derive(Debug)]
pub(crate) struct Inner {
    pub(crate) http: reqwest::Client,
    pub(crate) base_url: String,
    pub(crate) api_key: Option<String>,
    pub(crate) bearer_token: Option<String>,
    pub(crate) user_agent: String,
    pub(crate) retry: RetryPolicy,
    pub(crate) rate_limiter: Option<RateLimiter>,
    pub(crate) org_id: RwLock<Option<String>>,
}

/// Main entry point for the Commerce SDK. Cheap to clone — all state is
/// reference-counted behind an `Arc`.
#[derive(Debug, Clone)]
pub struct Client {
    pub(crate) inner: Arc<Inner>,
}

/// Builder for [`Client`]. Use [`Client::builder`] to obtain one.
pub struct ClientBuilder {
    api_key: Option<String>,
    bearer_token: Option<String>,
    base_url: String,
    user_agent: String,
    http_client: Option<reqwest::Client>,
    timeout: Duration,
    org_id: Option<String>,
    retry: RetryPolicy,
    rate_limit_rps: Option<f64>,
}

impl Client {
    /// Start building a new client authenticated with an API key.
    ///
    /// Pass an empty string to use bearer-token authentication exclusively;
    /// the SDK will prefer the bearer token over the API key when both are
    /// set, matching the Go SDK.
    #[must_use]
    pub fn builder(api_key: impl Into<String>) -> ClientBuilder {
        ClientBuilder {
            api_key: Some(api_key.into()).filter(|s| !s.is_empty()),
            bearer_token: None,
            base_url: DEFAULT_BASE_URL.into(),
            user_agent: format!("niyantra-commerce-rust/{VERSION}"),
            http_client: None,
            timeout: Duration::from_secs(30),
            org_id: None,
            retry: RetryPolicy::default(),
            rate_limit_rps: None,
        }
    }

    /// Update the organization ID used for subsequent org-scoped requests.
    /// Safe to call from multiple tasks.
    pub fn set_org_id(&self, org_id: impl Into<String>) {
        let mut guard = self.inner.org_id.write().expect("lock poisoned");
        *guard = Some(org_id.into());
    }

    /// Read the currently-set organization ID.
    #[must_use]
    pub fn org_id(&self) -> Option<String> {
        self.inner.org_id.read().expect("lock poisoned").clone()
    }

    /// Configured base URL (without the `/api/v1` prefix).
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.inner.base_url
    }

    // Service accessors — one per domain. Each returns a lightweight
    // wrapper that borrows the shared client. The wrappers are zero-cost
    // (just a reference) so calling these in hot paths is free.

    /// Access the `/api/v1/organizations` endpoints.
    #[must_use]
    pub fn organizations(&self) -> services::OrganizationService<'_> {
        services::OrganizationService::new(self)
    }

    /// Access the `/api/v1/products` endpoints.
    #[must_use]
    pub fn products(&self) -> services::ProductService<'_> {
        services::ProductService::new(self)
    }

    /// Access the `/api/v1/plans` endpoints.
    #[must_use]
    pub fn plans(&self) -> services::PlanService<'_> {
        services::PlanService::new(self)
    }

    /// Access the `/api/v1/customers` endpoints.
    #[must_use]
    pub fn customers(&self) -> services::CustomerService<'_> {
        services::CustomerService::new(self)
    }

    /// Access the `/api/v1/customers/{id}/contacts` endpoints.
    #[must_use]
    pub fn contacts(&self) -> services::ContactService<'_> {
        services::ContactService::new(self)
    }

    /// Access the `/api/v1/licenses` endpoints.
    #[must_use]
    pub fn licenses(&self) -> services::LicenseService<'_> {
        services::LicenseService::new(self)
    }

    /// Access the `/api/v1/activations` endpoints.
    #[must_use]
    pub fn activations(&self) -> services::ActivationService<'_> {
        services::ActivationService::new(self)
    }

    /// Access the `/api/v1/machines` endpoints.
    #[must_use]
    pub fn machines(&self) -> services::MachineService<'_> {
        services::MachineService::new(self)
    }

    /// Access the `/api/v1/subscriptions` endpoints.
    #[must_use]
    pub fn subscriptions(&self) -> services::SubscriptionService<'_> {
        services::SubscriptionService::new(self)
    }

    /// Access the `/api/v1/entitlements` endpoints.
    #[must_use]
    pub fn entitlements(&self) -> services::EntitlementService<'_> {
        services::EntitlementService::new(self)
    }

    /// Access the `/api/v1/addons` endpoints.
    #[must_use]
    pub fn addons(&self) -> services::AddonService<'_> {
        services::AddonService::new(self)
    }

    /// Access the `/api/v1/usage-meters` endpoints.
    #[must_use]
    pub fn usage_meters(&self) -> services::UsageMeterService<'_> {
        services::UsageMeterService::new(self)
    }

    /// Access the `/api/v1/usage-adjustments` and `/usage-credits` endpoints.
    #[must_use]
    pub fn usage(&self) -> services::UsageService<'_> {
        services::UsageService::new(self)
    }

    /// Access the `/api/v1/orders` endpoints.
    #[must_use]
    pub fn orders(&self) -> services::OrderService<'_> {
        services::OrderService::new(self)
    }

    /// Access the `/api/v1/payments` endpoints.
    #[must_use]
    pub fn payments(&self) -> services::PaymentService<'_> {
        services::PaymentService::new(self)
    }

    /// Access the `/api/v1/invoices` endpoints.
    #[must_use]
    pub fn invoices(&self) -> services::InvoiceService<'_> {
        services::InvoiceService::new(self)
    }

    /// Access the `/api/v1/webhook-endpoints` endpoints.
    #[must_use]
    pub fn webhook_endpoints(&self) -> services::WebhookEndpointService<'_> {
        services::WebhookEndpointService::new(self)
    }

    /// Access the `/api/v1/webhook-events` endpoints.
    #[must_use]
    pub fn webhook_events(&self) -> services::WebhookEventService<'_> {
        services::WebhookEventService::new(self)
    }

    /// Access the `/api/v1/applications` endpoints.
    #[must_use]
    pub fn applications(&self) -> services::ApplicationService<'_> {
        services::ApplicationService::new(self)
    }

    /// Access the `/api/v1/api-keys` endpoints.
    #[must_use]
    pub fn api_keys(&self) -> services::ApiKeyService<'_> {
        services::ApiKeyService::new(self)
    }

    /// Access the `/api/v1/offline-certificates` endpoints.
    #[must_use]
    pub fn offline_certificates(&self) -> services::OfflineCertificateService<'_> {
        services::OfflineCertificateService::new(self)
    }

    /// Access the `/api/v1/referral-programs` endpoints.
    #[must_use]
    pub fn referral_programs(&self) -> services::ReferralProgramService<'_> {
        services::ReferralProgramService::new(self)
    }

    /// Access the `/api/v1/referral-codes` endpoints.
    #[must_use]
    pub fn referral_codes(&self) -> services::ReferralCodeService<'_> {
        services::ReferralCodeService::new(self)
    }

    /// Access the `/api/v1/referral-events` endpoints.
    #[must_use]
    pub fn referral_events(&self) -> services::ReferralEventService<'_> {
        services::ReferralEventService::new(self)
    }

    /// Access the `/api/v1/commission-plans` endpoints.
    #[must_use]
    pub fn commission_plans(&self) -> services::CommissionPlanService<'_> {
        services::CommissionPlanService::new(self)
    }

    /// Access the `/api/v1/affiliates` endpoints.
    #[must_use]
    pub fn affiliates(&self) -> services::AffiliateService<'_> {
        services::AffiliateService::new(self)
    }

    /// Access the `/api/v1/affiliate-links` endpoints.
    #[must_use]
    pub fn affiliate_links(&self) -> services::AffiliateLinkService<'_> {
        services::AffiliateLinkService::new(self)
    }

    /// Access the `/api/v1/affiliate-events` endpoints.
    #[must_use]
    pub fn affiliate_events(&self) -> services::AffiliateEventService<'_> {
        services::AffiliateEventService::new(self)
    }

    /// Access the `/api/v1/commission-payouts` endpoints.
    #[must_use]
    pub fn commission_payouts(&self) -> services::CommissionPayoutService<'_> {
        services::CommissionPayoutService::new(self)
    }

    /// Access the `/api/v1/audit-logs` endpoints.
    #[must_use]
    pub fn audit_logs(&self) -> services::AuditLogService<'_> {
        services::AuditLogService::new(self)
    }

    /// Access the system endpoints (health check, signing key export).
    #[must_use]
    pub fn system(&self) -> services::SystemService<'_> {
        services::SystemService::new(self)
    }

    // ── Internal request plumbing ────────────────────────────────────

    pub(crate) async fn execute<Q, B, R>(
        &self,
        method: Method,
        path: &str,
        query: Option<&Q>,
        body: Option<&B>,
    ) -> Result<R>
    where
        Q: Serialize + ?Sized,
        B: Serialize + ?Sized,
        R: DeserializeOwned,
    {
        let bytes = self
            .execute_raw(method, /* api_v1_prefix */ true, path, query, body)
            .await?;
        if bytes.is_empty() {
            return serde_json::from_slice(b"null").map_err(Error::from);
        }
        serde_json::from_slice(&bytes).map_err(Error::from)
    }

    pub(crate) async fn execute_empty<Q, B>(
        &self,
        method: Method,
        path: &str,
        query: Option<&Q>,
        body: Option<&B>,
    ) -> Result<()>
    where
        Q: Serialize + ?Sized,
        B: Serialize + ?Sized,
    {
        self.execute_raw(method, /* api_v1_prefix */ true, path, query, body)
            .await?;
        Ok(())
    }

    /// Execute a request without the `/api/v1` prefix — used for the
    /// `/health` endpoint and any future top-level routes.
    pub(crate) async fn execute_unprefixed<R>(&self, method: Method, path: &str) -> Result<R>
    where
        R: DeserializeOwned,
    {
        let bytes = self
            .execute_raw::<(), ()>(method, false, path, None, None)
            .await?;
        if bytes.is_empty() {
            return serde_json::from_slice(b"null").map_err(Error::from);
        }
        serde_json::from_slice(&bytes).map_err(Error::from)
    }

    async fn execute_raw<Q, B>(
        &self,
        method: Method,
        api_v1_prefix: bool,
        path: &str,
        query: Option<&Q>,
        body: Option<&B>,
    ) -> Result<Vec<u8>>
    where
        Q: Serialize + ?Sized,
        B: Serialize + ?Sized,
    {
        if let Some(rl) = &self.inner.rate_limiter {
            rl.acquire().await;
        }

        let url = self.build_url(api_v1_prefix, path);

        let body_bytes = match body {
            Some(b) => Some(
                serde_json::to_vec(b)
                    .map_err(|e| Error::InvalidInput(format!("marshal body: {e}")))?,
            ),
            None => None,
        };

        let headers = self.base_headers()?;
        let policy = self.inner.retry;

        // Retry loop. We rebuild the RequestBuilder on every attempt because
        // reqwest consumes it when sending.
        let mut last_error: Option<Error> = None;
        let max_attempts = policy.max_retries.saturating_add(1);

        for attempt in 0..max_attempts {
            if attempt > 0 {
                if let Some(wait) = policy.backoff_for_attempt(attempt) {
                    tokio::time::sleep(wait).await;
                }
            }

            let mut builder = self.inner.http.request(method.clone(), &url);
            builder = builder.headers(headers.clone());
            if let Some(q) = query {
                builder = builder.query(q);
            }
            if let Some(bytes) = &body_bytes {
                builder = builder.body(bytes.clone());
            }

            let resp = match builder.send().await {
                Ok(r) => r,
                Err(e) => {
                    let err = Error::Http(e);
                    if !err.is_retryable() || attempt + 1 == max_attempts {
                        return Err(err);
                    }
                    last_error = Some(err);
                    continue;
                }
            };

            let status = resp.status();

            // Retry on 429 and 5xx.
            if status.as_u16() == 429 || status.is_server_error() {
                let retry_after = parse_retry_after(&resp);
                let _discard = resp.bytes().await.ok();
                if attempt + 1 == max_attempts {
                    return Err(Error::RateLimited { retry_after });
                }
                last_error = Some(Error::RateLimited { retry_after });
                continue;
            }

            let body_bytes = resp.bytes().await.map_err(Error::Http)?;

            if status.is_success() || status == StatusCode::NO_CONTENT {
                return Ok(body_bytes.to_vec());
            }

            // 4xx response — not retryable.
            return Err(Error::from_api_response(status.as_u16(), &body_bytes));
        }

        Err(last_error
            .unwrap_or_else(|| Error::InvalidInput("retry loop exited unexpectedly".into())))
    }

    fn build_url(&self, api_v1_prefix: bool, path: &str) -> String {
        let mut url = self.inner.base_url.clone();
        if api_v1_prefix {
            url.push_str(API_V1_PATH);
        }
        if !path.starts_with('/') {
            url.push('/');
        }
        url.push_str(path);
        url
    }

    fn base_headers(&self) -> Result<HeaderMap> {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        headers.insert(
            USER_AGENT,
            HeaderValue::from_str(&self.inner.user_agent)
                .map_err(|e| Error::InvalidInput(format!("user-agent: {e}")))?,
        );

        if let Some(token) = &self.inner.bearer_token {
            headers.insert(
                AUTHORIZATION,
                HeaderValue::from_str(&format!("Bearer {token}"))
                    .map_err(|e| Error::InvalidInput(format!("bearer token: {e}")))?,
            );
        } else if let Some(key) = &self.inner.api_key {
            headers.insert(
                API_KEY_HEADER,
                HeaderValue::from_str(key)
                    .map_err(|e| Error::InvalidInput(format!("api key: {e}")))?,
            );
        }

        if let Some(org) = self.org_id() {
            headers.insert(
                ORG_ID_HEADER,
                HeaderValue::from_str(&org)
                    .map_err(|e| Error::InvalidInput(format!("org id: {e}")))?,
            );
        }

        Ok(headers)
    }
}

fn parse_retry_after(resp: &reqwest::Response) -> Option<Duration> {
    resp.headers()
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .map(Duration::from_secs)
}

impl ClientBuilder {
    /// Override the API base URL. Defaults to [`DEFAULT_BASE_URL`]. Trailing
    /// slashes are stripped.
    #[must_use]
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        let mut u = url.into();
        while u.ends_with('/') {
            u.pop();
        }
        self.base_url = u;
        self
    }

    /// Use JWT bearer authentication. When set, takes precedence over any
    /// API key.
    #[must_use]
    pub fn bearer_token(mut self, token: impl Into<String>) -> Self {
        self.bearer_token = Some(token.into());
        self
    }

    /// Set the default `X-Org-ID` header applied to every request.
    #[must_use]
    pub fn org_id(mut self, org_id: impl Into<String>) -> Self {
        self.org_id = Some(org_id.into());
        self
    }

    /// Provide a custom [`reqwest::Client`]. Use this to share a pool with
    /// other HTTP callers in your app, or to inject a test transport.
    #[must_use]
    pub fn http_client(mut self, client: reqwest::Client) -> Self {
        self.http_client = Some(client);
        self
    }

    /// Override the request timeout. Only applied when the builder creates
    /// its own `reqwest::Client`; external clients supplied via
    /// [`Self::http_client`] keep their own timeout configuration.
    #[must_use]
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Override the default User-Agent string (`niyantra-commerce-rust/x.y.z`).
    #[must_use]
    pub fn user_agent(mut self, ua: impl Into<String>) -> Self {
        self.user_agent = ua.into();
        self
    }

    /// Enable client-side rate limiting at `rps` requests per second.
    #[must_use]
    pub fn rate_limit(mut self, rps: f64) -> Self {
        self.rate_limit_rps = Some(rps);
        self
    }

    /// Swap in a custom retry policy.
    #[must_use]
    pub fn retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.retry = policy;
        self
    }

    /// Finalise and build the [`Client`].
    pub fn build(self) -> Result<Client> {
        let http = match self.http_client {
            Some(client) => client,
            None => reqwest::Client::builder()
                .timeout(self.timeout)
                .build()
                .map_err(Error::Http)?,
        };

        let inner = Inner {
            http,
            base_url: self.base_url,
            api_key: self.api_key,
            bearer_token: self.bearer_token,
            user_agent: self.user_agent,
            retry: self.retry,
            rate_limiter: self.rate_limit_rps.map(RateLimiter::new),
            org_id: RwLock::new(self.org_id),
        };

        Ok(Client {
            inner: Arc::new(inner),
        })
    }
}

/// Serialise [`ListParams`] for use as query-string parameters.
pub(crate) fn list_params_query(params: &ListParams) -> Vec<(&'static str, String)> {
    let mut q = Vec::new();
    if let Some(limit) = params.limit {
        q.push(("limit", limit.to_string()));
    }
    if let Some(offset) = params.offset {
        q.push(("offset", offset.to_string()));
    }
    if let Some(search) = &params.search {
        q.push(("search", search.clone()));
    }
    if let Some(status) = &params.status {
        q.push(("status", status.clone()));
    }
    q
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_strips_trailing_slashes() {
        let client = Client::builder("sk_test")
            .base_url("https://api.example.com///")
            .build()
            .unwrap();
        assert_eq!(client.base_url(), "https://api.example.com");
    }

    #[test]
    fn builder_sets_default_user_agent() {
        let client = Client::builder("sk_test").build().unwrap();
        assert!(client
            .inner
            .user_agent
            .starts_with("niyantra-commerce-rust/"));
    }

    #[test]
    fn builder_ignores_empty_api_key() {
        let client = Client::builder("").bearer_token("tok").build().unwrap();
        assert!(client.inner.api_key.is_none());
        assert_eq!(client.inner.bearer_token.as_deref(), Some("tok"));
    }

    #[test]
    fn set_org_id_is_visible_immediately() {
        let client = Client::builder("sk_test").build().unwrap();
        assert_eq!(client.org_id(), None);
        client.set_org_id("org_1");
        assert_eq!(client.org_id().as_deref(), Some("org_1"));
    }

    #[test]
    fn build_url_prepends_api_v1() {
        let client = Client::builder("sk")
            .base_url("https://api.example.com")
            .build()
            .unwrap();
        assert_eq!(
            client.build_url(true, "/customers"),
            "https://api.example.com/api/v1/customers"
        );
        assert_eq!(
            client.build_url(false, "/health"),
            "https://api.example.com/health"
        );
    }

    #[test]
    fn list_params_query_skips_none() {
        let q = list_params_query(&ListParams::new().with_limit(50).with_status("active"));
        assert_eq!(q, vec![("limit", "50".into()), ("status", "active".into())]);
    }
}
