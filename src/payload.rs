//! Константы payloadType и trait для сообщений Open API.

use prost::Message;

use crate::error::{Error, Result};
use crate::proto::ProtoMessage;

/// Общие payload types (OpenApiCommonModelMessages).
pub mod common {
    /// ProtoMessage wrapper.
    pub const PROTO_MESSAGE: u32 = 5;
    /// ProtoErrorRes.
    pub const ERROR_RES: u32 = 50;
    /// ProtoHeartbeatEvent.
    pub const HEARTBEAT_EVENT: u32 = 51;
}

/// ProtoOA payload types (OpenApiModelMessages).
pub mod oa {
    pub const APPLICATION_AUTH_REQ: u32 = 2100;
    pub const APPLICATION_AUTH_RES: u32 = 2101;
    pub const ACCOUNT_AUTH_REQ: u32 = 2102;
    pub const ACCOUNT_AUTH_RES: u32 = 2103;
    pub const VERSION_REQ: u32 = 2104;
    pub const VERSION_RES: u32 = 2105;
    pub const NEW_ORDER_REQ: u32 = 2106;
    pub const TRAILING_SL_CHANGED_EVENT: u32 = 2107;
    pub const CANCEL_ORDER_REQ: u32 = 2108;
    pub const AMEND_ORDER_REQ: u32 = 2109;
    pub const AMEND_POSITION_SLTP_REQ: u32 = 2110;
    pub const CLOSE_POSITION_REQ: u32 = 2111;
    pub const ASSET_LIST_REQ: u32 = 2112;
    pub const ASSET_LIST_RES: u32 = 2113;
    pub const SYMBOLS_LIST_REQ: u32 = 2114;
    pub const SYMBOLS_LIST_RES: u32 = 2115;
    pub const SYMBOL_BY_ID_REQ: u32 = 2116;
    pub const SYMBOL_BY_ID_RES: u32 = 2117;
    pub const SYMBOLS_FOR_CONVERSION_REQ: u32 = 2118;
    pub const SYMBOLS_FOR_CONVERSION_RES: u32 = 2119;
    pub const SYMBOL_CHANGED_EVENT: u32 = 2120;
    pub const TRADER_REQ: u32 = 2121;
    pub const TRADER_RES: u32 = 2122;
    pub const TRADER_UPDATE_EVENT: u32 = 2123;
    pub const RECONCILE_REQ: u32 = 2124;
    pub const RECONCILE_RES: u32 = 2125;
    pub const EXECUTION_EVENT: u32 = 2126;
    pub const SUBSCRIBE_SPOTS_REQ: u32 = 2127;
    pub const SUBSCRIBE_SPOTS_RES: u32 = 2128;
    pub const UNSUBSCRIBE_SPOTS_REQ: u32 = 2129;
    pub const UNSUBSCRIBE_SPOTS_RES: u32 = 2130;
    pub const SPOT_EVENT: u32 = 2131;
    pub const ORDER_ERROR_EVENT: u32 = 2132;
    pub const DEAL_LIST_REQ: u32 = 2133;
    pub const DEAL_LIST_RES: u32 = 2134;
    pub const SUBSCRIBE_LIVE_TRENDBAR_REQ: u32 = 2135;
    pub const UNSUBSCRIBE_LIVE_TRENDBAR_REQ: u32 = 2136;
    pub const GET_TRENDBARS_REQ: u32 = 2137;
    pub const GET_TRENDBARS_RES: u32 = 2138;
    pub const EXPECTED_MARGIN_REQ: u32 = 2139;
    pub const EXPECTED_MARGIN_RES: u32 = 2140;
    pub const MARGIN_CHANGED_EVENT: u32 = 2141;
    pub const ERROR_RES: u32 = 2142;
    pub const CASH_FLOW_HISTORY_LIST_REQ: u32 = 2143;
    pub const CASH_FLOW_HISTORY_LIST_RES: u32 = 2144;
    pub const GET_TICKDATA_REQ: u32 = 2145;
    pub const GET_TICKDATA_RES: u32 = 2146;
    pub const ACCOUNTS_TOKEN_INVALIDATED_EVENT: u32 = 2147;
    pub const CLIENT_DISCONNECT_EVENT: u32 = 2148;
    pub const GET_ACCOUNTS_BY_ACCESS_TOKEN_REQ: u32 = 2149;
    pub const GET_ACCOUNTS_BY_ACCESS_TOKEN_RES: u32 = 2150;
    pub const GET_CTID_PROFILE_BY_TOKEN_REQ: u32 = 2151;
    pub const GET_CTID_PROFILE_BY_TOKEN_RES: u32 = 2152;
    pub const ASSET_CLASS_LIST_REQ: u32 = 2153;
    pub const ASSET_CLASS_LIST_RES: u32 = 2154;
    pub const DEPTH_EVENT: u32 = 2155;
    pub const SUBSCRIBE_DEPTH_QUOTES_REQ: u32 = 2156;
    pub const SUBSCRIBE_DEPTH_QUOTES_RES: u32 = 2157;
    pub const UNSUBSCRIBE_DEPTH_QUOTES_REQ: u32 = 2158;
    pub const UNSUBSCRIBE_DEPTH_QUOTES_RES: u32 = 2159;
    pub const SYMBOL_CATEGORY_REQ: u32 = 2160;
    pub const SYMBOL_CATEGORY_RES: u32 = 2161;
    pub const ACCOUNT_LOGOUT_REQ: u32 = 2162;
    pub const ACCOUNT_LOGOUT_RES: u32 = 2163;
    pub const ACCOUNT_DISCONNECT_EVENT: u32 = 2164;
    pub const SUBSCRIBE_LIVE_TRENDBAR_RES: u32 = 2165;
    pub const UNSUBSCRIBE_LIVE_TRENDBAR_RES: u32 = 2166;
    pub const MARGIN_CALL_LIST_REQ: u32 = 2167;
    pub const MARGIN_CALL_LIST_RES: u32 = 2168;
    pub const MARGIN_CALL_UPDATE_REQ: u32 = 2169;
    pub const MARGIN_CALL_UPDATE_RES: u32 = 2170;
    pub const MARGIN_CALL_UPDATE_EVENT: u32 = 2171;
    pub const MARGIN_CALL_TRIGGER_EVENT: u32 = 2172;
    pub const REFRESH_TOKEN_REQ: u32 = 2173;
    pub const REFRESH_TOKEN_RES: u32 = 2174;
    pub const ORDER_LIST_REQ: u32 = 2175;
    pub const ORDER_LIST_RES: u32 = 2176;
    pub const GET_DYNAMIC_LEVERAGE_REQ: u32 = 2177;
    pub const GET_DYNAMIC_LEVERAGE_RES: u32 = 2178;
    pub const DEAL_LIST_BY_POSITION_ID_REQ: u32 = 2179;
    pub const DEAL_LIST_BY_POSITION_ID_RES: u32 = 2180;
    pub const ORDER_DETAILS_REQ: u32 = 2181;
    pub const ORDER_DETAILS_RES: u32 = 2182;
    pub const ORDER_LIST_BY_POSITION_ID_REQ: u32 = 2183;
    pub const ORDER_LIST_BY_POSITION_ID_RES: u32 = 2184;
    pub const DEAL_OFFSET_LIST_REQ: u32 = 2185;
    pub const DEAL_OFFSET_LIST_RES: u32 = 2186;
    pub const GET_POSITION_UNREALIZED_PNL_REQ: u32 = 2187;
    pub const GET_POSITION_UNREALIZED_PNL_RES: u32 = 2188;
    pub const V1_PNL_CHANGE_EVENT: u32 = 2189;
    pub const V1_PNL_CHANGE_SUBSCRIBE_REQ: u32 = 2190;
    pub const V1_PNL_CHANGE_SUBSCRIBE_RES: u32 = 2191;
    pub const V1_PNL_CHANGE_UN_SUBSCRIBE_REQ: u32 = 2192;
    pub const V1_PNL_CHANGE_UN_SUBSCRIBE_RES: u32 = 2193;
}

/// Сообщение с известным payloadType.
pub trait PayloadMessage: Message + Default + Sized + Send {
    /// Числовой payloadType из proto enum.
    const PAYLOAD_TYPE: u32;

    /// Имя сообщения (для логов).
    fn type_name() -> &'static str {
        std::any::type_name::<Self>()
    }
}

/// Кодирует inner message в байты ProtoMessage-обёртки.
pub fn encode_proto_message(
    payload_type: u32,
    payload: &[u8],
    client_msg_id: Option<&str>,
) -> Result<Vec<u8>> {
    let msg = ProtoMessage {
        payload_type,
        payload: if payload.is_empty() {
            None
        } else {
            Some(payload.to_vec())
        },
        client_msg_id: client_msg_id.map(|s| s.to_string()),
    };
    let mut buf = Vec::with_capacity(msg.encoded_len());
    msg.encode(&mut buf)
        .map_err(|e| Error::Encode(e.to_string()))?;
    Ok(buf)
}

/// Кодирует типизированный запрос в ProtoMessage bytes.
pub fn encode_request<M: PayloadMessage>(msg: &M, client_msg_id: &str) -> Result<Vec<u8>> {
    let mut payload = Vec::with_capacity(msg.encoded_len());
    msg.encode(&mut payload)
        .map_err(|e| Error::Encode(e.to_string()))?;
    encode_proto_message(M::PAYLOAD_TYPE, &payload, Some(client_msg_id))
}

/// Декодирует байты в ProtoMessage.
pub fn decode_proto_message(bytes: &[u8]) -> Result<ProtoMessage> {
    ProtoMessage::decode(bytes).map_err(|e| Error::Decode(e.to_string()))
}

/// Декодирует payload ProtoMessage в конкретный тип.
pub fn decode_payload<M: Message + Default>(payload: &[u8]) -> Result<M> {
    M::decode(payload).map_err(|e| Error::Decode(e.to_string()))
}

/// Payload bytes из ProtoMessage.
pub fn message_payload(msg: &ProtoMessage) -> &[u8] {
    msg.payload.as_deref().unwrap_or(&[])
}

/// clientMsgId из ProtoMessage.
pub fn message_client_msg_id(msg: &ProtoMessage) -> Option<&str> {
    msg.client_msg_id.as_deref().filter(|s| !s.is_empty())
}

/// Имя payloadType для отладки.
pub fn payload_type_name(payload_type: u32) -> &'static str {
    match payload_type {
        common::ERROR_RES => "ProtoErrorRes",
        common::HEARTBEAT_EVENT => "ProtoHeartbeatEvent",
        oa::APPLICATION_AUTH_REQ => "ProtoOAApplicationAuthReq",
        oa::APPLICATION_AUTH_RES => "ProtoOAApplicationAuthRes",
        oa::ACCOUNT_AUTH_REQ => "ProtoOAAccountAuthReq",
        oa::ACCOUNT_AUTH_RES => "ProtoOAAccountAuthRes",
        oa::VERSION_REQ => "ProtoOAVersionReq",
        oa::VERSION_RES => "ProtoOAVersionRes",
        oa::ERROR_RES => "ProtoOAErrorRes",
        oa::SPOT_EVENT => "ProtoOASpotEvent",
        oa::DEPTH_EVENT => "ProtoOADepthEvent",
        oa::EXECUTION_EVENT => "ProtoOAExecutionEvent",
        _ => "Unknown",
    }
}
