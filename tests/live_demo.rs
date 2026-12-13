//! Live-тесты против demo/live cTrader.
//!
//! 1. Заполни `.env`: `CTRADER_CLIENT_ID`, `CTRADER_CLIENT_SECRET`
//! 2. В Open API portal добавь Redirect URI: `http://127.0.0.1:18765/callback`
//! 3. Один раз: `cargo run --bin oauth-login` (браузер → доступ → сессия в `.ctrader-session.json`)
//! 4. Тесты: `cargo test --features live --test live_demo -- --ignored --nocapture`

#![cfg(feature = "live")]

use std::env;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rust_ctrader_connector::config::Config;
use rust_ctrader_connector::payload::PayloadMessage;
use rust_ctrader_connector::proto::*;
use rust_ctrader_connector::rest::ConnectClient;
use rust_ctrader_connector::session::{load_session_fresh, session_path, OAuthSession};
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

fn live_client_for(is_live_account: bool) -> OpenApiClient {
    load_env();
    let mut cfg = if is_live_account {
        Config::live()
    } else {
        Config::demo()
    };
    // CTRADER_ENV — подсказка, но хост важнее согласовать с is_live аккаунта.
    if let Ok(env_name) = env::var("CTRADER_ENV") {
        let want_live = env_name.eq_ignore_ascii_case("live");
        if want_live != is_live_account {
            eprintln!(
                "предупреждение: CTRADER_ENV={env_name}, но аккаунт is_live={is_live_account} — берём хост по аккаунту"
            );
        }
    }
    cfg.command_timeout = Duration::from_secs(30);
    cfg.auto_reconnect = false;
    OpenApiClient::new(cfg)
}

fn live_client() -> OpenApiClient {
    load_env();
    let env_name = env::var("CTRADER_ENV").unwrap_or_else(|_| "demo".into());
    live_client_for(env_name.eq_ignore_ascii_case("live"))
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

    // Список аккаунтов можно получить с любого хоста после application_auth.
    let probe = live_client();
    probe.open().await.expect("open");
    probe
        .application_auth(&client_id, &client_secret)
        .await
        .expect("application_auth");
    let accounts = probe
        .accounts_by_access_token(&session.access_token)
        .await
        .expect("accounts");
    probe.close().await;

    assert!(
        !accounts.ctid_trader_account.is_empty(),
        "ожидали хотя бы один аккаунт"
    );
    for a in &accounts.ctid_trader_account {
        eprintln!(
            "  account id={} is_live={:?} login={:?}",
            a.ctid_trader_account_id, a.is_live, a.trader_login
        );
    }

    let chosen = env_optional("CTRADER_ACCOUNT_ID")
        .and_then(|s| s.parse::<u64>().ok())
        .and_then(|id| {
            accounts
                .ctid_trader_account
                .iter()
                .find(|a| a.ctid_trader_account_id == id)
        })
        .or_else(|| accounts.ctid_trader_account.first())
        .expect("аккаунт");

    let account_id = chosen.ctid_trader_account_id as i64;
    let is_live = chosen.is_live.unwrap_or(false);
    eprintln!("выбран account_id={account_id} is_live={is_live}");

    let client = live_client_for(is_live);
    client.open().await.expect("open matched host");
    client
        .application_auth(&client_id, &client_secret)
        .await
        .expect("application_auth on matched host");
    client
        .account_auth(account_id, &session.access_token)
        .await
        .unwrap_or_else(|e| panic!("account_auth({account_id}): {e}"));
    let trader = client.trader(account_id).await.expect("trader");
    assert_eq!(trader.ctid_trader_account_id, account_id);
    eprintln!(
        "OK trader account_id={} balance={}",
        trader.ctid_trader_account_id, trader.trader.balance
    );
    client.close().await;
}

struct AuthedLive {
    client: OpenApiClient,
    account_id: i64,
    access_token: String,
}

async fn open_authed_live() -> AuthedLive {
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

    let probe = live_client();
    probe.open().await.expect("open");
    probe
        .application_auth(&client_id, &client_secret)
        .await
        .expect("application_auth");
    let accounts = probe
        .accounts_by_access_token(&session.access_token)
        .await
        .expect("accounts");
    probe.close().await;

    let chosen = env_optional("CTRADER_ACCOUNT_ID")
        .and_then(|s| s.parse::<u64>().ok())
        .and_then(|id| {
            accounts
                .ctid_trader_account
                .iter()
                .find(|a| a.ctid_trader_account_id == id)
        })
        .or_else(|| accounts.ctid_trader_account.first())
        .expect("аккаунт");

    let account_id = chosen.ctid_trader_account_id as i64;
    let is_live = chosen.is_live.unwrap_or(false);
    eprintln!("live_all_get: account_id={account_id} is_live={is_live}");

    let client = live_client_for(is_live);
    client.open().await.expect("open matched host");
    client
        .application_auth(&client_id, &client_secret)
        .await
        .expect("application_auth");
    client
        .account_auth(account_id, &session.access_token)
        .await
        .unwrap_or_else(|e| panic!("account_auth({account_id}): {e}"));

    AuthedLive {
        client,
        account_id,
        access_token: session.access_token,
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time")
        .as_millis() as i64
}

fn pick_symbol(symbols: &[ProtoOaLightSymbol]) -> &ProtoOaLightSymbol {
    symbols
        .iter()
        .find(|s| {
            s.enabled.unwrap_or(true)
                && s.symbol_name
                    .as_deref()
                    .is_some_and(|n| n.contains("EUR") && n.contains("USD"))
        })
        .or_else(|| symbols.iter().find(|s| s.enabled.unwrap_or(true)))
        .or_else(|| symbols.first())
        .expect("нужен хотя бы один символ")
}

/// Все read/GET методы Open API + REST Connect (без торговли / subscribe / mutate).
#[tokio::test]
#[ignore = "live: сначала cargo run --bin oauth-login"]
async fn live_all_get_requests() {
    // --- REST Connect GET ---
    let client_id = env_required("CTRADER_CLIENT_ID");
    let client_secret = env_required("CTRADER_CLIENT_SECRET");
    let session: OAuthSession = load_session_fresh(&session_path(), &client_id, &client_secret)
        .await
        .expect("oauth session");
    let connect = ConnectClient::new();
    let profile = connect
        .profile(&session.access_token)
        .await
        .expect("REST GET /profile");
    eprintln!("OK REST profile keys≈{}", profile.as_object().map(|o| o.len()).unwrap_or(0));
    let ta = connect
        .trading_accounts(&session.access_token)
        .await
        .expect("REST GET /tradingaccounts");
    eprintln!("OK REST tradingaccounts count={}", ta.len());

    let AuthedLive {
        client,
        account_id,
        access_token,
    } = open_authed_live().await;

    // --- Open API reads (без account) ---
    let version = client.version().await.expect("version");
    eprintln!("OK version={}", version.version);

    let accounts = client
        .accounts_by_access_token(&access_token)
        .await
        .expect("accounts_by_access_token");
    assert!(!accounts.ctid_trader_account.is_empty());
    eprintln!(
        "OK accounts_by_access_token count={}",
        accounts.ctid_trader_account.len()
    );

    let profile_oa = client
        .ctid_profile_by_token(&access_token)
        .await
        .expect("ctid_profile_by_token");
    eprintln!(
        "OK ctid_profile_by_token user_id={}",
        profile_oa.profile.user_id
    );

    // --- Account-scoped reads ---
    let trader = client.trader(account_id).await.expect("trader");
    eprintln!("OK trader balance={}", trader.trader.balance);

    let reconcile = client.reconcile(account_id).await.expect("reconcile");
    eprintln!(
        "OK reconcile positions={} orders={}",
        reconcile.position.len(),
        reconcile.order.len()
    );

    let assets = client.asset_list(account_id).await.expect("asset_list");
    eprintln!("OK asset_list count={}", assets.asset.len());

    let asset_classes = client
        .asset_class_list(account_id)
        .await
        .expect("asset_class_list");
    eprintln!(
        "OK asset_class_list count={}",
        asset_classes.asset_class.len()
    );

    let categories = client
        .symbol_category_list(account_id)
        .await
        .expect("symbol_category_list");
    eprintln!(
        "OK symbol_category_list count={}",
        categories.symbol_category.len()
    );

    let symbols = client
        .symbols_list(account_id, false)
        .await
        .expect("symbols_list");
    assert!(!symbols.symbol.is_empty(), "symbols_list пустой");
    eprintln!("OK symbols_list count={}", symbols.symbol.len());

    let light = pick_symbol(&symbols.symbol);
    let symbol_id = light.symbol_id;
    eprintln!(
        "символ для market-data: id={} name={:?}",
        symbol_id, light.symbol_name
    );

    let full = client
        .symbol_by_id(account_id, vec![symbol_id])
        .await
        .expect("symbol_by_id");
    assert!(!full.symbol.is_empty());
    eprintln!(
        "OK symbol_by_id digits={} leverage_id={:?}",
        full.symbol[0].digits, full.symbol[0].leverage_id
    );

    if let (Some(first), Some(last)) = (light.base_asset_id, light.quote_asset_id) {
        let conv = client
            .symbols_for_conversion(ProtoOaSymbolsForConversionReq {
                payload_type: Some(ProtoOaSymbolsForConversionReq::PAYLOAD_TYPE as i32),
                ctid_trader_account_id: account_id,
                first_asset_id: first,
                last_asset_id: last,
            })
            .await
            .expect("symbols_for_conversion");
        eprintln!(
            "OK symbols_for_conversion chain={}",
            conv.symbol.len()
        );
    } else {
        eprintln!("skip symbols_for_conversion: нет base/quote asset");
    }

    let to_ts = now_ms();
    let from_day = to_ts - 86_400_000;
    let from_week = to_ts - 604_800_000;

    let bars = client
        .get_trendbars(ProtoOaGetTrendbarsReq {
            payload_type: Some(ProtoOaGetTrendbarsReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: account_id,
            symbol_id,
            period: ProtoOaTrendbarPeriod::M5 as i32,
            from_timestamp: Some(from_day),
            to_timestamp: Some(to_ts),
            count: Some(20),
        })
        .await
        .expect("get_trendbars");
    eprintln!("OK get_trendbars count={}", bars.trendbar.len());

    let ticks = client
        .get_tick_data(ProtoOaGetTickDataReq {
            payload_type: Some(ProtoOaGetTickDataReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: account_id,
            symbol_id,
            r#type: ProtoOaQuoteType::Bid as i32,
            from_timestamp: Some(to_ts - 60_000),
            to_timestamp: Some(to_ts),
        })
        .await
        .expect("get_tick_data");
    eprintln!(
        "OK get_tick_data count={} has_more={}",
        ticks.tick_data.len(),
        ticks.has_more
    );

    let volume = full.symbol[0]
        .min_volume
        .filter(|v| *v > 0)
        .unwrap_or(1000);
    let margin = client
        .expected_margin(ProtoOaExpectedMarginReq {
            payload_type: Some(ProtoOaExpectedMarginReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: account_id,
            symbol_id,
            volume: vec![volume],
        })
        .await
        .expect("expected_margin");
    eprintln!("OK expected_margin rows={}", margin.margin.len());

    let deals = client
        .deal_list(ProtoOaDealListReq {
            payload_type: Some(ProtoOaDealListReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: account_id,
            from_timestamp: Some(from_week),
            to_timestamp: Some(to_ts),
            max_rows: Some(50),
        })
        .await
        .expect("deal_list");
    eprintln!(
        "OK deal_list count={} has_more={}",
        deals.deal.len(),
        deals.has_more
    );

    let orders = client
        .order_list(ProtoOaOrderListReq {
            payload_type: Some(ProtoOaOrderListReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: account_id,
            from_timestamp: Some(from_week),
            to_timestamp: Some(to_ts),
        })
        .await
        .expect("order_list");
    eprintln!(
        "OK order_list count={} has_more={}",
        orders.order.len(),
        orders.has_more
    );

    let cash = client
        .cash_flow_history_list(ProtoOaCashFlowHistoryListReq {
            payload_type: Some(ProtoOaCashFlowHistoryListReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: account_id,
            from_timestamp: from_week,
            to_timestamp: to_ts,
        })
        .await
        .expect("cash_flow_history_list");
    eprintln!(
        "OK cash_flow_history_list count={}",
        cash.deposit_withdraw.len()
    );

    let mc = client
        .margin_call_list(account_id)
        .await
        .expect("margin_call_list");
    eprintln!("OK margin_call_list count={}", mc.margin_call.len());

    let pnl = client
        .position_unrealized_pnl(account_id)
        .await
        .expect("position_unrealized_pnl");
    eprintln!(
        "OK position_unrealized_pnl count={}",
        pnl.position_unrealized_pn_l.len()
    );

    if let Some(leverage_id) = full.symbol[0].leverage_id {
        let lev = client
            .dynamic_leverage_by_id(ProtoOaGetDynamicLeverageByIdReq {
                payload_type: Some(ProtoOaGetDynamicLeverageByIdReq::PAYLOAD_TYPE as i32),
                ctid_trader_account_id: account_id,
                leverage_id,
            })
            .await
            .expect("dynamic_leverage_by_id");
        eprintln!(
            "OK dynamic_leverage_by_id id={} tiers={}",
            lev.leverage.leverage_id,
            lev.leverage.tiers.len()
        );
    } else {
        eprintln!("skip dynamic_leverage_by_id: leverage_id отсутствует");
    }

    // Зависимые GET — только если есть данные (иначе нечего запрашивать).
    let position_id = reconcile
        .position
        .first()
        .map(|p| p.position_id)
        .or_else(|| deals.deal.first().map(|d| d.position_id));
    if let Some(position_id) = position_id {
        let by_pos = client
            .deal_list_by_position_id(ProtoOaDealListByPositionIdReq {
                payload_type: Some(ProtoOaDealListByPositionIdReq::PAYLOAD_TYPE as i32),
                ctid_trader_account_id: account_id,
                position_id,
                from_timestamp: None,
                to_timestamp: None,
            })
            .await
            .expect("deal_list_by_position_id");
        eprintln!(
            "OK deal_list_by_position_id position_id={position_id} deals={}",
            by_pos.deal.len()
        );

        let orders_by_pos = client
            .order_list_by_position_id(ProtoOaOrderListByPositionIdReq {
                payload_type: Some(ProtoOaOrderListByPositionIdReq::PAYLOAD_TYPE as i32),
                ctid_trader_account_id: account_id,
                position_id,
                from_timestamp: None,
                to_timestamp: None,
            })
            .await
            .expect("order_list_by_position_id");
        eprintln!(
            "OK order_list_by_position_id position_id={position_id} orders={}",
            orders_by_pos.order.len()
        );
    } else {
        eprintln!("skip deal/order_list_by_position_id: нет position_id");
    }

    let order_id = orders
        .order
        .first()
        .map(|o| o.order_id)
        .or_else(|| reconcile.order.first().map(|o| o.order_id))
        .or_else(|| deals.deal.first().map(|d| d.order_id));
    if let Some(order_id) = order_id {
        let details = client
            .order_details(ProtoOaOrderDetailsReq {
                payload_type: Some(ProtoOaOrderDetailsReq::PAYLOAD_TYPE as i32),
                ctid_trader_account_id: account_id,
                order_id,
            })
            .await
            .expect("order_details");
        eprintln!(
            "OK order_details order_id={order_id} deals={}",
            details.deal.len()
        );
    } else {
        eprintln!("skip order_details: нет order_id");
    }

    if let Some(deal) = deals.deal.first() {
        let offsets = client
            .deal_offset_list(ProtoOaDealOffsetListReq {
                payload_type: Some(ProtoOaDealOffsetListReq::PAYLOAD_TYPE as i32),
                ctid_trader_account_id: account_id,
                deal_id: deal.deal_id,
            })
            .await
            .expect("deal_offset_list");
        eprintln!(
            "OK deal_offset_list deal_id={} offset_by={} offsetting={}",
            deal.deal_id,
            offsets.offset_by.len(),
            offsets.offsetting.len()
        );
    } else {
        eprintln!("skip deal_offset_list: нет deals");
    }

    client.close().await;
    eprintln!("OK live_all_get_requests завершён");
}
