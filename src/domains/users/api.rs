use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Router,
};

use super::domain::User;
use crate::common::{escape_json, text};
use crate::AppState;

const JSON_HEADER: [(&str, &str); 1] = [("content-type", "application/json")];

fn user_to_json(u: &User) -> String {
    format!(
        r#"{{"id":{},"username":"{}","email":"{}","role":"{}"}}"#,
        u.id,
        escape_json(&u.username),
        escape_json(&u.email),
        escape_json(&u.role)
    )
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_users_handler))
        .route("/{id}", get(get_user_handler))
}

async fn list_users_handler(State(state): State<AppState>) -> impl IntoResponse {
    let items: Vec<String> = state.users.find_all().iter().map(user_to_json).collect();
    (StatusCode::OK, JSON_HEADER, format!("[{}]", items.join(",")))
}

async fn get_user_handler(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> impl IntoResponse {
    match state.users.find_by_id(id) {
        Some(u) => (StatusCode::OK, JSON_HEADER, user_to_json(&u)),
        None => (
            StatusCode::NOT_FOUND,
            JSON_HEADER,
            format!(r#"{{"error":"{}"}}"#, escape_json(text::ERR_NOT_FOUND)),
        ),
    }
}

