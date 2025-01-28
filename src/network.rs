use std::fmt;

/// Available Cardano networks for the Koios API
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Network {
    /// Mainnet - production network
    Mainnet,
    /// Preprod - pre-production test network
    Preprod,
    /// Preview - preview test network
    Preview,
    /// Guild - community test network
    Guild,
}

impl Network {
    /// Get the base URL for the network
    pub fn base_url(&self) -> &'static str {
        match self {
            Network::Mainnet => "https://api.koios.rest/api/v1",
            Network::Preprod => "https://preprod.koios.rest/api/v1",
            Network::Preview => "https://preview.koios.rest/api/v1",
            Network::Guild => "https://guild.koios.rest/api/v1",
        }
    }
}

impl Default for Network {
    fn default() -> Self {
        Network::Mainnet
    }
}

impl fmt::Display for Network {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Network::Mainnet => write!(f, "mainnet"),
            Network::Preprod => write!(f, "preprod"),
            Network::Preview => write!(f, "preview"),
            Network::Guild => write!(f, "guild"),
        }
    }
}

impl std::str::FromStr for Network {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "mainnet" => Ok(Network::Mainnet),
            "preprod" => Ok(Network::Preprod),
            "preview" => Ok(Network::Preview),
            "guild" => Ok(Network::Guild),
            _ => Err(format!("Unknown network: {}", s)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_network_default() {
        assert_eq!(Network::default(), Network::Mainnet);
    }

    #[test]
    fn test_network_base_urls() {
        assert_eq!(Network::Mainnet.base_url(), "https://api.koios.rest/api/v1");
        assert_eq!(
            Network::Preprod.base_url(),
            "https://preprod.koios.rest/api/v1"
        );
        assert_eq!(
            Network::Preview.base_url(),
            "https://preview.koios.rest/api/v1"
        );
        assert_eq!(Network::Guild.base_url(), "https://guild.koios.rest/api/v1");
    }

    #[test]
    fn test_network_display() {
        assert_eq!(Network::Mainnet.to_string(), "mainnet");
        assert_eq!(Network::Preprod.to_string(), "preprod");
        assert_eq!(Network::Preview.to_string(), "preview");
        assert_eq!(Network::Guild.to_string(), "guild");
    }

    #[test]
    fn test_network_from_str() {
        assert_eq!(Network::from_str("mainnet").unwrap(), Network::Mainnet);
        assert_eq!(Network::from_str("PREPROD").unwrap(), Network::Preprod);
        assert_eq!(Network::from_str("Preview").unwrap(), Network::Preview);
        assert_eq!(Network::from_str("guild").unwrap(), Network::Guild);
        assert!(Network::from_str("invalid").is_err());
    }
}
