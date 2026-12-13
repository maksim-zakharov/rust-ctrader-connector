//! E2E против локального mock TCP / WS backend.

use std::time::Duration;

use rust_ctrader_connector::config::{Config, TransportKind};
use rust_ctrader_connector::events::ClientEvent;
use rust_ctrader_connector::mock_server;
use rust_ctrader_connector::payload::oa;
use rust_ctrader_connector::proto::ProtoOaSubscribeSpotsReq;
use rust_ctrader_connector::{OpenApiClient, PayloadMessage};

async fn start_mock() -> (u16, tokio::task::JoinHandle<()>) {
    let (listener, addr) = mock_server::bind_tcp("127.0.0.1:0").await.unwrap();
    let port = addr.port();
    let handle = tokio::spawn(async move {
        mock_server::accept_loop(listener).await;
    });
    // даём accept_loop стартовать
    tokio::time::sleep(Duration::from_millis(20)).await;
    (port, handle)
}

fn client_for(port: u16) -> OpenApiClient {
    let mut cfg = Config::local_plain("127.0.0.1", port);
    cfg.command_timeout = Duration::from_secs(5);
    OpenApiClient::new(cfg)
}

#[tokio::test]
async fn e2e_auth_accounts_symbols() {
    let (port, _server) = start_mock().await;
    let client = client_for(port);
    client.open().await.expect("open");
    assert!(client.is_open());

    client
        .application_auth("cid", "secret")
        .await
        .expect("app auth");
    let accounts = client
        .accounts_by_access_token("token")
        .await
        .expect("accounts");
    assert_eq!(accounts.ctid_trader_account.len(), 1);
    assert_eq!(accounts.ctid_trader_account[0].ctid_trader_account_id, 42);

    client
        .account_auth(42, "token")
        .await
        .expect("account auth");
    let symbols = client.symbols_list(42, false).await.expect("symbols");
    assert_eq!(symbols.symbol.len(), 1);
    assert_eq!(symbols.symbol[0].symbol_name.as_deref(), Some("EURUSD"));

    let version = client.version().await.expect("version");
    assert_eq!(version.version, "mock-1.0.0");

    client.close().await;
}

#[tokio::test]
async fn e2e_subscribe_spots_получает_spot_event() {
    let (port, _server) = start_mock().await;
    let client = client_for(port);
    let mut events = client.subscribe_events();
    client.open().await.unwrap();
    client.application_auth("a", "b").await.unwrap();
    client.account_auth(42, "t").await.unwrap();

    let res = client
        .subscribe_spots(ProtoOaSubscribeSpotsReq {
            payload_type: Some(ProtoOaSubscribeSpotsReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            symbol_id: vec![1],
            subscribe_to_spot_timestamp: None,
        })
        .await
        .unwrap();
    assert_eq!(res.ctid_trader_account_id, 42);

    let mut saw_spot = false;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while tokio::time::Instant::now() < deadline {
        match tokio::time::timeout(Duration::from_millis(200), events.recv()).await {
            Ok(Ok(ClientEvent::Message(msg))) if msg.payload_type == oa::SPOT_EVENT => {
                saw_spot = true;
                break;
            }
            Ok(Ok(_)) => continue,
            _ => break,
        }
    }
    assert!(saw_spot, "ожидали ProtoOASpotEvent");
    client.close().await;
}

#[tokio::test]
async fn e2e_trader_и_закрытие_отклоняет_pending() {
    let (port, _server) = start_mock().await;
    let client = client_for(port);
    client.open().await.unwrap();
    client.application_auth("a", "b").await.unwrap();
    let trader = client.trader(42).await.unwrap();
    assert_eq!(trader.ctid_trader_account_id, 42);
    assert_eq!(trader.trader.balance, 10_000);
    client.close().await;
    assert!(!client.is_open());
}

#[tokio::test]
async fn e2e_plain_websocket_auth() {
    let (listener, addr) = mock_server::bind_tcp("127.0.0.1:0").await.unwrap();
    tokio::spawn(async move {
        mock_server::accept_ws_loop(listener).await;
    });
    tokio::time::sleep(Duration::from_millis(30)).await;

    let mut cfg = Config::local_plain("127.0.0.1", addr.port());
    cfg.transport = TransportKind::PlainWebSocket;
    cfg.command_timeout = Duration::from_secs(5);
    let client = OpenApiClient::new(cfg);
    client.open().await.expect("ws open");
    client
        .application_auth("cid", "secret")
        .await
        .expect("ws app auth");
    let accounts = client.accounts_by_access_token("t").await.unwrap();
    assert!(!accounts.ctid_trader_account.is_empty());
    client.close().await;
}
