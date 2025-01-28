use crate::{
    error::Result,
    models::{
        governance::{DrepEpochSummary, DrepHistory, DrepInfo, DrepMetadata, DrepUpdate, DrepVote},
        requests::DrepIdBulkRequest,
        CommitteeInfo, CommitteeVotes, ProposalList, ProposalVote, ProposalVotingSummary,
        VoterProposalList,
    },
    types::{CcHotId, DrepId, EpochNo, ProposalId, VoterId},
    Client,
};
use urlencoding::encode;

impl Client {
    /// Get summary of voting power and DRep count for each epoch
    ///
    /// # Arguments
    ///
    /// * `epoch_no` - Optional epoch number to query
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    /// use koios_sdk::types::EpochNo;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let summary = client.get_drep_epoch_summary(Some(EpochNo::new("320"))).await?;
    ///     println!("DRep epoch summary: {:?}", summary);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_drep_epoch_summary(
        &self,
        epoch_no: Option<EpochNo>,
    ) -> Result<Vec<DrepEpochSummary>> {
        let endpoint = if let Some(epoch) = epoch_no {
            format!("/drep_epoch_summary?_epoch_no={}", encode(&epoch.value()))
        } else {
            "/drep_epoch_summary".to_string()
        };
        self.get(&endpoint).await
    }

    /// Get list of all active delegated representatives (DReps)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let dreps = client.get_drep_list().await?;
    ///     println!("DRep list: {:?}", dreps);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_drep_list(&self) -> Result<Vec<DrepInfo>> {
        self.get("/drep_list").await
    }

    /// Get detailed information about requested delegated representatives (DReps)
    ///
    /// # Arguments
    ///
    /// * `drep_ids` - List of DRep IDs to query
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let drep_ids = vec![
    ///         "drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g".to_string()
    ///     ];
    ///     let info = client.get_drep_info(&drep_ids).await?;
    ///     println!("DRep info: {:?}", info);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_drep_info(&self, drep_ids: &[String]) -> Result<Vec<DrepInfo>> {
        let request = DrepIdBulkRequest::new(drep_ids.to_vec());
        self.post("/drep_info", &request).await
    }

    /// Get metadata for requested delegated representatives (DReps)
    ///
    /// # Arguments
    ///
    /// * `drep_ids` - List of DRep IDs to query
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let drep_ids = vec![
    ///         "drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g".to_string()
    ///     ];
    ///     let metadata = client.get_drep_metadata(&drep_ids).await?;
    ///     println!("DRep metadata: {:?}", metadata);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_drep_metadata(&self, drep_ids: &[String]) -> Result<Vec<DrepMetadata>> {
        let request = DrepIdBulkRequest::new(drep_ids.to_vec());
        self.post("/drep_metadata", &request).await
    }

    /// Get list of updates for requested (or all) delegated representatives (DReps)
    ///
    /// # Arguments
    ///
    /// * `drep_id` - Optional DRep ID to filter by
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    /// use koios_sdk::types::DrepId;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let updates = client.get_drep_updates(
    ///         Some(DrepId::new("drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g"))
    ///     ).await?;
    ///     println!("DRep updates: {:?}", updates);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_drep_updates(&self, drep_id: Option<DrepId>) -> Result<Vec<DrepUpdate>> {
        let endpoint = if let Some(id) = drep_id {
            format!("/drep_updates?_drep_id={}", encode(&id.value()))
        } else {
            "/drep_updates".to_string()
        };
        self.get(&endpoint).await
    }
    /// Get history of DReps voting power against each (or requested) epoch
    ///
    /// # Arguments
    ///
    /// * `epoch_no` - Optional epoch number to query
    /// * `drep_id` - Optional DRep ID to filter by
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    /// use koios_sdk::types::{EpochNo, DrepId};
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let history = client.get_drep_history(
    ///         Some(EpochNo::new("320")),
    ///         Some(DrepId::new("drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g"))
    ///     ).await?;
    ///     println!("DRep history: {:?}", history);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_drep_history(
        &self,
        epoch_no: Option<EpochNo>,
        drep_id: Option<DrepId>,
    ) -> Result<Vec<DrepHistory>> {
        let mut params = Vec::new();

        if let Some(epoch) = epoch_no {
            params.push(format!("_epoch_no={}", encode(&epoch.value())));
        }

        if let Some(id) = drep_id {
            params.push(format!("_drep_id={}", encode(&id.value())));
        }

        let endpoint = if params.is_empty() {
            "/drep_history".to_string()
        } else {
            format!("/drep_history?{}", params.join("&"))
        };

        self.get(&endpoint).await
    }

    /// Get list of all votes casted by requested delegated representative (DRep)
    ///
    /// # Arguments
    ///
    /// * `drep_id` - DRep ID to query
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    /// use koios_sdk::types::DrepId;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let votes = client.get_drep_votes(
    ///         &DrepId::new("drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g")
    ///     ).await?;
    ///     println!("DRep votes: {:?}", votes);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_drep_votes(&self, drep_id: &DrepId) -> Result<Vec<DrepVote>> {
        self.get(&format!(
            "/drep_votes?_drep_id={}",
            encode(&drep_id.value())
        ))
        .await
    }

    /// Get information about active committee and its members
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let info = client.get_committee_info().await?;
    ///     println!("Committee info: {:?}", info);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_committee_info(&self) -> Result<Vec<CommitteeInfo>> {
        self.get("/committee_info").await
    }

    /// Get list of all votes cast by given committee member or collective
    ///
    /// # Arguments
    ///
    /// * `cc_hot_id` - Committee member hot key ID
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    /// use koios_sdk::types::CcHotId;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let votes = client.get_committee_votes(
    ///         &CcHotId::new("cc_hot1abcdef1234567890abcdef1234567890abcdef1234567890abcdef123456")
    ///     ).await?;
    ///     println!("Committee votes: {:?}", votes);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_committee_votes(&self, cc_hot_id: &CcHotId) -> Result<Vec<CommitteeVotes>> {
        self.get(&format!(
            "/committee_votes?_cc_hot_id={}",
            encode(&cc_hot_id.value())
        ))
        .await
    }

    /// Get list of all governance proposals
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let proposals = client.get_proposal_list().await?;
    ///     println!("Proposal list: {:?}", proposals);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_proposal_list(&self) -> Result<Vec<ProposalList>> {
        self.get("/proposal_list").await
    }

    /// Get list of all governance proposals for specified DRep, SPO or Committee credential
    ///
    /// # Arguments
    ///
    /// * `voter_id` - Voter ID (DRep, SPO, or Committee credential)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    /// use koios_sdk::types::VoterId;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let proposals = client.get_voter_proposal_list(
    ///         &VoterId::new("drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g")
    ///     ).await?;
    ///     println!("Voter proposal list: {:?}", proposals);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_voter_proposal_list(
        &self,
        voter_id: &VoterId,
    ) -> Result<Vec<VoterProposalList>> {
        self.get(&format!(
            "/voter_proposal_list?_voter_id={}",
            encode(&voter_id.value())
        ))
        .await
    }

    /// Get summary of votes for given proposal
    ///
    /// # Arguments
    ///
    /// * `proposal_id` - Proposal ID to query
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    /// use koios_sdk::types::ProposalId;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let summary = client.get_proposal_voting_summary(
    ///         &ProposalId::new("gov_action1abcdef1234567890abcdef1234567890abcdef1234567890abcdef")
    ///     ).await?;
    ///     println!("Proposal voting summary: {:?}", summary);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_proposal_voting_summary(
        &self,
        proposal_id: &ProposalId,
    ) -> Result<Vec<ProposalVotingSummary>> {
        self.get(&format!(
            "/proposal_voting_summary?_proposal_id={}",
            encode(&proposal_id.value())
        ))
        .await
    }

    /// Get list of all votes cast on specified governance action
    ///
    /// # Arguments
    ///
    /// * `proposal_id` - Proposal ID to query
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    /// use koios_sdk::types::ProposalId;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let votes = client.get_proposal_votes(
    ///         &ProposalId::new("gov_action1abcdef1234567890abcdef1234567890abcdef1234567890abcdef")
    ///     ).await?;
    ///     println!("Proposal votes: {:?}", votes);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_proposal_votes(&self, proposal_id: &ProposalId) -> Result<Vec<ProposalVote>> {
        self.get(&format!(
            "/proposal_votes?_proposal_id={}",
            encode(&proposal_id.value())
        ))
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn test_get_drep_list() {
        let mock_server = MockServer::start().await;
        let client = Client::builder()
            .base_url(mock_server.uri())
            .build()
            .unwrap();

        let mock_response = json!([{
            "drep_id": "drep1arlq6qcjf8qd7kn03k8lqg6gxv7zw9r8684fa03akqfx7qarhgjqka6e5g",
            "hex": "e1faa57619c35f423a461f03c5507826c62b9c121446e95b91fb1b537f",
            "has_script": false,
            "registered": true,
            "deposit": "2000000",
            "active": true,
            "expires_epoch_no": null,
            "amount": "1000000000",
            "meta_url": null,
            "meta_hash": null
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
    }

    #[tokio::test]
    async fn test_get_proposal_list() {
        let mock_server = MockServer::start().await;
        let client = Client::builder()
            .base_url(mock_server.uri())
            .build()
            .unwrap();

        let mock_response = json!([{
            "block_time": 1630106091,
            "proposal_id": "gov_action1abcdef1234567890abcdef1234567890abcdef1234567890abcdef",
            "proposal_tx_hash": "6ed09ba58a56c6e946668038ba4d3cef8eb97a20cbf76c5970e1402e8a8d6541",
            "proposal_index": 0,
            "proposal_type": "parameter_change",
            "proposal_description": "Change protocol parameter X",
            "deposit": "1000000000",
            "return_address": "addr1qxqs59lphg8g6qndelq8xwqn60ag3aeyfcp33c2kdp46a09re5df3pzwwmyq946axfcejy5n4x0y99wqpgtp2gd0k09qsgy6pz",
            "proposed_epoch": 321
        }]);

        Mock::given(method("GET"))
            .and(path("/proposal_list"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&mock_server)
            .await;

        let response = client.get_proposal_list().await.unwrap();
        assert_eq!(response.len(), 1);
        assert_eq!(response[0].proposal_index, 0);
        // assert_eq!(response[0].proposal_type, ProposalType::ParameterChange);
    }

    // Add more tests for other endpoints...
}
