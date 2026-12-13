//! Интерактивный OAuth: локальный callback → code → tokens → session file.

use std::net::SocketAddr;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;
use tokio::time::timeout;
use url::Url;

use crate::error::{Error, Result};
use crate::rest::{authorize_url, exchange_code, OAuthScope};
use crate::session::{save_session, session_path, OAuthSession};

/// Дефолтный redirect для локального login (нужно добавить в Open API portal).
pub const DEFAULT_REDIRECT_URI: &str = "http://127.0.0.1:18765/callback";

/// Параметры интерактивного логина.
#[derive(Debug, Clone)]
pub struct OAuthLoginOptions {
    /// Client ID приложения.
    pub client_id: String,
    /// Client secret.
    pub client_secret: String,
    /// Redirect URI (должен совпадать с настройками приложения).
    pub redirect_uri: String,
    /// Scope.
    pub scope: OAuthScope,
    /// Таймаут ожидания callback.
    pub timeout: Duration,
    /// Открыть браузер автоматически.
    pub open_browser: bool,
}

impl OAuthLoginOptions {
    /// Из env: CTRADER_CLIENT_ID/SECRET, CTRADER_REDIRECT_URI.
    pub fn from_env() -> Result<Self> {
        let client_id = std::env::var("CTRADER_CLIENT_ID")
            .map_err(|_| Error::auth("нужен CTRADER_CLIENT_ID в .env"))?
            .trim()
            .to_string();
        let client_secret = std::env::var("CTRADER_CLIENT_SECRET")
            .map_err(|_| Error::auth("нужен CTRADER_CLIENT_SECRET в .env"))?
            .trim()
            .to_string();
        if client_id.is_empty() || client_secret.is_empty() {
            return Err(Error::auth("CTRADER_CLIENT_ID/SECRET пустые"));
        }
        let redirect_uri = std::env::var("CTRADER_REDIRECT_URI")
            .unwrap_or_else(|_| DEFAULT_REDIRECT_URI.to_string());
        Ok(Self {
            client_id,
            client_secret,
            redirect_uri,
            scope: OAuthScope::Trading,
            timeout: Duration::from_secs(300),
            open_browser: true,
        })
    }
}

/// Полный login: URL → браузер → callback → exchange → save session.
pub async fn run_oauth_login(opts: OAuthLoginOptions) -> Result<OAuthSession> {
    let redirect = Url::parse(&opts.redirect_uri)
        .map_err(|e| Error::auth(format!("невалидный redirect_uri: {e}")))?;
    let host = redirect.host_str().unwrap_or("127.0.0.1");
    let port = redirect.port().unwrap_or(80);
    let path = redirect.path().to_string();

    let listener = TcpListener::bind(format!("{host}:{port}"))
        .await
        .map_err(|e| {
            Error::auth(format!(
                "не удалось слушать {host}:{port}: {e}. Занят порт или нужен другой CTRADER_REDIRECT_URI"
            ))
        })?;

    let auth_url = authorize_url(&opts.client_id, &opts.redirect_uri, opts.scope)?;
    println!();
    println!("=== cTrader OAuth login ===");
    println!("1) Убедись, что в Open API portal → Redirect URIs добавлен:");
    println!("   {}", opts.redirect_uri);
    println!("2) Открой URL и выдай доступ приложению:");
    println!("{auth_url}");
    println!(
        "3) Жду redirect на локальный callback (таймаут {}s)...",
        opts.timeout.as_secs()
    );
    println!();

    if opts.open_browser {
        let _ = open_in_browser(&auth_url);
    }

    let (tx, rx) = oneshot::channel::<Result<String>>();
    let expected_path = path.clone();
    tokio::spawn(async move {
        match listener.accept().await {
            Ok((stream, addr)) => {
                let result = handle_callback(stream, addr, &expected_path).await;
                let _ = tx.send(result);
            }
            Err(e) => {
                let _ = tx.send(Err(Error::auth(format!("accept: {e}"))));
            }
        }
    });

    let code = timeout(opts.timeout, rx)
        .await
        .map_err(|_| Error::auth("таймаут ожидания OAuth callback"))?
        .map_err(|_| Error::auth("callback task dropped"))??;

    println!("code получен, меняю на tokens...");
    let tokens = exchange_code(
        &opts.client_id,
        &opts.client_secret,
        &code,
        &opts.redirect_uri,
    )
    .await?;
    let session = OAuthSession::from_token_response(tokens, &opts.redirect_uri)?;
    let path = session_path();
    save_session(&path, &session)?;
    println!("сессия сохранена в {} (не коммить в git)", path.display());
    Ok(session)
}

async fn handle_callback(
    mut stream: TcpStream,
    _addr: SocketAddr,
    expected_path: &str,
) -> Result<String> {
    let mut buf = vec![0u8; 8192];
    let n = stream
        .read(&mut buf)
        .await
        .map_err(|e| Error::auth(format!("read callback: {e}")))?;
    let req = String::from_utf8_lossy(&buf[..n]);
    let first_line = req.lines().next().unwrap_or("");
    // GET /callback?code=... HTTP/1.1
    let target = first_line.split_whitespace().nth(1).unwrap_or("");
    let full = format!("http://localhost{target}");
    let parsed = Url::parse(&full).map_err(|e| Error::auth(format!("bad callback url: {e}")))?;

    if parsed.path() != expected_path && !expected_path.is_empty() {
        // допускаем trailing slash mismatch
        let a = parsed.path().trim_end_matches('/');
        let b = expected_path.trim_end_matches('/');
        if a != b {
            let body = html_page(
                "Неверный path",
                &format!("ожидали {expected_path}, получили {}", parsed.path()),
            );
            let _ = write_http(&mut stream, 404, &body).await;
            return Err(Error::auth(format!(
                "callback path {} != {expected_path}",
                parsed.path()
            )));
        }
    }

    if let Some((_, err)) = parsed.query_pairs().find(|(k, _)| k == "error") {
        let desc = parsed
            .query_pairs()
            .find(|(k, _)| k == "error_description")
            .map(|(_, v)| v.to_string())
            .unwrap_or_default();
        let body = html_page("OAuth error", &format!("{err}: {desc}"));
        let _ = write_http(&mut stream, 400, &body).await;
        return Err(Error::auth(format!("oauth error: {err} {desc}")));
    }

    let code = parsed
        .query_pairs()
        .find(|(k, _)| k == "code")
        .map(|(_, v)| v.to_string())
        .ok_or_else(|| Error::auth("в callback нет ?code="))?;

    let body = html_page(
        "Авторизация успешна",
        "Можно закрыть вкладку и вернуться в терминал.",
    );
    write_http(&mut stream, 200, &body).await?;
    Ok(code)
}

async fn write_http(stream: &mut TcpStream, status: u16, body: &str) -> Result<()> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        _ => "Error",
    };
    let resp = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(resp.as_bytes())
        .await
        .map_err(|e| Error::auth(format!("write callback: {e}")))?;
    Ok(())
}

fn html_page(title: &str, message: &str) -> String {
    format!(
        r#"<!DOCTYPE html><html><head><meta charset="utf-8"><title>{title}</title></head>
<body style="font-family:sans-serif;max-width:40rem;margin:3rem auto">
<h1>{title}</h1><p>{message}</p></body></html>"#
    )
}

fn open_in_browser(url: &str) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        // URL с `&` нельзя передавать отдельным аргументом после -Command —
        // PowerShell парсит его как оператор. Вся команда — одна строка в кавычках.
        let escaped = url.replace('\'', "''");
        let ps = format!("Start-Process '{escaped}'");
        std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &ps])
            .spawn()
            .map_err(|e| Error::auth(format!("не открылся браузер: {e}")))?;
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(url)
            .spawn()
            .map_err(|e| Error::auth(format!("не открылся браузер: {e}")))?;
        return Ok(());
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map_err(|e| Error::auth(format!("не открылся браузер: {e}")))?;
        return Ok(());
    }
    #[allow(unreachable_code)]
    Ok(())
}
