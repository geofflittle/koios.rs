// lib.rs documentation update
//! Koios SDK - A Rust SDK for the Koios Cardano API
//!
//! This crate provides a strongly-typed client for interacting with the Koios API,
//! which provides access to Cardano blockchain data. Koios is a decentralized and
//! elastic RESTful query layer for exploring data on the Cardano blockchain.
//!
//! # Features
//!
//! - Strongly typed API client
//! - Support for multiple networks (Mainnet, Preprod, Preview, Guild)
//! - Authentication support (JWT Bearer tokens)
//! - Rate limiting
//! - Async/await support
//! - Comprehensive error handling
//! - Full coverage of Koios API endpoints
//!
//! # Example
//!
//! ```rust,no_run
//! use koios_sdk::{Client, Network, error::Result};
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     // Create a client with default configuration (Mainnet)
//!     let client = Client::new()?;
//!
//!     // Or specify a different network
//!     let client = Client::builder()
//!         .network(Network::Preprod)
//!         .build()?;
//!
//!     // Get the current tip of the blockchain
//!     let tip = client.get_tip().await?;
//!     println!("Current tip: {:?}", tip);
//!
//!     Ok(())
//! }
//! ```
//!
//! # Network Selection
//!
//! The SDK supports multiple Cardano networks:
//!
//! ```rust,no_run
//! use koios_sdk::{Client, Network};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // Connect to Preprod network
//!     let preprod_client = Client::builder()
//!         .network(Network::Preprod)
//!         .build()?;
//!
//!     // Connect to Preview network
//!     let preview_client = Client::builder()
//!         .network(Network::Preview)
//!         .build()?;
//!
//!     // Connect to Guild network
//!     let guild_client = Client::builder()
//!         .network(Network::Guild)
//!         .build()?;
//!
//!     Ok(())
//! }
//! ```
//!
//! # Authentication
//!
//! You can authenticate using a JWT Bearer token:
//!
//! ```rust,no_run
//! use koios_sdk::ClientBuilder;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = ClientBuilder::new()
//!         .auth_token("your-jwt-token")
//!         .build()?;
//!
//!     Ok(())
//! }
//! ```
//!
//! # Rate Limiting
//!
//! The SDK includes built-in rate limiting:
//!
//! ```rust,no_run
//! use koios_sdk::ClientBuilder;
//! use governor::Quota;
//! use std::num::NonZeroU32;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = ClientBuilder::new()
//!         .rate_limit(Quota::per_second(NonZeroU32::new(100).unwrap()))
//!         .build()?;
//!
//!     Ok(())
//! }
//! ```
//!
//! # Modules
//!
//! - [`client`] - Client implementation and builder
//! - [`api`] - API endpoint implementations
//! - [`models`] - Data models and types
//! - [`error`] - Error types and handling
//! - [`network`] - Network configuration and options

// client/mod.rs documentation update
//! Client implementation for the Koios API
//!
//! This module provides the main client implementation for interacting with the Koios API.
//! It includes the core [`Client`] struct, along with the builder pattern for configuration
//! via [`ClientBuilder`].
//!
//! # Examples
//!
//! Basic usage with default configuration (Mainnet):
//!
//! ```rust,no_run
//! use koios_sdk::Client;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = Client::new()?;
//!     let tip = client.get_tip().await?;
//!     println!("Current block: {:?}", tip);
//!     Ok(())
//! }
//! ```
//!
//! Using the builder pattern with network selection and custom configuration:
//!
//! ```rust,no_run
//! use koios_sdk::{ClientBuilder, Network};
//! use std::time::Duration;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = ClientBuilder::new()
//!         .network(Network::Preprod)
//!         .auth_token("your-jwt-token")
//!         .timeout(Duration::from_secs(60))
//!         .build()?;
//!     
//!     Ok(())
//! }
//! ```
//!
//! Custom base URL (overrides network setting):
//!
//! ```rust,no_run
//! use koios_sdk::ClientBuilder;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = ClientBuilder::new()
//!         .base_url("https://custom.api.com")
//!         .build()?;
//!     
//!     Ok(())
//! }
//! ```

// api/mod.rs documentation update
//! API endpoint implementations
//!
//! This module contains implementations for all Koios API endpoints, organized by category.
//! These implementations work across all supported networks (Mainnet, Preprod, Preview, Guild).
//!
//! - [`account`] - Stake account related endpoints
//! - [`address`] - Address related endpoints
//! - [`asset`] - Asset and token related endpoints
//! - [`block`] - Block related endpoints
//! - [`epoch`] - Epoch related endpoints
//! - [`governance`] - Governance related endpoints
//! - [`network`] - Network related endpoints
//! - [`ogmios`] - Ogmios v6 integration endpoints
//! - [`pool`] - Stake pool related endpoints
//! - [`script`] - Script related endpoints
//! - [`transaction`] - Transaction related endpoints
//!
//! # Examples
//!
//! Fetching account info on Mainnet:
//!
//! ```rust,no_run
//! use koios_sdk::Client;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = Client::new()?;
//!     let stake_addresses = vec![
//!         "stake1ux3g2c9dx2nhhehyrezyxpkstartcqmu9hk63qgfkccw5rqttygt7".to_string()
//!     ];
//!     let account_info = client.get_account_info(&stake_addresses).await?;
//!     println!("Account info: {:?}", account_info);
//!     Ok(())
//! }
//! ```
//!
//! Fetching account info on Preprod network:
//!
//! ```rust,no_run
//! use koios_sdk::{Client, Network};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = Client::builder()
//!         .network(Network::Preprod)
//!         .build()?;
//!
//!     let stake_addresses = vec![
//!         "stake_test1ux3g2c9dx2nhhehyrezyxpkstartcqmu9hk63qgfkccw5rqttygt7".to_string()
//!     ];
//!     let account_info = client.get_account_info(&stake_addresses).await?;
//!     println!("Account info: {:?}", account_info);
//!     Ok(())
//! }
//! ```

#![forbid(unsafe_code)]
#![warn(
    missing_debug_implementations,
    missing_copy_implementations,
    trivial_casts,
    trivial_numeric_casts,
    unused_import_braces,
    unused_qualifications,
    rust_2018_idioms
)]
#![allow(dead_code)]

pub mod api;
pub mod client;
pub mod error;
pub mod models;
pub mod network;
pub mod types;
mod utils;

pub use client::{Client, ClientBuilder};
pub use error::{Error, Result};
pub use network::Network;

/// Re-export of commonly used types
pub mod prelude {
    pub use crate::client::{Client, ClientBuilder};
    pub use crate::error::{Error, Result};
    pub use crate::models;
    pub use crate::network::Network;
    pub use crate::types::*;
}

// Version of the crate
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

// API version supported by this SDK
pub const API_VERSION: &str = "v1";

// Default API URL
pub const DEFAULT_API_URL: &str = "https://api.koios.rest/api/v1";
