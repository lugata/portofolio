use std::path::Path as FsPath;

use axum::{
    extract::Path,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};
use tower_http::services::ServeDir;

const DEFAULT_PORTRAIT_PNG: &[u8] = include_bytes!("../Dauw Bastha Fiastat Lugata.png");
const FAVICON_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" rx="8" fill="#0a0a0c"/><text x="16" y="22" text-anchor="middle" fill="#ffffff" font-family="sans-serif" font-size="17" font-weight="800">L.</text></svg>"##;
pub const IMAGES_DIR: &str = "storage/public/images";

pub fn service(base_path: proa::BasePath) -> axum::Router {
    proa::axum::base_path_assets(
        axum::Router::new().fallback_service(
            // proa-perf-ok: only for a bare `cargo test`; a build serves the catalog
            ServeDir::new("public").append_index_html_on_directories(false),
        ),
        base_path,
    )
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

pub async fn image_asset(Path(file): Path<String>) -> Response {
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

    if file == "favicon.svg" {
        return (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "image/svg+xml"),
                (header::CACHE_CONTROL, "public, max-age=3600"),
            ],
            FAVICON_SVG,
        )
            .into_response();
    }

    StatusCode::NOT_FOUND.into_response()
}
