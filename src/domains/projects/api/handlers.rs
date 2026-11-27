use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{Html, IntoResponse},
};

use super::super::domain::{Project, ProjectDomain};
use super::super::views::project_list_view_with_state;
use crate::common::{escape_json, json, text};
use crate::domains::studio::require_root;
use crate::AppState;

const JSON_HEADER: [(&str, &str); 1] = [("content-type", "application/json")];

fn err_json(status: StatusCode, msg: &str) -> (StatusCode, [(&'static str, &'static str); 1], String) {
    (
        status,
        JSON_HEADER,
        format!(r#"{{"error":"{}"}}"#, escape_json(msg)),
    )
}

fn sanitize_stack(stack: Vec<String>) -> Vec<String> {
    stack
        .into_iter()
        .map(|s| s.trim().chars().take(40).collect::<String>())
        .filter(|s| !s.is_empty())
        .take(12)
        .collect()
}

fn project_to_json(p: &Project, image_url: Option<&str>) -> String {
    let stack_json: Vec<String> = p
        .tech_stack
        .iter()
        .map(|s| format!(r#""{}""#, escape_json(s)))
        .collect();
    let domain = ProjectDomain::from_project(p).slug();
    let img = image_url.unwrap_or("");
    format!(
        r#"{{"id":{},"title":"{}","domain":"{}","description":"{}","image_url":"{}","tech_stack":[{}]}}"#,
        p.id,
        escape_json(&p.title),
        domain,
        escape_json(&p.description),
        escape_json(img),
        stack_json.join(",")
    )
}

/// Menghasilkan tampilan UI HTML menggunakan komponen views
pub async fn view_projects_html_handler(State(state): State<AppState>) -> Html<String> {
    let projects = state.projects.find_all();
    let images = state.projects.all_images();
    let texts = state.studio.snapshot().texts;
    Html(project_list_view_with_state(&projects, &images, &texts))
}

/// Menghasilkan data JSON API mentah
pub async fn list_projects_handler(State(state): State<AppState>) -> impl IntoResponse {
    let images = state.projects.all_images();
    let items: Vec<String> = state
        .projects
        .find_all()
        .iter()
        .map(|p| project_to_json(p, images.get(&p.id).map(String::as_str)))
        .collect();
    (StatusCode::OK, JSON_HEADER, format!("[{}]", items.join(",")))
}

pub async fn get_project_handler(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> impl IntoResponse {
    match state.projects.find_by_id(id) {
        Some(p) => {
            let img = state.projects.image_for(id);
            (StatusCode::OK, JSON_HEADER, project_to_json(&p, img.as_deref()))
        }
        None => err_json(StatusCode::NOT_FOUND, text::ERR_NOT_FOUND),
    }
}

pub async fn create_project_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> impl IntoResponse {
    if let Err(err) = require_root(&state, &headers) {
        return err.into_response();
    }
    let Some(title) = json::extract_str(&body, "title").map(|s| s.trim().to_string()) else {
        return err_json(StatusCode::BAD_REQUEST, "Field 'title' is required.").into_response();
    };
    let Some(description) = json::extract_str(&body, "description").map(|s| s.trim().to_string())
    else {
        return err_json(StatusCode::BAD_REQUEST, "Field 'description' is required.").into_response();
    };
    if title.is_empty() || title.len() > 150 || description.is_empty() || description.len() > 600 {
        return err_json(StatusCode::BAD_REQUEST, "Title or description length out of bounds.")
            .into_response();
    }
    let stack = json::extract_str_vec(&body, "tech_stack")
        .map(sanitize_stack)
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| vec!["Fullstack".to_string()]);
    let created = state.projects.add(&title, &description, stack);
    if let Some(img_url) = json::extract_str(&body, "image_url") {
        state.projects.set_image(created.id, &img_url);
    }
    let img = state.projects.image_for(created.id);
    (
        StatusCode::CREATED,
        JSON_HEADER,
        project_to_json(&created, img.as_deref()),
    )
        .into_response()
}

pub async fn update_project_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<u64>,
    body: String,
) -> impl IntoResponse {
    if let Err(err) = require_root(&state, &headers) {
        return err.into_response();
    }
    let title = json::extract_str(&body, "title").map(|s| s.trim().to_string());
    let description = json::extract_str(&body, "description").map(|s| s.trim().to_string());
    if let Some(ref t) = title
        && (t.is_empty() || t.len() > 150)
    {
        return err_json(StatusCode::BAD_REQUEST, "Invalid title length.").into_response();
    }
    if let Some(ref d) = description
        && (d.is_empty() || d.len() > 600)
    {
        return err_json(StatusCode::BAD_REQUEST, "Invalid description length.").into_response();
    }
    let stack = json::extract_str_vec(&body, "tech_stack").map(sanitize_stack);
    match state
        .projects
        .update(id, title.as_deref(), description.as_deref(), stack)
    {
        Some(updated) => {
            if let Some(img_url) = json::extract_str(&body, "image_url") {
                state.projects.set_image(id, &img_url);
            }
            let img = state.projects.image_for(id);
            (
                StatusCode::OK,
                JSON_HEADER,
                project_to_json(&updated, img.as_deref()),
            )
                .into_response()
        }
        None => err_json(StatusCode::NOT_FOUND, text::ERR_NOT_FOUND).into_response(),
    }
}

pub async fn delete_project_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<u64>,
) -> impl IntoResponse {
    if let Err(err) = require_root(&state, &headers) {
        return err.into_response();
    }
    if state.projects.delete(id) {
        (
            StatusCode::OK,
            JSON_HEADER,
            format!(r#"{{"deleted":true,"id":{id}}}"#),
        )
            .into_response()
    } else {
        err_json(StatusCode::NOT_FOUND, text::ERR_NOT_FOUND).into_response()
    }
}

