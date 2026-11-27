// Pure route declaration for Management Studio (handlers live cleanly in `handlers/`).

use axum::{
    extract::DefaultBodyLimit,
    routing::{get, post},
    Router,
};

use super::handlers::{animations, auth, media, texts};
pub use super::handlers::dashboard::manage_page_handler;
use crate::AppState;

pub fn auth_router() -> Router<AppState> {
    Router::new()
        .route("/login", post(auth::login_handler))
        .route("/logout", post(auth::logout_handler))
        .route("/session", get(auth::session_handler))
}

pub fn animations_router() -> Router<AppState> {
    Router::new()
        .route(
            "/",
            get(animations::get_animations_handler).post(animations::update_animations_handler),
        )
        .route("/presets", post(animations::upsert_preset_handler))
        .route("/reset", post(animations::reset_animations_handler))
}

pub fn profile_router() -> Router<AppState> {
    Router::new().route(
        "/",
        get(media::get_profile_handler).post(media::update_profile_handler),
    )
}

pub fn texts_router() -> Router<AppState> {
    Router::new()
        .route("/", get(texts::get_texts_handler).post(texts::update_texts_handler))
        .route("/reset", post(texts::reset_texts_handler))
}

pub fn images_api_router() -> Router<AppState> {
    Router::new()
        .route("/", get(media::list_images_handler))
        .route(
            "/upload/{target}",
            post(media::upload_image_handler)
                .layer(DefaultBodyLimit::max(media::MAX_UPLOAD_BYTES)),
        )
}

