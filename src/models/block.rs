use serde::{Deserialize, Serialize};

// Fix missing fields in Block struct
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub hash: String,
    pub epoch_no: u64,
    pub abs_slot: u64,
    pub epoch_slot: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_height: Option<u64>,
    pub block_size: u64,
    pub block_time: u64,
    pub tx_count: u64,
    pub vrf_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool: Option<String>,
    pub op_cert_counter: u64,
    pub proto_major: u64,
    pub proto_minor: u64,
    pub parent_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockInfo {
    pub hash: String,
    pub epoch_no: u64,
    pub abs_slot: u64,
    pub epoch_slot: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_height: Option<u64>,
    pub block_size: u64,
    pub block_time: u64,
    pub tx_count: u64,
    pub vrf_key: String,
    pub op_cert: String,
    pub op_cert_counter: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool: Option<String>,
    pub proto_major: u64,
    pub proto_minor: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_output: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_fees: Option<String>,
    pub num_confirmations: u64,
    pub parent_hash: String,
    pub child_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockTransaction {
    pub block_hash: String,
    pub tx_hash: String,
    pub epoch_no: u64,
    pub block_height: u64,
    pub block_time: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockTransactionCbor {
    pub tx_hash: String,
    pub block_hash: String,
    pub block_height: u64,
    pub epoch_no: u64,
    pub absolute_slot: u64,
    pub tx_timestamp: u64,
    pub cbor: String,
}

// Request/Response types for the API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockHashesRequest {
    pub block_hashes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockTxInfoRequest {
    pub block_hashes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inputs: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assets: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub withdrawals: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certs: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scripts: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytecode: Option<bool>,
}

impl Block {
    pub fn new(
        hash: String,
        epoch_no: u64,
        abs_slot: u64,
        epoch_slot: u64,
        block_height: Option<u64>,
        block_size: u64,
        block_time: u64,
        tx_count: u64,
        vrf_key: String,
        pool: Option<String>,
        op_cert_counter: u64,
        proto_major: u64,
        proto_minor: u64,
        parent_hash: String,
    ) -> Self {
        Self {
            hash,
            epoch_no,
            abs_slot,
            epoch_slot,
            block_height,
            block_size,
            block_time,
            tx_count,
            vrf_key,
            pool,
            op_cert_counter,
            proto_major,
            proto_minor,
            parent_hash,
        }
    }
}
