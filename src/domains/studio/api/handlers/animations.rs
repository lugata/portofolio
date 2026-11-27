// src/apps/studio/controllers/animations.rs
// HTTP handlers for `/api/animations/*` (softcoded RK4 spring presets & per-section config).

use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};

use crate::domains::studio::infra::require_root;
use super::JSON_HEADER;
use crate::common::escape_json;
use crate::AppState;

pub async fn get_animations_handler(State(state): State<AppState>) -> impl IntoResponse {
    (StatusCode::OK, JSON_HEADER, state.studio.snapshot().to_json())
}

pub async fn update_animations_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> impl IntoResponse {
    if let Err(err) = require_root(&state, &headers) {
        return err.into_response();
    }
    let updated = state.studio.update_global_and_section(&body);
    (StatusCode::OK, JSON_HEADER, updated.to_json()).into_response()
}

pub async fn upsert_preset_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> impl IntoResponse {
    if let Err(err) = require_root(&state, &headers) {
        return err.into_response();
    }
    match state.studio.upsert_preset(&body) {
        Ok(snap) => (StatusCode::OK, JSON_HEADER, snap.to_json()).into_response(),
        Err(msg) => (
            StatusCode::BAD_REQUEST,
            JSON_HEADER,
            format!(r#"{{"error":"{}"}}"#, escape_json(msg)),
        )
            .into_response(),
    }
}

pub async fn reset_animations_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(err) = require_root(&state, &headers) {
        return err.into_response();
    }
    let snap = state.studio.reset_defaults();
    (StatusCode::OK, JSON_HEADER, snap.to_json()).into_response()
}

