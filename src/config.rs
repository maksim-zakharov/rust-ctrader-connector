//! Конфигурация клиента Open API.

use std::time::Duration;

/// Хост demo Protobuf.
pub const DEMO_HOST: &str = "demo.ctraderapi.com";
/// Хост live Protobuf.
pub const LIVE_HOST: &str = "live.ctraderapi.com";
/// Порт Protobuf (TCP / WSS).
pub const PROTOBUF_PORT: u16 = 5035;

/// Интервал heartbeat по умолчанию (документация: не реже 10 с).
pub const DEFAULT_HEARTBEAT_INTERVAL: Duration = Duration::from_secs(10);
/// Таймаут команды по умолчанию.
pub const DEFAULT_COMMAND_TIMEOUT: Duration = Duration::from_secs(30);
/// Начальная задержка reconnect.
pub const DEFAULT_RECONNECT_DELAY: Duration = Duration::from_secs(1);
/// Потолок задержки reconnect.
pub const DEFAULT_MAX_RECONNECT_DELAY: Duration = Duration::from_secs(30);
/// Максимум попыток reconnect; 0 = без лимита.
pub const DEFAULT_MAX_RECONNECT_ATTEMPTS: u32 = 0;

/// Окружение Open API.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Environment {
    /// demo.ctraderapi.com
    Demo,
    /// live.ctraderapi.com
    Live,
}

impl Environment {
    /// Хост для окружения.
    pub fn host(self) -> &'static str {
        match self {
            Self::Demo => DEMO_HOST,
            Self::Live => LIVE_HOST,
        }
    }
}

/// Вид транспорта.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TransportKind {
    /// TLS TCP с 4-byte BE length prefix.
    #[default]
    Tcp,
    /// WebSocket Secure, binary frame = raw ProtoMessage.
    WebSocket,
    /// Нешифрованный TCP (только для локальных e2e / mock).
    PlainTcp,
    /// Нешифрованный WebSocket `ws://` (локальный mock).
    PlainWebSocket,
}

/// Конфигурация клиента.
#[derive(Debug, Clone)]
pub struct Config {
    /// Хост.
    pub host: String,
    /// Порт.
    pub port: u16,
    /// Транспорт.
    pub transport: TransportKind,
    /// Автоматический reconnect.
    pub auto_reconnect: bool,
    /// Максимум попыток reconnect; 0 = бесконечно.
    pub max_reconnect_attempts: u32,
    /// Начальная задержка reconnect.
    pub reconnect_delay: Duration,
    /// Потолок задержки reconnect.
    pub max_reconnect_delay: Duration,
    /// Интервал heartbeat; `Duration::ZERO` = выкл.
    pub heartbeat_interval: Duration,
    /// Таймаут ожидания ответа команды.
    pub command_timeout: Duration,
    /// Один retry при BLOCKED_PAYLOAD_TYPE.
    pub rate_limit_retry: bool,
    /// Таймаут TLS handshake / connect.
    pub connect_timeout: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            host: DEMO_HOST.to_string(),
            port: PROTOBUF_PORT,
            transport: TransportKind::Tcp,
            auto_reconnect: true,
            max_reconnect_attempts: DEFAULT_MAX_RECONNECT_ATTEMPTS,
            reconnect_delay: DEFAULT_RECONNECT_DELAY,
            max_reconnect_delay: DEFAULT_MAX_RECONNECT_DELAY,
            heartbeat_interval: DEFAULT_HEARTBEAT_INTERVAL,
            command_timeout: DEFAULT_COMMAND_TIMEOUT,
            rate_limit_retry: true,
            connect_timeout: Duration::from_secs(15),
        }
    }
}

impl Config {
    /// Конфиг для demo.
    pub fn demo() -> Self {
        Self {
            host: DEMO_HOST.to_string(),
            ..Self::default()
        }
    }

    /// Конфиг для live.
    pub fn live() -> Self {
        Self {
            host: LIVE_HOST.to_string(),
            ..Self::default()
        }
    }

    /// Конфиг для локального mock (plain TCP).
    pub fn local_plain(host: impl Into<String>, port: u16) -> Self {
        Self {
            host: host.into(),
            port,
            transport: TransportKind::PlainTcp,
            auto_reconnect: false,
            heartbeat_interval: Duration::ZERO,
            ..Self::default()
        }
    }

    /// Вычисляет задержку reconnect с экспонентой и jitter.
    pub fn compute_reconnect_delay_ms(&self, attempt: u32) -> u64 {
        compute_reconnect_delay_ms(
            self.reconnect_delay.as_millis() as u64,
            self.max_reconnect_delay.as_millis() as u64,
            attempt,
        )
    }
}

/// Экспоненциальный backoff с jitter `[0.5, 1.0) * capped`.
///
/// `attempt` начинается с 1.
pub fn compute_reconnect_delay_ms(base_ms: u64, max_ms: u64, attempt: u32) -> u64 {
    let attempt = attempt.max(1);
    let exp = (attempt - 1).min(20);
    let capped = base_ms.saturating_mul(1u64 << exp).min(max_ms);
    let jitter = 0.5 + rand::random::<f64>() * 0.5;
    ((capped as f64) * jitter).floor() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn задержка_растёт_и_ограничивается_потолком() {
        let base = 1000;
        let max = 5000;
        for attempt in 1..=10 {
            let d = compute_reconnect_delay_ms(base, max, attempt);
            // jitter ∈ [0.5, 1.0) от min(base*2^(n-1), max)
            assert!(d <= max, "delay={d} attempt={attempt}");
            assert!(d >= base / 2, "delay={d} attempt={attempt}");
        }
        // На больших attempt должен упираться в потолок (с учётом jitter ≥ max/2).
        let late = compute_reconnect_delay_ms(base, max, 20);
        assert!(late >= max / 2 && late <= max, "late={late}");
    }

    #[test]
    fn demo_и_live_хосты() {
        assert_eq!(Config::demo().host, DEMO_HOST);
        assert_eq!(Config::live().host, LIVE_HOST);
        assert_eq!(Environment::Demo.host(), DEMO_HOST);
    }
}
