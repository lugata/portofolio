use std::path::Path as FsPath;

use axum::{
    extract::Path,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};
use tower_http::services::ServeDir;

const DEFAULT_PORTRAIT_PNG: &[u8] = include_bytes!("../Dauw Bastha Fiastat Lugata.png");
const DEFAULT_PORTRAIT_480_WEBP: &[u8] = include_bytes!("assets/portrait-480.webp");
const DEFAULT_PORTRAIT_960_WEBP: &[u8] = include_bytes!("assets/portrait-960.webp");
const DEFAULT_PORTRAIT_480_AVIF: &[u8] = include_bytes!("assets/portrait-480.avif");
const DEFAULT_PORTRAIT_960_AVIF: &[u8] = include_bytes!("assets/portrait-960.avif");
const DEFAULT_PORTRAIT_OG_JPG: &[u8] = include_bytes!("assets/portrait-og.jpg");
const BENCH_SVG: &[u8] = include_bytes!("pages/home_sections/bench.svg");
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
    } else if lower.ends_with(".avif") {
        Some("image/avif")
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

    if let Some((ct, bytes)) = match file.as_str() {
        "portrait.png" => Some(("image/png", DEFAULT_PORTRAIT_PNG)),
        "portrait-480.webp" => Some(("image/webp", DEFAULT_PORTRAIT_480_WEBP)),
        "portrait-960.webp" => Some(("image/webp", DEFAULT_PORTRAIT_960_WEBP)),
        "portrait-480.avif" => Some(("image/avif", DEFAULT_PORTRAIT_480_AVIF)),
        "portrait-960.avif" => Some(("image/avif", DEFAULT_PORTRAIT_960_AVIF)),
        "portrait-og.jpg" => Some(("image/jpeg", DEFAULT_PORTRAIT_OG_JPG)),
        "favicon.svg" => Some(("image/svg+xml", FAVICON_SVG)),
        _ => None,
    } {
        return (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, ct),
                (header::CACHE_CONTROL, "public, max-age=3600"),
            ],
            bytes,
        )
            .into_response();
    }

    StatusCode::NOT_FOUND.into_response()
}

pub async fn studio_admin_script() -> Response {
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            ),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        crate::components::motion::motion_admin_script(),
    )
        .into_response()
}

pub async fn footer_game_script() -> Response {
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            ),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        crate::components::motion::motion_footer_game_script(),
    )
        .into_response()
}

pub async fn bench_svg() -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "image/svg+xml; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        BENCH_SVG,
    )
        .into_response()
}
