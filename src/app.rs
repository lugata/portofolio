use axum::{routing::get, Router};

use crate::common::media_assets;
use crate::domains;
use crate::domains::home::home_handler;
use crate::domains::projects::view_projects_html_handler;
use crate::domains::studio::manage_page_handler;
use crate::AppState;

/// Builds the full application router (shared by `main.rs` and HTTP integration tests).
pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(home_handler))
        .route("/projects", get(view_projects_html_handler))
        .route("/manage", get(manage_page_handler))
        .nest("/assets/images", media_assets::images_router())
        .nest("/api", domains::api_router())
        .with_state(state)
}

