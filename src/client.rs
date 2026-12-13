//! Фасад OpenApiClient: соединение, RPC, heartbeat, reconnect, события.

use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use parking_lot::Mutex;
use tokio::sync::{broadcast, mpsc, oneshot};
use uuid::Uuid;

use crate::config::{Config, TransportKind};
use crate::error::{Error, Result};
use crate::events::{ClientEvent, ConnectionState};
use crate::payload::{self, decode_payload, encode_proto_message, encode_request, PayloadMessage};
use crate::proto::{ProtoHeartbeatEvent, ProtoMessage};
use crate::reconnect::ReconnectState;
use crate::rpc::{interpret_response, CommandMap, SharedCommandMap};
use crate::transport;

/// Тип reconnect-handler: async fn после успешного reconnect.
pub type ReconnectHandler = Arc<
    dyn Fn(OpenApiClient) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<()>> + Send>>
        + Send
        + Sync,
>;

struct Shared {
    config: Config,
    state: Mutex<ConnectionState>,
    commands: SharedCommandMap,
    event_tx: broadcast::Sender<ClientEvent>,
    /// Активный транспорт (sender).
    outbound: Mutex<Option<mpsc::Sender<Bytes>>>,
    /// Сигнал остановки reader/heartbeat.
    shutdown_tx: Mutex<Option<oneshot::Sender<()>>>,
    reconnect: Mutex<ReconnectState>,
    handlers: Mutex<Vec<ReconnectHandler>>,
    /// Флаг явного close — не делать reconnect.
    closing: Mutex<bool>,
    /// Задачи reader/writer/heartbeat.
    tasks: Mutex<Vec<tokio::task::JoinHandle<()>>>,
}

/// Клиент cTrader Open API.
#[derive(Clone)]
pub struct OpenApiClient {
    inner: Arc<Shared>,
}

/// Builder клиента.
#[derive(Debug, Clone, Default)]
pub struct OpenApiClientBuilder {
    config: Config,
}

impl OpenApiClientBuilder {
    /// Новый builder с default config (demo).
    pub fn new() -> Self {
        Self::default()
    }

    /// Demo-окружение.
    pub fn demo(mut self) -> Self {
        self.config = Config::demo();
        self
    }

    /// Live-окружение.
    pub fn live(mut self) -> Self {
        self.config = Config::live();
        self
    }

    /// Полная замена конфига.
    pub fn config(mut self, config: Config) -> Self {
        self.config = config;
        self
    }

    /// Хост.
    pub fn host(mut self, host: impl Into<String>) -> Self {
        self.config.host = host.into();
        self
    }

    /// Порт.
    pub fn port(mut self, port: u16) -> Self {
        self.config.port = port;
        self
    }

    /// Транспорт.
    pub fn transport(mut self, kind: TransportKind) -> Self {
        self.config.transport = kind;
        self
    }

    /// Auto reconnect.
    pub fn auto_reconnect(mut self, enabled: bool) -> Self {
        self.config.auto_reconnect = enabled;
        self
    }

    /// Интервал heartbeat.
    pub fn heartbeat_interval(mut self, d: Duration) -> Self {
        self.config.heartbeat_interval = d;
        self
    }

    /// Таймаут команды.
    pub fn command_timeout(mut self, d: Duration) -> Self {
        self.config.command_timeout = d;
        self
    }

    /// Rate-limit retry.
    pub fn rate_limit_retry(mut self, enabled: bool) -> Self {
        self.config.rate_limit_retry = enabled;
        self
    }

    /// Собирает клиент (ещё не подключён).
    pub fn build(self) -> OpenApiClient {
        OpenApiClient::new(self.config)
    }
}

impl OpenApiClient {
    /// Создаёт клиент с конфигом.
    pub fn new(config: Config) -> Self {
        let (event_tx, _) = broadcast::channel(512);
        Self {
            inner: Arc::new(Shared {
                config,
                state: Mutex::new(ConnectionState::Closed),
                commands: Arc::new(CommandMap::new()),
                event_tx,
                outbound: Mutex::new(None),
                shutdown_tx: Mutex::new(None),
                reconnect: Mutex::new(ReconnectState::default()),
                handlers: Mutex::new(Vec::new()),
                closing: Mutex::new(false),
                tasks: Mutex::new(Vec::new()),
            }),
        }
    }

    /// Builder.
    pub fn builder() -> OpenApiClientBuilder {
        OpenApiClientBuilder::new()
    }

    /// Текущий конфиг.
    pub fn config(&self) -> &Config {
        &self.inner.config
    }

    /// Состояние соединения.
    pub fn state(&self) -> ConnectionState {
        *self.inner.state.lock()
    }

    /// Открыто ли соединение.
    pub fn is_open(&self) -> bool {
        matches!(self.state(), ConnectionState::Open)
    }

    /// Число ожидающих команд.
    pub fn pending_command_count(&self) -> usize {
        self.inner.commands.len()
    }

    /// Подписка на события.
    pub fn subscribe_events(&self) -> broadcast::Receiver<ClientEvent> {
        self.inner.event_tx.subscribe()
    }

    /// Добавляет reconnect handler.
    pub fn add_reconnect_handler<F, Fut>(&self, f: F)
    where
        F: Fn(OpenApiClient) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<()>> + Send + 'static,
    {
        let handler: ReconnectHandler = Arc::new(move |client| Box::pin(f(client)));
        self.inner.handlers.lock().push(handler);
    }

    fn set_state(&self, state: ConnectionState) {
        *self.inner.state.lock() = state;
        let _ = self.inner.event_tx.send(ClientEvent::StateChange(state));
    }

    fn emit(&self, event: ClientEvent) {
        let _ = self.inner.event_tx.send(event);
    }

    /// Открывает соединение.
    pub async fn open(&self) -> Result<()> {
        {
            let st = self.state();
            if matches!(st, ConnectionState::Open | ConnectionState::Connecting) {
                return Err(Error::AlreadyOpen);
            }
        }
        *self.inner.closing.lock() = false;
        self.set_state(ConnectionState::Connecting);
        match self.connect_once().await {
            Ok(()) => {
                self.inner.reconnect.lock().reset();
                self.set_state(ConnectionState::Open);
                self.emit(ClientEvent::Open);
                Ok(())
            }
            Err(e) => {
                self.set_state(ConnectionState::Closed);
                Err(e)
            }
        }
    }

    async fn connect_once(&self) -> Result<()> {
        let mut handle = transport::connect(&self.inner.config).await?;
        let outbound = handle.sender.clone();
        *self.inner.outbound.lock() = Some(outbound);

        let (shutdown_tx, mut shutdown_rx) = oneshot::channel::<()>();
        *self.inner.shutdown_tx.lock() = Some(shutdown_tx);

        let client = self.clone();
        let commands = Arc::clone(&self.inner.commands);
        let event_tx = self.inner.event_tx.clone();
        let mut receiver = handle.receiver;

        let reader = tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = &mut shutdown_rx => break,
                    msg = receiver.recv() => {
                        match msg {
                            Some(bytes) => {
                                if let Err(e) = client.handle_inbound(&commands, &event_tx, &bytes) {
                                    tracing::warn!(error = %e, "ошибка обработки inbound");
                                }
                            }
                            None => {
                                client.on_transport_closed();
                                break;
                            }
                        }
                    }
                }
            }
        });

        let mut tasks = vec![reader];
        tasks.append(&mut handle._tasks);

        if !self.inner.config.heartbeat_interval.is_zero() {
            let hb_client = self.clone();
            let interval = self.inner.config.heartbeat_interval;
            let hb = tokio::spawn(async move {
                let mut ticker = tokio::time::interval(interval);
                ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                // первый tick сразу — пропускаем
                ticker.tick().await;
                loop {
                    ticker.tick().await;
                    if !hb_client.is_open() {
                        break;
                    }
                    if let Err(e) = hb_client.send_heartbeat().await {
                        tracing::warn!(error = %e, "не удалось отправить heartbeat");
                        break;
                    }
                }
            });
            tasks.push(hb);
        }

        *self.inner.tasks.lock() = tasks;
        Ok(())
    }

    fn handle_inbound(
        &self,
        commands: &CommandMap,
        event_tx: &broadcast::Sender<ClientEvent>,
        bytes: &Bytes,
    ) -> Result<()> {
        let msg = payload::decode_proto_message(bytes)?;
        if let Some(id) = payload::message_client_msg_id(&msg) {
            if commands.complete(id, interpret_response(msg.clone())) {
                return Ok(());
            }
        }

        // Heartbeat от сервера — не RPC
        if msg.payload_type == payload::common::HEARTBEAT_EVENT {
            let _ = event_tx.send(ClientEvent::Message(msg));
            return Ok(());
        }

        let _ = event_tx.send(ClientEvent::Message(msg));
        Ok(())
    }

    fn on_transport_closed(&self) {
        self.inner.commands.reject_all(Error::ConnectionClosed);
        *self.inner.outbound.lock() = None;

        let closing = *self.inner.closing.lock();
        if closing || !self.inner.config.auto_reconnect {
            self.set_state(ConnectionState::Closed);
            self.emit(ClientEvent::Close);
            return;
        }

        let client = self.clone();
        tokio::spawn(async move {
            client.run_reconnect_loop().await;
        });
    }

    async fn run_reconnect_loop(&self) {
        loop {
            if *self.inner.closing.lock() {
                self.set_state(ConnectionState::Closed);
                self.emit(ClientEvent::Close);
                return;
            }
            let delay = {
                let mut st = self.inner.reconnect.lock();
                st.next_delay_ms(&self.inner.config)
            };
            let Some(delay_ms) = delay else {
                self.set_state(ConnectionState::Closed);
                self.emit(ClientEvent::ReconnectFailed);
                self.emit(ClientEvent::Close);
                return;
            };
            let attempt = self.inner.reconnect.lock().attempt;
            self.set_state(ConnectionState::Reconnecting);
            self.emit(ClientEvent::Reconnecting { attempt });
            tokio::time::sleep(Duration::from_millis(delay_ms)).await;

            match self.connect_once().await {
                Ok(()) => {
                    self.inner.reconnect.lock().reset();
                    self.set_state(ConnectionState::Open);
                    self.emit(ClientEvent::Reconnected);
                    let handlers: Vec<_> = self.inner.handlers.lock().clone();
                    for h in handlers {
                        if let Err(e) = h(self.clone()).await {
                            tracing::error!(error = %e, "reconnect handler завершился с ошибкой");
                            self.emit(ClientEvent::Error(e.to_string()));
                        }
                    }
                    return;
                }
                Err(e) => {
                    tracing::warn!(error = %e, "reconnect не удался");
                    self.emit(ClientEvent::Error(e.to_string()));
                }
            }
        }
    }

    /// Закрывает соединение без reconnect.
    pub async fn close(&self) {
        *self.inner.closing.lock() = true;
        if let Some(tx) = self.inner.shutdown_tx.lock().take() {
            let _ = tx.send(());
        }
        *self.inner.outbound.lock() = None;
        self.inner.commands.reject_all(Error::ConnectionClosed);
        let tasks = std::mem::take(&mut *self.inner.tasks.lock());
        for t in tasks {
            t.abort();
        }
        self.set_state(ConnectionState::Closed);
        self.emit(ClientEvent::Close);
    }

    async fn send_raw_bytes(&self, data: Bytes) -> Result<()> {
        let tx = self.inner.outbound.lock().clone().ok_or(Error::NotOpen)?;
        tx.send(data).await.map_err(|_| Error::ConnectionClosed)
    }

    /// Отправляет heartbeat (не регистрируется в command map).
    pub async fn send_heartbeat(&self) -> Result<()> {
        let hb = ProtoHeartbeatEvent {
            payload_type: Some(payload::common::HEARTBEAT_EVENT as i32),
        };
        let mut payload = Vec::new();
        prost::Message::encode(&hb, &mut payload).map_err(|e| Error::Encode(e.to_string()))?;
        let bytes = encode_proto_message(payload::common::HEARTBEAT_EVENT, &payload, None)?;
        self.send_raw_bytes(Bytes::from(bytes)).await
    }

    /// Низкоуровневая отправка команды: ждёт ответ по clientMsgId.
    pub async fn send_command_raw(
        &self,
        payload_type: u32,
        payload: Vec<u8>,
    ) -> Result<ProtoMessage> {
        self.send_command_raw_once(payload_type, payload, true)
            .await
    }

    async fn send_command_raw_once(
        &self,
        payload_type: u32,
        payload: Vec<u8>,
        allow_retry: bool,
    ) -> Result<ProtoMessage> {
        if !self.is_open() {
            return Err(Error::NotOpen);
        }
        let client_msg_id = Uuid::new_v4().to_string();
        let rx = self.inner.commands.register(client_msg_id.clone());
        let bytes = encode_proto_message(payload_type, &payload, Some(&client_msg_id))?;
        if let Err(e) = self.send_raw_bytes(Bytes::from(bytes)).await {
            self.inner.commands.complete(&client_msg_id, Err(e.clone()));
            return Err(e);
        }

        let timeout = self.inner.config.command_timeout;
        let result = tokio::time::timeout(timeout, rx).await;
        let response = match result {
            Ok(Ok(r)) => r,
            Ok(Err(_)) => Err(Error::ConnectionClosed),
            Err(_) => {
                self.inner.commands.complete(
                    &client_msg_id,
                    Err(Error::CommandTimeout {
                        client_msg_id: client_msg_id.clone(),
                    }),
                );
                Err(Error::CommandTimeout { client_msg_id })
            }
        };

        match response {
            Err(Error::Command(ref ce))
                if allow_retry
                    && self.inner.config.rate_limit_retry
                    && ce.error_code == "BLOCKED_PAYLOAD_TYPE" =>
            {
                let wait = ce.retry_after.unwrap_or(1).max(1);
                tokio::time::sleep(Duration::from_secs(wait)).await;
                Box::pin(self.send_command_raw_once(payload_type, payload, false)).await
            }
            other => other,
        }
    }

    /// Типизированная отправка: кодирует Req, декодирует Res.
    pub async fn send_command<Req, Res>(&self, req: Req) -> Result<Res>
    where
        Req: PayloadMessage,
        Res: PayloadMessage,
    {
        let mut body = Vec::with_capacity(prost::Message::encoded_len(&req));
        prost::Message::encode(&req, &mut body).map_err(|e| Error::Encode(e.to_string()))?;
        let msg = self.send_command_raw(Req::PAYLOAD_TYPE, body).await?;
        if msg.payload_type == payload::oa::ERROR_RES
            || msg.payload_type == payload::common::ERROR_RES
        {
            return Err(interpret_response(msg).unwrap_err());
        }
        decode_payload::<Res>(payload::message_payload(&msg)).map_err(|e| {
            Error::Decode(format!(
                "expected {} ({}), got payload_type {}: {e}",
                Res::type_name(),
                Res::PAYLOAD_TYPE,
                msg.payload_type
            ))
        })
    }

    /// Отправка Req и возврат сырого ProtoMessage (для ExecutionEvent и т.п.).
    pub async fn send_command_msg<Req: PayloadMessage>(&self, req: Req) -> Result<ProtoMessage> {
        let mut body = Vec::with_capacity(prost::Message::encoded_len(&req));
        prost::Message::encode(&req, &mut body).map_err(|e| Error::Encode(e.to_string()))?;
        let _ = encode_request::<Req>;
        self.send_command_raw(Req::PAYLOAD_TYPE, body).await
    }

    /// Как send_command, но глотает только Error::Command.
    pub async fn try_send_command<Req, Res>(&self, req: Req) -> Result<Option<Res>>
    where
        Req: PayloadMessage,
        Res: PayloadMessage,
    {
        match self.send_command::<Req, Res>(req).await {
            Ok(r) => Ok(Some(r)),
            Err(Error::Command(_)) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

// Нужен RwLock? Убрал неиспользуемый — проверю compile.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_demo() {
        let c = OpenApiClient::builder().demo().build();
        assert_eq!(c.config().host, crate::config::DEMO_HOST);
        assert_eq!(c.state(), ConnectionState::Closed);
    }
}
