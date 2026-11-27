// src/apps/studio/controllers/media.rs
// HTTP handlers for `/api/profile` & `/api/images/*` (portrait upload, safe format sniffing & URL overrides).

use std::path::Path as FsPath;

use axum::{
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};

use crate::domains::studio::infra::require_root;
use super::JSON_HEADER;
use crate::common::{escape_json, media_assets::IMAGES_DIR, text};
use crate::AppState;

pub const MAX_UPLOAD_BYTES: usize = 8 * 1024 * 1024;

pub async fn get_profile_handler(State(state): State<AppState>) -> impl IntoResponse {
    (
        StatusCode::OK,
        JSON_HEADER,
        state.studio.snapshot().profile.to_json(),
    )
}

pub async fn update_profile_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> impl IntoResponse {
    if let Err(err) = require_root(&state, &headers) {
        return err.into_response();
    }
    match state.studio.update_profile(&body) {
        Ok(profile) => (StatusCode::OK, JSON_HEADER, profile.to_json()).into_response(),
        Err(msg) => (
            StatusCode::BAD_REQUEST,
            JSON_HEADER,
            format!(r#"{{"error":"{}"}}"#, escape_json(msg)),
        )
            .into_response(),
    }
}

fn detect_image_ext(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if let Ok(text) = std::str::from_utf8(bytes) {
        let lower = text.trim_start().to_ascii_lowercase();
        if (lower.starts_with("<svg") || lower.starts_with("<?xml"))
            && lower.contains("<svg")
            && !lower.contains("<script")
            && !lower.contains("javascript:")
        {
            Some("svg")
        } else {
            None
        }
    } else {
        None
    }
}

fn cleanup_old_target_files(target: &str) {
    for ext in ["png", "jpg", "webp", "gif", "svg"] {
        let _ = std::fs::remove_file(FsPath::new(IMAGES_DIR).join(format!("{target}.{ext}")));
    }
}

pub async fn list_images_handler(State(state): State<AppState>) -> impl IntoResponse {
    let profile = state.studio.snapshot().profile;
    let project_images = state.projects.all_images();

    let mut files = vec!["portrait.png".to_string()];
    if let Ok(entries) = std::fs::read_dir(IMAGES_DIR) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name != ".gitkeep" && !files.contains(&name) {
                files.push(name);
            }
        }
    }
    let files_json: Vec<String> = files.iter().map(|f| format!(r#""{}""#, escape_json(f))).collect();

    let mut proj_pairs: Vec<String> = project_images
        .iter()
        .map(|(id, url)| format!(r#""{}":"{}""#, id, escape_json(url)))
        .collect();
    proj_pairs.sort();

    let json = format!(
        r#"{{"avatar_url":"{}","avatar_back_url":"{}","avatar_filter":"{}","files":[{}],"project_images":{{{}}}}}"#,
        escape_json(&profile.avatar_url),
        escape_json(&profile.avatar_back_url),
        escape_json(&profile.avatar_filter),
        files_json.join(","),
        proj_pairs.join(",")
    );
    (StatusCode::OK, JSON_HEADER, json)
}

pub async fn upload_image_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(target): Path<String>,
    body: Bytes,
) -> impl IntoResponse {
    if let Err(err) = require_root(&state, &headers) {
        return err.into_response();
    }
    if body.is_empty() || body.len() > MAX_UPLOAD_BYTES {
        return (
            StatusCode::BAD_REQUEST,
            JSON_HEADER,
            r#"{"error":"Image payload must be 1B..8MB."}"#.to_string(),
        )
            .into_response();
    }

    let Some(ext) = detect_image_ext(&body) else {
        return (
            StatusCode::BAD_REQUEST,
            JSON_HEADER,
            r#"{"error":"Unsupported or unsafe image format."}"#.to_string(),
        )
            .into_response();
    };

    let safe_target = match target.as_str() {
        "portrait" => "portrait".to_string(),
        "portrait-back" => "portrait-back".to_string(),
        other if other.starts_with("project-") => {
            let Ok(id) = other.trim_start_matches("project-").parse::<u64>() else {
                return (
                    StatusCode::BAD_REQUEST,
                    JSON_HEADER,
                    r#"{"error":"Invalid project target."}"#.to_string(),
                )
                    .into_response();
            };
            if state.projects.find_by_id(id).is_none() {
                return (
                    StatusCode::NOT_FOUND,
                    JSON_HEADER,
                    format!(r#"{{"error":"{}"}}"#, escape_json(text::ERR_NOT_FOUND)),
                )
                    .into_response();
            }
            format!("project-{id}")
        }
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                JSON_HEADER,
                r#"{"error":"Invalid upload target."}"#.to_string(),
            )
                .into_response();
        }
    };

    if std::fs::create_dir_all(IMAGES_DIR).is_err() {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            JSON_HEADER,
            r#"{"error":"Failed to prepare storage directory."}"#.to_string(),
        )
            .into_response();
    }

    cleanup_old_target_files(&safe_target);
    let filename = format!("{safe_target}.{ext}");
    let disk_path = FsPath::new(IMAGES_DIR).join(&filename);
    if std::fs::write(&disk_path, &body).is_err() {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            JSON_HEADER,
            r#"{"error":"Failed to persist image."}"#.to_string(),
        )
            .into_response();
    }

    let url = format!("/assets/images/{filename}");
    if let Some(id_str) = safe_target.strip_prefix("project-") {
        if let Ok(id) = id_str.parse::<u64>() {
            state.projects.set_image(id, &url);
        }
    } else {
        state.studio.set_avatar_url(&safe_target, &url);
    }

    (
        StatusCode::OK,
        JSON_HEADER,
        format!(
            r#"{{"url":"{}","target":"{}"}}"#,
            escape_json(&url),
            escape_json(&safe_target)
        ),
    )
        .into_response()
}

