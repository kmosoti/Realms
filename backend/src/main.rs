use realms_service::{Database, router};
use std::{env, net::SocketAddr};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address: SocketAddr = env::var("REALMS_BIND")
        .unwrap_or_else(|_| "127.0.0.1:3000".into())
        .parse()?;
    if !address.ip().is_loopback() {
        return Err("REALMS_BIND requires a loopback IP address".into());
    }
    let database =
        Database::open(env::var("REALMS_DB").unwrap_or_else(|_| "realms.sqlite3".into()))?;
    let listener = TcpListener::bind(address).await?;
    eprintln!("Realms listening on {}", listener.local_addr()?);
    axum::serve(listener, router(database))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
