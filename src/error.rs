use axum::{
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};

use crate::models::escape_json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("render failed: {0}")]
    Render(#[from] proa::WriteError),
    #[error("{0}")]
    BadRequest(String),
    #[error("{0}")]
    Unauthorized(&'static str),
    #[error("{0}")]
    NotFound(&'static str),
    #[error("{0}")]
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::Render(err) => {
                tracing::error!(error = %err, "render failed");
                (StatusCode::INTERNAL_SERVER_ERROR, "request failed").into_response()
            }
            AppError::BadRequest(msg) => json_error(StatusCode::BAD_REQUEST, &msg),
            AppError::Unauthorized(msg) => json_error(StatusCode::UNAUTHORIZED, msg),
            AppError::NotFound(msg) => json_error(StatusCode::NOT_FOUND, msg),
            AppError::Internal(msg) => {
                tracing::error!(error = %msg, "internal server error");
                json_error(StatusCode::INTERNAL_SERVER_ERROR, &msg)
            }
        }
    }
}

fn json_error(status: StatusCode, msg: &str) -> Response {
    let body = format!(r#"{{"error":"{}"}}"#, escape_json(msg));
    (
        status,
        [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
        body,
    )
        .into_response()
}
