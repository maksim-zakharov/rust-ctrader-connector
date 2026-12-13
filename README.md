# rust-ctrader-connector

Rust-клиент [cTrader Open API](https://help.ctrader.com/open-api/).

- **Protobuf** на порту `5035` (TLS TCP и WSS)
- **REST**: OAuth code/refresh → token, Spotware Connect (`/profile`, `/tradingaccounts`)
- Heartbeat, auto-reconnect с backoff+jitter, типизированные методы для всех `ProtoOA*Req`
- Локальный mock-backend для e2e

> Не официальный продукт Spotware.

## Quickstart

```toml
[dependencies]
rust-ctrader-connector = { git = "https://github.com/maksim-zakharov/rust-ctrader-connector" }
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

## Auth

1. OAuth authorize URL: `authorize_url(client_id, redirect_uri, OAuthScope::Trading)`
2. Обмен code → tokens: `exchange_code(...)` → `https://openapi.ctrader.com/apps/token`
3. Refresh: REST `refresh_access_token` или protobuf `refresh_token_protobuf`
4. На сокете: `application_auth` → `accounts_by_access_token` → `account_auth`
5. Connect HTTP (Bearer): `profile`, `trading_accounts`

Playground-токены можно положить в `.env` (см. `.env.example`).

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
cp .env.example .env   # заполнить
cargo test --features live --test live_demo -- --ignored --nocapture
```

## Обновление proto

```powershell
./scripts/pull-proto.ps1
```

## Лицензия

MIT
