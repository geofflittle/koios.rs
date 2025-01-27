mod account;
mod address;
mod asset;
mod block;
mod epoch;
mod governance;
mod utxo;
mod network;
mod pool;
mod script;
mod transaction;

pub use account::*;
pub use address::*;
pub use asset::*;
pub use block::*;
pub use epoch::*;
pub use governance::*;
pub use utxo::*;
pub use network::*;
pub use pool::*;
pub use script::*;
pub use transaction::*;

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
