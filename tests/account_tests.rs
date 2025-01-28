// tests/account_tests.rs

use koios_sdk::{
    models::account::{AccountActionType, AccountStatus, RewardType},
    Client,
};
use pretty_assertions::assert_eq;
use serde_json::json;
use wiremock::{
    matchers::{body_json, header, method, path},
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
async fn test_get_account_list() {
    let (mock_server, client) = setup_test_client().await;

    let mock_response = json!([{
        "stake_address": "stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc",
        "stake_address_hex": "e1faa57619c35f423a461f03c5507826c62b9c121446e95b91fb1b537f",
        "script_hash": null
    }]);

    Mock::given(method("GET"))
        .and(path("/account_list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_account_list().await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(
        response[0].stake_address,
        "stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc"
    );
}

#[tokio::test]
async fn test_get_account_info() {
    let (mock_server, client) = setup_test_client().await;

    let stake_addresses =
        vec!["stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc".to_string()];

    let mock_response = json!([{
        "stake_address": "stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc",
        "status": "registered",
        "delegated_pool": "pool1pu5jlj4q9w9jlxeu370a3c9myx47md5j5m2str0naunn2q3lkdy",
        "total_balance": "12345678",
        "utxo": "10000000",
        "rewards": "2345678",
        "withdrawals": "0",
        "rewards_available": "2345678",
        "deposit": "3000000",
        "reserves": "0",
        "treasury": "0"
    }]);

    Mock::given(method("POST"))
        .and(path("/account_info"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "_stake_addresses": stake_addresses
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_account_info(&stake_addresses).await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].stake_address, stake_addresses[0]);
    assert_eq!(response[0].total_balance, "12345678");
    assert_eq!(response[0].status, AccountStatus::Registered);
}

#[tokio::test]
async fn test_get_account_info_cached() {
    let (mock_server, client) = setup_test_client().await;

    let stake_addresses =
        vec!["stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc".to_string()];

    let mock_response = json!([{
        "stake_address": "stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc",
        "status": "registered",
        "delegated_pool": "pool1pu5jlj4q9w9jlxeu370a3c9myx47md5j5m2str0naunn2q3lkdy",
        "total_balance": "12345678",
        "utxo": "10000000",
        "rewards": "2345678",
        "withdrawals": "0",
        "rewards_available": "2345678",
        "deposit": "3000000",
        "reserves": "0",
        "treasury": "0"
    }]);

    Mock::given(method("POST"))
        .and(path("/account_info_cached"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "_stake_addresses": stake_addresses
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client
        .get_account_info_cached(&stake_addresses)
        .await
        .unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].stake_address, stake_addresses[0]);
    assert_eq!(response[0].total_balance, "12345678");
    assert_eq!(response[0].status, AccountStatus::Registered);
}

#[tokio::test]
async fn test_get_account_utxos() {
    let (mock_server, client) = setup_test_client().await;

    let stake_addresses =
        vec!["stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc".to_string()];

    let mock_response = json!([{
        "tx_hash": "f144a8264acf4bdfe2e1241170969c930d64ab6b0996a4a45237b623f1dd670e",
        "tx_index": 0,
        "address": "addr1qxqs59lphg8g6qndelq8xwqn60ag3aeyfcp33c2kdp46a09re5df3pzwwmyq946axfcejy5n4x0y99wqpgtp2gd0k09qsgy6pz",
        "value": "10000000",
        "stake_address": "stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc",
        "payment_cred": "a2944a17b8d8b7ede6e365432cf59ff5276c7c3a99e2b89d47c87661",
        "epoch_no": 321,
        "block_height": 7017300,
        "block_time": 1630106091,
        "datum_hash": null,
        "inline_datum": null,
        "reference_script": null,
        "asset_list": [],
        "is_spent": false
    }]);

    Mock::given(method("POST"))
        .and(path("/account_utxos"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "_stake_addresses": stake_addresses,
            "_extended": true
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client
        .get_account_utxos(&stake_addresses, Some(true))
        .await
        .unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(
        response[0].tx_hash,
        "f144a8264acf4bdfe2e1241170969c930d64ab6b0996a4a45237b623f1dd670e"
    );
    assert_eq!(response[0].value, "10000000");
    assert!(!response[0].is_spent);
}

#[tokio::test]
async fn test_get_account_transactions() {
    let (mock_server, client) = setup_test_client().await;

    let stake_address = "stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc";

    let mock_response = json!([{
        "tx_hash": "f144a8264acf4bdfe2e1241170969c930d64ab6b0996a4a45237b623f1dd670e",
        "epoch_no": 321,
        "block_height": 7017300,
        "block_time": 1630106091
    }]);

    Mock::given(method("GET"))
        .and(path("/account_txs"))
        .and(wiremock::matchers::query_param(
            "_stake_address",
            stake_address,
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client
        .get_account_transactions(
            koios_sdk::types::StakeAddress(stake_address.to_string()),
            None,
        )
        .await
        .unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(
        response[0].tx_hash,
        "f144a8264acf4bdfe2e1241170969c930d64ab6b0996a4a45237b623f1dd670e"
    );
    assert_eq!(response[0].epoch_no, 321);
}

#[tokio::test]
async fn test_get_account_rewards() {
    let (mock_server, client) = setup_test_client().await;

    let stake_addresses =
        vec!["stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc".to_string()];

    let mock_response = json!([{
        "stake_address": "stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc",
        "rewards": [{
            "earned_epoch": 321,
            "spendable_epoch": 323,
            "amount": "12345678",
            "type": "member",
            "pool_id": "pool1pu5jlj4q9w9jlxeu370a3c9myx47md5j5m2str0naunn2q3lkdy"
        }]
    }]);

    Mock::given(method("POST"))
        .and(path("/account_rewards"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "_stake_addresses": stake_addresses,
            "_epoch_no": 321
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client
        .get_account_rewards(&stake_addresses, Some("321".to_string()))
        .await
        .unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].stake_address, stake_addresses[0]);
    assert_eq!(response[0].rewards.len(), 1);
    assert_eq!(response[0].rewards[0].amount, "12345678");
    assert_eq!(response[0].rewards[0].reward_type, RewardType::Member);
}

#[tokio::test]
async fn test_get_account_updates() {
    let (mock_server, client) = setup_test_client().await;

    let stake_addresses =
        vec!["stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc".to_string()];

    let mock_response = json!([{
        "stake_address": "stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc",
        "updates": [{
            "action_type": "registration",
            "tx_hash": "f144a8264acf4bdfe2e1241170969c930d64ab6b0996a4a45237b623f1dd670e",
            "epoch_no": 321,
            "epoch_slot": 85691,
            "absolute_slot": 53384091,
            "block_time": 1630106091
        }]
    }]);

    Mock::given(method("POST"))
        .and(path("/account_updates"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "_stake_addresses": stake_addresses
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_account_updates(&stake_addresses).await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].stake_address, stake_addresses[0]);
    assert_eq!(response[0].updates.len(), 1);
    assert_eq!(
        response[0].updates[0].action_type,
        AccountActionType::Registration
    );
}

#[tokio::test]
async fn test_get_account_addresses() {
    let (mock_server, client) = setup_test_client().await;

    let stake_addresses =
        vec!["stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc".to_string()];

    let mock_response = json!([{
        "stake_address": "stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc",
        "addresses": [
            "addr1qxqs59lphg8g6qndelq8xwqn60ag3aeyfcp33c2kdp46a09re5df3pzwwmyq946axfcejy5n4x0y99wqpgtp2gd0k09qsgy6pz"
        ]
    }]);

    Mock::given(method("POST"))
        .and(path("/account_addresses"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "_stake_addresses": stake_addresses,
            "_first_only": true,
            "_empty": false
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client
        .get_account_addresses(&stake_addresses, Some(true), Some(false))
        .await
        .unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].stake_address, stake_addresses[0]);
    assert_eq!(response[0].addresses.len(), 1);
}

#[tokio::test]
async fn test_get_account_assets() {
    let (mock_server, client) = setup_test_client().await;

    let stake_addresses =
        vec!["stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc".to_string()];

    let mock_response = json!([{
        "stake_address": "stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc",
        "policy_id": "1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209",
        "asset_name": "token1",
        "fingerprint": "asset1sl88uq7vjx4vf7qq98v5vjml8ufztrs9tq9l4m",
        "decimals": 6,
        "quantity": "1000000"
    }]);

    Mock::given(method("POST"))
        .and(path("/account_assets"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "_stake_addresses": stake_addresses
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_account_assets(&stake_addresses).await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].stake_address, stake_addresses[0]);
    assert_eq!(
        response[0].policy_id,
        "1e349c9bdea19fd6c147626a5260bc44b71635f398b67c59881df209"
    );
    assert_eq!(response[0].quantity, "1000000");
}

#[tokio::test]
async fn test_get_account_history() {
    let (mock_server, client) = setup_test_client().await;

    let stake_addresses =
        vec!["stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc".to_string()];

    let mock_response = json!([{
        "stake_address": "stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc",
        "history": [{
            "pool_id": "pool1pu5jlj4q9w9jlxeu370a3c9myx47md5j5m2str0naunn2q3lkdy",
            "epoch_no": 321,
            "active_stake": "12345678"
        }]
    }]);

    Mock::given(method("POST"))
        .and(path("/account_history"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "_stake_addresses": stake_addresses,
            "_epoch_no": 321
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client
        .get_account_history(&stake_addresses, Some("321".to_string()))
        .await
        .unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].stake_address, stake_addresses[0]);
    assert_eq!(response[0].history.len(), 1);
    assert_eq!(response[0].history[0].epoch_no, 321);
    assert_eq!(response[0].history[0].active_stake, "12345678");
}

// Test error cases
#[tokio::test]
async fn test_account_info_error_handling() {
    let (mock_server, client) = setup_test_client().await;

    let stake_addresses =
        vec!["stake1u9ylzsgxaa6xctf4juup682ar3juj85n8tx3hthnljg47zctvm3rc".to_string()];

    Mock::given(method("POST"))
        .and(path("/account_info"))
        .respond_with(ResponseTemplate::new(404).set_body_string("Not Found"))
        .mount(&mock_server)
        .await;

    let error = client.get_account_info(&stake_addresses).await.unwrap_err();
    match error {
        koios_sdk::error::Error::Api { status, message } => {
            assert_eq!(status, 404);
            assert_eq!(message, "Not Found");
        }
        _ => panic!("Expected API error"),
    }
}

#[tokio::test]
async fn test_rate_limit_handling() {
    let (mock_server, client) = setup_test_client().await;

    Mock::given(method("GET"))
        .and(path("/account_list"))
        .respond_with(ResponseTemplate::new(429).set_body_string("Rate limit exceeded"))
        .mount(&mock_server)
        .await;

    let error = client.get_account_list().await.unwrap_err();
    match error {
        koios_sdk::error::Error::Api { status, message } => {
            assert_eq!(status, 429);
            assert_eq!(message, "Rate limit exceeded");
        }
        _ => panic!("Expected API error"),
    }
}
