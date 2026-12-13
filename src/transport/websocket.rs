//! WSS транспорт: binary frame = raw ProtoMessage (без length prefix).

use std::time::Duration;

use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;
use tokio::time::timeout;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

use crate::error::{Error, Result};
use crate::transport::TransportHandle;

/// Подключение по WSS к `wss://host:port`.
pub async fn connect_wss(
    host: &str,
    port: u16,
    connect_timeout: Duration,
) -> Result<TransportHandle> {
    let url = format!("wss://{host}:{port}");
    let (ws, _) = timeout(connect_timeout, connect_async(&url))
        .await
        .map_err(|_| Error::transport(format!("wss connect timeout to {url}")))?
        .map_err(|e| Error::transport(format!("wss connect {url}: {e}")))?;

    let (mut sink, mut stream) = ws.split();
    let (inbound_tx, inbound_rx) = mpsc::channel::<Bytes>(256);
    let (outbound_tx, mut outbound_rx) = mpsc::channel::<Bytes>(256);

    let read_task = tokio::spawn(async move {
        while let Some(msg) = stream.next().await {
            match msg {
                Ok(Message::Binary(data)) => {
                    if inbound_tx.send(data).await.is_err() {
                        break;
                    }
                }
                Ok(Message::Close(_)) => break,
                Ok(Message::Ping(_)) | Ok(Message::Pong(_)) | Ok(Message::Frame(_)) => {}
                Ok(Message::Text(_)) => {
                    tracing::warn!("получен текстовый WS кадр, ожидался binary protobuf");
                }
                Err(e) => {
                    tracing::warn!(error = %e, "ошибка чтения WSS");
                    break;
                }
            }
        }
    });

    let write_task = tokio::spawn(async move {
        while let Some(data) = outbound_rx.recv().await {
            if let Err(e) = sink.send(Message::Binary(data)).await {
                tracing::warn!(error = %e, "ошибка записи WSS");
                break;
            }
        }
        let _ = sink.close().await;
    });

    Ok(TransportHandle {
        sender: outbound_tx,
        receiver: inbound_rx,
        _tasks: vec![read_task, write_task],
    })
}

/// Plain WS для локального mock (`ws://host:port`).
pub async fn connect_ws_plain(
    host: &str,
    port: u16,
    connect_timeout: Duration,
) -> Result<TransportHandle> {
    let url = format!("ws://{host}:{port}");
    let (ws, _) = timeout(connect_timeout, connect_async(&url))
        .await
        .map_err(|_| Error::transport(format!("ws connect timeout to {url}")))?
        .map_err(|e| Error::transport(format!("ws connect {url}: {e}")))?;

    let (mut sink, mut stream) = ws.split();
    let (inbound_tx, inbound_rx) = mpsc::channel::<Bytes>(256);
    let (outbound_tx, mut outbound_rx) = mpsc::channel::<Bytes>(256);

    let read_task = tokio::spawn(async move {
        while let Some(msg) = stream.next().await {
            match msg {
                Ok(Message::Binary(data)) => {
                    if inbound_tx.send(data).await.is_err() {
                        break;
                    }
                }
                Ok(Message::Close(_)) => break,
                Ok(_) => {}
                Err(e) => {
                    tracing::warn!(error = %e, "ошибка чтения WS");
                    break;
                }
            }
        }
    });

    let write_task = tokio::spawn(async move {
        while let Some(data) = outbound_rx.recv().await {
            if let Err(e) = sink.send(Message::Binary(data)).await {
                tracing::warn!(error = %e, "ошибка записи WS");
                break;
            }
        }
        let _ = sink.close().await;
    });

    Ok(TransportHandle {
        sender: outbound_tx,
        receiver: inbound_rx,
        _tasks: vec![read_task, write_task],
    })
}
