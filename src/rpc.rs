//! Карта ожидающих команд по clientMsgId.

use std::collections::HashMap;
use std::sync::Arc;

use parking_lot::Mutex;
use tokio::sync::oneshot;

use crate::error::{CommandError, Error, Result};
use crate::payload::{self, message_client_msg_id, message_payload};
use crate::proto::ProtoMessage;

/// Ответ на команду (сырой ProtoMessage).
pub type CommandResponse = ProtoMessage;

/// Карта pending-команд.
#[derive(Default)]
pub struct CommandMap {
    inner: Mutex<HashMap<String, oneshot::Sender<Result<CommandResponse>>>>,
}

impl CommandMap {
    /// Создаёт пустую карту.
    pub fn new() -> Self {
        Self::default()
    }

    /// Регистрирует ожидание ответа.
    pub fn register(&self, client_msg_id: String) -> oneshot::Receiver<Result<CommandResponse>> {
        let (tx, rx) = oneshot::channel();
        self.inner.lock().insert(client_msg_id, tx);
        rx
    }

    /// Доставляет ответ по clientMsgId. Возвращает true, если команда найдена.
    pub fn complete(&self, client_msg_id: &str, result: Result<CommandResponse>) -> bool {
        if let Some(tx) = self.inner.lock().remove(client_msg_id) {
            let _ = tx.send(result);
            true
        } else {
            false
        }
    }

    /// Отклоняет все ожидающие команды.
    pub fn reject_all(&self, err: Error) {
        let pending: Vec<_> = self.inner.lock().drain().collect();
        for (_, tx) in pending {
            let _ = tx.send(Err(err.clone()));
        }
    }

    /// Число ожидающих команд.
    pub fn len(&self) -> usize {
        self.inner.lock().len()
    }

    /// Пуста ли карта.
    pub fn is_empty(&self) -> bool {
        self.inner.lock().is_empty()
    }
}

/// Разбирает ProtoMessage: ошибка или успех.
pub fn interpret_response(msg: ProtoMessage) -> Result<ProtoMessage> {
    let client_msg_id = message_client_msg_id(&msg).map(|s| s.to_string());
    if msg.payload_type == payload::oa::ERROR_RES {
        let err = payload::decode_payload::<crate::proto::ProtoOaErrorRes>(message_payload(&msg))?;
        return Err(Error::Command(CommandError {
            error_code: err.error_code,
            description: err.description.unwrap_or_default(),
            retry_after: err.retry_after.filter(|v| *v > 0),
            client_msg_id,
            payload_type: Some(msg.payload_type),
            ctid_trader_account_id: err.ctid_trader_account_id,
        }));
    }
    if msg.payload_type == payload::common::ERROR_RES {
        let err = payload::decode_payload::<crate::proto::ProtoErrorRes>(message_payload(&msg))?;
        return Err(Error::Command(CommandError {
            error_code: err.error_code,
            description: err.description.unwrap_or_default(),
            retry_after: None,
            client_msg_id,
            payload_type: Some(msg.payload_type),
            ctid_trader_account_id: None,
        }));
    }
    Ok(msg)
}

/// Обёртка Arc над CommandMap.
pub type SharedCommandMap = Arc<CommandMap>;

#[cfg(test)]
mod tests {
    use super::*;
    use prost::Message;

    #[tokio::test]
    async fn register_и_complete() {
        let map = CommandMap::new();
        let rx = map.register("id-1".into());
        assert_eq!(map.len(), 1);
        let msg = ProtoMessage {
            payload_type: 2101,
            payload: None,
            client_msg_id: Some("id-1".into()),
        };
        assert!(map.complete("id-1", Ok(msg.clone())));
        let got = rx.await.unwrap().unwrap();
        assert_eq!(got.payload_type, 2101);
        assert!(map.is_empty());
    }

    #[tokio::test]
    async fn reject_all_закрывает_ожидания() {
        let map = CommandMap::new();
        let rx = map.register("a".into());
        map.reject_all(Error::ConnectionClosed);
        let err = rx.await.unwrap().unwrap_err();
        assert!(matches!(err, Error::ConnectionClosed));
    }

    #[test]
    fn interpret_oa_error() {
        let err = crate::proto::ProtoOaErrorRes {
            payload_type: Some(payload::oa::ERROR_RES as i32),
            ctid_trader_account_id: Some(1),
            error_code: "BLOCKED_PAYLOAD_TYPE".into(),
            description: Some("slow down".into()),
            maintenance_end_timestamp: None,
            retry_after: Some(3),
        };
        let mut payload = Vec::new();
        err.encode(&mut payload).unwrap();
        let msg = ProtoMessage {
            payload_type: payload::oa::ERROR_RES,
            payload: Some(payload),
            client_msg_id: Some("x".into()),
        };
        let e = interpret_response(msg).unwrap_err();
        match e {
            Error::Command(c) => {
                assert_eq!(c.error_code, "BLOCKED_PAYLOAD_TYPE");
                assert_eq!(c.retry_after, Some(3));
            }
            other => panic!("unexpected {other:?}"),
        }
    }
}
