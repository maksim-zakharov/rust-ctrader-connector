//! Ошибки клиента cTrader Open API.

use thiserror::Error;

/// Ошибка выполнения команды / транспорта / HTTP.
#[derive(Debug, Error, Clone)]
pub enum Error {
    /// Ошибка транспортного уровня (сокет, TLS, WebSocket).
    #[error("transport: {0}")]
    Transport(String),

    /// Соединение закрыто до получения ответа.
    #[error("connection closed")]
    ConnectionClosed,

    /// Таймаут ожидания ответа на команду.
    #[error("command timeout (client_msg_id={client_msg_id})")]
    CommandTimeout {
        /// Идентификатор запроса клиента.
        client_msg_id: String,
    },

    /// Ответ сервера с errorCode (ProtoOAErrorRes / ProtoErrorRes).
    #[error("command error {0}")]
    Command(CommandError),

    /// Неизвестный payloadType в ответе на команду.
    #[error("unknown payload type {payload_type}")]
    UnknownPayloadType {
        /// Числовой payloadType.
        payload_type: u32,
        /// clientMsgId, если был.
        client_msg_id: Option<String>,
    },

    /// Ошибка декодирования protobuf.
    #[error("decode: {0}")]
    Decode(String),

    /// Ошибка кодирования protobuf.
    #[error("encode: {0}")]
    Encode(String),

    /// HTTP / OAuth ошибка.
    #[error("http: {0}")]
    Http(String),

    /// Ошибка авторизации / токена.
    #[error("auth: {0}")]
    Auth(String),

    /// Клиент ещё не открыт.
    #[error("client is not open")]
    NotOpen,

    /// Клиент уже открыт / в процессе подключения.
    #[error("client is already open or connecting")]
    AlreadyOpen,

    /// Внутренняя ошибка.
    #[error("internal: {0}")]
    Internal(String),
}

/// Детали ошибки команды Open API.
#[derive(Debug, Clone)]
pub struct CommandError {
    /// Код ошибки (строка, как в протоколе).
    pub error_code: String,
    /// Описание.
    pub description: String,
    /// Секунды до разблокировки payload (rate limit).
    pub retry_after: Option<u64>,
    /// clientMsgId запроса.
    pub client_msg_id: Option<String>,
    /// payloadType ответа.
    pub payload_type: Option<u32>,
    /// ctidTraderAccountId, если есть.
    pub ctid_trader_account_id: Option<i64>,
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.error_code, self.description)
    }
}

impl Error {
    /// Создаёт transport-ошибку.
    pub fn transport(msg: impl Into<String>) -> Self {
        Self::Transport(msg.into())
    }

    /// Создаёт HTTP-ошибку.
    pub fn http(msg: impl Into<String>) -> Self {
        Self::Http(msg.into())
    }

    /// Создаёт auth-ошибку.
    pub fn auth(msg: impl Into<String>) -> Self {
        Self::Auth(msg.into())
    }
}

/// Результат библиотеки.
pub type Result<T> = std::result::Result<T, Error>;

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::Transport(value.to_string())
    }
}
