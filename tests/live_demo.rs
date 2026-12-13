//! Live-тесты против demo/live cTrader. Запуск:
//! `cargo test --features live --test live_demo -- --ignored --nocapture`
//! Требует `.env` с CTRADER_* переменными.

#![cfg(feature = "live")]

use std::env;
use std::time::Duration;

use rust_ctrader_connector::config::{Config, Environment};
use rust_ctrader_connector::OpenApiClient;

fn load_env() {
    let _ = dotenvy::dotenv();
}

fn env_required(key: &str) -> String {
    env::var(key).unwrap_or_else(|_| panic!("нужна переменная окружения {key}"))
}

#[tokio::test]
#[ignore = "live demo: нужен .env с CTRADER_CLIENT_ID/SECRET/ACCESS_TOKEN"]
async fn live_application_auth_и_аккаунты() {
    load_env();
    let client_id = env_required("CTRADER_CLIENT_ID");
    let client_secret = env_required("CTRADER_CLIENT_SECRET");
    let access_token = env_required("CTRADER_ACCESS_TOKEN");
    let env_name = env::var("CTRADER_ENV").unwrap_or_else(|_| "demo".into());

    let mut cfg = if env_name.eq_ignore_ascii_case("live") {
        Config::live()
    } else {
        Config::demo()
    };
    cfg.command_timeout = Duration::from_secs(30);
    cfg.auto_reconnect = false;

    let client = OpenApiClient::new(cfg);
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

    let account_id = env::var("CTRADER_ACCOUNT_ID")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(accounts.ctid_trader_account[0].ctid_trader_account_id as i64);

    client
        .account_auth(account_id, &access_token)
        .await
        .expect("account_auth");
    let trader = client.trader(account_id).await.expect("trader");
    assert_eq!(trader.ctid_trader_account_id, account_id);
    let _ = Environment::Demo;
    client.close().await;
}
