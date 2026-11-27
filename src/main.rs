// src/main.rs
// Thin server bootstrap — router setup lives in src/app.rs,
// domain modules live in src/domains/{home,projects,studio,users}/, and shared shell in src/common/.

use portfolio_api::common::config::AppConfig;
use portfolio_api::common::text;
use portfolio_api::{build_router, AppState};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let config = AppConfig::load();
    let bind_addr = format!("{}:{}", config.app_host, config.app_port);
    let app = build_router(AppState::new(config));

    let listener = TcpListener::bind(&bind_addr).await.unwrap();
    println!("{} aktif di http://{}", text::APP_TITLE, bind_addr);
    println!("   -> Portfolio Home     : http://{}/", bind_addr);
    println!("   -> Projects Catalog   : http://{}/projects", bind_addr);
    println!("   -> Endpoint API JSON  : http://{}/api/projects", bind_addr);

    axum::serve(listener, app).await.unwrap();
}
