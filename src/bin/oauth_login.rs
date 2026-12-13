//! Интерактивный OAuth login.
//!
//! ```text
//! # в .env: CTRADER_CLIENT_ID, CTRADER_CLIENT_SECRET
//! # в Open API portal → Redirect URIs: http://127.0.0.1:18765/callback
//! cargo run --bin oauth-login
//! ```

use rust_ctrader_connector::oauth_login::{run_oauth_login, OAuthLoginOptions};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .try_init()
        .ok();

    let _ = dotenvy::dotenv();
    match OAuthLoginOptions::from_env() {
        Ok(opts) => match run_oauth_login(opts).await {
            Ok(session) => {
                println!(
                    "OK: access_token len={}, refresh_token len={}, expires_at={}",
                    session.access_token.len(),
                    session.refresh_token.len(),
                    session.expires_at_unix
                );
            }
            Err(e) => {
                eprintln!("oauth-login error: {e}");
                std::process::exit(1);
            }
        },
        Err(e) => {
            eprintln!("{e}");
            eprintln!("Заполни .env (CTRADER_CLIENT_ID / CTRADER_CLIENT_SECRET).");
            std::process::exit(1);
        }
    }
}
