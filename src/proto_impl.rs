//! Реализации PayloadMessage для сгенерированных prost-типов.

use crate::payload::{self, PayloadMessage};
use crate::proto::*;

macro_rules! impl_payload {
    ($ty:ty, $code:expr) => {
        impl PayloadMessage for $ty {
            const PAYLOAD_TYPE: u32 = $code;
        }
    };
}

impl_payload!(ProtoHeartbeatEvent, payload::common::HEARTBEAT_EVENT);
impl_payload!(ProtoErrorRes, payload::common::ERROR_RES);

impl_payload!(ProtoOaApplicationAuthReq, payload::oa::APPLICATION_AUTH_REQ);
impl_payload!(ProtoOaApplicationAuthRes, payload::oa::APPLICATION_AUTH_RES);
impl_payload!(ProtoOaAccountAuthReq, payload::oa::ACCOUNT_AUTH_REQ);
impl_payload!(ProtoOaAccountAuthRes, payload::oa::ACCOUNT_AUTH_RES);
impl_payload!(ProtoOaVersionReq, payload::oa::VERSION_REQ);
impl_payload!(ProtoOaVersionRes, payload::oa::VERSION_RES);
impl_payload!(ProtoOaNewOrderReq, payload::oa::NEW_ORDER_REQ);
impl_payload!(
    ProtoOaTrailingSlChangedEvent,
    payload::oa::TRAILING_SL_CHANGED_EVENT
);
impl_payload!(ProtoOaCancelOrderReq, payload::oa::CANCEL_ORDER_REQ);
impl_payload!(ProtoOaAmendOrderReq, payload::oa::AMEND_ORDER_REQ);
impl_payload!(
    ProtoOaAmendPositionSltpReq,
    payload::oa::AMEND_POSITION_SLTP_REQ
);
impl_payload!(ProtoOaClosePositionReq, payload::oa::CLOSE_POSITION_REQ);
impl_payload!(ProtoOaAssetListReq, payload::oa::ASSET_LIST_REQ);
impl_payload!(ProtoOaAssetListRes, payload::oa::ASSET_LIST_RES);
impl_payload!(ProtoOaSymbolsListReq, payload::oa::SYMBOLS_LIST_REQ);
impl_payload!(ProtoOaSymbolsListRes, payload::oa::SYMBOLS_LIST_RES);
impl_payload!(ProtoOaSymbolByIdReq, payload::oa::SYMBOL_BY_ID_REQ);
impl_payload!(ProtoOaSymbolByIdRes, payload::oa::SYMBOL_BY_ID_RES);
impl_payload!(
    ProtoOaSymbolsForConversionReq,
    payload::oa::SYMBOLS_FOR_CONVERSION_REQ
);
impl_payload!(
    ProtoOaSymbolsForConversionRes,
    payload::oa::SYMBOLS_FOR_CONVERSION_RES
);
impl_payload!(ProtoOaSymbolChangedEvent, payload::oa::SYMBOL_CHANGED_EVENT);
impl_payload!(ProtoOaTraderReq, payload::oa::TRADER_REQ);
impl_payload!(ProtoOaTraderRes, payload::oa::TRADER_RES);
impl_payload!(ProtoOaTraderUpdatedEvent, payload::oa::TRADER_UPDATE_EVENT);
impl_payload!(ProtoOaReconcileReq, payload::oa::RECONCILE_REQ);
impl_payload!(ProtoOaReconcileRes, payload::oa::RECONCILE_RES);
impl_payload!(ProtoOaExecutionEvent, payload::oa::EXECUTION_EVENT);
impl_payload!(ProtoOaSubscribeSpotsReq, payload::oa::SUBSCRIBE_SPOTS_REQ);
impl_payload!(ProtoOaSubscribeSpotsRes, payload::oa::SUBSCRIBE_SPOTS_RES);
impl_payload!(
    ProtoOaUnsubscribeSpotsReq,
    payload::oa::UNSUBSCRIBE_SPOTS_REQ
);
impl_payload!(
    ProtoOaUnsubscribeSpotsRes,
    payload::oa::UNSUBSCRIBE_SPOTS_RES
);
impl_payload!(ProtoOaSpotEvent, payload::oa::SPOT_EVENT);
impl_payload!(ProtoOaOrderErrorEvent, payload::oa::ORDER_ERROR_EVENT);
impl_payload!(ProtoOaDealListReq, payload::oa::DEAL_LIST_REQ);
impl_payload!(ProtoOaDealListRes, payload::oa::DEAL_LIST_RES);
impl_payload!(
    ProtoOaSubscribeLiveTrendbarReq,
    payload::oa::SUBSCRIBE_LIVE_TRENDBAR_REQ
);
impl_payload!(
    ProtoOaUnsubscribeLiveTrendbarReq,
    payload::oa::UNSUBSCRIBE_LIVE_TRENDBAR_REQ
);
impl_payload!(ProtoOaGetTrendbarsReq, payload::oa::GET_TRENDBARS_REQ);
impl_payload!(ProtoOaGetTrendbarsRes, payload::oa::GET_TRENDBARS_RES);
impl_payload!(ProtoOaExpectedMarginReq, payload::oa::EXPECTED_MARGIN_REQ);
impl_payload!(ProtoOaExpectedMarginRes, payload::oa::EXPECTED_MARGIN_RES);
impl_payload!(ProtoOaMarginChangedEvent, payload::oa::MARGIN_CHANGED_EVENT);
impl_payload!(ProtoOaErrorRes, payload::oa::ERROR_RES);
impl_payload!(
    ProtoOaCashFlowHistoryListReq,
    payload::oa::CASH_FLOW_HISTORY_LIST_REQ
);
impl_payload!(
    ProtoOaCashFlowHistoryListRes,
    payload::oa::CASH_FLOW_HISTORY_LIST_RES
);
impl_payload!(ProtoOaGetTickDataReq, payload::oa::GET_TICKDATA_REQ);
impl_payload!(ProtoOaGetTickDataRes, payload::oa::GET_TICKDATA_RES);
impl_payload!(
    ProtoOaAccountsTokenInvalidatedEvent,
    payload::oa::ACCOUNTS_TOKEN_INVALIDATED_EVENT
);
impl_payload!(
    ProtoOaClientDisconnectEvent,
    payload::oa::CLIENT_DISCONNECT_EVENT
);
impl_payload!(
    ProtoOaGetAccountListByAccessTokenReq,
    payload::oa::GET_ACCOUNTS_BY_ACCESS_TOKEN_REQ
);
impl_payload!(
    ProtoOaGetAccountListByAccessTokenRes,
    payload::oa::GET_ACCOUNTS_BY_ACCESS_TOKEN_RES
);
impl_payload!(
    ProtoOaGetCtidProfileByTokenReq,
    payload::oa::GET_CTID_PROFILE_BY_TOKEN_REQ
);
impl_payload!(
    ProtoOaGetCtidProfileByTokenRes,
    payload::oa::GET_CTID_PROFILE_BY_TOKEN_RES
);
impl_payload!(ProtoOaAssetClassListReq, payload::oa::ASSET_CLASS_LIST_REQ);
impl_payload!(ProtoOaAssetClassListRes, payload::oa::ASSET_CLASS_LIST_RES);
impl_payload!(ProtoOaDepthEvent, payload::oa::DEPTH_EVENT);
impl_payload!(
    ProtoOaSubscribeDepthQuotesReq,
    payload::oa::SUBSCRIBE_DEPTH_QUOTES_REQ
);
impl_payload!(
    ProtoOaSubscribeDepthQuotesRes,
    payload::oa::SUBSCRIBE_DEPTH_QUOTES_RES
);
impl_payload!(
    ProtoOaUnsubscribeDepthQuotesReq,
    payload::oa::UNSUBSCRIBE_DEPTH_QUOTES_REQ
);
impl_payload!(
    ProtoOaUnsubscribeDepthQuotesRes,
    payload::oa::UNSUBSCRIBE_DEPTH_QUOTES_RES
);
impl_payload!(
    ProtoOaSymbolCategoryListReq,
    payload::oa::SYMBOL_CATEGORY_REQ
);
impl_payload!(
    ProtoOaSymbolCategoryListRes,
    payload::oa::SYMBOL_CATEGORY_RES
);
impl_payload!(ProtoOaAccountLogoutReq, payload::oa::ACCOUNT_LOGOUT_REQ);
impl_payload!(ProtoOaAccountLogoutRes, payload::oa::ACCOUNT_LOGOUT_RES);
impl_payload!(
    ProtoOaAccountDisconnectEvent,
    payload::oa::ACCOUNT_DISCONNECT_EVENT
);
impl_payload!(
    ProtoOaSubscribeLiveTrendbarRes,
    payload::oa::SUBSCRIBE_LIVE_TRENDBAR_RES
);
impl_payload!(
    ProtoOaUnsubscribeLiveTrendbarRes,
    payload::oa::UNSUBSCRIBE_LIVE_TRENDBAR_RES
);
impl_payload!(ProtoOaMarginCallListReq, payload::oa::MARGIN_CALL_LIST_REQ);
impl_payload!(ProtoOaMarginCallListRes, payload::oa::MARGIN_CALL_LIST_RES);
impl_payload!(
    ProtoOaMarginCallUpdateReq,
    payload::oa::MARGIN_CALL_UPDATE_REQ
);
impl_payload!(
    ProtoOaMarginCallUpdateRes,
    payload::oa::MARGIN_CALL_UPDATE_RES
);
impl_payload!(
    ProtoOaMarginCallUpdateEvent,
    payload::oa::MARGIN_CALL_UPDATE_EVENT
);
impl_payload!(
    ProtoOaMarginCallTriggerEvent,
    payload::oa::MARGIN_CALL_TRIGGER_EVENT
);
impl_payload!(ProtoOaRefreshTokenReq, payload::oa::REFRESH_TOKEN_REQ);
impl_payload!(ProtoOaRefreshTokenRes, payload::oa::REFRESH_TOKEN_RES);
impl_payload!(ProtoOaOrderListReq, payload::oa::ORDER_LIST_REQ);
impl_payload!(ProtoOaOrderListRes, payload::oa::ORDER_LIST_RES);
impl_payload!(
    ProtoOaGetDynamicLeverageByIdReq,
    payload::oa::GET_DYNAMIC_LEVERAGE_REQ
);
impl_payload!(
    ProtoOaGetDynamicLeverageByIdRes,
    payload::oa::GET_DYNAMIC_LEVERAGE_RES
);
impl_payload!(
    ProtoOaDealListByPositionIdReq,
    payload::oa::DEAL_LIST_BY_POSITION_ID_REQ
);
impl_payload!(
    ProtoOaDealListByPositionIdRes,
    payload::oa::DEAL_LIST_BY_POSITION_ID_RES
);
impl_payload!(ProtoOaOrderDetailsReq, payload::oa::ORDER_DETAILS_REQ);
impl_payload!(ProtoOaOrderDetailsRes, payload::oa::ORDER_DETAILS_RES);
impl_payload!(
    ProtoOaOrderListByPositionIdReq,
    payload::oa::ORDER_LIST_BY_POSITION_ID_REQ
);
impl_payload!(
    ProtoOaOrderListByPositionIdRes,
    payload::oa::ORDER_LIST_BY_POSITION_ID_RES
);
impl_payload!(ProtoOaDealOffsetListReq, payload::oa::DEAL_OFFSET_LIST_REQ);
impl_payload!(ProtoOaDealOffsetListRes, payload::oa::DEAL_OFFSET_LIST_RES);
impl_payload!(
    ProtoOaGetPositionUnrealizedPnLReq,
    payload::oa::GET_POSITION_UNREALIZED_PNL_REQ
);
impl_payload!(
    ProtoOaGetPositionUnrealizedPnLRes,
    payload::oa::GET_POSITION_UNREALIZED_PNL_RES
);
impl_payload!(ProtoOAv1PnLChangeEvent, payload::oa::V1_PNL_CHANGE_EVENT);
impl_payload!(
    ProtoOAv1PnLChangeSubscribeReq,
    payload::oa::V1_PNL_CHANGE_SUBSCRIBE_REQ
);
impl_payload!(
    ProtoOAv1PnLChangeSubscribeRes,
    payload::oa::V1_PNL_CHANGE_SUBSCRIBE_RES
);
impl_payload!(
    ProtoOAv1PnLChangeUnSubscribeReq,
    payload::oa::V1_PNL_CHANGE_UN_SUBSCRIBE_REQ
);
impl_payload!(
    ProtoOAv1PnLChangeUnSubscribeRes,
    payload::oa::V1_PNL_CHANGE_UN_SUBSCRIBE_RES
);
