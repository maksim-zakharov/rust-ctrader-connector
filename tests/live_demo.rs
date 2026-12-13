//! Live-тесты против demo/live cTrader.
//!
//! 1. Заполни `.env`: `CTRADER_CLIENT_ID`, `CTRADER_CLIENT_SECRET`
//! 2. В Open API portal добавь Redirect URI: `http://127.0.0.1:18765/callback`
//! 3. Один раз: `cargo run --bin oauth-login` (браузер → доступ → сессия в `.ctrader-session.json`)
//! 4. Тесты: `cargo test --features live --test live_demo -- --ignored --nocapture`

#![cfg(feature = "live")]

use std::env;
use std::time::Duration;

use rust_ctrader_connector::config::Config;
use rust_ctrader_connector::session::{load_session_fresh, session_path};
use rust_ctrader_connector::OpenApiClient;

fn load_env() {
    let _ = dotenvy::dotenv();
}

fn env_required(key: &str) -> String {
    load_env();
    let v = env::var(key).unwrap_or_else(|_| panic!("нужна переменная окружения {key}"));
    assert!(!v.trim().is_empty(), "{key} пустой — заполни в .env");
    v
}

fn env_optional(key: &str) -> Option<String> {
    load_env();
    env::var(key)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn live_client() -> OpenApiClient {
    load_env();
    let env_name = env::var("CTRADER_ENV").unwrap_or_else(|_| "demo".into());
    let mut cfg = if env_name.eq_ignore_ascii_case("live") {
        Config::live()
    } else {
        Config::demo()
    };
    cfg.command_timeout = Duration::from_secs(30);
    cfg.auto_reconnect = false;
    OpenApiClient::new(cfg)
}

#[tokio::test]
#[ignore = "live: CTRADER_CLIENT_ID/SECRET в .env"]
async fn live_application_auth() {
    let client_id = env_required("CTRADER_CLIENT_ID");
    let client_secret = env_required("CTRADER_CLIENT_SECRET");
    let client = live_client();
    client.open().await.expect("open");
    client
        .application_auth(&client_id, &client_secret)
        .await
        .expect("application_auth");
    let version = client.version().await.expect("version");
    assert!(!version.version.is_empty());
    eprintln!("OK application_auth, server version={}", version.version);
    client.close().await;
}

#[tokio::test]
#[ignore = "live: сначала cargo run --bin oauth-login"]
async fn live_oauth_session_accounts_и_trader() {
    let client_id = env_required("CTRADER_CLIENT_ID");
    let client_secret = env_required("CTRADER_CLIENT_SECRET");
    let path = session_path();
    let session = load_session_fresh(&path, &client_id, &client_secret)
        .await
        .unwrap_or_else(|e| {
            panic!(
                "{e}\nСделай: cargo run --bin oauth-login\nФайл сессии: {}",
                path.display()
            )
        });

    let client = live_client();
    client.open().await.expect("open");
    client
        .application_auth(&client_id, &client_secret)
        .await
        .expect("application_auth");
    let accounts = client
        .accounts_by_access_token(&session.access_token)
        .await
        .expect("accounts");
    assert!(
        !accounts.ctid_trader_account.is_empty(),
        "ожидали хотя бы один аккаунт"
    );
    let env_name = env::var("CTRADER_ENV").unwrap_or_else(|_| "demo".into());
    let want_live = env_name.eq_ignore_ascii_case("live");
    for a in &accounts.ctid_trader_account {
        eprintln!(
            "  account id={} is_live={:?} login={:?}",
            a.ctid_trader_account_id, a.is_live, a.trader_login
        );
    }

    let account_id = env_optional("CTRADER_ACCOUNT_ID")
        .and_then(|s| s.parse().ok())
        .or_else(|| {
            accounts
                .ctid_trader_account
                .iter()
                .find(|a| a.is_live.unwrap_or(false) == want_live)
                .map(|a| a.ctid_trader_account_id as i64)
        })
        .unwrap_or_else(|| {
            panic!(
                "нет аккаунта под CTRADER_ENV={env_name} (нужен is_live={want_live}). \
                 Задай CTRADER_ACCOUNT_ID или переключи env / выдачу доступа."
            )
        });
    eprintln!("выбран account_id={account_id} для env={env_name}");

    client
        .account_auth(account_id, &session.access_token)
        .await
        .unwrap_or_else(|e| {
            panic!(
                "account_auth({account_id}): {e}. Demo-аккаунты — только demo.ctraderapi.com, live — только live."
            )
        });
    let trader = client.trader(account_id).await.expect("trader");
    assert_eq!(trader.ctid_trader_account_id, account_id);
    eprintln!(
        "OK trader account_id={} balance={}",
        trader.ctid_trader_account_id, trader.trader.balance
    );
    client.close().await;
}
