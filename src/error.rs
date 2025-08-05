use thiserror::Error;

/// Result type for Backpack API operations
pub type Result<T> = std::result::Result<T, BackpackError>;

/// Error types for Backpack API operations
#[derive(Error, Debug)]
pub enum BackpackError {
    #[error("HTTP request failed: {0}")]
    HttpError(#[from] reqwest::Error),

    #[error("JSON serialization/deserialization failed: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("API error: {message}")]
    ApiError {
        message: String,
        status_code: Option<u16>,
    },

    #[error("Authentication failed: {0}")]
    AuthError(String),

    #[error("Invalid configuration: {0}")]
    ConfigError(String),

    #[error("Rate limit exceeded")]
    RateLimitError,

    #[error("Network error: {0}")]
    NetworkError(String),

    #[error("Unknown error: {0}")]
    Unknown(String),
}

impl BackpackError {
    /// Create a new API error
    pub fn api_error(message: impl Into<String>, status_code: Option<u16>) -> Self {
        Self::ApiError {
            message: message.into(),
            status_code,
        }
    }

    /// Create a new authentication error
    pub fn auth_error(message: impl Into<String>) -> Self {
        Self::AuthError(message.into())
    }

    /// Create a new configuration error
    pub fn config_error(message: impl Into<String>) -> Self {
        Self::ConfigError(message.into())
    }

    /// Create a new network error
    pub fn network_error(message: impl Into<String>) -> Self {
        Self::NetworkError(message.into())
    }
}
