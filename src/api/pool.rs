use crate::{
    error::Result,
    models::{
        pool::{PoolDelegator, PoolDelegatorsHistory, PoolInfo, PoolList, PoolSnapshot},
        requests::PoolIdsRequest,
        PoolHistoryInfo, PoolIdsOptionalRequest, PoolMetadataInfo, PoolRegistration, PoolRelay,
        PoolUpdate, PoolVotes,
    },
    types::{EpochNo, PoolBech32},
    Client,
};
use urlencoding::encode;

impl Client {
    /// Get list of brief info for all pools
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let pools = client.get_pool_list().await?;
    ///     println!("Pool list: {:?}", pools);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_pool_list(&self) -> Result<Vec<PoolList>> {
        self.get("/pool_list").await
    }

    /// Get current pool statuses and details for a specified list of pool ids
    ///
    /// # Arguments
    ///
    /// * `pool_ids` - List of pool IDs to query
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let pool_ids = vec![
    ///         "pool1pu5jlj4q9w9jlxeu370a3c9myx47md5j5m2str0naunn2q3lkdy".to_string()
    ///     ];
    ///     let info = client.get_pool_info(&pool_ids).await?;
    ///     println!("Pool info: {:?}", info);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_pool_info(&self, pool_ids: &[String]) -> Result<Vec<PoolInfo>> {
        let request = PoolIdsRequest::new(pool_ids.to_vec());
        self.post("/pool_info", &request).await
    }

    /// Get Mark, Set and Go stake snapshots for the selected pool
    ///
    /// # Arguments
    ///
    /// * `pool_bech32` - Pool ID in bech32 format
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    /// use koios_sdk::types::PoolBech32;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let pool_id = PoolBech32::new(
    ///         "pool1pu5jlj4q9w9jlxeu370a3c9myx47md5j5m2str0naunn2q3lkdy"
    ///     );
    ///     let snapshot = client.get_pool_stake_snapshot(&pool_id).await?;
    ///     println!("Pool stake snapshot: {:?}", snapshot);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_pool_stake_snapshot(
        &self,
        pool_bech32: &PoolBech32,
    ) -> Result<Vec<PoolSnapshot>> {
        self.get(&format!(
            "/pool_stake_snapshot?_pool_bech32={}",
            encode(&pool_bech32.value())
        ))
        .await
    }

    /// Get information about live delegators for a given pool
    ///
    /// # Arguments
    ///
    /// * `pool_bech32` - Pool ID in bech32 format
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    /// use koios_sdk::types::PoolBech32;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let pool_id = PoolBech32::new(
    ///         "pool1pu5jlj4q9w9jlxeu370a3c9myx47md5j5m2str0naunn2q3lkdy"
    ///     );
    ///     let delegators = client.get_pool_delegators(&pool_id).await?;
    ///     println!("Pool delegators: {:?}", delegators);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_pool_delegators(
        &self,
        pool_bech32: &PoolBech32,
    ) -> Result<Vec<PoolDelegator>> {
        self.get(&format!(
            "/pool_delegators?_pool_bech32={}",
            encode(&pool_bech32.value())
        ))
        .await
    }

    /// Get information about active delegators (incl. history) for a given pool and epoch number
    ///
    /// # Arguments
    ///
    /// * `pool_bech32` - Pool ID in bech32 format
    /// * `epoch_no` - Optional epoch number to query
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    /// use koios_sdk::types::{PoolBech32, EpochNo};
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let pool_id = PoolBech32::new(
    ///         "pool1pu5jlj4q9w9jlxeu370a3c9myx47md5j5m2str0naunn2q3lkdy"
    ///     );
    ///     let history = client.get_pool_delegators_history(
    ///         &pool_id,
    ///         Some(EpochNo::new("320"))
    ///     ).await?;
    ///     println!("Pool delegators history: {:?}", history);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_pool_delegators_history(
        &self,
        pool_bech32: &PoolBech32,
        epoch_no: Option<EpochNo>,
    ) -> Result<Vec<PoolDelegatorsHistory>> {
        let mut endpoint = format!(
            "/pool_delegators_history?_pool_bech32={}",
            encode(&pool_bech32.value())
        );

        if let Some(epoch) = epoch_no {
            endpoint.push_str(&format!("&_epoch_no={}", encode(&epoch.value())));
        }

        self.get(&endpoint).await
    }

    /// Get pool stake, block and reward history for a specific epoch or all epochs
    ///
    /// # Arguments
    ///
    /// * `pool_bech32` - Pool ID in bech32 format
    /// * `epoch_no` - Optional epoch number to query
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    /// use koios_sdk::types::{PoolBech32, EpochNo};
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let pool_id = PoolBech32::new(
    ///         "pool1pu5jlj4q9w9jlxeu370a3c9myx47md5j5m2str0naunn2q3lkdy"
    ///     );
    ///     let history = client.get_pool_history(
    ///         &pool_id,
    ///         Some(EpochNo::new("320"))
    ///     ).await?;
    ///     println!("Pool history: {:?}", history);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_pool_history(
        &self,
        pool_bech32: &PoolBech32,
        epoch_no: Option<EpochNo>,
    ) -> Result<Vec<PoolHistoryInfo>> {
        let mut endpoint = format!(
            "/pool_history?_pool_bech32={}",
            encode(&pool_bech32.value())
        );

        if let Some(epoch) = epoch_no {
            endpoint.push_str(&format!("&_epoch_no={}", encode(&epoch.value())));
        }

        self.get(&endpoint).await
    }

    /// Get update history for all pools or a specific pool
    ///
    /// # Arguments
    ///
    /// * `pool_bech32` - Optional pool ID in bech32 format to filter by
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    /// use koios_sdk::types::PoolBech32;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let pool_id = PoolBech32::new(
    ///         "pool1pu5jlj4q9w9jlxeu370a3c9myx47md5j5m2str0naunn2q3lkdy"
    ///     );
    ///     let updates = client.get_pool_updates(Some(&pool_id)).await?;
    ///     println!("Pool updates: {:?}", updates);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_pool_updates(
        &self,
        pool_bech32: Option<&PoolBech32>,
    ) -> Result<Vec<PoolUpdate>> {
        let endpoint = if let Some(pool_id) = pool_bech32 {
            format!("/pool_updates?_pool_bech32={}", encode(&pool_id.value()))
        } else {
            "/pool_updates".to_string()
        };
        self.get(&endpoint).await
    }

    /// Get all pool registrations initiated in the requested epoch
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
    ///     let registrations = client.get_pool_registrations(
    ///         Some(EpochNo::new("320"))
    ///     ).await?;
    ///     println!("Pool registrations: {:?}", registrations);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_pool_registrations(
        &self,
        epoch_no: Option<EpochNo>,
    ) -> Result<Vec<PoolRegistration>> {
        let endpoint = if let Some(epoch) = epoch_no {
            format!("/pool_registrations?_epoch_no={}", encode(&epoch.value()))
        } else {
            "/pool_registrations".to_string()
        };
        self.get(&endpoint).await
    }
    /// Get all pool retirements initiated in the requested epoch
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
    ///     let retirements = client.get_pool_retirements(
    ///         Some(EpochNo::new("320"))
    ///     ).await?;
    ///     println!("Pool retirements: {:?}", retirements);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_pool_retirements(
        &self,
        epoch_no: Option<EpochNo>,
    ) -> Result<Vec<PoolRegistration>> {
        let endpoint = if let Some(epoch) = epoch_no {
            format!("/pool_retirements?_epoch_no={}", encode(&epoch.value()))
        } else {
            "/pool_retirements".to_string()
        };
        self.get(&endpoint).await
    }

    /// Get a list of registered relays for all pools
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let relays = client.get_pool_relays().await?;
    ///     println!("Pool relays: {:?}", relays);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_pool_relays(&self) -> Result<Vec<PoolRelay>> {
        self.get("/pool_relays").await
    }

    /// Get list of all votes cast by a pool
    ///
    /// # Arguments
    ///
    /// * `pool_bech32` - Pool ID in bech32 format
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    /// use koios_sdk::types::PoolBech32;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let pool_id = PoolBech32::new(
    ///         "pool1pu5jlj4q9w9jlxeu370a3c9myx47md5j5m2str0naunn2q3lkdy"
    ///     );
    ///     let votes = client.get_pool_votes(&pool_id).await?;
    ///     println!("Pool votes: {:?}", votes);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_pool_votes(&self, pool_bech32: &PoolBech32) -> Result<Vec<PoolVotes>> {
        self.get(&format!(
            "/pool_votes?_pool_bech32={}",
            encode(&pool_bech32.value())
        ))
        .await
    }

    /// Get metadata (on & off-chain) for all pools or specific pools
    ///
    /// # Arguments
    ///
    /// * `pool_ids` - Optional list of pool IDs to query
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use koios_sdk::Client;
    ///
    /// #[tokio::main]
    /// async fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new()?;
    ///     let pool_ids = Some(vec![
    ///         "pool1pu5jlj4q9w9jlxeu370a3c9myx47md5j5m2str0naunn2q3lkdy".to_string()
    ///     ]);
    ///     let metadata = client.get_pool_metadata(pool_ids.as_deref()).await?;
    ///     println!("Pool metadata: {:?}", metadata);
    ///     Ok(())
    /// }
    /// ```
    pub async fn get_pool_metadata(
        &self,
        pool_ids: Option<&[String]>,
    ) -> Result<Vec<PoolMetadataInfo>> {
        let request = PoolIdsOptionalRequest::new(pool_ids.map(|ids| ids.to_vec()));
        self.post("/pool_metadata", &request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn test_get_pool_list() {
        let mock_server = MockServer::start().await;
        let client = Client::builder()
            .base_url(mock_server.uri())
            .build()
            .unwrap();

        let mock_response = json!([{
            "pool_id_bech32": "pool1pu5jlj4q9w9jlxeu370a3c9myx47md5j5m2str0naunn2q3lkdy",
            "pool_id_hex": "0f292fcaa02b8b2f9b3c8f9fd8e0bb21abedb692a6d5058df3ef2735",
            "active_epoch_no": 321,
            "margin": 0.015,
            "fixed_cost": "340000000",
            "pledge": "10000000000",
            "reward_addr": "stake1uxkptsa4lkr55jleztw43t37vgdn88l6ghclfwuxld2eykq7dls9w",
            "owners": ["stake1u98nnlkvkk23vtvf9273uq7cph5ww6u2yq2389psuqet90sv4xv9v"],
            "relays": [],
            "ticker": "TEST",
            "meta_url": "https://example.com/metadata.json",
            "meta_hash": "e394c39f06741ace92445d61d0853d8358fd49d1fd08a0b26599bda520",
            "pool_status": "registered",
            "retiring_epoch": null
        }]);

        Mock::given(method("GET"))
            .and(path("/pool_list"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&mock_server)
            .await;

        let response = client.get_pool_list().await.unwrap();
        assert_eq!(response.len(), 1);
        assert_eq!(
            response[0].pool_id_bech32,
            "pool1pu5jlj4q9w9jlxeu370a3c9myx47md5j5m2str0naunn2q3lkdy"
        );
    }

    #[tokio::test]
    async fn test_get_pool_history() {
        let mock_server = MockServer::start().await;
        let client = Client::builder()
            .base_url(mock_server.uri())
            .build()
            .unwrap();

        let pool_id = "pool1pu5jlj4q9w9jlxeu370a3c9myx47md5j5m2str0naunn2q3lkdy";
        let mock_response = json!([{
            "epoch_no": 321,
            "active_stake": "1000000000000",
            "active_stake_pct": 0.5,
            "saturation_pct": 0.75,
            "block_cnt": 100,
            "delegator_cnt": 1000,
            "margin": 0.015,
            "fixed_cost": "340000000",
            "pool_fees": "1500000000",
            "deleg_rewards": "10000000000",
            "epoch_ros": 0.05
        }]);

        Mock::given(method("GET"))
            .and(path("/pool_history"))
            .and(query_param("_pool_bech32", pool_id))
            .respond_with(ResponseTemplate::new(200).set_body_json(&mock_response))
            .mount(&mock_server)
            .await;

        let response = client
            .get_pool_history(&PoolBech32::new(pool_id), None)
            .await
            .unwrap();
        assert_eq!(response.len(), 1);
        assert_eq!(response[0].epoch_no, 321);
    }

    // Add more tests for other endpoints...
}
