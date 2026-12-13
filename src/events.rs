//! События жизненного цикла и push-сообщения.

use crate::proto::ProtoMessage;

/// Состояние клиента.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    /// Закрыт.
    Closed,
    /// Идёт подключение.
    Connecting,
    /// Открыт.
    Open,
    /// Идёт reconnect.
    Reconnecting,
}

/// Событие клиента.
#[derive(Debug, Clone)]
pub enum ClientEvent {
    /// Соединение открыто.
    Open,
    /// Соединение закрыто.
    Close,
    /// Ошибка.
    Error(String),
    /// Начат reconnect.
    Reconnecting {
        /// Номер попытки.
        attempt: u32,
    },
    /// Reconnect успешен.
    Reconnected,
    /// Исчерпан лимит попыток.
    ReconnectFailed,
    /// Смена состояния.
    StateChange(ConnectionState),
    /// Входящее protobuf-сообщение (push или любой inbound).
    Message(ProtoMessage),
    /// Не удалось сопоставить payloadType (редко — сырой envelope уже в Message).
    UnknownMessage {
        /// payloadType.
        payload_type: u32,
    },
}
