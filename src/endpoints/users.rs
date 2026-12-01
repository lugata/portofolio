use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Response,
};

use crate::app::AppState;
use crate::endpoints::auth::json_response;
use crate::models::{escape_json, text, User};

fn user_to_json(u: &User) -> String {
    format!(
        r#"{{"id":{},"username":"{}","email":"{}","role":"{}"}}"#,
        u.id,
        escape_json(&u.username),
        escape_json(&u.email),
        escape_json(&u.role)
    )
}

pub async fn list(State(state): State<AppState>) -> Response {
    let items: Vec<String> = state.users.find_all().iter().map(user_to_json).collect();
    json_response(StatusCode::OK, format!("[{}]", items.join(",")))
}

pub async fn get_one(State(state): State<AppState>, Path(id): Path<u64>) -> Response {
    match state.users.find_by_id(id) {
        Some(u) => json_response(StatusCode::OK, user_to_json(&u)),
        None => json_response(
            StatusCode::NOT_FOUND,
            format!(r#"{{"error":"{}"}}"#, escape_json(text::ERR_NOT_FOUND)),
        ),
    }
}
