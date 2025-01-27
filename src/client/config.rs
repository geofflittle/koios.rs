use serde::{Deserialize, Serialize};
use std::time::Duration;
use url::Url;

/// Configuration options for the Koios API client
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Base URL for the API
    pub base_url: Url,
    
    /// Optional bearer token for authentication
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bearer_token: Option<String>,
    
    /// Timeout for API requests
    pub timeout: Duration,
    
    /// Maximum number of retries for failed requests
    pub max_retries: u32,
    
    /// Rate limit for requests (requests per second)
    pub rate_limit: u32,
}

impl Config {
    /// Creates a new configuration with default values
    pub fn new(base_url: Url) -> Self {
        Self {
            base_url,
            bearer_token: None,
            timeout: Duration::from_secs(30),
            max_retries: 3,
            rate_limit: 10,
        }
    }

    /// Sets the bearer token for authentication
    pub fn with_bearer_token(mut self, token: impl Into<String>) -> Self {
        self.bearer_token = Some(token.into());
        self
    }

    /// Sets the request timeout
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Sets the maximum number of retries
    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Sets the rate limit
    pub fn with_rate_limit(mut self, rate_limit: u32) -> Self {
        self.rate_limit = rate_limit;
        self
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new(
            Url::parse("https://api.koios.rest/api/v1/").expect("Invalid default URL"),
        )
    }
}