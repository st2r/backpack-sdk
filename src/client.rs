use crate::{
    config::BackpackClientConfig,
    error::{BackpackError, Result},
    models::*,
};
use chrono::{DateTime, Utc};
use reqwest::{
    header::{HeaderMap, HeaderValue, CONTENT_TYPE, USER_AGENT},
    Client,
};
use serde_json::Value;
use std::time::Duration;

/// Backpack API client
pub struct BackpackClient {
    http_client: Client,
}

impl BackpackClient {
    pub fn new(config: BackpackClientConfig) -> Self {
        let private_key = config.private_key;
        let public_key = config.public_key;

        Self {
            http_client: Client::builder()
                .build()
                .expect("Failed to build HTTP client"),
        }
    }

    /// Make a GET request
    async fn get<T>(&self, endpoint: &str) -> Result<T>
    where
        T: for<'de> serde::Deserialize<'de>,
    {
        let url = format!("{}{}", self.config.base_url, endpoint);
        let mut request = self.http_client.get(&url);

        // Add authentication headers if available
        if let (Some(api_key), Some(_api_secret)) = (&self.config.api_key, &self.config.api_secret)
        {
            request = request.header("X-API-Key", api_key);
        }

        let response = request.send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            return Err(BackpackError::api_error(error_text, Some(status.as_u16())));
        }

        let data = response.json::<T>().await?;
        Ok(data)
    }

    /// Make a POST request
    async fn post<T>(&self, endpoint: &str, body: &impl serde::Serialize) -> Result<T>
    where
        T: for<'de> serde::Deserialize<'de>,
    {
        let url = format!("{}{}", self.config.base_url, endpoint);
        let mut request = self.http_client.post(&url);

        // Add authentication headers if available
        if let (Some(api_key), Some(_api_secret)) = (&self.config.api_key, &self.config.api_secret)
        {
            request = request.header("X-API-Key", api_key);
        }

        let response = request.json(body).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            return Err(BackpackError::api_error(error_text, Some(status.as_u16())));
        }

        let data = response.json::<T>().await?;
        Ok(data)
    }
}
