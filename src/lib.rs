//! A Rust SDK for the Koios Cardano API
//!
//! This crate provides a strongly-typed client for interacting with the Koios API,
//! which provides access to Cardano blockchain data.

#![deny(missing_docs)]
#![deny(missing_debug_implementations)]
#![deny(rust_2018_idioms)]

pub mod api;
pub mod client;
pub mod error;
pub mod models;
pub mod types;
pub mod utils;

pub use client::Client;
pub use error::Error;

/// Re-exports of commonly used types
pub mod prelude {
    pub use crate::client::Client;
    pub use crate::error::Error;
    pub use crate::models;
    pub use crate::types::*;
}

// Version of the crate
pub const VERSION: &str = env!("CARGO_PKG_VERSION");