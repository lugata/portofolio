use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::Response,
};

use crate::app::AppState;
use crate::endpoints::auth::{json_response, require_root};
use crate::models::{escape_json, json, project_links, text, Project, ProjectDomain};

fn err_json(status: StatusCode, msg: &str) -> Response {
    json_response(status, format!(r#"{{"error":"{}"}}"#, escape_json(msg)))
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
    let links_json: Vec<String> = project_links(&p.title)
        .iter()
        .map(|(label, url)| {
            format!(
                r#"{{"label":"{}","url":"{}"}}"#,
                escape_json(label),
                escape_json(url)
            )
        })
        .collect();
    let domain = ProjectDomain::from_project(p).slug();
    let img = image_url.unwrap_or("");
    format!(
        r#"{{"id":{},"title":"{}","domain":"{}","description":"{}","image_url":"{}","tech_stack":[{}],"links":[{}]}}"#,
        p.id,
        escape_json(&p.title),
        domain,
        escape_json(&p.description),
        escape_json(img),
        stack_json.join(","),
        links_json.join(","),
    )
}

pub async fn list(State(state): State<AppState>) -> Response {
    let images = state.projects.all_images();
    let items: Vec<String> = state
        .projects
        .find_all()
        .iter()
        .map(|p| project_to_json(p, images.get(&p.id).map(String::as_str)))
        .collect();
    json_response(StatusCode::OK, format!("[{}]", items.join(",")))
}

pub async fn get_one(State(state): State<AppState>, Path(id): Path<u64>) -> Response {
    match state.projects.find_by_id(id) {
        Some(p) => {
            let img = state.projects.image_for(id);
            json_response(StatusCode::OK, project_to_json(&p, img.as_deref()))
        }
        None => err_json(StatusCode::NOT_FOUND, text::ERR_NOT_FOUND),
    }
}

pub async fn create(State(state): State<AppState>, headers: HeaderMap, body: String) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    let Some(title) = json::extract_str(&body, "title").map(|s| s.trim().to_string()) else {
        return err_json(StatusCode::BAD_REQUEST, "Field 'title' is required.");
    };
    let Some(description) = json::extract_str(&body, "description").map(|s| s.trim().to_string())
    else {
        return err_json(StatusCode::BAD_REQUEST, "Field 'description' is required.");
    };
    if title.is_empty() || title.len() > 150 || description.is_empty() || description.len() > 600 {
        return err_json(
            StatusCode::BAD_REQUEST,
            "Title or description length out of bounds.",
        );
    }
    let stack = json::extract_str_vec(&body, "tech_stack")
        .map(sanitize_stack)
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| vec!["Fullstack".to_string()]);
    let created = state.projects.add(&title, &description, stack).await;
    if let Some(img_url) = json::extract_str(&body, "image_url") {
        state.projects.set_image(created.id, &img_url).await;
    }
    let img = state.projects.image_for(created.id);
    json_response(
        StatusCode::CREATED,
        project_to_json(&created, img.as_deref()),
    )
}

pub async fn update(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<u64>,
    body: String,
) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    let title = json::extract_str(&body, "title").map(|s| s.trim().to_string());
    let description = json::extract_str(&body, "description").map(|s| s.trim().to_string());
    if let Some(ref t) = title {
        if t.is_empty() || t.len() > 150 {
            return err_json(StatusCode::BAD_REQUEST, "Invalid title length.");
        }
    }
    if let Some(ref d) = description {
        if d.is_empty() || d.len() > 600 {
            return err_json(StatusCode::BAD_REQUEST, "Invalid description length.");
        }
    }
    let stack = json::extract_str_vec(&body, "tech_stack").map(sanitize_stack);
    match state
        .projects
        .update(id, title.as_deref(), description.as_deref(), stack)
        .await
    {
        Some(updated) => {
            if let Some(img_url) = json::extract_str(&body, "image_url") {
                state.projects.set_image(id, &img_url).await;
            }
            let img = state.projects.image_for(id);
            json_response(StatusCode::OK, project_to_json(&updated, img.as_deref()))
        }
        None => err_json(StatusCode::NOT_FOUND, text::ERR_NOT_FOUND),
    }
}

pub async fn delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<u64>,
) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    if state.projects.delete(id).await {
        json_response(StatusCode::OK, format!(r#"{{"deleted":true,"id":{id}}}"#))
    } else {
        err_json(StatusCode::NOT_FOUND, text::ERR_NOT_FOUND)
    }
}
