// src/apps/studio/controllers/texts.rs
// HTTP handlers for `/api/texts/*` (all softcoded UI copy, menu drawer tabs & bench stations).

use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};

use crate::domains::studio::infra::require_root;
use super::JSON_HEADER;
use crate::AppState;

pub async fn get_texts_handler(State(state): State<AppState>) -> impl IntoResponse {
    (
        StatusCode::OK,
        JSON_HEADER,
        state.studio.snapshot().texts.to_api_json(),
    )
}

pub async fn update_texts_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> impl IntoResponse {
    if let Err(err) = require_root(&state, &headers) {
        return err.into_response();
    }
    let texts = state.studio.update_texts(&body);
    (StatusCode::OK, JSON_HEADER, texts.to_api_json()).into_response()
}

pub async fn reset_texts_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(err) = require_root(&state, &headers) {
        return err.into_response();
    }
    let texts = state.studio.reset_texts();
    (StatusCode::OK, JSON_HEADER, texts.to_api_json()).into_response()
}

