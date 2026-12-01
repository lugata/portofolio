use std::path::Path as FsPath;

use axum::{
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::Response,
};

use crate::app::AppState;
use crate::endpoints::auth::{json_response, require_root};
use crate::models::{escape_json, text};
use crate::static_assets::IMAGES_DIR;

pub const MAX_UPLOAD_BYTES: usize = 8 * 1024 * 1024;

pub async fn get_profile(State(state): State<AppState>) -> Response {
    json_response(StatusCode::OK, state.studio.snapshot().profile.to_json())
}

pub async fn update_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    match state.studio.update_profile(&body).await {
        Ok(profile) => json_response(StatusCode::OK, profile.to_json()),
        Err(msg) => json_response(
            StatusCode::BAD_REQUEST,
            format!(r#"{{"error":"{}"}}"#, escape_json(msg)),
        ),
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
    } else if let Ok(text_body) = std::str::from_utf8(bytes) {
        let lower = text_body.trim_start().to_ascii_lowercase();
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

pub async fn list_images(State(state): State<AppState>) -> Response {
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
    let files_json: Vec<String> = files
        .iter()
        .map(|f| format!(r#""{}""#, escape_json(f)))
        .collect();

    let mut proj_pairs: Vec<String> = project_images
        .iter()
        .map(|(id, url)| format!(r#""{}":"{}""#, id, escape_json(url)))
        .collect();
    proj_pairs.sort();

    let body = format!(
        r#"{{"avatar_url":"{}","avatar_back_url":"{}","avatar_filter":"{}","files":[{}],"project_images":{{{}}}}}"#,
        escape_json(&profile.avatar_url),
        escape_json(&profile.avatar_back_url),
        escape_json(&profile.avatar_filter),
        files_json.join(","),
        proj_pairs.join(",")
    );
    json_response(StatusCode::OK, body)
}

pub async fn upload_image(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(target): Path<String>,
    body: Bytes,
) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    if body.is_empty() || body.len() > MAX_UPLOAD_BYTES {
        return json_response(
            StatusCode::BAD_REQUEST,
            r#"{"error":"Image payload must be 1B..8MB."}"#.into(),
        );
    }

    let Some(ext) = detect_image_ext(&body) else {
        return json_response(
            StatusCode::BAD_REQUEST,
            r#"{"error":"Unsupported or unsafe image format."}"#.into(),
        );
    };

    let safe_target = match target.as_str() {
        "portrait" => "portrait".to_string(),
        "portrait-back" => "portrait-back".to_string(),
        other if other.starts_with("project-") => {
            let Ok(id) = other.trim_start_matches("project-").parse::<u64>() else {
                return json_response(
                    StatusCode::BAD_REQUEST,
                    r#"{"error":"Invalid project target."}"#.into(),
                );
            };
            if state.projects.find_by_id(id).is_none() {
                return json_response(
                    StatusCode::NOT_FOUND,
                    format!(r#"{{"error":"{}"}}"#, escape_json(text::ERR_NOT_FOUND)),
                );
            }
            format!("project-{id}")
        }
        _ => {
            return json_response(
                StatusCode::BAD_REQUEST,
                r#"{"error":"Invalid upload target."}"#.into(),
            )
        }
    };

    if std::fs::create_dir_all(IMAGES_DIR).is_err() {
        return json_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            r#"{"error":"Failed to prepare storage directory."}"#.into(),
        );
    }

    cleanup_old_target_files(&safe_target);
    let filename = format!("{safe_target}.{ext}");
    let disk_path = FsPath::new(IMAGES_DIR).join(&filename);
    if std::fs::write(&disk_path, &body).is_err() {
        return json_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            r#"{"error":"Failed to persist image."}"#.into(),
        );
    }

    let url = format!("/assets/images/{filename}");
    if let Some(id_str) = safe_target.strip_prefix("project-") {
        if let Ok(id) = id_str.parse::<u64>() {
            state.projects.set_image(id, &url).await;
        }
    } else {
        state.studio.set_avatar_url(&safe_target, &url).await;
    }

    json_response(
        StatusCode::OK,
        format!(
            r#"{{"url":"{}","target":"{}"}}"#,
            escape_json(&url),
            escape_json(&safe_target)
        ),
    )
}
