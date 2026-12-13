//! Логика reconnect: backoff, лимит попыток.

use crate::config::Config;

/// Состояние контроллера reconnect.
#[derive(Debug, Clone, Default)]
pub struct ReconnectState {
    /// Текущая попытка (1-based после первого сбоя).
    pub attempt: u32,
}

impl ReconnectState {
    /// Сброс после успешного open.
    pub fn reset(&mut self) {
        self.attempt = 0;
    }

    /// Увеличивает счётчик и возвращает задержку в мс, либо None если лимит исчерпан.
    pub fn next_delay_ms(&mut self, config: &Config) -> Option<u64> {
        self.attempt = self.attempt.saturating_add(1);
        if config.max_reconnect_attempts > 0 && self.attempt > config.max_reconnect_attempts {
            return None;
        }
        Some(config.compute_reconnect_delay_ms(self.attempt))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn лимит_попыток() {
        let cfg = Config {
            max_reconnect_attempts: 2,
            reconnect_delay: Duration::from_millis(10),
            max_reconnect_delay: Duration::from_millis(100),
            ..Default::default()
        };
        let mut st = ReconnectState::default();
        assert!(st.next_delay_ms(&cfg).is_some());
        assert!(st.next_delay_ms(&cfg).is_some());
        assert!(st.next_delay_ms(&cfg).is_none());
    }

    #[test]
    fn безлимитный_reconnect() {
        let cfg = Config {
            max_reconnect_attempts: 0,
            ..Default::default()
        };
        let mut st = ReconnectState::default();
        for _ in 0..20 {
            assert!(st.next_delay_ms(&cfg).is_some());
        }
    }
}
