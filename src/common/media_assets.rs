// src/common/media_assets.rs
// Serves uploaded & default portrait images from /assets/images/{file}.
// Strict allowlist prevents path traversal; default portrait is embedded at compile time.

use std::path::Path as FsPath;

use axum::{
    extract::Path,
    http::{header, StatusCode},
    response::IntoResponse,
    routing::get,
    Router,
};

use crate::AppState;

const DEFAULT_PORTRAIT_PNG: &[u8] = include_bytes!("../../Dauw Bastha Fiastat Lugata.png");
pub const IMAGES_DIR: &str = "storage/public/images";

pub fn images_router() -> Router<AppState> {
    Router::new().route("/{file}", get(serve_image_asset))
}

fn is_safe_asset_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 120
        && !name.contains("..")
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

fn image_content_type(file: &str) -> Option<&'static str> {
    let lower = file.to_ascii_lowercase();
    if lower.ends_with(".png") {
        Some("image/png")
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        Some("image/jpeg")
    } else if lower.ends_with(".webp") {
        Some("image/webp")
    } else if lower.ends_with(".gif") {
        Some("image/gif")
    } else if lower.ends_with(".svg") {
        Some("image/svg+xml")
    } else {
        None
    }
}

async fn serve_image_asset(Path(file): Path<String>) -> impl IntoResponse {
    if !is_safe_asset_name(&file) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(content_type) = image_content_type(&file) else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let disk_path = FsPath::new(IMAGES_DIR).join(&file);
    if let Ok(bytes) = std::fs::read(&disk_path) {
        return (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, content_type),
                (header::CACHE_CONTROL, "no-cache"),
            ],
            bytes,
        )
            .into_response();
    }

    if file == "portrait.png" {
        return (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "image/png"),
                (header::CACHE_CONTROL, "public, max-age=3600"),
            ],
            DEFAULT_PORTRAIT_PNG,
        )
            .into_response();
    }

    StatusCode::NOT_FOUND.into_response()
}

