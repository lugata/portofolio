use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::Response,
};

use crate::app::AppState;
use crate::endpoints::auth::{json_response, require_root};
use crate::models::{
    contact_list_to_json, escape_json, json, sanitize_contact_email, sanitize_contact_text, text,
};

fn err_json(status: StatusCode, msg: &str) -> Response {
    json_response(status, format!(r#"{{"error":"{}"}}"#, escape_json(msg)))
}

/// Public "Let's talk" message submission (`POST /api/contact`).
pub async fn submit(State(state): State<AppState>, body: String) -> Response {
    let name = json::extract_str(&body, "name")
        .map(|s| sanitize_contact_text(&s, 120))
        .unwrap_or_default();
    if name.is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "Field 'name' is required.");
    }

    let Some(email) = json::extract_str(&body, "email").and_then(|s| sanitize_contact_email(&s))
    else {
        return err_json(StatusCode::BAD_REQUEST, "Valid 'email' is required.");
    };

    let message = json::extract_str(&body, "message")
        .map(|s| sanitize_contact_text(&s, 2000))
        .unwrap_or_default();
    if message.is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "Field 'message' is required.");
    }

    let saved = state.contacts.add(&name, &email, &message).await;
    json_response(
        StatusCode::CREATED,
        format!(
            r#"{{"saved":true,"id":{},"message":{}}}"#,
            saved.id,
            saved.to_json()
        ),
    )
}

/// Root-only inbox list (`GET /api/contact`).
pub async fn list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    json_response(StatusCode::OK, contact_list_to_json(&state.contacts.list()))
}

/// Root-only mark single message read/unread (`POST /api/contact/{id}/read`).
pub async fn mark_read(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<u64>,
    body: String,
) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    let is_read = json::extract_bool(&body, "is_read").unwrap_or(true);
    match state.contacts.set_read(id, is_read).await {
        Some(msg) => json_response(
            StatusCode::OK,
            format!(
                r#"{{"unread_count":{},"message":{}}}"#,
                state.contacts.unread_count(),
                msg.to_json()
            ),
        ),
        None => err_json(StatusCode::NOT_FOUND, text::ERR_NOT_FOUND),
    }
}

/// Root-only mark all messages read (`POST /api/contact/read-all`).
pub async fn mark_all_read(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    state.contacts.mark_all_read().await;
    json_response(StatusCode::OK, r#"{"unread_count":0}"#.to_string())
}

/// Root-only delete message (`DELETE /api/contact/{id}`).
pub async fn delete_one(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<u64>,
) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    if state.contacts.delete(id).await {
        json_response(
            StatusCode::OK,
            format!(
                r#"{{"deleted":true,"id":{},"unread_count":{}}}"#,
                id,
                state.contacts.unread_count()
            ),
        )
    } else {
        err_json(StatusCode::NOT_FOUND, text::ERR_NOT_FOUND)
    }
}
