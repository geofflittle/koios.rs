// tests/governance_tests.rs

use koios_sdk::{
    models::governance::{CommitteeMemberStatus, ProposalType, Vote, VoterRole},
    types::{CcHotId, DrepId, EpochNo, ProposalId, VoterId},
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
async fn test_get_drep_epoch_summary() {
    let (mock_server, client) = setup_test_client().await;

    let epoch_no = EpochNo::new("321");

    let mock_response = json!([{
        "epoch_no": 321,
        "amount": "42000000000",
        "dreps": 100
    }]);

    Mock::given(method("GET"))
        .and(path("/drep_epoch_summary"))
        .and(query_param("_epoch_no", epoch_no.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_drep_epoch_summary(Some(epoch_no)).await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].epoch_no, 321);
    assert_eq!(response[0].amount, "42000000000");
    assert_eq!(response[0].dreps, 100);
}

#[tokio::test]
async fn test_get_drep_list() {
    let (mock_server, client) = setup_test_client().await;

    let mock_response = json!([{
        "drep_id": "drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g",
        "hex": "e1faa57619c35f423a461f03c5507826c62b9c121446e95b91fb1b537f",
        "has_script": false,
        "registered": true,
        "deposit": "2000000",
        "active": true,
        "expires_epoch_no": null,
        "amount": "1000000000",
        "meta_url": "https://example.com/metadata.json",
        "meta_hash": "e394c39f06741ace92445d61d0853d8358fd49d1fd08a0b26599bda520"
    }]);

    Mock::given(method("GET"))
        .and(path("/drep_list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_drep_list().await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(
        response[0].drep_id,
        "drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g"
    );
    assert_eq!(
        response[0].hex,
        "e1faa57619c35f423a461f03c5507826c62b9c121446e95b91fb1b537f"
    );
    assert!(!response[0].has_script);
    assert!(response[0].registered);
    assert!(response[0].active);
    assert_eq!(response[0].amount, "1000000000");
}

#[tokio::test]
async fn test_get_drep_info() {
    let (mock_server, client) = setup_test_client().await;

    let drep_ids =
        vec!["drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g".to_string()];

    let mock_response = json!([{
        "drep_id": "drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g",
        "hex": "e1faa57619c35f423a461f03c5507826c62b9c121446e95b91fb1b537f",
        "has_script": false,
        "registered": true,
        "deposit": "2000000",
        "active": true,
        "expires_epoch_no": null,
        "amount": "1000000000",
        "meta_url": "https://example.com/metadata.json",
        "meta_hash": "e394c39f06741ace92445d61d0853d8358fd49d1fd08a0b26599bda520"
    }]);

    Mock::given(method("POST"))
        .and(path("/drep_info"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "_drep_ids": drep_ids
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_drep_info(&drep_ids).await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].drep_id, drep_ids[0]);
    assert_eq!(response[0].deposit.as_ref().unwrap(), "2000000");
    assert!(response[0].active);
    assert_eq!(response[0].amount, "1000000000");
}

#[tokio::test]
async fn test_get_drep_metadata() {
    let (mock_server, client) = setup_test_client().await;

    let drep_ids =
        vec!["drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g".to_string()];

    let mock_response = json!([{
        "drep_id": "drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g",
        "hex": "e1faa57619c35f423a461f03c5507826c62b9c121446e95b91fb1b537f",
        "has_script": false,
        "meta_url": "https://example.com/metadata.json",
        "meta_hash": "e394c39f06741ace92445d61d0853d8358fd49d1fd08a0b26599bda520",
        "meta_json": {
            "name": "Test DRep",
            "description": "Test Delegation Representative"
        },
        "bytes": null,
        "warning": null,
        "language": "en",
        "comment": null,
        "is_valid": true
    }]);

    Mock::given(method("POST"))
        .and(path("/drep_metadata"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(json!({
            "_drep_ids": drep_ids
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_drep_metadata(&drep_ids).await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].drep_id, drep_ids[0]);
    assert_eq!(
        response[0].meta_url.as_ref().unwrap(),
        "https://example.com/metadata.json"
    );
    assert_eq!(response[0].language.as_ref().unwrap(), "en");
    assert!(response[0].is_valid.unwrap());
}

#[tokio::test]
async fn test_get_drep_updates() {
    let (mock_server, client) = setup_test_client().await;

    let drep_id = DrepId::new("drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g");

    let mock_response = json!([{
        "drep_id": drep_id.value(),
        "hex": "e1faa57619c35f423a461f03c5507826c62b9c121446e95b91fb1b537f",
        "has_script": false,
        "update_tx_hash": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
        "cert_index": 0,
        "block_time": 1630106091,
        "action": "registered",
        "deposit": "2000000",
        "meta_url": "https://example.com/metadata.json",
        "meta_hash": "e394c39f06741ace92445d61d0853d8358fd49d1fd08a0b26599bda520",
        "meta_json": {
            "name": "Test DRep",
            "description": "Test Delegation Representative"
        }
    }]);

    Mock::given(method("GET"))
        .and(path("/drep_updates"))
        .and(query_param("_drep_id", drep_id.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client
        .get_drep_updates(Some(drep_id.clone()))
        .await
        .unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].drep_id, drep_id.value());
    assert_eq!(response[0].cert_index, 0);
    assert_eq!(response[0].deposit.as_ref().unwrap(), "2000000");
    assert_eq!(
        response[0].meta_url.as_ref().unwrap(),
        "https://example.com/metadata.json"
    );
}

#[tokio::test]
async fn test_get_drep_history() {
    let (mock_server, client) = setup_test_client().await;

    let epoch_no = EpochNo::new("321");
    let drep_id = DrepId::new("drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g");

    let mock_response = json!([{
        "drep_id": drep_id.value(),
        "epoch_no": 321,
        "amount": "1000000000"
    }]);

    Mock::given(method("GET"))
        .and(path("/drep_history"))
        .and(query_param("_epoch_no", epoch_no.value()))
        .and(query_param("_drep_id", drep_id.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client
        .get_drep_history(Some(epoch_no), Some(drep_id.clone()))
        .await
        .unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].drep_id, drep_id.value());
    assert_eq!(response[0].epoch_no, 321);
    assert_eq!(response[0].amount, "1000000000");
}

#[tokio::test]
async fn test_get_drep_votes() {
    let (mock_server, client) = setup_test_client().await;

    let drep_id = DrepId::new("drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g");

    let mock_response = json!([{
        "proposal_id": "gov_action1abcdef1234567890abcdef1234567890abcdef1234567890abcdef",
        "proposal_tx_hash": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
        "proposal_index": 0,
        "vote_tx_hash": "7ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6542",
        "block_time": 1630106091,
        "vote": "yes",  // Fixed: Changed from "yes" to "yes"
        "meta_url": "https://example.com/vote-metadata.json",
        "meta_hash": "e394c39f06741ace92445d61d0853d8358fd49d1fd08a0b26599bda520"
    }]);

    Mock::given(method("GET"))
        .and(path("/drep_votes"))
        .and(query_param("_drep_id", drep_id.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_drep_votes(&drep_id).await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].proposal_index, 0);
    assert_eq!(response[0].vote, Vote::Yes);
    assert_eq!(
        response[0].meta_url.as_ref().unwrap(),
        "https://example.com/vote-metadata.json"
    );
}

#[tokio::test]
async fn test_get_committee_info() {
    let (mock_server, client) = setup_test_client().await;

    let mock_response = json!([{
        "proposal_id": "gov_action1abcdef1234567890abcdef1234567890abcdef1234567890abcdef",
        "proposal_tx_hash": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
        "proposal_index": 0,
        "quorum_numerator": 3,
        "quorum_denominator": 5,
        "members": [{
            "status": "authorized",
            "cc_cold_hex": "e1faa57619c35f423a461f03c5507826c62b9c121446e95b91fb1b537f",
            "cc_cold_has_script": false,
            "cc_hot_hex": "a2944a17b8d8b7ede6e365432cf59ff5276c7c3a99e2b89d47c87661",
            "cc_hot_has_script": false,
            "expiration_epoch": 350
        }]
    }]);

    Mock::given(method("GET"))
        .and(path("/committee_info"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_committee_info().await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].proposal_index, 0);
    assert_eq!(response[0].quorum_numerator, 3);
    assert_eq!(response[0].quorum_denominator, 5);

    let member = &response[0].members[0];
    assert_eq!(member.status, CommitteeMemberStatus::Authorized);
    assert!(!member.cc_cold_has_script);
    assert_eq!(member.expiration_epoch, 350);
}

#[tokio::test]
async fn test_get_committee_votes() {
    let (mock_server, client) = setup_test_client().await;

    let cc_hot_id =
        CcHotId::new("cc_hot1abcdef1234567890abcdef1234567890abcdef1234567890abcdef123456");

    let mock_response = json!([{
        "proposal_id": "gov_action1abcdef1234567890abcdef1234567890abcdef1234567890abcdef",
        "proposal_tx_hash": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
        "proposal_index": 0,
        "vote_tx_hash": "7ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6542",
        "block_time": 1630106091,
        "vote": "yes",
        "meta_url": "https://example.com/vote-metadata.json",
        "meta_hash": "e394c39f06741ace92445d61d0853d8358fd49d1fd08a0b26599bda520"
    }]);

    Mock::given(method("GET"))
        .and(path("/committee_votes"))
        .and(query_param("_cc_hot_id", cc_hot_id.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_committee_votes(&cc_hot_id).await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].proposal_index, 0);
    assert_eq!(response[0].vote, Vote::Yes);
}

#[tokio::test]
async fn test_get_proposal_list() {
    let (mock_server, client) = setup_test_client().await;

    let mock_response = json!([{
        "block_time": 1630106091,
        "proposal_id": "gov_action1abcdef1234567890abcdef1234567890abcdef1234567890abcdef",
        "proposal_tx_hash": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
        "proposal_index": 0,
        "proposal_type": "parameter_change",
        "proposal_description": {
            "title": "Test Proposal",
            "description": "This is a test proposal"
        },
        "deposit": "1000000000",
        "return_address": "addr1qxqs59lphg8g6qndelq8xwqn60ag3aeyfcp33c2kdp46a09re5df3pzwwmyq946axfcejy5n4x0y99wqpgtp2gd0k09qsgy6pz",
        "proposed_epoch": 321,
        "ratified_epoch": null,
        "enacted_epoch": null,
        "dropped_epoch": null,
        "expired_epoch": null,
        "expiration": 1630451690,
        "meta_url": "https://example.com/proposal-metadata.json",
        "meta_hash": "e394c39f06741ace92445d61d0853d8358fd49d1fd08a0b26599bda520",
        "meta_json": {
            "title": "Test Proposal",
            "description": "This is a test proposal"
        },
        "meta_comment": null,
        "meta_language": "en",
        "meta_is_valid": true,
        "param_proposal": {
            "protocolVersion": {
                "major": 7,
                "minor": 0
            }
        }
    }]);

    Mock::given(method("GET"))
        .and(path("/proposal_list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_proposal_list().await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].proposal_index, 0);
    assert_eq!(response[0].proposal_type, ProposalType::ParameterChange);
    assert_eq!(response[0].deposit, "1000000000");
    assert_eq!(response[0].proposed_epoch, 321);
}

#[tokio::test]
async fn test_get_voter_proposal_list() {
    let (mock_server, client) = setup_test_client().await;

    let voter_id = VoterId::new("drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g");

    let mock_response = json!([{
        "block_time": 1630106091,
        "proposal_id": "gov_action1abcdef1234567890abcdef1234567890abcdef1234567890abcdef",
        "proposal_tx_hash": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
        "proposal_index": 0,
        "proposal_type": "parameter_change",
        "proposal_description": {
            "title": "Test Proposal",
            "description": "This is a test proposal"
        },
        "deposit": "1000000000",
        "return_address": "addr1qxqs59lphg8g6qndelq8xwqn60ag3aeyfcp33c2kdp46a09re5df3pzwwmyq946axfcejy5n4x0y99wqpgtp2gd0k09qsgy6pz",
        "proposed_epoch": 321,
        "ratified_epoch": null,
        "enacted_epoch": null,
        "dropped_epoch": null,
        "expired_epoch": null,
        "expiration": null,
        "meta_url": "https://example.com/proposal-metadata.json",
        "meta_hash": "e394c39f06741ace92445d61d0853d8358fd49d1fd08a0b26599bda520",
        "meta_json": {
            "title": "Test Proposal",
            "description": "This is a test proposal"
        }
    }]);

    Mock::given(method("GET"))
        .and(path("/voter_proposal_list"))
        .and(query_param("_voter_id", voter_id.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_voter_proposal_list(&voter_id).await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].proposal_index, 0);
    assert_eq!(response[0].proposal_type, ProposalType::ParameterChange);
    assert_eq!(response[0].deposit, "1000000000");
}

#[tokio::test]
async fn test_get_proposal_voting_summary() {
    let (mock_server, client) = setup_test_client().await;

    let proposal_id =
        ProposalId::new("gov_action1abcdef1234567890abcdef1234567890abcdef1234567890abcdef");

    let mock_response = json!([{
        "proposal_type": "parameter_change",
        "epoch_no": 321,
        "drep_yes_votes_cast": 75,
        "drep_active_yes_vote_power": 15000000000_i64,
        "drep_yes_vote_power": 15000000000_i64,
        "drep_yes_pct": 75.0,
        "drep_no_votes_cast": 25,
        "drep_active_no_vote_power": 5000000000_i64,
        "drep_no_vote_power": 5000000000_i64,
        "drep_no_pct": 25.0,
        "drep_abstain_votes_cast": 0,
        "drep_active_abstain_vote_power": 0,
        "drep_always_no_confidence_vote_power": 0,
        "drep_always_abstain_vote_power": 0,
        "pool_yes_votes_cast": 80,
        "pool_active_yes_vote_power": 16000000000_i64,
        "pool_yes_vote_power": 16000000000_i64,
        "pool_yes_pct": 80.0,
        "pool_no_votes_cast": 20,
        "pool_active_no_vote_power": 40000000000_i64,
        "pool_no_vote_power": 40000000000_i64,
        "pool_no_pct": 20.0,
        "pool_abstain_votes_cast": 0,
        "pool_active_abstain_vote_power": 0,
        "pool_passive_always_abstain_votes_assigned": 0,
        "pool_passive_always_abstain_vote_power": 0,
        "pool_passive_always_no_confidence_votes_assigned": 0,
        "pool_passive_always_no_confidence_vote_power": 0,
        "committee_yes_votes_cast": 4,
        "committee_yes_pct": 80.0,
        "committee_no_votes_cast": 1,
        "committee_no_pct": 20.0,
        "committee_abstain_votes_cast": 0
    }]);

    Mock::given(method("GET"))
        .and(path("/proposal_voting_summary"))
        .and(query_param("_proposal_id", proposal_id.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client
        .get_proposal_voting_summary(&proposal_id)
        .await
        .unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].proposal_type, ProposalType::ParameterChange);
    assert_eq!(response[0].epoch_no, 321);
    assert_eq!(response[0].drep_yes_votes_cast, 75);
    assert_eq!(response[0].drep_yes_pct, 75.0);
    assert_eq!(response[0].pool_yes_votes_cast, 80);
    assert_eq!(response[0].pool_yes_pct, 80.0);
    assert_eq!(response[0].committee_yes_votes_cast, 4);
    assert_eq!(response[0].committee_yes_pct, 80.0);
}

#[tokio::test]
async fn test_get_proposal_votes() {
    let (mock_server, client) = setup_test_client().await;

    let proposal_id =
        ProposalId::new("gov_action1abcdef1234567890abcdef1234567890abcdef1234567890abcdef");

    let mock_response = json!([{
        "block_time": 1630106091,
        "voter_role": "d_rep",
        "voter_id": "drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g",
        "voter_hex": "e1faa57619c35f423a461f03c5507826c62b9c121446e95b91fb1b537f",
        "voter_has_script": false,
        "vote": "yes",
        "meta_url": "https://example.com/vote-metadata.json",
        "meta_hash": "e394c39f06741ace92445d61d0853d8358fd49d1fd08a0b26599bda520"
    }]);

    Mock::given(method("GET"))
        .and(path("/proposal_votes"))
        .and(query_param("_proposal_id", proposal_id.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
        .mount(&mock_server)
        .await;

    let response = client.get_proposal_votes(&proposal_id).await.unwrap();
    assert_eq!(response.len(), 1);
    assert_eq!(response[0].voter_role, VoterRole::DRep);
    assert_eq!(
        response[0].voter_id,
        "drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g"
    );
    assert_eq!(response[0].vote, Vote::Yes);
    assert_eq!(
        response[0].meta_url.as_ref().unwrap(),
        "https://example.com/vote-metadata.json"
    );
    assert!(!response[0].voter_has_script);
}

// Error handling tests
#[tokio::test]
async fn test_invalid_drep_id() {
    let (mock_server, client) = setup_test_client().await;

    let drep_id = DrepId::new("invalid_drep_id");

    Mock::given(method("GET"))
        .and(path("/drep_votes"))
        .and(query_param("_drep_id", drep_id.value()))
        .respond_with(ResponseTemplate::new(400).set_body_string("Invalid DRep ID format"))
        .mount(&mock_server)
        .await;

    let error = client.get_drep_votes(&drep_id).await.unwrap_err();
    match error {
        koios_sdk::error::Error::Api { status, message } => {
            assert_eq!(status, 400);
            assert_eq!(message, "Invalid DRep ID format");
        }
        _ => panic!("Expected API error"),
    }
}

#[tokio::test]
async fn test_drep_not_found() {
    let (mock_server, client) = setup_test_client().await;

    let drep_id = DrepId::new("drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g");

    Mock::given(method("GET"))
        .and(path("/drep_votes"))
        .and(query_param("_drep_id", drep_id.value()))
        .respond_with(ResponseTemplate::new(404).set_body_string("DRep not found"))
        .mount(&mock_server)
        .await;

    let error = client.get_drep_votes(&drep_id).await.unwrap_err();
    match error {
        koios_sdk::error::Error::Api { status, message } => {
            assert_eq!(status, 404);
            assert_eq!(message, "DRep not found");
        }
        _ => panic!("Expected API error"),
    }
}

#[tokio::test]
async fn test_invalid_proposal_id() {
    let (mock_server, client) = setup_test_client().await;

    let proposal_id = ProposalId::new("invalid_proposal_id");

    Mock::given(method("GET"))
        .and(path("/proposal_votes"))
        .and(query_param("_proposal_id", proposal_id.value()))
        .respond_with(ResponseTemplate::new(400).set_body_string("Invalid proposal ID format"))
        .mount(&mock_server)
        .await;

    let error = client.get_proposal_votes(&proposal_id).await.unwrap_err();
    match error {
        koios_sdk::error::Error::Api { status, message } => {
            assert_eq!(status, 400);
            assert_eq!(message, "Invalid proposal ID format");
        }
        _ => panic!("Expected API error"),
    }
}

// Integration tests
#[tokio::test]
async fn test_drep_info_and_votes_integration() {
    let (mock_server, client) = setup_test_client().await;

    let drep_id = DrepId::new("drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g");
    let drep_ids = vec![drep_id.value().to_string()];

    // Mock drep info response
    let info_response = json!([{
        "drep_id": drep_id.value(),
        "hex": "e1faa57619c35f423a461f03c5507826c62b9c121446e95b91fb1b537f",
        "has_script": false,
        "registered": true,
        "deposit": "2000000",
        "active": true,
        "expires_epoch_no": null,
        "amount": "1000000000",
        "meta_url": "https://example.com/metadata.json",
        "meta_hash": "e394c39f06741ace92445d61d0853d8358fd49d1fd08a0b26599bda520"
    }]);

    Mock::given(method("POST"))
        .and(path("/drep_info"))
        .and(body_json(json!({
            "_drep_ids": drep_ids
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&info_response))
        .mount(&mock_server)
        .await;

    // Mock drep votes response
    let votes_response = json!([{
        "proposal_id": "gov_action1abcdef1234567890abcdef1234567890abcdef1234567890abcdef",
        "proposal_tx_hash": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
        "proposal_index": 0,
        "vote_tx_hash": "7ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6542",
        "block_time": 1630106091,
        "vote": "yes",
        "meta_url": "https://example.com/vote-metadata.json",
        "meta_hash": "e394c39f06741ace92445d61d0853d8358fd49d1fd08a0b26599bda520"
    }]);

    Mock::given(method("GET"))
        .and(path("/drep_votes"))
        .and(query_param("_drep_id", drep_id.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&votes_response))
        .mount(&mock_server)
        .await;

    // Execute both requests concurrently
    let (info, votes) = tokio::join!(
        client.get_drep_info(&drep_ids),
        client.get_drep_votes(&drep_id)
    );

    let info = info.unwrap();
    let votes = votes.unwrap();

    // Verify info response
    assert_eq!(info.len(), 1);
    assert_eq!(info[0].drep_id, drep_id.value());
    assert!(info[0].active);
    assert_eq!(info[0].amount, "1000000000");

    // Verify votes response
    assert_eq!(votes.len(), 1);
    assert_eq!(votes[0].vote, Vote::Yes);
    assert_eq!(votes[0].proposal_index, 0);
}

#[tokio::test]
async fn test_comprehensive_proposal_workflow() {
    let (mock_server, client) = setup_test_client().await;

    let proposal_id =
        ProposalId::new("gov_action1abcdef1234567890abcdef1234567890abcdef1234567890abcdef");

    // Mock proposal list response
    let list_response = json!([{
        "block_time": 1630106091,
        "proposal_id": proposal_id.value(),
        "proposal_tx_hash": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
        "proposal_index": 0,
        "proposal_type": "parameter_change",  // Fixed case
        "proposal_description": {
            "title": "Test Proposal",
            "description": "This is a test proposal"
        },
        "deposit": "1000000000",
        "return_address": "addr1qxqs59lphg8g6qndelq8xwqn60ag3aeyfcp33c2kdp46a09re5df3pzwwmyq946axfcejy5n4x0y99wqpgtp2gd0k09qsgy6pz",
        "proposed_epoch": 321,
        "meta_url": "https://example.com/proposal-metadata.json",
        "meta_hash": "e394c39f06741ace92445d61d0853d8358fd49d1fd08a0b26599bda520",
        "param_proposal": {
            "protocolVersion": {
                "major": 7,
                "minor": 0
            }
        }
    }]);

    Mock::given(method("GET"))
        .and(path("/proposal_list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&list_response))
        .mount(&mock_server)
        .await;

    // Mock voting summary response
    let summary_response = json!([{
        "proposal_type": "parameter_change",
        "epoch_no": 321,
        "drep_yes_votes_cast": 75,
        "drep_active_yes_vote_power": 15000000000_i64,
        "drep_yes_vote_power": 15000000000_i64,
        "drep_yes_pct": 75.0,
        "drep_no_votes_cast": 25,
        "drep_active_no_vote_power": 5000000000_i64,
        "drep_no_vote_power": 5000000000_i64,
        "drep_no_pct": 25.0,
        "drep_abstain_votes_cast": 0,
        "drep_active_abstain_vote_power": 0,
        "drep_always_no_confidence_vote_power": 0,
        "drep_always_abstain_vote_power": 0,
        "pool_yes_votes_cast": 80,
        "pool_active_yes_vote_power": 16000000000_i64,
        "pool_yes_vote_power": 16000000000_i64,
        "pool_yes_pct": 80.0,
        "pool_no_votes_cast": 20,
        "pool_active_no_vote_power": 4000000000_i64,
        "pool_no_vote_power": 4000000000_i64,
        "pool_no_pct": 20.0,
        "pool_abstain_votes_cast": 0,
        "pool_active_abstain_vote_power": 0,
        "pool_passive_always_abstain_votes_assigned": 0,
        "pool_passive_always_abstain_vote_power": 0,
        "pool_passive_always_no_confidence_votes_assigned": 0,
        "pool_passive_always_no_confidence_vote_power": 0,
        "committee_yes_votes_cast": 4,
        "committee_yes_pct": 80.0,
        "committee_no_votes_cast": 1,
        "committee_no_pct": 20.0,
        "committee_abstain_votes_cast": 0
    }]);

    Mock::given(method("GET"))
        .and(path("/proposal_voting_summary"))
        .and(query_param("_proposal_id", proposal_id.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&summary_response))
        .mount(&mock_server)
        .await;

    // Mock proposal votes response
    let votes_response = json!([{
        "block_time": 1630106091,
        "voter_role": "d_rep",  // Already correct case
        "voter_id": "drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g",
        "voter_hex": "e1faa57619c35f423a461f03c5507826c62b9c121446e95b91fb1b537f",
        "voter_has_script": false,
        "vote": "yes"  // Fixed case
    }]);

    Mock::given(method("GET"))
        .and(path("/proposal_votes"))
        .and(query_param("_proposal_id", proposal_id.value()))
        .respond_with(ResponseTemplate::new(200).set_body_json(&votes_response))
        .mount(&mock_server)
        .await;

    // Execute all requests concurrently
    let (list, summary, votes) = tokio::join!(
        client.get_proposal_list(),
        client.get_proposal_voting_summary(&proposal_id),
        client.get_proposal_votes(&proposal_id)
    );

    let list = list.unwrap();
    let summary = summary.unwrap();
    let votes = votes.unwrap();

    // Verify proposal list
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].proposal_id, proposal_id.value());
    assert_eq!(list[0].proposal_type, ProposalType::ParameterChange);
    assert_eq!(list[0].proposed_epoch, 321);

    // Verify voting summary
    assert_eq!(summary.len(), 1);
    assert_eq!(summary[0].proposal_type, ProposalType::ParameterChange);
    assert_eq!(summary[0].drep_yes_pct, 75.0);
    assert_eq!(summary[0].pool_yes_pct, 80.0);
    assert_eq!(summary[0].committee_yes_pct, 80.0);

    // Verify votes
    assert_eq!(votes.len(), 1);
    assert_eq!(votes[0].vote, Vote::Yes);
    assert_eq!(votes[0].voter_role, VoterRole::DRep);
}
