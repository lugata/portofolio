pub mod home;
pub mod projects;
pub mod studio;
pub mod users;

use axum::Router;

use crate::AppState;

/// Combines JSON REST API routers exposed by each domain gate.
pub fn api_router() -> Router<AppState> {
    Router::new()
        .nest("/projects", projects::router())
        .nest("/users", users::router())
        .nest("/animations", studio::animations_router())
        .nest("/profile", studio::profile_router())
        .nest("/texts", studio::texts_router())
        .nest("/images", studio::images_api_router())
        .nest("/auth", studio::auth_router())
}

