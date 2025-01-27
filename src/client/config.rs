// src/client/config.rs

use governor::Quota;
use std::time::Duration;

/// Configuration options for the Koios client
#[derive(Debug, Clone)]
pub struct Config {
    /// Base URL for the API
    pub base_url: String,

    /// Authentication token (if required)
    pub auth_token: Option<String>,

    /// Request timeout
    pub timeout: Duration,

    /// Rate limiting quota
    pub rate_limit: Quota,
}

impl Config {
    /// Create a new configuration with custom settings
    pub fn new(
        base_url: String,
        auth_token: Option<String>,
        timeout: Duration,
        rate_limit: Quota,
    ) -> Self {
        Self {
            base_url,
            auth_token,
            timeout,
            rate_limit,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            base_url: crate::DEFAULT_API_URL.to_string(),
            auth_token: None,
            timeout: Duration::from_secs(30),
            rate_limit: Quota::per_second(100u32.try_into().unwrap()), // Using try_into instead of nonzero_ext
        }
    }
}
