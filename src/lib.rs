pub mod api;
pub mod client;
pub mod config;
pub mod error;
pub mod models;

pub use api::BackpackApi;
pub use client::BackpackClient;
pub use error::{BackpackError, Result};
pub use models::*;

/// Re-export commonly used types
pub mod prelude {
    pub use crate::{models::*, BackpackApi, BackpackClient, BackpackError, Result};
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::BackpackConfig;
    use chrono::{DateTime, Utc};

    #[test]
    fn test_config_default() {
        let config = BackpackConfig::new();
        assert_eq!(config.base_url, "https://api.backpack.exchange");
        assert_eq!(config.timeout, 30);
        assert_eq!(config.max_retries, 3);
        assert!(!config.has_auth());
    }

    #[test]
    fn test_config_with_auth() {
        let config = BackpackConfig::new()
            .with_api_key("test_key")
            .with_api_secret("test_secret");

        assert!(config.has_auth());
        assert_eq!(config.api_key, Some("test_key".to_string()));
        assert_eq!(config.api_secret, Some("test_secret".to_string()));
    }

    #[test]
    fn test_config_builder() {
        let config = BackpackConfig::new()
            .with_base_url("https://test.api.com")
            .with_timeout(60)
            .with_max_retries(5);

        assert_eq!(config.base_url, "https://test.api.com");
        assert_eq!(config.timeout, 60);
        assert_eq!(config.max_retries, 5);
    }

    #[test]
    fn test_error_creation() {
        let api_error = BackpackError::api_error("Test error", Some(400));
        match api_error {
            BackpackError::ApiError {
                message,
                status_code,
            } => {
                assert_eq!(message, "Test error");
                assert_eq!(status_code, Some(400));
            }
            _ => panic!("Expected ApiError"),
        }

        let auth_error = BackpackError::auth_error("Auth failed");
        match auth_error {
            BackpackError::AuthError(msg) => {
                assert_eq!(msg, "Auth failed");
            }
            _ => panic!("Expected AuthError"),
        }
    }

    #[test]
    fn test_models_serialization() {
        let symbol = Symbol {
            symbol: "SOL-USDC".to_string(),
            base_asset: "SOL".to_string(),
            quote_asset: "USDC".to_string(),
            status: "TRADING".to_string(),
            min_order_size: "0.1".to_string(),
            max_order_size: "1000000".to_string(),
            tick_size: "0.01".to_string(),
            step_size: "0.1".to_string(),
        };

        let json = serde_json::to_string(&symbol).unwrap();
        let deserialized: Symbol = serde_json::from_str(&json).unwrap();

        assert_eq!(symbol.symbol, deserialized.symbol);
        assert_eq!(symbol.base_asset, deserialized.base_asset);
        assert_eq!(symbol.quote_asset, deserialized.quote_asset);
    }

    #[test]
    fn test_order_side_serialization() {
        let buy_side = OrderSide::Buy;
        let sell_side = OrderSide::Sell;

        let buy_json = serde_json::to_string(&buy_side).unwrap();
        let sell_json = serde_json::to_string(&sell_side).unwrap();

        assert_eq!(buy_json, "\"BUY\"");
        assert_eq!(sell_json, "\"SELL\"");
    }

    #[test]
    fn test_order_type_serialization() {
        let market_order = OrderType::Market;
        let limit_order = OrderType::Limit;

        let market_json = serde_json::to_string(&market_order).unwrap();
        let limit_json = serde_json::to_string(&limit_order).unwrap();

        assert_eq!(market_json, "\"MARKET\"");
        assert_eq!(limit_json, "\"LIMIT\"");
    }
}
