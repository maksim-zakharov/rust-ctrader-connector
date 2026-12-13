//! Локальный mock Open API (plain TCP length-prefix). Запуск: `cargo run --bin mock-server`.

use std::env;

use rust_ctrader_connector::mock_server;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .try_init()
        .ok();
    let port: u16 = env::var("MOCK_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(15035);
    let addr = format!("127.0.0.1:{port}");
    println!("mock-server listening on {addr}");
    if let Err(e) = mock_server::run_tcp(&addr).await {
        eprintln!("mock-server error: {e}");
        std::process::exit(1);
    }
}
