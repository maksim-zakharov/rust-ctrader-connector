//! OAuth 2.0: authorize URL, code→token, refresh.

use serde::Deserialize;

use crate::error::{Error, Result};

const AUTHORIZE_BASE: &str = "https://id.ctrader.com/my/settings/openapi/grantingaccess/";
const TOKEN_URL: &str = "https://openapi.ctrader.com/apps/token";

/// Scope доступа Open API.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OAuthScope {
    /// Только просмотр (accounts).
    Accounts,
    /// Полный доступ включая торговлю.
    Trading,
}

impl OAuthScope {
    /// Строковое значение query-параметра.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Accounts => "accounts",
            Self::Trading => "trading",
        }
    }
}

/// Ответ `/apps/token`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenResponse {
    /// Access token.
    pub access_token: Option<String>,
    /// Тип токена (обычно bearer).
    pub token_type: Option<String>,
    /// TTL в секундах.
    pub expires_in: Option<i64>,
    /// Refresh token.
    pub refresh_token: Option<String>,
    /// Код ошибки (null при успехе).
    pub error_code: Option<String>,
    /// Описание ошибки.
    pub description: Option<String>,
}

impl TokenResponse {
    /// Проверяет успешность и возвращает токены.
    pub fn into_tokens(self) -> Result<(String, String, i64)> {
        if let Some(code) = self
            .error_code
            .as_ref()
            .filter(|c| !c.is_empty() && *c != "null")
        {
            return Err(Error::auth(format!(
                "{code}: {}",
                self.description.unwrap_or_default()
            )));
        }
        let access = self
            .access_token
            .filter(|s| !s.is_empty())
            .ok_or_else(|| Error::auth("accessToken отсутствует в ответе"))?;
        let refresh = self.refresh_token.unwrap_or_default();
        let expires = self.expires_in.unwrap_or(0);
        Ok((access, refresh, expires))
    }
}

/// Собирает URL выдачи authorization code.
pub fn authorize_url(client_id: &str, redirect_uri: &str, scope: OAuthScope) -> Result<String> {
    let mut url = url::Url::parse(AUTHORIZE_BASE).map_err(|e| Error::http(e.to_string()))?;
    {
        let mut q = url.query_pairs_mut();
        q.append_pair("client_id", client_id);
        q.append_pair("redirect_uri", redirect_uri);
        q.append_pair("scope", scope.as_str());
        q.append_pair("product", "web");
    }
    Ok(url.into())
}

/// Обмен authorization code на tokens.
pub async fn exchange_code(
    client_id: &str,
    client_secret: &str,
    code: &str,
    redirect_uri: &str,
) -> Result<TokenResponse> {
    token_request(&[
        ("grant_type", "authorization_code"),
        ("code", code),
        ("redirect_uri", redirect_uri),
        ("client_id", client_id),
        ("client_secret", client_secret),
    ])
    .await
}

/// Обновление access token через refresh_token (REST).
pub async fn refresh_access_token(
    client_id: &str,
    client_secret: &str,
    refresh_token: &str,
) -> Result<TokenResponse> {
    token_request(&[
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token),
        ("client_id", client_id),
        ("client_secret", client_secret),
    ])
    .await
}

async fn token_request(params: &[(&str, &str)]) -> Result<TokenResponse> {
    let client = reqwest::Client::new();
    let resp = client
        .get(TOKEN_URL)
        .query(params)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|e| Error::http(e.to_string()))?;
    let status = resp.status();
    let body = resp.text().await.map_err(|e| Error::http(e.to_string()))?;
    let parsed: TokenResponse =
        serde_json::from_str(&body).map_err(|e| Error::http(format!("json: {e}; body={body}")))?;
    if !status.is_success() {
        if let Some(code) = &parsed.error_code {
            return Err(Error::auth(format!(
                "HTTP {status}: {code}: {}",
                parsed.description.clone().unwrap_or_default()
            )));
        }
        return Err(Error::http(format!("HTTP {status}: {body}")));
    }
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authorize_url_содержит_параметры() {
        let u = authorize_url("cid", "https://app/cb", OAuthScope::Trading).unwrap();
        assert!(u.contains("client_id=cid"));
        assert!(u.contains("scope=trading"));
        assert!(u.contains("product=web"));
    }

    #[test]
    fn token_response_ошибка() {
        let t = TokenResponse {
            access_token: None,
            token_type: None,
            expires_in: None,
            refresh_token: None,
            error_code: Some("INVALID".into()),
            description: Some("bad".into()),
        };
        assert!(t.into_tokens().is_err());
    }
}
