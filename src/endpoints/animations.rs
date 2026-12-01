use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Response,
};

use crate::app::AppState;
use crate::endpoints::auth::{json_response, require_root};
use crate::models::escape_json;

pub async fn get_all(State(state): State<AppState>) -> Response {
    json_response(StatusCode::OK, state.studio.snapshot().to_json())
}

pub async fn update(State(state): State<AppState>, headers: HeaderMap, body: String) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    let updated = state.studio.update_global_and_section(&body).await;
    json_response(StatusCode::OK, updated.to_json())
}

pub async fn upsert_preset(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    match state.studio.upsert_preset(&body).await {
        Ok(snap) => json_response(StatusCode::OK, snap.to_json()),
        Err(msg) => json_response(
            StatusCode::BAD_REQUEST,
            format!(r#"{{"error":"{}"}}"#, escape_json(msg)),
        ),
    }
}

pub async fn reset(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    let snap = state.studio.reset_defaults().await;
    json_response(StatusCode::OK, snap.to_json())
}
