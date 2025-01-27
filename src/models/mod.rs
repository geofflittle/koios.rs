pub mod account;
pub mod address;
pub mod asset;
pub mod block;
pub mod epoch;
pub mod governance;
pub mod network;
pub mod pool;
pub mod script;
pub mod transaction;
pub mod utxo;
pub mod requests;

pub use account::*;
pub use address::*;
pub use asset::*;
pub use block::*;
pub use epoch::*;
pub use governance::*;
pub use network::*;
pub use pool::*;
pub use script::*;
pub use transaction::*;
pub use utxo::*;
pub use requests::*;

// Common types that might be used across multiple modules
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetItem {
    pub policy_id: String,
    pub asset_name: String,
    pub fingerprint: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decimals: Option<u64>,
    pub quantity: String,
}
