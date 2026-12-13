//! Транспорты Open API: TLS TCP, Plain TCP, WSS.

mod tcp;
mod websocket;

use async_trait::async_trait;
use bytes::Bytes;
use tokio::sync::mpsc;

use crate::config::{Config, TransportKind};
use crate::error::{Error, Result};

pub use tcp::{connect_plain_tcp, connect_tls_tcp};
pub use websocket::{connect_ws_plain, connect_wss};

/// Входящее сырое сообщение (байты ProtoMessage).
pub type Inbound = Bytes;

/// Исходящее сырое сообщение.
pub type Outbound = Bytes;

/// Абстракция транспорта.
#[async_trait]
pub trait Transport: Send + Sync {
    /// Отправляет кадр (для TCP — уже без length prefix на этом уровне?  
    /// Контракт: `send` принимает **сырые байты ProtoMessage**; TCP-транспорт сам добавляет length prefix).
    async fn send(&self, data: Bytes) -> Result<()>;

    /// Закрывает соединение.
    async fn close(&self) -> Result<()>;
}

/// Пара: handle отправки + канал входящих сообщений + задача reader.
pub struct TransportHandle {
    /// Отправка.
    pub sender: mpsc::Sender<Outbound>,
    /// Приём ProtoMessage bytes.
    pub receiver: mpsc::Receiver<Inbound>,
    /// Join handle фонового reader/writer (опционально для drop).
    pub _tasks: Vec<tokio::task::JoinHandle<()>>,
}

impl TransportHandle {
    /// Отправляет ProtoMessage bytes.
    pub async fn send(&self, data: Bytes) -> Result<()> {
        self.sender
            .send(data)
            .await
            .map_err(|_| Error::ConnectionClosed)
    }

    /// Закрывает канал отправки (writer завершится).
    pub fn close(&self) {
        // Drop sender by replacing — caller should drop handle.
    }
}

/// Открывает транспорт по конфигу.
pub async fn connect(config: &Config) -> Result<TransportHandle> {
    match config.transport {
        TransportKind::Tcp => {
            connect_tls_tcp(&config.host, config.port, config.connect_timeout).await
        }
        TransportKind::PlainTcp => {
            connect_plain_tcp(&config.host, config.port, config.connect_timeout).await
        }
        TransportKind::WebSocket => {
            connect_wss(&config.host, config.port, config.connect_timeout).await
        }
        TransportKind::PlainWebSocket => {
            connect_ws_plain(&config.host, config.port, config.connect_timeout).await
        }
    }
}
