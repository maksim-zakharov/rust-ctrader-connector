# rust-ctrader-connector — контекст для LLM

Rust-клиент [cTrader Open API](https://help.ctrader.com/open-api/): Protobuf поверх TLS TCP / WSS + REST OAuth/Connect.

## Preflight перед «готово»

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
```

Live (опционально):

```bash
# .env: CTRADER_CLIENT_ID/SECRET; portal Redirect URI = http://127.0.0.1:18765/callback
cargo run --bin oauth-login          # → .ctrader-session.json (gitignore)
cargo test --features live --test live_demo -- --ignored --nocapture
```

## Структура

- `proto/` — vendored Spotware `.proto` (`scripts/pull-proto.ps1`)
- `src/client.rs` — `OpenApiClient` (RPC, heartbeat, reconnect, events)
- `src/transport/` — TLS TCP, Plain TCP, WSS, Plain WS
- `src/framing.rs` — 4-byte BE length prefix (только TCP)
- `src/api/` — typed wrappers на все `ProtoOA*Req`
- `src/rest/` — OAuth token + Connect profile/accounts
- `src/mock_server.rs` — локальный backend для e2e
- `tests/e2e_mock.rs`, `tests/api_methods.rs`, `tests/live_demo.rs`

## Публикация

Крейт внутренний: `publish = false`. На crates.io не публиковать.
Потребители подключают его локальным `path` к соседнему репозиторию.

## Конвенции

- Публичный API и идентификаторы — на английском; комментарии/`tracing` — можно на русском.
- Не тащить бизнес-логику ордеров/портфеля в крейт (это потребитель).
- JSON protocol (`*:5036`) вне scope v1.
