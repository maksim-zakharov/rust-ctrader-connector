//! In-process / standalone mock cTrader Open API (plain TCP + WS).

use std::net::SocketAddr;
use std::sync::Arc;

use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use prost::Message;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tokio_util::codec::{FramedRead, FramedWrite};

use crate::error::{Error, Result};
use crate::framing::LengthPrefixCodec;
use crate::payload::{self, encode_proto_message, message_payload};
use crate::proto::*;

/// Запускает plain TCP mock на `addr`.
pub async fn run_tcp(addr: &str) -> Result<()> {
    let listener = TcpListener::bind(addr)
        .await
        .map_err(|e| Error::transport(e.to_string()))?;
    tracing::info!(%addr, "mock TCP слушает");
    accept_loop(listener).await;
    Ok(())
}

/// Биндит listener и возвращает фактический адрес (для e2e).
pub async fn bind_tcp(addr: &str) -> Result<(TcpListener, SocketAddr)> {
    let listener = TcpListener::bind(addr)
        .await
        .map_err(|e| Error::transport(e.to_string()))?;
    let local = listener
        .local_addr()
        .map_err(|e| Error::transport(e.to_string()))?;
    Ok((listener, local))
}

/// Accept loop для TCP.
pub async fn accept_loop(listener: TcpListener) {
    while let Ok((stream, _)) = listener.accept().await {
        tokio::spawn(async move {
            let _ = handle_tcp_client(stream).await;
        });
    }
}

/// Accept loop для WebSocket (тот же handler сообщений).
pub async fn accept_ws_loop(listener: TcpListener) {
    while let Ok((stream, _)) = listener.accept().await {
        tokio::spawn(async move {
            let _ = handle_ws_client(stream).await;
        });
    }
}

async fn handle_tcp_client(stream: TcpStream) -> Result<()> {
    let (reader, writer) = tokio::io::split(stream);
    let mut framed_read = FramedRead::new(reader, LengthPrefixCodec::new());
    let mut framed_write = FramedWrite::new(writer, LengthPrefixCodec::new());

    while let Some(frame) = framed_read.next().await {
        let frame = frame?;
        let responses = handle_proto_bytes(&frame)?;
        for resp in responses {
            framed_write
                .send(Bytes::from(resp))
                .await
                .map_err(|e| Error::transport(e.to_string()))?;
        }
    }
    Ok(())
}

async fn handle_ws_client(stream: TcpStream) -> Result<()> {
    let ws = accept_async(stream)
        .await
        .map_err(|e| Error::transport(e.to_string()))?;
    let (mut sink, mut stream) = ws.split();
    while let Some(msg) = stream.next().await {
        let msg = msg.map_err(|e| Error::transport(e.to_string()))?;
        match msg {
            WsMessage::Binary(data) => {
                let responses = handle_proto_bytes(&data)?;
                for resp in responses {
                    sink.send(WsMessage::Binary(Bytes::from(resp)))
                        .await
                        .map_err(|e| Error::transport(e.to_string()))?;
                }
            }
            WsMessage::Close(_) => break,
            _ => {}
        }
    }
    Ok(())
}

/// Обрабатывает один ProtoMessage и возвращает ответные кадры (без length prefix).
pub fn handle_proto_bytes(bytes: &[u8]) -> Result<Vec<Vec<u8>>> {
    let msg = payload::decode_proto_message(bytes)?;
    let client_msg_id = payload::message_client_msg_id(&msg)
        .unwrap_or("")
        .to_string();
    let body = message_payload(&msg);

    if msg.payload_type == payload::common::HEARTBEAT_EVENT {
        return Ok(vec![]);
    }

    match msg.payload_type {
        payload::oa::APPLICATION_AUTH_REQ => Ok(vec![encode_res(
            payload::oa::APPLICATION_AUTH_RES,
            &ProtoOaApplicationAuthRes {
                payload_type: Some(payload::oa::APPLICATION_AUTH_RES as i32),
            },
            &client_msg_id,
        )?]),
        payload::oa::ACCOUNT_AUTH_REQ => {
            let req =
                ProtoOaAccountAuthReq::decode(body).map_err(|e| Error::Decode(e.to_string()))?;
            Ok(vec![encode_res(
                payload::oa::ACCOUNT_AUTH_RES,
                &ProtoOaAccountAuthRes {
                    payload_type: Some(payload::oa::ACCOUNT_AUTH_RES as i32),
                    ctid_trader_account_id: req.ctid_trader_account_id,
                },
                &client_msg_id,
            )?])
        }
        payload::oa::VERSION_REQ => Ok(vec![encode_res(
            payload::oa::VERSION_RES,
            &ProtoOaVersionRes {
                payload_type: Some(payload::oa::VERSION_RES as i32),
                version: "mock-1.0.0".into(),
            },
            &client_msg_id,
        )?]),
        payload::oa::GET_ACCOUNTS_BY_ACCESS_TOKEN_REQ => Ok(vec![encode_res(
            payload::oa::GET_ACCOUNTS_BY_ACCESS_TOKEN_RES,
            &ProtoOaGetAccountListByAccessTokenRes {
                payload_type: Some(payload::oa::GET_ACCOUNTS_BY_ACCESS_TOKEN_RES as i32),
                access_token: "mock".into(),
                permission_scope: Some(0),
                ctid_trader_account: vec![ProtoOaCtidTraderAccount {
                    ctid_trader_account_id: 42,
                    is_live: Some(false),
                    trader_login: Some(1001),
                    last_closing_deal_timestamp: None,
                    last_balance_update_timestamp: None,
                    broker_title_short: Some("MockBroker".into()),
                }],
            },
            &client_msg_id,
        )?]),
        payload::oa::SYMBOLS_LIST_REQ => {
            let req =
                ProtoOaSymbolsListReq::decode(body).map_err(|e| Error::Decode(e.to_string()))?;
            Ok(vec![encode_res(
                payload::oa::SYMBOLS_LIST_RES,
                &ProtoOaSymbolsListRes {
                    payload_type: Some(payload::oa::SYMBOLS_LIST_RES as i32),
                    ctid_trader_account_id: req.ctid_trader_account_id,
                    symbol: vec![ProtoOaLightSymbol {
                        symbol_id: 1,
                        symbol_name: Some("EURUSD".into()),
                        enabled: Some(true),
                        base_asset_id: None,
                        quote_asset_id: None,
                        symbol_category_id: None,
                        description: None,
                        sorting_number: None,
                    }],
                    archived_symbol: vec![],
                },
                &client_msg_id,
            )?])
        }
        payload::oa::SUBSCRIBE_SPOTS_REQ => {
            let req =
                ProtoOaSubscribeSpotsReq::decode(body).map_err(|e| Error::Decode(e.to_string()))?;
            let ack = encode_res(
                payload::oa::SUBSCRIBE_SPOTS_RES,
                &ProtoOaSubscribeSpotsRes {
                    payload_type: Some(payload::oa::SUBSCRIBE_SPOTS_RES as i32),
                    ctid_trader_account_id: req.ctid_trader_account_id,
                },
                &client_msg_id,
            )?;
            let spot = encode_res(
                payload::oa::SPOT_EVENT,
                &ProtoOaSpotEvent {
                    payload_type: Some(payload::oa::SPOT_EVENT as i32),
                    ctid_trader_account_id: req.ctid_trader_account_id,
                    symbol_id: req.symbol_id.first().copied().unwrap_or(1),
                    bid: Some(110_000),
                    ask: Some(120_000),
                    trendbar: vec![],
                    session_close: None,
                    timestamp: Some(1),
                },
                "",
            )?;
            Ok(vec![ack, spot])
        }
        payload::oa::TRADER_REQ => {
            let req = ProtoOaTraderReq::decode(body).map_err(|e| Error::Decode(e.to_string()))?;
            Ok(vec![encode_res(
                payload::oa::TRADER_RES,
                &ProtoOaTraderRes {
                    payload_type: Some(payload::oa::TRADER_RES as i32),
                    ctid_trader_account_id: req.ctid_trader_account_id,
                    trader: ProtoOaTrader {
                        ctid_trader_account_id: req.ctid_trader_account_id,
                        balance: 10_000,
                        deposit_asset_id: 1,
                        ..Default::default()
                    },
                },
                &client_msg_id,
            )?])
        }
        // Универсальный ответ по таблице Req → Res.
        req_pt if req_to_res(req_pt).is_some() => {
            let res_pt = req_to_res(req_pt).unwrap();
            let account_id = extract_account_id(body).unwrap_or(42);
            Ok(vec![encode_generic_res(
                res_pt,
                account_id,
                &client_msg_id,
            )?])
        }
        other => Ok(vec![encode_res(
            payload::oa::ERROR_RES,
            &ProtoOaErrorRes {
                payload_type: Some(payload::oa::ERROR_RES as i32),
                ctid_trader_account_id: None,
                error_code: "UNSUPPORTED_MESSAGE".into(),
                description: Some(format!("mock: unsupported payloadType {other}")),
                maintenance_end_timestamp: None,
                retry_after: None,
            },
            &client_msg_id,
        )?]),
    }
}

/// Карта ProtoOA*Req → ответный payloadType.
fn req_to_res(req_pt: u32) -> Option<u32> {
    use payload::oa::*;
    Some(match req_pt {
        NEW_ORDER_REQ
        | CANCEL_ORDER_REQ
        | AMEND_ORDER_REQ
        | AMEND_POSITION_SLTP_REQ
        | CLOSE_POSITION_REQ => EXECUTION_EVENT,
        ASSET_LIST_REQ => ASSET_LIST_RES,
        SYMBOLS_LIST_REQ => SYMBOLS_LIST_RES,
        SYMBOL_BY_ID_REQ => SYMBOL_BY_ID_RES,
        SYMBOLS_FOR_CONVERSION_REQ => SYMBOLS_FOR_CONVERSION_RES,
        ASSET_CLASS_LIST_REQ => ASSET_CLASS_LIST_RES,
        TRADER_REQ => TRADER_RES,
        RECONCILE_REQ => RECONCILE_RES,
        SUBSCRIBE_SPOTS_REQ => SUBSCRIBE_SPOTS_RES,
        UNSUBSCRIBE_SPOTS_REQ => UNSUBSCRIBE_SPOTS_RES,
        DEAL_LIST_REQ => DEAL_LIST_RES,
        ORDER_LIST_REQ => ORDER_LIST_RES,
        EXPECTED_MARGIN_REQ => EXPECTED_MARGIN_RES,
        CASH_FLOW_HISTORY_LIST_REQ => CASH_FLOW_HISTORY_LIST_RES,
        GET_TICKDATA_REQ => GET_TICKDATA_RES,
        GET_ACCOUNTS_BY_ACCESS_TOKEN_REQ => GET_ACCOUNTS_BY_ACCESS_TOKEN_RES,
        GET_CTID_PROFILE_BY_TOKEN_REQ => GET_CTID_PROFILE_BY_TOKEN_RES,
        SUBSCRIBE_DEPTH_QUOTES_REQ => SUBSCRIBE_DEPTH_QUOTES_RES,
        UNSUBSCRIBE_DEPTH_QUOTES_REQ => UNSUBSCRIBE_DEPTH_QUOTES_RES,
        SYMBOL_CATEGORY_REQ => SYMBOL_CATEGORY_RES,
        ACCOUNT_LOGOUT_REQ => ACCOUNT_LOGOUT_RES,
        SUBSCRIBE_LIVE_TRENDBAR_REQ => SUBSCRIBE_LIVE_TRENDBAR_RES,
        UNSUBSCRIBE_LIVE_TRENDBAR_REQ => UNSUBSCRIBE_LIVE_TRENDBAR_RES,
        GET_TRENDBARS_REQ => GET_TRENDBARS_RES,
        MARGIN_CALL_LIST_REQ => MARGIN_CALL_LIST_RES,
        MARGIN_CALL_UPDATE_REQ => MARGIN_CALL_UPDATE_RES,
        REFRESH_TOKEN_REQ => REFRESH_TOKEN_RES,
        GET_DYNAMIC_LEVERAGE_REQ => GET_DYNAMIC_LEVERAGE_RES,
        DEAL_LIST_BY_POSITION_ID_REQ => DEAL_LIST_BY_POSITION_ID_RES,
        ORDER_DETAILS_REQ => ORDER_DETAILS_RES,
        ORDER_LIST_BY_POSITION_ID_REQ => ORDER_LIST_BY_POSITION_ID_RES,
        DEAL_OFFSET_LIST_REQ => DEAL_OFFSET_LIST_RES,
        GET_POSITION_UNREALIZED_PNL_REQ => GET_POSITION_UNREALIZED_PNL_RES,
        V1_PNL_CHANGE_SUBSCRIBE_REQ => V1_PNL_CHANGE_SUBSCRIBE_RES,
        V1_PNL_CHANGE_UN_SUBSCRIBE_REQ => V1_PNL_CHANGE_UN_SUBSCRIBE_RES,
        APPLICATION_AUTH_REQ => APPLICATION_AUTH_RES,
        ACCOUNT_AUTH_REQ => ACCOUNT_AUTH_RES,
        VERSION_REQ => VERSION_RES,
        _ => return None,
    })
}

fn extract_account_id(body: &[u8]) -> Option<i64> {
    if let Ok(r) = ProtoOaAssetListReq::decode(body) {
        return Some(r.ctid_trader_account_id);
    }
    None
}

fn encode_generic_res(res_pt: u32, account_id: i64, client_msg_id: &str) -> Result<Vec<u8>> {
    match res_pt {
        payload::oa::ASSET_LIST_RES => encode_res(
            res_pt,
            &ProtoOaAssetListRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                asset: vec![],
            },
            client_msg_id,
        ),
        payload::oa::ASSET_CLASS_LIST_RES => encode_res(
            res_pt,
            &ProtoOaAssetClassListRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                asset_class: vec![],
            },
            client_msg_id,
        ),
        payload::oa::SYMBOL_BY_ID_RES => encode_res(
            res_pt,
            &ProtoOaSymbolByIdRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                symbol: vec![],
                archived_symbol: vec![],
            },
            client_msg_id,
        ),
        payload::oa::SYMBOLS_FOR_CONVERSION_RES => encode_res(
            res_pt,
            &ProtoOaSymbolsForConversionRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                symbol: vec![],
            },
            client_msg_id,
        ),
        payload::oa::SYMBOL_CATEGORY_RES => encode_res(
            res_pt,
            &ProtoOaSymbolCategoryListRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                symbol_category: vec![],
            },
            client_msg_id,
        ),
        payload::oa::RECONCILE_RES => encode_res(
            res_pt,
            &ProtoOaReconcileRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                position: vec![],
                order: vec![],
            },
            client_msg_id,
        ),
        payload::oa::SUBSCRIBE_SPOTS_RES => encode_res(
            res_pt,
            &ProtoOaSubscribeSpotsRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
            },
            client_msg_id,
        ),
        payload::oa::UNSUBSCRIBE_SPOTS_RES => encode_res(
            res_pt,
            &ProtoOaUnsubscribeSpotsRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
            },
            client_msg_id,
        ),
        payload::oa::SUBSCRIBE_DEPTH_QUOTES_RES => encode_res(
            res_pt,
            &ProtoOaSubscribeDepthQuotesRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
            },
            client_msg_id,
        ),
        payload::oa::UNSUBSCRIBE_DEPTH_QUOTES_RES => encode_res(
            res_pt,
            &ProtoOaUnsubscribeDepthQuotesRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
            },
            client_msg_id,
        ),
        payload::oa::SUBSCRIBE_LIVE_TRENDBAR_RES => encode_res(
            res_pt,
            &ProtoOaSubscribeLiveTrendbarRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
            },
            client_msg_id,
        ),
        payload::oa::UNSUBSCRIBE_LIVE_TRENDBAR_RES => encode_res(
            res_pt,
            &ProtoOaUnsubscribeLiveTrendbarRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
            },
            client_msg_id,
        ),
        payload::oa::GET_TRENDBARS_RES => encode_res(
            res_pt,
            &{
                #[allow(deprecated)]
                ProtoOaGetTrendbarsRes {
                    payload_type: Some(res_pt as i32),
                    ctid_trader_account_id: account_id,
                    period: 0,
                    timestamp: None,
                    trendbar: vec![],
                    symbol_id: None,
                    has_more: Some(false),
                }
            },
            client_msg_id,
        ),
        payload::oa::GET_TICKDATA_RES => encode_res(
            res_pt,
            &ProtoOaGetTickDataRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                tick_data: vec![],
                has_more: false,
            },
            client_msg_id,
        ),
        payload::oa::DEAL_LIST_RES => encode_res(
            res_pt,
            &ProtoOaDealListRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                deal: vec![],
                has_more: false,
            },
            client_msg_id,
        ),
        payload::oa::ORDER_LIST_RES => encode_res(
            res_pt,
            &ProtoOaOrderListRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                order: vec![],
                has_more: false,
            },
            client_msg_id,
        ),
        payload::oa::EXPECTED_MARGIN_RES => encode_res(
            res_pt,
            &ProtoOaExpectedMarginRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                margin: vec![],
                money_digits: None,
            },
            client_msg_id,
        ),
        payload::oa::CASH_FLOW_HISTORY_LIST_RES => encode_res(
            res_pt,
            &ProtoOaCashFlowHistoryListRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                deposit_withdraw: vec![],
            },
            client_msg_id,
        ),
        payload::oa::GET_CTID_PROFILE_BY_TOKEN_RES => encode_res(
            res_pt,
            &ProtoOaGetCtidProfileByTokenRes {
                payload_type: Some(res_pt as i32),
                profile: ProtoOaCtidProfile { user_id: 1 },
            },
            client_msg_id,
        ),
        payload::oa::ACCOUNT_LOGOUT_RES => encode_res(
            res_pt,
            &ProtoOaAccountLogoutRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
            },
            client_msg_id,
        ),
        payload::oa::MARGIN_CALL_LIST_RES => encode_res(
            res_pt,
            &ProtoOaMarginCallListRes {
                payload_type: Some(res_pt as i32),
                margin_call: vec![],
            },
            client_msg_id,
        ),
        payload::oa::MARGIN_CALL_UPDATE_RES => encode_res(
            res_pt,
            &ProtoOaMarginCallUpdateRes {
                payload_type: Some(res_pt as i32),
            },
            client_msg_id,
        ),
        payload::oa::REFRESH_TOKEN_RES => encode_res(
            res_pt,
            &ProtoOaRefreshTokenRes {
                payload_type: Some(res_pt as i32),
                access_token: "new-access".into(),
                token_type: "bearer".into(),
                expires_in: 3600,
                refresh_token: "new-refresh".into(),
            },
            client_msg_id,
        ),
        payload::oa::GET_DYNAMIC_LEVERAGE_RES => encode_res(
            res_pt,
            &ProtoOaGetDynamicLeverageByIdRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                leverage: ProtoOaDynamicLeverage {
                    leverage_id: 1,
                    tiers: vec![],
                },
            },
            client_msg_id,
        ),
        payload::oa::DEAL_LIST_BY_POSITION_ID_RES => encode_res(
            res_pt,
            &ProtoOaDealListByPositionIdRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                deal: vec![],
                has_more: false,
            },
            client_msg_id,
        ),
        payload::oa::ORDER_DETAILS_RES => encode_res(
            res_pt,
            &ProtoOaOrderDetailsRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                order: ProtoOaOrder::default(),
                deal: vec![],
            },
            client_msg_id,
        ),
        payload::oa::ORDER_LIST_BY_POSITION_ID_RES => encode_res(
            res_pt,
            &ProtoOaOrderListByPositionIdRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                order: vec![],
                has_more: false,
            },
            client_msg_id,
        ),
        payload::oa::DEAL_OFFSET_LIST_RES => encode_res(
            res_pt,
            &ProtoOaDealOffsetListRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                offset_by: vec![],
                offsetting: vec![],
            },
            client_msg_id,
        ),
        payload::oa::GET_POSITION_UNREALIZED_PNL_RES => encode_res(
            res_pt,
            &ProtoOaGetPositionUnrealizedPnLRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                position_unrealized_pn_l: vec![],
                money_digits: 8,
            },
            client_msg_id,
        ),
        payload::oa::V1_PNL_CHANGE_SUBSCRIBE_RES => encode_res(
            res_pt,
            &ProtoOAv1PnLChangeSubscribeRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
            },
            client_msg_id,
        ),
        payload::oa::V1_PNL_CHANGE_UN_SUBSCRIBE_RES => encode_res(
            res_pt,
            &ProtoOAv1PnLChangeUnSubscribeRes {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
            },
            client_msg_id,
        ),
        payload::oa::EXECUTION_EVENT => encode_res(
            res_pt,
            &ProtoOaExecutionEvent {
                payload_type: Some(res_pt as i32),
                ctid_trader_account_id: account_id,
                execution_type: 0,
                position: None,
                order: None,
                deal: None,
                bonus_deposit_withdraw: None,
                deposit_withdraw: None,
                error_code: None,
                is_server_event: None,
            },
            client_msg_id,
        ),
        _ => encode_res(
            payload::oa::ERROR_RES,
            &ProtoOaErrorRes {
                payload_type: Some(payload::oa::ERROR_RES as i32),
                ctid_trader_account_id: Some(account_id),
                error_code: "UNSUPPORTED_MESSAGE".into(),
                description: Some(format!("mock: no stub for res {res_pt}")),
                maintenance_end_timestamp: None,
                retry_after: None,
            },
            client_msg_id,
        ),
    }
}

fn encode_res<M: Message>(payload_type: u32, msg: &M, client_msg_id: &str) -> Result<Vec<u8>> {
    let mut payload = Vec::new();
    msg.encode(&mut payload)
        .map_err(|e| Error::Encode(e.to_string()))?;
    encode_proto_message(
        payload_type,
        &payload,
        if client_msg_id.is_empty() {
            None
        } else {
            Some(client_msg_id)
        },
    )
}

/// Читает ровно один length-prefixed кадр.
pub async fn read_one_frame(stream: &mut TcpStream) -> Result<Vec<u8>> {
    let mut len_buf = [0u8; 4];
    stream
        .read_exact(&mut len_buf)
        .await
        .map_err(|e| Error::transport(e.to_string()))?;
    let len = u32::from_be_bytes(len_buf) as usize;
    let mut body = vec![0u8; len];
    stream
        .read_exact(&mut body)
        .await
        .map_err(|e| Error::transport(e.to_string()))?;
    Ok(body)
}

/// Пишет length-prefixed кадр.
pub async fn write_frame(stream: &mut TcpStream, payload: &[u8]) -> Result<()> {
    let frame = crate::framing::encode_frame(payload)?;
    stream
        .write_all(&frame)
        .await
        .map_err(|e| Error::transport(e.to_string()))?;
    Ok(())
}

/// Состояние shared для расширенных сценариев.
#[derive(Default)]
pub struct MockState {
    /// Счётчик auth.
    pub app_auths: std::sync::atomic::AtomicUsize,
}

/// Обёртка Arc.
pub type SharedMockState = Arc<MockState>;
