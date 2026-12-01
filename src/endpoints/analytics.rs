use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Response,
};

use crate::app::AppState;
use crate::endpoints::auth::{json_response, require_root};
use crate::models::analytics::{
    now_utc_timestamp, sanitize_device, sanitize_event_type, sanitize_path, sanitize_section,
    sanitize_text_field, sanitize_token_id, AnalyticsEvent, AskChatLog,
};
use crate::models::copy::sanitize_ga_measurement_id;
use crate::models::{escape_json, json};

const MAX_EVENT_BODY_BYTES: usize = 8 * 1024;

fn err_json(status: StatusCode, msg: &str) -> Response {
    json_response(status, format!(r#"{{"error":"{}"}}"#, escape_json(msg)))
}

/// Public telemetry & Ask Lugata transcript ingestion endpoint (`POST /api/analytics/event`).
pub async fn collect_event(State(state): State<AppState>, body: String) -> Response {
    if body.len() > MAX_EVENT_BODY_BYTES {
        return err_json(
            StatusCode::PAYLOAD_TOO_LARGE,
            "Analytics payload exceeds 8KB limit.",
        );
    }

    let visitor_id = json::extract_str(&body, "visitor_id")
        .map(|s| sanitize_token_id(&s))
        .unwrap_or_default();
    if visitor_id.is_empty() {
        return err_json(StatusCode::BAD_REQUEST, "Field 'visitor_id' is required.");
    }

    let raw_session = json::extract_str(&body, "session_id")
        .map(|s| sanitize_token_id(&s))
        .unwrap_or_default();
    let session_id = if raw_session.is_empty() {
        visitor_id.clone()
    } else {
        raw_session
    };

    let Some(event_type) =
        json::extract_str(&body, "event_type").and_then(|s| sanitize_event_type(&s))
    else {
        return err_json(
            StatusCode::BAD_REQUEST,
            "Invalid or unsupported 'event_type'.",
        );
    };

    let Some(path) = json::extract_str(&body, "path").and_then(|s| sanitize_path(&s)) else {
        return err_json(
            StatusCode::BAD_REQUEST,
            "Field 'path' must be a valid public path.",
        );
    };

    if !state.analytics.check_rate(&visitor_id) {
        return err_json(
            StatusCode::TOO_MANY_REQUESTS,
            "Analytics rate limit exceeded for this visitor.",
        );
    }

    let section = json::extract_str(&body, "section")
        .map(|s| sanitize_section(&s))
        .unwrap_or_default();
    let scroll_pct = json::extract_u64(&body, "scroll_pct").unwrap_or(0).min(100) as u8;
    let duration_ms = json::extract_u64(&body, "duration_ms")
        .unwrap_or(0)
        .min(3_600_000) as u32;
    let referrer = json::extract_str(&body, "referrer")
        .map(|s| sanitize_text_field(&s, 200))
        .unwrap_or_default();
    let device = json::extract_str(&body, "device")
        .map(|s| sanitize_device(&s))
        .unwrap_or("desktop");
    let meta = json::extract_str(&body, "meta")
        .map(|s| sanitize_text_field(&s, 200))
        .unwrap_or_default();

    let created_at = now_utc_timestamp();

    let id = if event_type == "ask_chat" {
        let prompt = json::extract_str(&body, "prompt")
            .map(|s| sanitize_text_field(&s, 500))
            .unwrap_or_default();
        let reply = json::extract_str(&body, "reply")
            .map(|s| sanitize_text_field(&s, 1200))
            .unwrap_or_default();
        if prompt.is_empty() || reply.is_empty() {
            return err_json(
                StatusCode::BAD_REQUEST,
                "Fields 'prompt' and 'reply' are required for ask_chat.",
            );
        }
        let raw_engine = json::extract_str(&body, "engine")
            .map(|s| sanitize_text_field(&s, 48))
            .unwrap_or_default();
        let engine = if raw_engine.is_empty() {
            "rust-wasm-micro-lm".to_string()
        } else {
            raw_engine
        };
        let latency_ms = json::extract_u64(&body, "latency_ms")
            .unwrap_or_else(|| u64::from(duration_ms))
            .min(300_000) as u32;

        state
            .analytics
            .record_chat(
                AskChatLog {
                    id: 0,
                    visitor_id,
                    session_id,
                    path,
                    prompt,
                    reply,
                    engine,
                    latency_ms,
                    created_at,
                },
                &section,
                scroll_pct,
                device,
            )
            .await
    } else {
        state
            .analytics
            .record_event(AnalyticsEvent {
                id: 0,
                visitor_id,
                session_id,
                event_type: event_type.to_string(),
                path,
                section,
                scroll_pct,
                duration_ms,
                referrer,
                device: device.to_string(),
                meta,
                created_at,
            })
            .await
    };

    json_response(
        StatusCode::ACCEPTED,
        format!(r#"{{"recorded":true,"id":{id}}}"#),
    )
}

/// Root-only dashboard summary endpoint (`GET /api/analytics/dashboard`).
pub async fn dashboard(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    let copy = state.studio.snapshot().texts;
    let (ga_id, ga_source) = state.effective_ga_id(&copy);
    let data = state.analytics.dashboard(ga_id.as_deref(), ga_source).await;
    json_response(StatusCode::OK, data.to_json())
}

/// Root-only Google Analytics 4 Measurement ID updater (`POST /api/analytics/ga`).
pub async fn update_ga(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: String,
) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    let Some(raw) = json::extract_str(&body, "ga_measurement_id") else {
        return err_json(
            StatusCode::BAD_REQUEST,
            "Field 'ga_measurement_id' is required.",
        );
    };
    let trimmed = raw.trim();
    let payload_val = if trimmed.is_empty() {
        String::new()
    } else {
        let Some(clean) = sanitize_ga_measurement_id(trimmed) else {
            return err_json(
                StatusCode::BAD_REQUEST,
                "Invalid Google Analytics Measurement ID (must match G-XXXXXXXXXX).",
            );
        };
        clean
    };

    let json_update = format!(
        r#"{{"analytics.ga_measurement_id":"{}"}}"#,
        escape_json(&payload_val)
    );
    let updated_copy = state.studio.update_texts(&json_update).await;
    let (effective_id, ga_source) = state.effective_ga_id(&updated_copy);
    let active = effective_id.is_some();
    json_response(
        StatusCode::OK,
        format!(
            r#"{{"ga_measurement_id":"{}","ga_source":"{}","active":{}}}"#,
            escape_json(effective_id.as_deref().unwrap_or("")),
            escape_json(ga_source),
            active,
        ),
    )
}

/// Root-only log reset endpoint (`POST /api/analytics/clear`).
pub async fn clear(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(err) = require_root(&state, &headers) {
        return *err;
    }
    state.analytics.clear().await;
    json_response(StatusCode::OK, r#"{"cleared":true}"#.to_string())
}
