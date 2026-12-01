use std::time::Duration;

use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

use portfolio_api::{app, config, routes};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    let cfg = config::Config::from_env()?;
    let addr = cfg.address;
    let base_path = cfg.base_path.clone();
    let state = app::AppState::connect(cfg).await;
    tracing::info!(
        database_mode = state.db.mode_label(),
        "initialized storage layer"
    );
    let router = routes::router(state, base_path)?;
    let listener = TcpListener::bind(addr).await?;
    tracing::info!(address = %listener.local_addr()?, "Proa portfolio site listening");
    let _ = proa::axum::serve(listener, router, Duration::from_secs(30)).await?;
    Ok(())
}
