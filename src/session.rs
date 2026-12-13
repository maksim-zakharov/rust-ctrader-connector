//! Локальная OAuth-сессия (файл вне git).

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::rest::{refresh_access_token, TokenResponse};

/// Имя файла сессии по умолчанию (в cwd проекта).
pub const DEFAULT_SESSION_FILE: &str = ".ctrader-session.json";

/// Запас до истечения access token, после которого делаем refresh (секунды).
const EXPIRY_SKEW_SECS: i64 = 120;

/// Сохранённые OAuth-токены.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthSession {
    /// Access token.
    pub access_token: String,
    /// Refresh token.
    pub refresh_token: String,
    /// Тип токена.
    #[serde(default = "default_token_type")]
    pub token_type: String,
    /// Unix-время истечения access token.
    pub expires_at_unix: i64,
    /// Redirect URI, с которым выданы токены.
    #[serde(default)]
    pub redirect_uri: String,
    /// Когда сессия обновлена.
    pub updated_at_unix: i64,
}

fn default_token_type() -> String {
    "bearer".into()
}

impl OAuthSession {
    /// Собирает сессию из ответа token endpoint.
    pub fn from_token_response(resp: TokenResponse, redirect_uri: &str) -> Result<Self> {
        let (access, refresh, expires_in) = resp.into_tokens()?;
        let now = now_unix();
        Ok(Self {
            access_token: access,
            refresh_token: refresh,
            token_type: "bearer".into(),
            expires_at_unix: now.saturating_add(expires_in.max(0)),
            redirect_uri: redirect_uri.to_string(),
            updated_at_unix: now,
        })
    }

    /// Access token ещё валиден (с запасом).
    pub fn is_access_valid(&self) -> bool {
        now_unix() + EXPIRY_SKEW_SECS < self.expires_at_unix
    }
}

/// Путь к файлу сессии: `CTRADER_SESSION_PATH` или `./.ctrader-session.json`.
pub fn session_path() -> PathBuf {
    std::env::var("CTRADER_SESSION_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(DEFAULT_SESSION_FILE))
}

/// Читает сессию с диска.
pub fn load_session(path: impl AsRef<Path>) -> Result<OAuthSession> {
    let path = path.as_ref();
    let raw = std::fs::read_to_string(path).map_err(|e| {
        Error::auth(format!(
            "нет сессии {path}: {e}. Запусти: cargo run --bin oauth-login",
            path = path.display()
        ))
    })?;
    serde_json::from_str(&raw).map_err(|e| Error::auth(format!("битая сессия: {e}")))
}

/// Пишет сессию на диск (права по возможности ограничены на Unix).
pub fn save_session(path: impl AsRef<Path>, session: &OAuthSession) -> Result<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| Error::auth(e.to_string()))?;
        }
    }
    let json = serde_json::to_string_pretty(session).map_err(|e| Error::auth(e.to_string()))?;
    std::fs::write(path, format!("{json}\n")).map_err(|e| Error::auth(e.to_string()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

/// Загружает сессию; при истечении access — refresh и перезапись файла.
pub async fn load_session_fresh(
    path: impl AsRef<Path>,
    client_id: &str,
    client_secret: &str,
) -> Result<OAuthSession> {
    let path = path.as_ref();
    let mut session = load_session(path)?;
    if session.is_access_valid() {
        return Ok(session);
    }
    if session.refresh_token.is_empty() {
        return Err(Error::auth(
            "access token истёк, refresh_token пуст — запусти cargo run --bin oauth-login",
        ));
    }
    tracing::info!("access token истёк — обновляю через refresh_token");
    let resp = refresh_access_token(client_id, client_secret, &session.refresh_token).await?;
    let redirect = session.redirect_uri.clone();
    session = OAuthSession::from_token_response(resp, &redirect)?;
    save_session(path, &session)?;
    Ok(session)
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rest::TokenResponse;

    #[test]
    fn roundtrip_session_file() {
        let dir = tempfile_dir();
        let path = dir.join("sess.json");
        let s = OAuthSession::from_token_response(
            TokenResponse {
                access_token: Some("a".into()),
                token_type: Some("bearer".into()),
                expires_in: Some(3600),
                refresh_token: Some("r".into()),
                error_code: None,
                description: None,
            },
            "http://127.0.0.1:18765/callback",
        )
        .unwrap();
        save_session(&path, &s).unwrap();
        let loaded = load_session(&path).unwrap();
        assert_eq!(loaded.access_token, "a");
        assert_eq!(loaded.refresh_token, "r");
        assert!(loaded.is_access_valid());
        let _ = std::fs::remove_dir_all(dir);
    }

    fn tempfile_dir() -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("ctrader-sess-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&p).unwrap();
        p
    }
}
