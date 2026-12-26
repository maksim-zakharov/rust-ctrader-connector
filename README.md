# rust-ctrader-connector

Rust-клиент [cTrader Open API](https://help.ctrader.com/open-api/).

- **Protobuf** на порту `5035` (TLS TCP и WSS)
- **REST**: OAuth code/refresh → token, Spotware Connect (`/profile`, `/tradingaccounts`)
- Heartbeat, auto-reconnect с backoff+jitter, типизированные методы для всех `ProtoOA*Req`
- Локальный mock-backend для e2e

> Не официальный продукт Spotware.

Внутренний крейт: на crates.io не публикуется.

## Quickstart

```toml
[dependencies]
rust-ctrader-connector = { path = "../rust-ctrader-connector" }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

```rust
use rust_ctrader_connector::OpenApiClient;

#[tokio::main]
async fn main() -> rust_ctrader_connector::Result<()> {
    let client = OpenApiClient::builder().demo().build();
    client.open().await?;
    client.application_auth("CLIENT_ID", "CLIENT_SECRET").await?;
    let accounts = client.accounts_by_access_token("ACCESS_TOKEN").await?;
    let account_id = accounts.ctid_trader_account[0].ctid_trader_account_id as i64;
    client.account_auth(account_id, "ACCESS_TOKEN").await?;
    let symbols = client.symbols_list(account_id, false).await?;
    println!("{} symbols", symbols.symbol.len());
    client.close().await;
    Ok(())
}
```

## Auth / OAuth login (локально)

`clientId` + `clientSecret` авторизуют только **приложение**. Для аккаунта нужен OAuth access token.

### Один раз

1. В [Open API portal](https://openapi.ctrader.com/) → приложение → **Redirect URIs** добавь ровно:
   `http://127.0.0.1:18765/callback`
2. В `.env`: `CTRADER_CLIENT_ID`, `CTRADER_CLIENT_SECRET`, `CTRADER_REDIRECT_URI` (уже в `.env.example`).
3. Запусти логин — откроется браузер, ты выдаёшь доступ, редирект на localhost, токены пишутся в **`.ctrader-session.json`** (в `.gitignore`):

```bash
cargo run --bin oauth-login
```

Повторно авторизоваться не нужно: live-тесты читают сессию и при истечении access делают refresh.

### Программно

1. `authorize_url` / `run_oauth_login`
2. `exchange_code` / `refresh_access_token`
3. Сокет: `application_auth` → `accounts_by_access_token` → `account_auth`

## Транспорты

| Kind | Описание |
|------|----------|
| `Tcp` (default) | TLS + length-prefix 4 BE |
| `WebSocket` | `wss://host:5035`, binary = raw `ProtoMessage` |
| `PlainTcp` / `PlainWebSocket` | только для локальных e2e/mock |

Hosts: `demo.ctraderapi.com` / `live.ctraderapi.com`, port `5035`.

## Тесты

```bash
cargo test
cargo run --bin mock-server   # MOCK_PORT=15035
```

Live (demo):

```bash
# .env + redirect URI в portal (см. Auth выше)
cargo run --bin oauth-login
cargo test --features live --test live_demo -- --ignored --nocapture
```

## Обновление proto

```powershell
./scripts/pull-proto.ps1
```

## Лицензия

MIT
