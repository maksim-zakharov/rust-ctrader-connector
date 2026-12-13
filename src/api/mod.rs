//! Типизированные обёртки над всеми ProtoOA*Req.

use crate::client::OpenApiClient;
use crate::error::Result;
use crate::payload::{message_payload, PayloadMessage};
use crate::proto::*;

impl OpenApiClient {
    /// ProtoOAApplicationAuthReq.
    pub async fn application_auth(
        &self,
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
    ) -> Result<ProtoOaApplicationAuthRes> {
        self.send_command(ProtoOaApplicationAuthReq {
            payload_type: Some(ProtoOaApplicationAuthReq::PAYLOAD_TYPE as i32),
            client_id: client_id.into(),
            client_secret: client_secret.into(),
        })
        .await
    }

    /// ProtoOAAccountAuthReq.
    pub async fn account_auth(
        &self,
        ctid_trader_account_id: i64,
        access_token: impl Into<String>,
    ) -> Result<ProtoOaAccountAuthRes> {
        self.send_command(ProtoOaAccountAuthReq {
            payload_type: Some(ProtoOaAccountAuthReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id,
            access_token: access_token.into(),
        })
        .await
    }

    /// ProtoOAVersionReq.
    pub async fn version(&self) -> Result<ProtoOaVersionRes> {
        self.send_command(ProtoOaVersionReq {
            payload_type: Some(ProtoOaVersionReq::PAYLOAD_TYPE as i32),
        })
        .await
    }

    /// ProtoOAGetAccountListByAccessTokenReq.
    pub async fn accounts_by_access_token(
        &self,
        access_token: impl Into<String>,
    ) -> Result<ProtoOaGetAccountListByAccessTokenRes> {
        self.send_command(ProtoOaGetAccountListByAccessTokenReq {
            payload_type: Some(ProtoOaGetAccountListByAccessTokenReq::PAYLOAD_TYPE as i32),
            access_token: access_token.into(),
        })
        .await
    }

    /// ProtoOARefreshTokenReq.
    pub async fn refresh_token_protobuf(
        &self,
        refresh_token: impl Into<String>,
    ) -> Result<ProtoOaRefreshTokenRes> {
        self.send_command(ProtoOaRefreshTokenReq {
            payload_type: Some(ProtoOaRefreshTokenReq::PAYLOAD_TYPE as i32),
            refresh_token: refresh_token.into(),
        })
        .await
    }

    /// ProtoOATraderReq.
    pub async fn trader(&self, ctid_trader_account_id: i64) -> Result<ProtoOaTraderRes> {
        self.send_command(ProtoOaTraderReq {
            payload_type: Some(ProtoOaTraderReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id,
        })
        .await
    }

    /// ProtoOAReconcileReq.
    pub async fn reconcile(&self, ctid_trader_account_id: i64) -> Result<ProtoOaReconcileRes> {
        self.send_command(ProtoOaReconcileReq {
            payload_type: Some(ProtoOaReconcileReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id,
            return_protection_orders: None,
        })
        .await
    }

    /// ProtoOAAssetListReq.
    pub async fn asset_list(&self, ctid_trader_account_id: i64) -> Result<ProtoOaAssetListRes> {
        self.send_command(ProtoOaAssetListReq {
            payload_type: Some(ProtoOaAssetListReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id,
        })
        .await
    }

    /// ProtoOAAssetClassListReq.
    pub async fn asset_class_list(
        &self,
        ctid_trader_account_id: i64,
    ) -> Result<ProtoOaAssetClassListRes> {
        self.send_command(ProtoOaAssetClassListReq {
            payload_type: Some(ProtoOaAssetClassListReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id,
        })
        .await
    }

    /// ProtoOASymbolsListReq.
    pub async fn symbols_list(
        &self,
        ctid_trader_account_id: i64,
        include_archived_symbols: bool,
    ) -> Result<ProtoOaSymbolsListRes> {
        self.send_command(ProtoOaSymbolsListReq {
            payload_type: Some(ProtoOaSymbolsListReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id,
            include_archived_symbols: Some(include_archived_symbols),
        })
        .await
    }

    /// ProtoOASymbolByIdReq.
    pub async fn symbol_by_id(
        &self,
        ctid_trader_account_id: i64,
        symbol_id: Vec<i64>,
    ) -> Result<ProtoOaSymbolByIdRes> {
        self.send_command(ProtoOaSymbolByIdReq {
            payload_type: Some(ProtoOaSymbolByIdReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id,
            symbol_id,
        })
        .await
    }

    /// ProtoOASymbolsForConversionReq.
    pub async fn symbols_for_conversion(
        &self,
        req: ProtoOaSymbolsForConversionReq,
    ) -> Result<ProtoOaSymbolsForConversionRes> {
        self.send_command(req).await
    }

    /// ProtoOASymbolCategoryListReq.
    pub async fn symbol_category_list(
        &self,
        ctid_trader_account_id: i64,
    ) -> Result<ProtoOaSymbolCategoryListRes> {
        self.send_command(ProtoOaSymbolCategoryListReq {
            payload_type: Some(ProtoOaSymbolCategoryListReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id,
        })
        .await
    }

    /// ProtoOASubscribeSpotsReq.
    pub async fn subscribe_spots(
        &self,
        req: ProtoOaSubscribeSpotsReq,
    ) -> Result<ProtoOaSubscribeSpotsRes> {
        self.send_command(req).await
    }

    /// ProtoOAUnsubscribeSpotsReq.
    pub async fn unsubscribe_spots(
        &self,
        req: ProtoOaUnsubscribeSpotsReq,
    ) -> Result<ProtoOaUnsubscribeSpotsRes> {
        self.send_command(req).await
    }

    /// ProtoOASubscribeDepthQuotesReq.
    pub async fn subscribe_depth_quotes(
        &self,
        req: ProtoOaSubscribeDepthQuotesReq,
    ) -> Result<ProtoOaSubscribeDepthQuotesRes> {
        self.send_command(req).await
    }

    /// ProtoOAUnsubscribeDepthQuotesReq.
    pub async fn unsubscribe_depth_quotes(
        &self,
        req: ProtoOaUnsubscribeDepthQuotesReq,
    ) -> Result<ProtoOaUnsubscribeDepthQuotesRes> {
        self.send_command(req).await
    }

    /// ProtoOASubscribeLiveTrendbarReq.
    pub async fn subscribe_live_trendbar(
        &self,
        req: ProtoOaSubscribeLiveTrendbarReq,
    ) -> Result<ProtoOaSubscribeLiveTrendbarRes> {
        self.send_command(req).await
    }

    /// ProtoOAUnsubscribeLiveTrendbarReq.
    pub async fn unsubscribe_live_trendbar(
        &self,
        req: ProtoOaUnsubscribeLiveTrendbarReq,
    ) -> Result<ProtoOaUnsubscribeLiveTrendbarRes> {
        self.send_command(req).await
    }

    /// ProtoOAGetTrendbarsReq.
    pub async fn get_trendbars(
        &self,
        req: ProtoOaGetTrendbarsReq,
    ) -> Result<ProtoOaGetTrendbarsRes> {
        self.send_command(req).await
    }

    /// ProtoOAGetTickDataReq.
    pub async fn get_tick_data(&self, req: ProtoOaGetTickDataReq) -> Result<ProtoOaGetTickDataRes> {
        self.send_command(req).await
    }

    /// ProtoOANewOrderReq → ExecutionEvent.
    pub async fn new_order(&self, req: ProtoOaNewOrderReq) -> Result<ProtoOaExecutionEvent> {
        let msg = self.send_command_msg(req).await?;
        crate::payload::decode_payload(message_payload(&msg))
    }

    /// ProtoOACancelOrderReq → ExecutionEvent.
    pub async fn cancel_order(&self, req: ProtoOaCancelOrderReq) -> Result<ProtoOaExecutionEvent> {
        let msg = self.send_command_msg(req).await?;
        crate::payload::decode_payload(message_payload(&msg))
    }

    /// ProtoOAAmendOrderReq → ExecutionEvent.
    pub async fn amend_order(&self, req: ProtoOaAmendOrderReq) -> Result<ProtoOaExecutionEvent> {
        let msg = self.send_command_msg(req).await?;
        crate::payload::decode_payload(message_payload(&msg))
    }

    /// ProtoOAAmendPositionSLTPReq → ExecutionEvent.
    pub async fn amend_position_sltp(
        &self,
        req: ProtoOaAmendPositionSltpReq,
    ) -> Result<ProtoOaExecutionEvent> {
        let msg = self.send_command_msg(req).await?;
        crate::payload::decode_payload(message_payload(&msg))
    }

    /// ProtoOAClosePositionReq → ExecutionEvent.
    pub async fn close_position(
        &self,
        req: ProtoOaClosePositionReq,
    ) -> Result<ProtoOaExecutionEvent> {
        let msg = self.send_command_msg(req).await?;
        crate::payload::decode_payload(message_payload(&msg))
    }

    /// ProtoOADealListReq.
    pub async fn deal_list(&self, req: ProtoOaDealListReq) -> Result<ProtoOaDealListRes> {
        self.send_command(req).await
    }

    /// ProtoOAOrderListReq.
    pub async fn order_list(&self, req: ProtoOaOrderListReq) -> Result<ProtoOaOrderListRes> {
        self.send_command(req).await
    }

    /// ProtoOAExpectedMarginReq.
    pub async fn expected_margin(
        &self,
        req: ProtoOaExpectedMarginReq,
    ) -> Result<ProtoOaExpectedMarginRes> {
        self.send_command(req).await
    }

    /// ProtoOACashFlowHistoryListReq.
    pub async fn cash_flow_history_list(
        &self,
        req: ProtoOaCashFlowHistoryListReq,
    ) -> Result<ProtoOaCashFlowHistoryListRes> {
        self.send_command(req).await
    }

    /// ProtoOAGetCtidProfileByTokenReq.
    pub async fn ctid_profile_by_token(
        &self,
        access_token: impl Into<String>,
    ) -> Result<ProtoOaGetCtidProfileByTokenRes> {
        self.send_command(ProtoOaGetCtidProfileByTokenReq {
            payload_type: Some(ProtoOaGetCtidProfileByTokenReq::PAYLOAD_TYPE as i32),
            access_token: access_token.into(),
        })
        .await
    }

    /// ProtoOAAccountLogoutReq.
    pub async fn account_logout(
        &self,
        ctid_trader_account_id: i64,
    ) -> Result<ProtoOaAccountLogoutRes> {
        self.send_command(ProtoOaAccountLogoutReq {
            payload_type: Some(ProtoOaAccountLogoutReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id,
        })
        .await
    }

    /// ProtoOAMarginCallListReq.
    pub async fn margin_call_list(
        &self,
        ctid_trader_account_id: i64,
    ) -> Result<ProtoOaMarginCallListRes> {
        self.send_command(ProtoOaMarginCallListReq {
            payload_type: Some(ProtoOaMarginCallListReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id,
        })
        .await
    }

    /// ProtoOAMarginCallUpdateReq.
    pub async fn margin_call_update(
        &self,
        req: ProtoOaMarginCallUpdateReq,
    ) -> Result<ProtoOaMarginCallUpdateRes> {
        self.send_command(req).await
    }

    /// ProtoOAGetDynamicLeverageByIDReq.
    pub async fn dynamic_leverage_by_id(
        &self,
        req: ProtoOaGetDynamicLeverageByIdReq,
    ) -> Result<ProtoOaGetDynamicLeverageByIdRes> {
        self.send_command(req).await
    }

    /// ProtoOADealListByPositionIdReq.
    pub async fn deal_list_by_position_id(
        &self,
        req: ProtoOaDealListByPositionIdReq,
    ) -> Result<ProtoOaDealListByPositionIdRes> {
        self.send_command(req).await
    }

    /// ProtoOAOrderDetailsReq.
    pub async fn order_details(
        &self,
        req: ProtoOaOrderDetailsReq,
    ) -> Result<ProtoOaOrderDetailsRes> {
        self.send_command(req).await
    }

    /// ProtoOAOrderListByPositionIdReq.
    pub async fn order_list_by_position_id(
        &self,
        req: ProtoOaOrderListByPositionIdReq,
    ) -> Result<ProtoOaOrderListByPositionIdRes> {
        self.send_command(req).await
    }

    /// ProtoOADealOffsetListReq.
    pub async fn deal_offset_list(
        &self,
        req: ProtoOaDealOffsetListReq,
    ) -> Result<ProtoOaDealOffsetListRes> {
        self.send_command(req).await
    }

    /// ProtoOAGetPositionUnrealizedPnLReq.
    pub async fn position_unrealized_pnl(
        &self,
        ctid_trader_account_id: i64,
    ) -> Result<ProtoOaGetPositionUnrealizedPnLRes> {
        self.send_command(ProtoOaGetPositionUnrealizedPnLReq {
            payload_type: Some(ProtoOaGetPositionUnrealizedPnLReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id,
        })
        .await
    }

    /// ProtoOAv1PnLChangeSubscribeReq.
    pub async fn pnl_change_subscribe(
        &self,
        ctid_trader_account_id: i64,
    ) -> Result<ProtoOAv1PnLChangeSubscribeRes> {
        self.send_command(ProtoOAv1PnLChangeSubscribeReq {
            payload_type: Some(ProtoOAv1PnLChangeSubscribeReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id,
        })
        .await
    }

    /// ProtoOAv1PnLChangeUnSubscribeReq.
    pub async fn pnl_change_unsubscribe(
        &self,
        ctid_trader_account_id: i64,
    ) -> Result<ProtoOAv1PnLChangeUnSubscribeRes> {
        self.send_command(ProtoOAv1PnLChangeUnSubscribeReq {
            payload_type: Some(ProtoOAv1PnLChangeUnSubscribeReq::PAYLOAD_TYPE as i32),
            ctid_trader_account_id,
        })
        .await
    }
}
