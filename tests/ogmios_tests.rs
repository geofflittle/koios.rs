// tests/ogmios_tests.rs

use koios_sdk::{
    Client,
    models::{
        network::OgmiosTip,
        requests::OgmiosRequest
    },
};
use pretty_assertions::assert_eq;
use serde_json::json;
use wiremock::{
    matchers::{method, path, header, body_json},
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
async fn test_query_ogmios_network_tip() {
    let (mock_server, client) = setup_test_client().await;

    let mock_response = json!({
        "jsonrpc": "2.0",
        "method": "queryNetwork/tip",
        "result": {
            "slot": 42000000,
            "id": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541"
        }
    });

    Mock::given(method("POST"))
        .and(path("/ogmios"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "jsonrpc": "2.0",
            "method": "queryNetwork/tip",
            "params": null
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.query_ogmios("queryNetwork/tip", None).await.unwrap();
    assert_eq!(response.method, "queryNetwork/tip");
    assert_eq!(response.result.slot, 42000000);
    assert_eq!(response.result.id, "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541");
}

#[tokio::test]
async fn test_query_ogmios_with_params() {
    let (mock_server, client) = setup_test_client().await;

    let params = json!({
        "query": "testQuery",
        "value": 123
    });

    let mock_response = json!({
        "jsonrpc": "2.0",
        "method": "testMethod",
        "result": {
            "slot": 42000000,
            "id": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541"
        }
    });

    Mock::given(method("POST"))
        .and(path("/ogmios"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "jsonrpc": "2.0",
            "method": "testMethod",
            "params": {
                "query": "testQuery",
                "value": 123
            }
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.query_ogmios("testMethod", Some(params)).await.unwrap();
    assert_eq!(response.method, "testMethod");
    assert_eq!(response.result.slot, 42000000);
}

#[tokio::test]
async fn test_query_ogmios_chain_sync() {
    let (mock_server, client) = setup_test_client().await;

    let mock_response = json!({
        "jsonrpc": "2.0",
        "method": "chainSync/nextBlock",
        "result": {
            "slot": 42000001,
            "id": "7ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6542"
        }
    });

    Mock::given(method("POST"))
        .and(path("/ogmios"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "jsonrpc": "2.0",
            "method": "chainSync/nextBlock",
            "params": null
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.query_ogmios("chainSync/nextBlock", None).await.unwrap();
    assert_eq!(response.method, "chainSync/nextBlock");
    assert_eq!(response.result.slot, 42000001);
}

// Error handling tests
#[tokio::test]
async fn test_invalid_method() {
    let (mock_server, client) = setup_test_client().await;

    Mock::given(method("POST"))
        .and(path("/ogmios"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "jsonrpc": "2.0",
            "method": "invalidMethod",
            "params": null
        })))
        .respond_with(ResponseTemplate::new(400).set_body_string("Method not found"))
        .mount(&mock_server)
        .await;

    let error = client.query_ogmios("invalidMethod", None).await.unwrap_err();
    match error {
        koios_sdk::error::Error::Api { status, message } => {
            assert_eq!(status, 400);
            assert_eq!(message, "Method not found");
        }
        _ => panic!("Expected API error"),
    }
}

#[tokio::test]
async fn test_invalid_params() {
    let (mock_server, client) = setup_test_client().await;

    let params = json!({
        "invalidParam": true
    });

    Mock::given(method("POST"))
        .and(path("/ogmios"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "jsonrpc": "2.0",
            "method": "testMethod",
            "params": {
                "invalidParam": true
            }
        })))
        .respond_with(ResponseTemplate::new(400).set_body_string("Invalid parameters"))
        .mount(&mock_server)
        .await;

    let error = client.query_ogmios("testMethod", Some(params)).await.unwrap_err();
    match error {
        koios_sdk::error::Error::Api { status, message } => {
            assert_eq!(status, 400);
            assert_eq!(message, "Invalid parameters");
        }
        _ => panic!("Expected API error"),
    }
}

#[tokio::test]
async fn test_service_unavailable() {
    let (mock_server, client) = setup_test_client().await;

    Mock::given(method("POST"))
        .and(path("/ogmios"))
        .respond_with(ResponseTemplate::new(503).set_body_string("Service unavailable"))
        .mount(&mock_server)
        .await;

    let error = client.query_ogmios("queryNetwork/tip", None).await.unwrap_err();
    match error {
        koios_sdk::error::Error::Api { status, message } => {
            assert_eq!(status, 503);
            assert_eq!(message, "Service unavailable");
        }
        _ => panic!("Expected API error"),
    }
}

// Integration tests
#[tokio::test]
async fn test_ogmios_tip_and_block_integration() {
    let (mock_server, client) = setup_test_client().await;

    // Mock tip query response
    let tip_response = json!({
        "jsonrpc": "2.0",
        "method": "queryNetwork/tip",
        "result": {
            "slot": 42000000,
            "id": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541"
        }
    });

    Mock::given(method("POST"))
        .and(path("/ogmios"))
        .and(body_json(json!({
            "jsonrpc": "2.0",
            "method": "queryNetwork/tip",
            "params": null
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&tip_response))
        .mount(&mock_server)
        .await;

    // Mock block query response
    let block_params = json!({
        "point": {
            "slot": 42000000,
            "id": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541"
        }
    });

    let block_response = json!({
        "jsonrpc": "2.0",
        "method": "queryNetwork/block",
        "result": {
            "slot": 42000000,
            "id": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
            "block": {
                "header": {},
                "transactions": []
            }
        }
    });

    Mock::given(method("POST"))
        .and(path("/ogmios"))
        .and(body_json(json!({
            "jsonrpc": "2.0",
            "method": "queryNetwork/block",
            "params": block_params
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&block_response))
        .mount(&mock_server)
        .await;

    // Execute tip query
    let tip = client.query_ogmios("queryNetwork/tip", None).await.unwrap();
    assert_eq!(tip.result.slot, 42000000);

    // Execute block query with tip info
    let block = client.query_ogmios("queryNetwork/block", Some(block_params)).await.unwrap();
    assert_eq!(block.result.slot, tip.result.slot);
    assert_eq!(block.result.id, tip.result.id);
}

#[tokio::test]
async fn test_ogmios_batch_requests() {
    let (mock_server, client) = setup_test_client().await;

    let methods = vec!["queryNetwork/tip", "chainSync/nextBlock"];
    let mut responses = Vec::new();

    for (i, method_name) in methods.iter().enumerate() {
        let mock_response = json!({
            "jsonrpc": "2.0",
            "method": method_name,
            "result": {
                "slot": 42000000 + i as u64,
                "id": format!("{}ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d654{}", i+6, i+1)
            }
        });

        Mock::given(wiremock::matchers::method("POST"))
            .and(path("/ogmios"))
            .and(body_json(json!({
                "jsonrpc": "2.0",
                "method": method_name,
                "params": null
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&mock_server)
            .await;

        let response = client.query_ogmios(method_name, None).await.unwrap();
        responses.push(response);
    }

    assert_eq!(responses.len(), 2);
    assert_eq!(responses[0].result.slot, 42000000);
    assert_eq!(responses[1].result.slot, 42000001);
}