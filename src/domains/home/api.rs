use axum::{extract::State, response::Html};

use super::views::render_home_page_with_copy;
use crate::AppState;

/// Axum HTTP handler for `GET /`.
pub async fn home_handler(State(state): State<AppState>) -> Html<String> {
    let projects = state.projects.find_all();
    let images = state.projects.all_images();
    let snap = state.studio.snapshot();
    Html(render_home_page_with_copy(&projects, &images, &snap.profile, &snap.texts))
}

