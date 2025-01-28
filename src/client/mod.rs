// src/client/mod.rs

mod builder;
mod config;
mod rate_limit;

pub use builder::ClientBuilder;
pub use config::Config;
use rate_limit::RateLimiter;

use crate::error::{Error, Result};
use reqwest::{Client as ReqwestClient, StatusCode};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::sync::Arc;

/// Client for interacting with the Koios API
#[derive(Debug, Clone)]
pub struct Client {
    http_client: ReqwestClient,
    base_url: String,
    auth_token: Option<String>,
    rate_limiter: Arc<RateLimiter>,
}

impl Client {
    /// Create a new client with default configuration
    pub fn new() -> Result<Self> {
        Self::builder().build()
    }

    /// Create a new client builder
    pub fn builder() -> ClientBuilder {
        ClientBuilder::new()
    }

    /// Create a new client with custom configuration
    pub(crate) fn with_config(config: Config) -> Result<Self> {
        let http_client = ReqwestClient::builder().timeout(config.timeout).build()?;

        Ok(Self {
            http_client,
            base_url: config.base_url,
            auth_token: config.auth_token,
            rate_limiter: Arc::new(RateLimiter::new(config.rate_limit)),
        })
    }

    /// Get the base URL of the client
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Get the authentication token if set
    pub fn auth_token(&self) -> Option<&str> {
        self.auth_token.as_deref()
    }

    /// Make a GET request to the API
    pub(crate) async fn get<T>(&self, endpoint: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        // Apply rate limiting
        self.rate_limiter
            .check()
            .await
            .map_err(|e| Error::RateLimit(e.wait_time().as_secs()))?;

        let url = format!("{}{}", self.base_url, endpoint);
        let mut request = self.http_client.get(&url);

        if let Some(token) = &self.auth_token {
            request = request.header("Authorization", format!("Bearer {}", token));
        }

        let response = request.send().await?;

        match response.status() {
            StatusCode::OK => Ok(response.json().await?),
            status => {
                let message = response
                    .text()
                    .await
                    .unwrap_or_else(|_| "Unknown error".to_string());
                Err(Error::Api {
                    status: status.as_u16(),
                    message,
                })
            }
        }
    }

    /// Make a POST request to the API
    pub(crate) async fn post<T, B>(&self, endpoint: &str, body: &B) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize,
    {
        // Apply rate limiting
        self.rate_limiter
            .check()
            .await
            .map_err(|e| Error::RateLimit(e.wait_time().as_secs()))?;

        let url = format!("{}{}", self.base_url, endpoint);
        let mut request = self.http_client.post(&url).json(body);

        if let Some(token) = &self.auth_token {
            request = request.header("Authorization", format!("Bearer {}", token));
        }

        let response = request.send().await?;
        let status = response.status();
        let text = response.text().await?;

        // Parse JSON-RPC error response
        if !status.is_success() {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) {
                if let Some(error) = json.get("error") {
                    if let Some(message) = error.get("message").and_then(|m| m.as_str()) {
                        return Err(Error::Api {
                            status: status.as_u16(),
                            message: message.to_string(),
                        });
                    }
                }
            }
            return Err(Error::Api {
                status: status.as_u16(),
                message: text,
            });
        }

        // Parse successful response
        match serde_json::from_str(&text) {
            Ok(value) => Ok(value),
            Err(e) => Err(Error::Json(e)),
        }
    }

    /// Make a POST request with CBOR data to the API
    pub(crate) async fn post_cbor<T>(&self, endpoint: &str, data: &[u8]) -> Result<T>
    where
        T: DeserializeOwned,
    {
        // Apply rate limiting
        self.rate_limiter
            .check()
            .await
            .map_err(|e| Error::RateLimit(e.wait_time().as_secs()))?;

        let url = format!("{}{}", self.base_url, endpoint);
        let mut request = self
            .http_client
            .post(&url)
            .header("Content-Type", "application/cbor")
            .body(data.to_vec());

        if let Some(token) = &self.auth_token {
            request = request.header("Authorization", format!("Bearer {}", token));
        }

        let response = request.send().await?;

        match response.status() {
            StatusCode::OK | StatusCode::ACCEPTED => Ok(response.json().await?),
            status => {
                let message = response
                    .text()
                    .await
                    .unwrap_or_else(|_| "Unknown error".to_string());
                Err(Error::Api {
                    status: status.as_u16(),
                    message,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn test_get_request() {
        let mock_server = MockServer::start().await;
        let client = Client::builder()
            .base_url(mock_server.uri())
            .build()
            .unwrap();

        let mock_response = json!({
            "data": "test"
        });

        Mock::given(method("GET"))
            .and(path("/test"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&mock_server)
            .await;

        let response: serde_json::Value = client.get("/test").await.unwrap();
        assert_eq!(response, mock_response);
    }

    #[tokio::test]
    async fn test_post_request() {
        let mock_server = MockServer::start().await;
        let client = Client::builder()
            .base_url(mock_server.uri())
            .build()
            .unwrap();

        let request_body = json!({
            "test": "data"
        });

        let mock_response = json!({
            "result": "success"
        });

        Mock::given(method("POST"))
            .and(path("/test"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&mock_server)
            .await;

        let response: serde_json::Value = client.post("/test", &request_body).await.unwrap();
        assert_eq!(response, mock_response);
    }

    #[tokio::test]
    async fn test_error_handling() {
        let mock_server = MockServer::start().await;
        let client = Client::builder()
            .base_url(mock_server.uri())
            .build()
            .unwrap();

        Mock::given(method("GET"))
            .and(path("/test"))
            .respond_with(ResponseTemplate::new(404).set_body_string("Not Found"))
            .mount(&mock_server)
            .await;

        let error = client.get::<serde_json::Value>("/test").await.unwrap_err();
        match error {
            Error::Api { status, message } => {
                assert_eq!(status, 404);
                assert_eq!(message, "Not Found");
            }
            _ => panic!("Expected API error"),
        }
    }

    #[tokio::test]
    async fn test_auth_token() {
        let mock_server = MockServer::start().await;
        let client = Client::builder()
            .base_url(mock_server.uri())
            .auth_token("test-token")
            .build()
            .unwrap();

        assert_eq!(client.auth_token(), Some("test-token"));
    }
}
