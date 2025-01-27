// src/client/builder.rs

use crate::{
    error::Result,
    client::{Client, Config},
};
use std::time::Duration;
use governor::Quota;

/// Builder for creating a configured Client instance
#[derive(Debug, Default)]
pub struct ClientBuilder {
    config: Config,
}

impl ClientBuilder {
    /// Create a new client builder with default configuration
    pub fn new() -> Self {
        Self {
            config: Config::default(),
        }
    }

    /// Set the base URL for the API
    pub fn base_url<S: Into<String>>(mut self, url: S) -> Self {
        self.config.base_url = url.into();
        self
    }

    /// Set the authentication token
    pub fn auth_token<S: Into<String>>(mut self, token: S) -> Self {
        self.config.auth_token = Some(token.into());
        self
    }

    /// Set the request timeout
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.config.timeout = timeout;
        self
    }

    /// Set the rate limit
    pub fn rate_limit(mut self, quota: Quota) -> Self {
        self.config.rate_limit = quota;
        self
    }

    /// Build the client with the current configuration
    pub fn build(self) -> Result<Client> {
        Client::with_config(self.config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use nonzero_ext::nonzero;

    #[test]
    fn test_builder_default() {
        let client = ClientBuilder::new().build().unwrap();
        assert_eq!(client.base_url(), crate::DEFAULT_API_URL);
    }

    #[test]
    fn test_builder_custom_config() {
        let client = ClientBuilder::new()
            .base_url("https://custom.api.com")
            .auth_token("test-token")
            .timeout(Duration::from_secs(60))
            .rate_limit(Quota::per_second(nonzero!(50u32)))
            .build()
            .unwrap();

        assert_eq!(client.base_url(), "https://custom.api.com");
        assert_eq!(client.auth_token(), Some("test-token"));
    }
}