// tests/asset_tests.rs

use koios_sdk::{
    types::{AfterBlockHeight, AssetName, AssetNameNft, AssetPolicy, AssetPolicyNft},
    Client,
};
use pretty_assertions::assert_eq;
use serde_json::json;
use wiremock::{
    matchers::{body_json, header, method, path, query_param},
    Mock, MockServer, ResponseTemplate,
};

// Helper function to create test client with mock server
async fn setup_test_client() -> (MockServer, Client) {
    let mock_server = MockServer::start().await;
    let client = Client::builder()
        .base_url(mock_server.uri())
        .build()
        .unwrap();
    (mock_server, client)
}

#[tokio::test]
async fn test_get_asset_list() {
    let (mock_server, client) = setup_test_client().await;

    let mock_response = json!([{
        "policy_id": "1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209",
        "asset_name": "token1",
        "asset_name_ascii": "token1",
        "fingerprint": "asset1sl88uq7vjx4vf7qq98v5vjml8ufztrs9tq9l4m"
    }]);

    Mock::given(method("GET"))
        .and(path("/asset_list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_asset_list().await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(
        response[0].policy_id,
        "1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209"
    );
    assert_eq!(response[0].asset_name, "token1");
    assert_eq!(
        response[0].fingerprint,
        "asset1sl88uq7vjx4vf7qq98v5vjml8ufztrs9tq9l4m"
    );
}

#[tokio::test]
async fn test_get_policy_asset_list() {
    let (mock_server, client) = setup_test_client().await;

    let policy_id = AssetPolicy::new("1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209");

    let mock_response = json!([{
        "asset_name": "token1",
        "fingerprint": "asset1sl88uq7vjx4vf7qq98v5vjml8ufztrs9tq9l4m",
        "total_supply": "1000000",
        "decimals": 6
    }]);

    Mock::given(method("GET"))
        .and(path("/policy_asset_list"))
        .and(query_param("_asset_policy", policy_id.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_policy_asset_list(&policy_id).await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].asset_name, "token1");
    assert_eq!(response[0].total_supply, "1000000");
    assert_eq!(response[0].decimals, Some(6));
}

#[tokio::test]
async fn test_get_asset_token_registry() {
    let (mock_server, client) = setup_test_client().await;

    let mock_response = json!([{
        "policy_id": "1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209",
        "asset_name": "token1",
        "asset_name_ascii": "token1",
        "ticker": "TKN1",
        "description": "Test Token 1",
        "url": "https://token1.com",
        "decimals": 6,
        "logo": "base64encodedlogo..."
    }]);

    Mock::given(method("GET"))
        .and(path("/asset_token_registry"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_asset_token_registry().await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(
        response[0].policy_id,
        "1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209"
    );
    assert_eq!(response[0].ticker.as_ref().unwrap(), "TKN1");
    assert_eq!(response[0].decimals.unwrap(), 6);
}

#[tokio::test]
async fn test_get_asset_info() {
    let (mock_server, client) = setup_test_client().await;

    let asset_list = vec![vec![
        "1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209".to_string(),
        "token1".to_string(),
    ]];

    let mock_response = json!([{
        "policy_id": "1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209",
        "asset_name": "token1",
        "asset_name_ascii": "token1",
        "fingerprint": "asset1sl88uq7vjx4vf7qq98v5vjml8ufztrs9tq9l4m",
        "minting_tx_hash": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
        "total_supply": "1000000",
        "mint_cnt": 1,
        "burn_cnt": 0,
        "creation_time": 1630106091,
        "minting_tx_metadata": null,
        "token_registry_metadata": {
            "name": "Token 1",
            "description": "Test Token 1",
            "ticker": "TKN1",
            "url": "https://token1.com",
            "logo": null,
            "decimals": 6
        },
        "cip68_metadata": null
    }]);

    Mock::given(method("POST"))
        .and(path("/asset_info"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "_asset_list": asset_list
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_asset_info(&asset_list).await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(
        response[0].policy_id,
        "1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209"
    );
    assert_eq!(response[0].total_supply, "1000000");
    assert_eq!(response[0].mint_cnt, 1);
    assert_eq!(response[0].burn_cnt, 0);

    let registry = response[0].token_registry_metadata.as_ref().unwrap();
    assert_eq!(registry.decimals, 6);
    assert_eq!(registry.ticker.as_ref().unwrap(), "TKN1");
}

#[tokio::test]
async fn test_get_asset_utxos() {
    let (mock_server, client) = setup_test_client().await;

    let asset_list = vec![vec![
        "1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209".to_string(),
        "token1".to_string(),
    ]];

    let mock_response = json!([{
        "tx_hash": "f144a8264acf4bdfe2e1241170969c930d64ab6b0996a4a45237b623f1dd670e",
        "tx_index": 0,
        "address": "addr1qxqs59lphg8g6qndelq8xwqn60ag3aeyfcp33c2kdp46a09re5df3pzwwmyq946axfcejy5n4x0y99wqpgtp2gd0k09qsgy6pz",
        "value": "12345678",
        "stake_address": "stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc",
        "payment_cred": "a2944a17b8d8b7ede6e365432cf59ff5276c7c3a99e2b89d47c87661",
        "epoch_no": 321,
        "block_height": 7017300,
        "block_time": 1630106091,
        "datum_hash": null,
        "inline_datum": null,
        "reference_script": null,
        "asset_list": [{
            "policy_id": "1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209",
            "asset_name": "token1",
            "fingerprint": "asset1sl88uq7vjx4vf7qq98v5vjml8ufztrs9tq9l4m",
            "decimals": 6,
            "quantity": "1000000"
        }],
        "is_spent": false
    }]);

    Mock::given(method("POST"))
        .and(path("/asset_utxos"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "_asset_list": asset_list,
            "_extended": true
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client
        .get_asset_utxos(&asset_list, Some(true))
        .await
        .unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(
        response[0].tx_hash,
        "f144a8264acf4bdfe2e1241170969c930d64ab6b0996a4a45237b623f1dd670e"
    );
    assert!(!response[0].is_spent);
    assert_eq!(response[0].asset_list.as_ref().unwrap().len(), 1);

    let asset = &response[0].asset_list.as_ref().unwrap()[0];
    assert_eq!(asset.quantity, "1000000");
    assert_eq!(asset.decimals, Some(6));
}

#[tokio::test]
async fn test_get_asset_history() {
    let (mock_server, client) = setup_test_client().await;

    let policy_id = AssetPolicy::new("1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209");
    let asset_name = AssetName::new("token1");

    let mock_response = json!([{
        "policy_id": "1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209",
        "asset_name": "token1",
        "fingerprint": "asset1sl88uq7vjx4vf7qq98v5vjml8ufztrs9tq9l4m",
        "minting_txs": [{
            "tx_hash": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
            "block_time": 1630106091,
            "quantity": "1000000",
            "metadata": []
        }]
    }]);

    Mock::given(method("GET"))
        .and(path("/asset_history"))
        .and(query_param("_asset_policy", policy_id.value()))
        .and(query_param("_asset_name", asset_name.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client
        .get_asset_history(&policy_id, &asset_name)
        .await
        .unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].policy_id, policy_id.value());
    assert_eq!(response[0].asset_name, asset_name.value());

    let minting_tx = &response[0].minting_txs.as_ref().unwrap()[0];
    assert_eq!(minting_tx.quantity, "1000000");
    assert_eq!(minting_tx.block_time, 1630106091);
}

#[tokio::test]
async fn test_get_asset_nft_address() {
    let (mock_server, client) = setup_test_client().await;

    let policy_id = AssetPolicyNft::new("1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209");
    let asset_name = AssetNameNft::new("nft1");

    let mock_response = json!([{
        "payment_address": "addr1qxqs59lphg8g6qndelq8xwqn60ag3aeyfcp33c2kdp46a09re5df3pzwwmyq946axfcejy5n4x0y99wqpgtp2gd0k09qsgy6pz",
        "stake_address": "stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc"
    }]);

    Mock::given(method("GET"))
        .and(path("/asset_nft_address"))
        .and(query_param("_asset_policy_nft", policy_id.value()))
        .and(query_param("_asset_name_nft", asset_name.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client
        .get_asset_nft_address(&policy_id, &asset_name)
        .await
        .unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].payment_address, "addr1qxqs59lphg8g6qndelq8xwqn60ag3aeyfcp33c2kdp46a09re5df3pzwwmyq946axfcejy5n4x0y99wqpgtp2gd0k09qsgy6pz");
    assert_eq!(
        response[0].stake_address.as_ref().unwrap(),
        "stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc"
    );
}

#[tokio::test]
async fn test_get_policy_asset_addresses() {
    let (mock_server, client) = setup_test_client().await;

    let policy_id = AssetPolicy::new("1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209");

    let mock_response = json!([{
        "asset_name": "token1",
        "payment_address": "addr1qxqs59lphg8g6qndelq8xwqn60ag3aeyfcp33c2kdp46a09re5df3pzwwmyq946axfcejy5n4x0y99wqpgtp2gd0k09qsgy6pz",
        "stake_address": "stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc",
        "quantity": "1000000"
    }]);

    Mock::given(method("GET"))
        .and(path("/policy_asset_addresses"))
        .and(query_param("_asset_policy", policy_id.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_policy_asset_addresses(&policy_id).await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].asset_name, "token1");
    assert_eq!(response[0].quantity, "1000000");
    assert_eq!(
        response[0].stake_address.as_ref().unwrap(),
        "stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc"
    );
}

#[tokio::test]
async fn test_get_policy_asset_info() {
    let (mock_server, client) = setup_test_client().await;

    let policy_id = AssetPolicy::new("1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209");

    let mock_response = json!([{
        "asset_name": "token1",
        "asset_name_ascii": "token1",
        "fingerprint": "asset1sl88uq7vjx4vf7qq98v5vjml8ufztrs9tq9l4m",
        "minting_tx_hash": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
        "total_supply": "1000000",
        "mint_cnt": 1,
        "burn_cnt": 0,
        "creation_time": 1630106091,
        "minting_tx_metadata": null,
        "token_registry_metadata": {
            "name": "Token 1",
            "description": "Test Token 1",
            "ticker": "TKN1",
            "url": "https://token1.com",
            "logo": null,
            "decimals": 6
        }
    }]);

    Mock::given(method("GET"))
        .and(path("/policy_asset_info"))
        .and(query_param("_asset_policy", policy_id.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_policy_asset_info(&policy_id).await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].asset_name, "token1");
    assert_eq!(response[0].total_supply, "1000000");
    assert_eq!(response[0].mint_cnt, 1);
    assert_eq!(response[0].burn_cnt, 0);

    let registry = response[0].token_registry_metadata.as_ref().unwrap();
    assert_eq!(registry.decimals, 6);
    assert_eq!(registry.ticker.as_ref().unwrap(), "TKN1");
}

#[tokio::test]
async fn test_get_policy_asset_mints() {
    let (mock_server, client) = setup_test_client().await;

    let policy_id = AssetPolicy::new("1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209");

    let mock_response = json!([{
        "asset_name": "token1",
        "asset_name_ascii": "token1",
        "fingerprint": "asset1sl88uq7vjx4vf7qq98v5vjml8ufztrs9tq9l4m",
        "minting_tx_hash": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
        "total_supply": "1000000",
        "mint_cnt": 1,
        "burn_cnt": 0,
        "creation_time": 1630106091,
        "minting_tx_metadata": null,
        "decimals": 6
    }]);

    Mock::given(method("GET"))
        .and(path("/policy_asset_mints"))
        .and(query_param("_asset_policy", policy_id.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_policy_asset_mints(&policy_id).await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].asset_name, "token1");
    assert_eq!(response[0].total_supply, "1000000");
    assert_eq!(response[0].mint_cnt, 1);
    assert_eq!(response[0].burn_cnt, 0);
    assert_eq!(response[0].decimals, Some(6));
}

#[tokio::test]
async fn test_get_asset_summary() {
    let (mock_server, client) = setup_test_client().await;

    let policy_id = AssetPolicy::new("1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209");
    let asset_name = AssetName::new("token1");

    let mock_response = json!([{
        "policy_id": "1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209",
        "asset_name": "token1",
        "fingerprint": "asset1sl88uq7vjx4vf7qq98v5vjml8ufztrs9tq9l4m",
        "total_transactions": 100,
        "staked_wallets": 50,
        "unstaked_addresses": 20,
        "addresses": 70,
        "active_stake_pct": 0.75
    }]);

    Mock::given(method("GET"))
        .and(path("/asset_summary"))
        .and(query_param("_asset_policy", policy_id.value()))
        .and(query_param("_asset_name", asset_name.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client
        .get_asset_summary(&policy_id, &asset_name)
        .await
        .unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].policy_id, policy_id.value());
    assert_eq!(response[0].asset_name, asset_name.value());
    assert_eq!(response[0].total_transactions, 100);
    assert_eq!(response[0].staked_wallets, 50);
    assert_eq!(response[0].unstaked_addresses, 20);
    assert_eq!(response[0].addresses, 70);
    assert_eq!(response[0].active_stake_pct, 0.75);
}

#[tokio::test]
async fn test_get_asset_transactions() {
    let (mock_server, client) = setup_test_client().await;

    let policy_id = AssetPolicy::new("1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209");
    let asset_name = AssetName::new("token1");

    let mock_response = json!([{
        "tx_hash": "f144a8264acf4bdfe2e1241170969c930d64ab6b0996a4a45237b623f1dd670e",
        "epoch_no": 321,
        "block_height": 7017300,
        "block_time": 1630106091
    }]);

    Mock::given(method("GET"))
        .and(path("/asset_txs"))
        .and(query_param("_asset_policy", policy_id.value()))
        .and(query_param("_asset_name", asset_name.value()))
        .and(query_param("_after_block_height", "7017000"))
        .and(query_param("_history", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client
        .get_asset_transactions(
            &policy_id,
            &asset_name,
            Some(AfterBlockHeight(7017000)),
            Some(true.into()),
        )
        .await
        .unwrap();

    assert_eq!(response.len(), 1);
    assert_eq!(
        response[0].tx_hash,
        "f144a8264acf4bdfe2e1241170969c930d64ab6b0996a4a45237b623f1dd670e"
    );
    assert_eq!(response[0].epoch_no, 321);
    assert_eq!(response[0].block_height, 7017300);
    assert_eq!(response[0].block_time, 1630106091);
}

// Error handling tests
#[tokio::test]
async fn test_invalid_policy_id() {
    let (mock_server, client) = setup_test_client().await;

    let policy_id = AssetPolicy::new("invalid_policy_id");

    Mock::given(method("GET"))
        .and(path("/policy_asset_info"))
        .and(query_param("_asset_policy", policy_id.value()))
        .respond_with(ResponseTemplate::new(400).set_body_string("Invalid policy ID format"))
        .mount(&mock_server)
        .await;

    let error = client.get_policy_asset_info(&policy_id).await.unwrap_err();
    match error {
        koios_sdk::error::Error::Api { status, message } => {
            assert_eq!(status, 400);
            assert_eq!(message, "Invalid policy ID format");
        }
        _ => panic!("Expected API error"),
    }
}

#[tokio::test]
async fn test_policy_not_found() {
    let (mock_server, client) = setup_test_client().await;

    let policy_id = AssetPolicy::new("1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209");

    Mock::given(method("GET"))
        .and(path("/policy_asset_info"))
        .and(query_param("_asset_policy", policy_id.value()))
        .respond_with(ResponseTemplate::new(404).set_body_string("Policy not found"))
        .mount(&mock_server)
        .await;

    let error = client.get_policy_asset_info(&policy_id).await.unwrap_err();
    match error {
        koios_sdk::error::Error::Api { status, message } => {
            assert_eq!(status, 404);
            assert_eq!(message, "Policy not found");
        }
        _ => panic!("Expected API error"),
    }
}

// Integration test
#[tokio::test]
async fn test_asset_info_and_history_integration() {
    let (mock_server, client) = setup_test_client().await;

    let policy_id = AssetPolicy::new("1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209");
    let asset_name = AssetName::new("token1");
    let asset_list = vec![vec![
        policy_id.value().to_string(),
        asset_name.value().to_string(),
    ]];
    // In test_asset_info_and_history_integration...

    // Mock asset info response
    let info_response = json!([{
        "policy_id": policy_id.value(),
        "asset_name": asset_name.value(),
        "asset_name_ascii": "token1",
        "fingerprint": "asset1sl88uq7vjx4vf7qq98v5vjml8ufztrs9tq9l4m",
        "minting_tx_hash": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
        "total_supply": "1000000",
        "mint_cnt": 1,
        "burn_cnt": 0,
        "creation_time": 1630106091,
        "minting_tx_metadata": null,
        "token_registry_metadata": {
            "name": "Token 1",
            "description": "Test Token 1",
            "ticker": "TKN1",
            "url": "https://token1.com",
            "logo": null,
            "decimals": 6
        },
        "cip68_metadata": null
    }]);

    Mock::given(method("POST"))
        .and(path("/asset_info"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "_asset_list": asset_list
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&info_response))
        .mount(&mock_server)
        .await;

    // Mock asset history response
    let history_response = json!([{
        "policy_id": policy_id.value(),
        "asset_name": asset_name.value(),
        "fingerprint": "asset1sl88uq7vjx4vf7qq98v5vjml8ufztrs9tq9l4m",
        "minting_txs": [{
            "tx_hash": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
            "block_time": 1630106091,
            "quantity": "1000000",
            "metadata": []
        }]
    }]);

    Mock::given(method("GET"))
        .and(path("/asset_history"))
        .and(query_param("_asset_policy", policy_id.value()))
        .and(query_param("_asset_name", asset_name.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&history_response))
        .mount(&mock_server)
        .await;

    // Execute both requests concurrently
    let (info, history) = tokio::join!(
        client.get_asset_info(&asset_list),
        client.get_asset_history(&policy_id, &asset_name)
    );

    let info = info.unwrap();
    let history = history.unwrap();

    // Verify data consistency between responses
    assert_eq!(info.len(), 1);
    assert_eq!(history.len(), 1);

    // Check matching fields
    assert_eq!(info[0].policy_id, history[0].policy_id);
    assert_eq!(info[0].asset_name.as_ref().unwrap(), &history[0].asset_name);
    assert_eq!(info[0].fingerprint, history[0].fingerprint);
    assert_eq!(
        info[0].minting_tx_hash,
        history[0].minting_txs.as_ref().unwrap()[0].tx_hash
    );
    assert_eq!(
        info[0].creation_time,
        history[0].minting_txs.as_ref().unwrap()[0].block_time
    );

    // Verify specific fields from each response
    assert_eq!(info[0].total_supply, "1000000");
    assert_eq!(info[0].mint_cnt, 1);
    assert_eq!(info[0].burn_cnt, 0);

    let registry = info[0].token_registry_metadata.as_ref().unwrap();
    assert_eq!(registry.decimals, 6);
    assert_eq!(registry.ticker.as_ref().unwrap(), "TKN1");

    let minting_tx = &history[0].minting_txs.as_ref().unwrap()[0];
    assert_eq!(minting_tx.quantity, "1000000");
}

// Batch operation tests
#[tokio::test]
async fn test_batch_asset_info() {
    let (mock_server, client) = setup_test_client().await;

    let asset_list = vec![
        vec![
            "1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209".to_string(),
            "token1".to_string(),
        ],
        vec![
            "2f349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209".to_string(),
            "token2".to_string(),
        ],
    ];

    let mock_response = json!([
        {
            "policy_id": "1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209",
            "asset_name": "token1",
            "asset_name_ascii": "token1",
            "fingerprint": "asset1sl88uq7vjx4vf7qq98v5vjml8ufztrs9tq9l4m",
            "minting_tx_hash": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
            "total_supply": "1000000",
            "mint_cnt": 1,
            "burn_cnt": 0,
            "creation_time": 1630106091,
            "minting_tx_metadata": null,
            "token_registry_metadata": {
                "name": "Token 1",
                "description": "Test Token 1",
                "ticker": "TKN1",
                "url": "https://token1.com",
                "logo": null,
                "decimals": 6
            },
            "cip68_metadata": null
        },
        {
            "policy_id": "2f349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209",
            "asset_name": "token2",
            "asset_name_ascii": "token2",
            "fingerprint": "asset2sl88uq7vjx4vf7qq98v5vjml8ufztrs9tq9l4m",
            "minting_tx_hash": "7ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6542",
            "total_supply": "2000000",
            "mint_cnt": 1,
            "burn_cnt": 0,
            "creation_time": 1630106092,
            "minting_tx_metadata": null,
            "token_registry_metadata": {
                "name": "Token 2",
                "description": "Test Token 2",
                "ticker": "TKN2",
                "url": "https://token2.com",
                "logo": null,
                "decimals": 6
            },
            "cip68_metadata": null
        }
    ]);

    Mock::given(method("POST"))
        .and(path("/asset_info"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "_asset_list": asset_list
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_asset_info(&asset_list).await.unwrap();
    assert_eq!(response.len(), 2);

    // Verify first asset
    assert_eq!(
        response[0].policy_id,
        "1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209"
    );
    assert_eq!(response[0].asset_name.as_ref().unwrap(), "token1");
    assert_eq!(response[0].total_supply, "1000000");

    // Verify second asset
    assert_eq!(
        response[1].policy_id,
        "2f349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209"
    );
    assert_eq!(response[1].asset_name.as_ref().unwrap(), "token2");
    assert_eq!(response[1].total_supply, "2000000");
}
