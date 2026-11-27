// src/apps/studio/controllers/auth.rs
// HTTP handlers for `/api/auth/{login,logout,session}` (strictly root-gated).

use axum::{
    extract::State,
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
};

use crate::domains::studio::infra::SESSION_COOKIE;
use super::JSON_HEADER;
use crate::common::{escape_json, json};
use crate::AppState;

pub async fn login_handler(State(state): State<AppState>, body: String) -> impl IntoResponse {
    let username = json::extract_str(&body, "username").unwrap_or_default();
    let password = json::extract_str(&body, "password").unwrap_or_default();
    match state.auth.login(&state.config, &username, &password) {
        Some(token) => {
            let cookie = format!(
                "{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age=43200"
            );
            (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, "application/json".to_string()),
                    (header::SET_COOKIE, cookie),
                ],
                format!(
                    r#"{{"authenticated":true,"username":"root","role":"root","token":"{}"}}"#,
                    escape_json(&token)
                ),
            )
        }
        None => (
            StatusCode::UNAUTHORIZED,
            [
                (header::CONTENT_TYPE, "application/json".to_string()),
                (header::SET_COOKIE, String::new()),
            ],
            r#"{"authenticated":false,"error":"Invalid root credentials."}"#.to_string(),
        ),
    }
}

pub async fn logout_handler(State(state): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    state.auth.logout_headers(&headers);
    let clear_cookie = format!("{SESSION_COOKIE}=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0");
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "application/json".to_string()),
            (header::SET_COOKIE, clear_cookie),
        ],
        r#"{"authenticated":false}"#.to_string(),
    )
}

pub async fn session_handler(State(state): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    let ok = state.auth.verify_headers(&headers);
    let body = if ok {
        r#"{"authenticated":true,"username":"root","role":"root"}"#
    } else {
        r#"{"authenticated":false}"#
    };
    (StatusCode::OK, JSON_HEADER, body.to_string())
}

