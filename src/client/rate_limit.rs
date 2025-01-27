// src/client/rate_limit.rs

use governor::{
    clock::DefaultClock,
    state::{InMemoryState, NotKeyed},
    RateLimiter as Governor,
};
use std::sync::Arc;

/// Rate limiter implementation for the API client
#[derive(Debug, Clone)]
pub struct RateLimiter {
    limiter: Arc<Governor<NotKeyed, InMemoryState, DefaultClock>>,
}

impl RateLimiter {
    /// Create a new rate limiter with the specified quota
    pub fn new(quota: governor::Quota) -> Self {
        Self {
            limiter: Arc::new(Governor::direct(quota)),
        }
    }

    /// Check if a request can be made
    pub async fn check(&self) -> Result<(), governor::error::RateLimitError> {
        self.limiter.check()
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        use nonzero_ext::nonzero;
        Self::new(governor::Quota::per_second(nonzero!(100u32)))
    }
}