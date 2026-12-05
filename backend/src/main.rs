use leptos_config::LeptosOptions;
use realms_service::{Database, router_with_options};
use std::{env, net::SocketAddr};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() > 1 || args.first().is_some_and(|arg| arg != "seed") {
        return Err("usage: realms-service [seed]".into());
    }
    let mut options = LeptosOptions::builder()
        .output_name("realms")
        .site_root(env::var("LEPTOS_SITE_ROOT").unwrap_or_else(|_| "target/site".into()))
        .build();
    let address: SocketAddr = env::var("REALMS_BIND")
        .or_else(|_| env::var("LEPTOS_SITE_ADDR"))
        .unwrap_or_else(|_| "127.0.0.1:3000".into())
        .parse()?;
    if !address.ip().is_loopback() {
        return Err("REALMS_BIND requires a loopback IP address".into());
    }
    options.site_addr = address;
    if let Ok(port) = env::var("LEPTOS_RELOAD_PORT") {
        options.reload_port = port.parse()?;
    }
    let database =
        Database::open(env::var("REALMS_DB").unwrap_or_else(|_| "realms.sqlite3".into()))?;
    if !args.is_empty() {
        database.seed_demo().await?;
        println!("Demo library is ready.");
        return Ok(());
    }
    let listener = TcpListener::bind(address).await?;
    eprintln!("Realms listening on {}", listener.local_addr()?);
    axum::serve(listener, router_with_options(database, options))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
