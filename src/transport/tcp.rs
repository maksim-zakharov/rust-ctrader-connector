//! TLS / plain TCP транспорт с length-prefix framing.

use std::sync::Arc;
use std::time::Duration;

use bytes::{Bytes, BytesMut};
use futures_util::{SinkExt, StreamExt};
use rustls::pki_types::ServerName;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tokio_rustls::TlsConnector;
use tokio_util::codec::{FramedRead, FramedWrite};

use crate::error::{Error, Result};
use crate::framing::LengthPrefixCodec;
use crate::transport::TransportHandle;

/// Подключение по TLS TCP.
pub async fn connect_tls_tcp(
    host: &str,
    port: u16,
    connect_timeout: Duration,
) -> Result<TransportHandle> {
    let addr = format!("{host}:{port}");
    let stream = timeout(connect_timeout, TcpStream::connect(&addr))
        .await
        .map_err(|_| Error::transport(format!("connect timeout to {addr}")))?
        .map_err(|e| Error::transport(format!("tcp connect {addr}: {e}")))?;

    let mut root_store = rustls::RootCertStore::empty();
    root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    #[allow(deprecated)]
    let provider = rustls::crypto::ring::default_provider();
    let tls_config = rustls::ClientConfig::builder_with_provider(provider.into())
        .with_safe_default_protocol_versions()
        .map_err(|e| Error::transport(format!("tls config: {e}")))?
        .with_root_certificates(root_store)
        .with_no_client_auth();
    let connector = TlsConnector::from(Arc::new(tls_config));
    let server_name: ServerName<'static> = ServerName::try_from(host.to_owned())
        .map_err(|e| Error::transport(format!("invalid server name: {e}")))?;
    let tls = timeout(connect_timeout, connector.connect(server_name, stream))
        .await
        .map_err(|_| Error::transport("tls handshake timeout"))?
        .map_err(|e| Error::transport(format!("tls handshake: {e}")))?;

    Ok(spawn_framed(tls))
}

/// Подключение без TLS (mock / e2e).
pub async fn connect_plain_tcp(
    host: &str,
    port: u16,
    connect_timeout: Duration,
) -> Result<TransportHandle> {
    let addr = format!("{host}:{port}");
    let stream = timeout(connect_timeout, TcpStream::connect(&addr))
        .await
        .map_err(|_| Error::transport(format!("connect timeout to {addr}")))?
        .map_err(|e| Error::transport(format!("tcp connect {addr}: {e}")))?;
    Ok(spawn_framed(stream))
}

fn spawn_framed<S>(stream: S) -> TransportHandle
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let (reader, writer) = tokio::io::split(stream);
    let mut framed_read = FramedRead::new(reader, LengthPrefixCodec::new());
    let mut framed_write = FramedWrite::new(writer, LengthPrefixCodec::new());

    let (inbound_tx, inbound_rx) = mpsc::channel::<Bytes>(256);
    let (outbound_tx, mut outbound_rx) = mpsc::channel::<Bytes>(256);

    let read_task = tokio::spawn(async move {
        while let Some(item) = framed_read.next().await {
            match item {
                Ok(frame) => {
                    if inbound_tx.send(Bytes::from(frame.to_vec())).await.is_err() {
                        break;
                    }
                }
                Err(e) => {
                    tracing::warn!(error = %e, "ошибка чтения TCP кадра");
                    break;
                }
            }
        }
    });

    let write_task = tokio::spawn(async move {
        while let Some(data) = outbound_rx.recv().await {
            if let Err(e) = framed_write.send(data).await {
                tracing::warn!(error = %e, "ошибка записи TCP кадра");
                break;
            }
        }
    });

    TransportHandle {
        sender: outbound_tx,
        receiver: inbound_rx,
        _tasks: vec![read_task, write_task],
    }
}

/// Вспомогательный буфер для тестов framing на потоке.
#[allow(dead_code)]
pub fn split_test_buffer(buf: &mut BytesMut) -> Result<Option<BytesMut>> {
    use tokio_util::codec::Decoder;
    LengthPrefixCodec::new().decode(buf)
}
