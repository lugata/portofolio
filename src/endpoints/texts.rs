use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Response,
};

use crate::app::AppState;
use crate::endpoints::auth::{json_response, require_root};

pub async fn get_all(State(state): State<AppState>) -> Response {
    json_response(StatusCode::OK, state.studio.snapshot().texts.to_api_json())
}

pub async fn update(State(state): State<AppState>, headers: HeaderMap, body: String) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    let texts = state.studio.update_texts(&body).await;
    json_response(StatusCode::OK, texts.to_api_json())
}

pub async fn reset(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    let texts = state.studio.reset_texts().await;
    json_response(StatusCode::OK, texts.to_api_json())
}
