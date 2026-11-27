// src/apps/studio/controllers/dashboard.rs
// SSR entry controller for `/manage`: gates access behind root session auth.

use axum::{
    extract::State,
    http::HeaderMap,
    response::Html,
};

use crate::domains::studio::views::{render_manage_page, render_root_login_page_with_copy};
use crate::AppState;

pub async fn manage_page_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Html<String> {
    let snap = state.studio.snapshot();
    if !state.auth.verify_headers(&headers) {
        return Html(render_root_login_page_with_copy(&snap.texts));
    }
    let projects = state.projects.find_all();
    let images = state.projects.all_images();
    Html(render_manage_page(&snap, &projects, &images))
}

