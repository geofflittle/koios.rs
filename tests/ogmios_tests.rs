// tests/ogmios_tests.rs

use koios_sdk::Client;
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

    let response = client
        .query_ogmios("testMethod", Some(params))
        .await
        .unwrap();
    assert_eq!(response.method, "testMethod");
    assert_eq!(response.result.slot, 42000000);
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

    let error = client
        .query_ogmios("testMethod", Some(params))
        .await
        .unwrap_err();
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

    let error = client
        .query_ogmios("queryNetwork/tip", None)
        .await
        .unwrap_err();
    match error {
        koios_sdk::error::Error::Api { status, message } => {
            assert_eq!(status, 503);
            assert_eq!(message, "Service unavailable");
        }
        _ => panic!("Expected API error"),
    }
}
