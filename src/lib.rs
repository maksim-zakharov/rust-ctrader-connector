//! Rust-клиент [cTrader Open API](https://help.ctrader.com/open-api/).
//!
//! Поддерживает Protobuf поверх TLS TCP и WSS, REST OAuth/Connect,
//! heartbeat, auto-reconnect и типизированные методы для всех `ProtoOA*Req`.

#![warn(missing_docs)]

pub mod api;
pub mod client;
pub mod config;
pub mod error;
pub mod events;
pub mod framing;
pub mod mock_server;
/// Константы payloadType Open API.
#[allow(missing_docs)]
pub mod payload;
pub mod reconnect;
pub mod rest;
pub mod rpc;
pub mod transport;

mod proto_impl;

/// Сгенерированные prost-типы из Spotware `.proto`.
#[allow(missing_docs, clippy::all)]
pub mod proto {
    include!(concat!(env!("OUT_DIR"), "/_.rs"));
}

pub use client::{OpenApiClient, OpenApiClientBuilder, ReconnectHandler};
pub use config::{Config, Environment, TransportKind};
pub use error::{CommandError, Error, Result};
pub use events::{ClientEvent, ConnectionState};
pub use payload::PayloadMessage;
pub use rest::{
    authorize_url, exchange_code, profile, refresh_access_token, trading_accounts, ConnectClient,
    OAuthScope, TokenResponse,
};
