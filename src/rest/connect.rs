//! Spotware Connect HTTP API (Bearer).

use serde_json::Value;

use crate::error::{Error, Result};

/// Базовый URL Connect API.
pub const CONNECT_BASE: &str = "https://api.spotware.com/connect";

/// HTTP-клиент Connect API.
#[derive(Debug, Clone)]
pub struct ConnectClient {
    /// Base URL без завершающего `/`.
    pub base_url: String,
    http: reqwest::Client,
}

impl Default for ConnectClient {
    fn default() -> Self {
        Self::new()
    }
}

impl ConnectClient {
    /// Клиент с прод base URL.
    pub fn new() -> Self {
        Self {
            base_url: CONNECT_BASE.to_string(),
            http: reqwest::Client::new(),
        }
    }

    /// Клиент с произвольным base (для тестов).
    pub fn with_base(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            http: reqwest::Client::new(),
        }
    }

    fn bearer_headers(access_token: &str) -> Result<reqwest::header::HeaderMap> {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            reqwest::header::AUTHORIZATION,
            format!("Bearer {access_token}")
                .parse()
                .map_err(|e| Error::http(format!("header: {e}")))?,
        );
        headers.insert(
            reqwest::header::ACCEPT,
            "application/json"
                .parse()
                .map_err(|e| Error::http(format!("header: {e}")))?,
        );
        Ok(headers)
    }

    /// GET /profile.
    pub async fn profile(&self, access_token: &str) -> Result<Value> {
        let resp = self
            .http
            .get(format!("{}/profile", self.base_url))
            .headers(Self::bearer_headers(access_token)?)
            .send()
            .await
            .map_err(|e| Error::http(e.to_string()))?;
        let status = resp.status();
        let body = resp.text().await.map_err(|e| Error::http(e.to_string()))?;
        if !status.is_success() {
            return Err(Error::http(format!("HTTP {status}: {body}")));
        }
        serde_json::from_str(&body).map_err(|e| Error::http(e.to_string()))
    }

    /// GET /tradingaccounts.
    pub async fn trading_accounts(&self, access_token: &str) -> Result<Vec<Value>> {
        let resp = self
            .http
            .get(format!("{}/tradingaccounts", self.base_url))
            .headers(Self::bearer_headers(access_token)?)
            .send()
            .await
            .map_err(|e| Error::http(e.to_string()))?;
        let status = resp.status();
        let body = resp.text().await.map_err(|e| Error::http(e.to_string()))?;
        if !status.is_success() {
            return Err(Error::http(format!("HTTP {status}: {body}")));
        }
        let value: Value = serde_json::from_str(&body).map_err(|e| Error::http(e.to_string()))?;
        match value {
            Value::Array(arr) => Ok(arr),
            _ => Ok(vec![]),
        }
    }
}

/// GET /connect/profile (прод).
pub async fn profile(access_token: &str) -> Result<Value> {
    ConnectClient::new().profile(access_token).await
}

/// GET /connect/tradingaccounts (прод).
pub async fn trading_accounts(access_token: &str) -> Result<Vec<Value>> {
    ConnectClient::new().trading_accounts(access_token).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn profile_шлёт_bearer_и_парсит_json() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/profile"))
            .and(header("Authorization", "Bearer tok123"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "nickname": "trader"
            })))
            .mount(&server)
            .await;

        let client = ConnectClient::with_base(server.uri());
        let profile = client.profile("tok123").await.unwrap();
        assert_eq!(profile["nickname"], "trader");
    }

    #[tokio::test]
    async fn trading_accounts_не_массив_даёт_пустой_список() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/tradingaccounts"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"x": 1})))
            .mount(&server)
            .await;
        let client = ConnectClient::with_base(server.uri());
        let accounts = client.trading_accounts("t").await.unwrap();
        assert!(accounts.is_empty());
    }
}
