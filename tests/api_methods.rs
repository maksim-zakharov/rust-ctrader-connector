//! Покрытие публичных typed API методов через mock backend.

use std::time::Duration;

use rust_ctrader_connector::config::Config;
use rust_ctrader_connector::mock_server;
use rust_ctrader_connector::payload::PayloadMessage;
use rust_ctrader_connector::proto::*;
use rust_ctrader_connector::OpenApiClient;

async fn open_authed() -> OpenApiClient {
    let (listener, addr) = mock_server::bind_tcp("127.0.0.1:0").await.unwrap();
    tokio::spawn(async move {
        mock_server::accept_loop(listener).await;
    });
    tokio::time::sleep(Duration::from_millis(20)).await;
    let mut cfg = Config::local_plain("127.0.0.1", addr.port());
    cfg.command_timeout = Duration::from_secs(5);
    let client = OpenApiClient::new(cfg);
    client.open().await.unwrap();
    client.application_auth("cid", "sec").await.unwrap();
    client.account_auth(42, "tok").await.unwrap();
    client
}

#[tokio::test]
async fn все_основные_typed_методы() {
    let client = open_authed().await;

    client.version().await.unwrap();
    client.accounts_by_access_token("tok").await.unwrap();
    client.refresh_token_protobuf("rt").await.unwrap();
    client.trader(42).await.unwrap();
    client.reconcile(42).await.unwrap();
    client.asset_list(42).await.unwrap();
    client.asset_class_list(42).await.unwrap();
    client.symbols_list(42, true).await.unwrap();
    client.symbol_by_id(42, vec![1]).await.unwrap();
    client
        .symbols_for_conversion(ProtoOaSymbolsForConversionReq {
            payload_type: Some(ProtoOaSymbolsForConversionReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            first_asset_id: 1,
            last_asset_id: 2,
        })
        .await
        .unwrap();
    client.symbol_category_list(42).await.unwrap();

    client
        .subscribe_spots(ProtoOaSubscribeSpotsReq {
            payload_type: Some(ProtoOaSubscribeSpotsReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            symbol_id: vec![1],
            subscribe_to_spot_timestamp: None,
        })
        .await
        .unwrap();
    client
        .unsubscribe_spots(ProtoOaUnsubscribeSpotsReq {
            payload_type: Some(ProtoOaUnsubscribeSpotsReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            symbol_id: vec![1],
        })
        .await
        .unwrap();
    client
        .subscribe_depth_quotes(ProtoOaSubscribeDepthQuotesReq {
            payload_type: Some(ProtoOaSubscribeDepthQuotesReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            symbol_id: vec![1],
        })
        .await
        .unwrap();
    client
        .unsubscribe_depth_quotes(ProtoOaUnsubscribeDepthQuotesReq {
            payload_type: Some(ProtoOaUnsubscribeDepthQuotesReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            symbol_id: vec![1],
        })
        .await
        .unwrap();
    client
        .subscribe_live_trendbar(ProtoOaSubscribeLiveTrendbarReq {
            payload_type: Some(ProtoOaSubscribeLiveTrendbarReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            period: 1,
            symbol_id: 1,
        })
        .await
        .unwrap();
    client
        .unsubscribe_live_trendbar(ProtoOaUnsubscribeLiveTrendbarReq {
            payload_type: Some(ProtoOaUnsubscribeLiveTrendbarReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            period: 1,
            symbol_id: 1,
        })
        .await
        .unwrap();
    client
        .get_trendbars(ProtoOaGetTrendbarsReq {
            payload_type: Some(ProtoOaGetTrendbarsReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            symbol_id: 1,
            period: 1,
            from_timestamp: None,
            to_timestamp: None,
            count: None,
        })
        .await
        .unwrap();
    client
        .get_tick_data(ProtoOaGetTickDataReq {
            payload_type: Some(ProtoOaGetTickDataReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            symbol_id: 1,
            r#type: 1,
            from_timestamp: None,
            to_timestamp: None,
        })
        .await
        .unwrap();

    client
        .deal_list(ProtoOaDealListReq {
            payload_type: Some(ProtoOaDealListReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            from_timestamp: Some(0),
            to_timestamp: Some(1),
            max_rows: None,
        })
        .await
        .unwrap();
    client
        .order_list(ProtoOaOrderListReq {
            payload_type: Some(ProtoOaOrderListReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            from_timestamp: None,
            to_timestamp: None,
        })
        .await
        .unwrap();
    client
        .expected_margin(ProtoOaExpectedMarginReq {
            payload_type: Some(ProtoOaExpectedMarginReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            symbol_id: 1,
            volume: vec![1000],
        })
        .await
        .unwrap();
    client
        .cash_flow_history_list(ProtoOaCashFlowHistoryListReq {
            payload_type: Some(ProtoOaCashFlowHistoryListReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            from_timestamp: 0,
            to_timestamp: 1,
        })
        .await
        .unwrap();
    client.ctid_profile_by_token("tok").await.unwrap();
    client.margin_call_list(42).await.unwrap();
    client
        .margin_call_update(ProtoOaMarginCallUpdateReq {
            payload_type: Some(ProtoOaMarginCallUpdateReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            margin_call: ProtoOaMarginCall::default(),
        })
        .await
        .unwrap();
    client
        .dynamic_leverage_by_id(ProtoOaGetDynamicLeverageByIdReq {
            payload_type: Some(ProtoOaGetDynamicLeverageByIdReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            leverage_id: 1,
        })
        .await
        .unwrap();
    client
        .deal_list_by_position_id(ProtoOaDealListByPositionIdReq {
            payload_type: Some(ProtoOaDealListByPositionIdReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            position_id: 1,
            from_timestamp: None,
            to_timestamp: None,
        })
        .await
        .unwrap();
    client
        .order_details(ProtoOaOrderDetailsReq {
            payload_type: Some(ProtoOaOrderDetailsReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            order_id: 1,
        })
        .await
        .unwrap();
    client
        .order_list_by_position_id(ProtoOaOrderListByPositionIdReq {
            payload_type: Some(ProtoOaOrderListByPositionIdReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            position_id: 1,
            from_timestamp: None,
            to_timestamp: None,
        })
        .await
        .unwrap();
    client
        .deal_offset_list(ProtoOaDealOffsetListReq {
            payload_type: Some(ProtoOaDealOffsetListReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            deal_id: 1,
        })
        .await
        .unwrap();
    client.position_unrealized_pnl(42).await.unwrap();
    client.pnl_change_subscribe(42).await.unwrap();
    client.pnl_change_unsubscribe(42).await.unwrap();
    client.account_logout(42).await.unwrap();

    client.close().await;
}

#[tokio::test]
async fn торговые_методы_возвращают_execution_event() {
    let client = open_authed().await;
    let exec = client
        .new_order(ProtoOaNewOrderReq {
            payload_type: Some(ProtoOaNewOrderReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            symbol_id: 1,
            order_type: 1,
            trade_side: 1,
            volume: 1000,
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(exec.ctid_trader_account_id, 42);

    client
        .cancel_order(ProtoOaCancelOrderReq {
            payload_type: Some(ProtoOaCancelOrderReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            order_id: 1,
        })
        .await
        .unwrap();
    client
        .close_position(ProtoOaClosePositionReq {
            payload_type: Some(ProtoOaClosePositionReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id: 42,
            position_id: 1,
            volume: 1000,
        })
        .await
        .unwrap();
    client.close().await;
}
