//! Retry policy for transient transport failures.
//!
//! Matches the Go SDK behaviour exactly: up to 3 retries (4 total attempts)
//! with exponential backoff starting at 500ms. The `Retry-After` header on
//! 429/503 responses overrides the backoff when present.

use std::time::Duration;

/// Configurable retry policy for the HTTP client.
///
/// Defaults mirror the Go SDK: 3 retries, 500ms initial backoff, multiplier
/// of 2. All fields are `pub` so callers can construct custom policies
/// inline.
#[derive(Debug, Clone, Copy)]
pub struct RetryPolicy {
    /// Maximum number of retry attempts after the initial request. Total
    /// request count is `max_retries + 1`.
    pub max_retries: u32,
    /// Base delay for the first retry. Each subsequent retry doubles this.
    pub initial_backoff: Duration,
    /// Multiplier applied to `initial_backoff` on every retry.
    pub backoff_multiplier: f64,
    /// Upper cap on any single backoff delay (protects against pathological
    /// `Retry-After` values).
    pub max_backoff: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 3,
            initial_backoff: Duration::from_millis(500),
            backoff_multiplier: 2.0,
            max_backoff: Duration::from_secs(60),
        }
    }
}

impl RetryPolicy {
    /// Create a policy that disables retries entirely.
    #[must_use]
    pub fn disabled() -> Self {
        Self {
            max_retries: 0,
            ..Self::default()
        }
    }

    /// Compute the delay for the `attempt`-th retry (1-indexed — the first
    /// retry is attempt 1). Returns `None` when the attempt exceeds
    /// `max_retries`.
    #[must_use]
    pub fn backoff_for_attempt(&self, attempt: u32) -> Option<Duration> {
        if attempt == 0 || attempt > self.max_retries {
            return None;
        }
        let multiplier = self.backoff_multiplier.powi((attempt - 1) as i32);
        let millis = self.initial_backoff.as_millis() as f64 * multiplier;
        let capped = millis.min(self.max_backoff.as_millis() as f64);
        Some(Duration::from_millis(capped as u64))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_schedule_matches_gosdk() {
        let p = RetryPolicy::default();
        assert_eq!(p.backoff_for_attempt(1), Some(Duration::from_millis(500)));
        assert_eq!(p.backoff_for_attempt(2), Some(Duration::from_millis(1000)));
        assert_eq!(p.backoff_for_attempt(3), Some(Duration::from_millis(2000)));
        assert_eq!(p.backoff_for_attempt(4), None);
        assert_eq!(p.backoff_for_attempt(0), None);
    }

    #[test]
    fn disabled_returns_none_for_all_attempts() {
        let p = RetryPolicy::disabled();
        assert_eq!(p.backoff_for_attempt(1), None);
    }

    #[test]
    fn respects_max_backoff() {
        let p = RetryPolicy {
            max_retries: 10,
            initial_backoff: Duration::from_secs(10),
            backoff_multiplier: 3.0,
            max_backoff: Duration::from_secs(20),
        };
        // attempt 2 would be 30s unclamped; cap clamps to 20s.
        assert_eq!(p.backoff_for_attempt(2), Some(Duration::from_secs(20)));
    }
}
