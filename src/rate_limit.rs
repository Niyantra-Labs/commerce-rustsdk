//! Simple token-bucket rate limiter.
//!
//! Mirrors the Go SDK's use of `golang.org/x/time/rate` with a bucket sized
//! to `rps + 1`. The implementation is intentionally minimal — enough for
//! the SDK's own guard-rails without pulling a full rate-limiting crate.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tokio::time::sleep;

/// Token-bucket limiter: `rps` sustained rate with a burst of `rps + 1`.
#[derive(Debug)]
pub struct RateLimiter {
    rps: f64,
    capacity: f64,
    state: Mutex<State>,
}

#[derive(Debug)]
struct State {
    tokens: f64,
    last: Instant,
}

impl RateLimiter {
    /// Create a new limiter targeting `rps` requests per second. The burst
    /// capacity is `ceil(rps) + 1`.
    #[must_use]
    pub fn new(rps: f64) -> Self {
        let capacity = rps.max(1.0) + 1.0;
        Self {
            rps,
            capacity,
            state: Mutex::new(State {
                tokens: capacity,
                last: Instant::now(),
            }),
        }
    }

    /// Block until at least one token is available, then consume it.
    ///
    /// The future is cancel-safe: if the caller's future is dropped while
    /// sleeping, no token is consumed.
    pub async fn acquire(&self) {
        loop {
            let wait = {
                let mut state = self.state.lock().expect("lock poisoned");
                let now = Instant::now();
                let elapsed = now.duration_since(state.last).as_secs_f64();
                state.tokens = (state.tokens + elapsed * self.rps).min(self.capacity);
                state.last = now;
                if state.tokens >= 1.0 {
                    state.tokens -= 1.0;
                    return;
                }
                let deficit = 1.0 - state.tokens;
                Duration::from_secs_f64(deficit / self.rps.max(f64::EPSILON))
            };
            sleep(wait).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn acquires_immediately_under_burst() {
        let lim = RateLimiter::new(100.0);
        let start = Instant::now();
        for _ in 0..5 {
            lim.acquire().await;
        }
        assert!(
            start.elapsed() < Duration::from_millis(50),
            "burst should be free"
        );
    }

    #[tokio::test]
    async fn sustains_configured_rate() {
        // 10 rps → 10 acquires after the initial burst should take ~0.5s.
        let lim = RateLimiter::new(10.0);
        // Drain burst first.
        for _ in 0..12 {
            lim.acquire().await;
        }
        let start = Instant::now();
        for _ in 0..5 {
            lim.acquire().await;
        }
        let elapsed = start.elapsed();
        assert!(
            elapsed >= Duration::from_millis(400),
            "too fast: {elapsed:?}"
        );
    }
}
