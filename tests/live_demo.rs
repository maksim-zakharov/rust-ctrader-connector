//! Live-тесты против demo/live cTrader. Запуск:
//! `cargo test --features live --test live_demo -- --ignored --nocapture`
//! Требует `.env` с CTRADER_* переменными.

#![cfg(feature = "live")]

use std::env;
use std::time::Duration;

use rust_ctrader_connector::config::Config;
use rust_ctrader_connector::OpenApiClient;

fn load_env() {
    let _ = dotenvy::dotenv();
}

fn env_required(key: &str) -> String {
    load_env();
    let v = env::var(key).unwrap_or_else(|_| panic!("нужна переменная окружения {key}"));
    assert!(
        !v.trim().is_empty(),
        "{key} пустой — заполни в .env"
    );
    v
}

fn env_optional(key: &str) -> Option<String> {
    load_env();
    env::var(key).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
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
#[ignore = "live demo: нужен .env с CTRADER_CLIENT_ID/SECRET"]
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
    assert!(!version.version.is_empty(), "версия сервера пустая");
    eprintln!("OK application_auth, server version={}", version.version);
    client.close().await;
}

#[tokio::test]
#[ignore = "live demo: нужен CTRADER_ACCESS_TOKEN из Playground"]
async fn live_accounts_и_trader() {
    let client_id = env_required("CTRADER_CLIENT_ID");
    let client_secret = env_required("CTRADER_CLIENT_SECRET");
    let access_token = env_required("CTRADER_ACCESS_TOKEN");

    let client = live_client();
    client.open().await.expect("open");
    client
        .application_auth(&client_id, &client_secret)
        .await
        .expect("application_auth");
    let accounts = client
        .accounts_by_access_token(&access_token)
        .await
        .expect("accounts");
    assert!(
        !accounts.ctid_trader_account.is_empty(),
        "ожидали хотя бы один аккаунт"
    );
    eprintln!(
        "OK accounts: {} шт.",
        accounts.ctid_trader_account.len()
    );

    let account_id = env_optional("CTRADER_ACCOUNT_ID")
        .and_then(|s| s.parse().ok())
        .unwrap_or(accounts.ctid_trader_account[0].ctid_trader_account_id as i64);

    client
        .account_auth(account_id, &access_token)
        .await
        .expect("account_auth");
    let trader = client.trader(account_id).await.expect("trader");
    assert_eq!(trader.ctid_trader_account_id, account_id);
    eprintln!(
        "OK trader account_id={} balance={}",
        trader.ctid_trader_account_id, trader.trader.balance
    );
    client.close().await;
}
