// Zero-dependency Root Authentication & Session Gate (`std` only).
// Only username `"root"` with configured `ROOT_PASSWORD` can access `/manage` and mutating APIs.

use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::hash::BuildHasher;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::{
    extract::State,
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};

use crate::app::AppState;
use crate::config::Config;
use crate::models::{escape_json, json};

pub const SESSION_COOKIE: &str = "lugata_root_session";
const SESSION_TTL: Duration = Duration::from_secs(12 * 3600);
static TOKEN_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Clone)]
pub struct AuthStore {
    sessions: Arc<RwLock<HashMap<String, Instant>>>,
}

impl Default for AuthStore {
    fn default() -> Self {
        Self::new()
    }
}

fn ct_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let max_len = ab.len().max(bb.len());
    let mut diff: usize = ab.len() ^ bb.len();
    for i in 0..max_len {
        let x = ab.get(i).copied().unwrap_or(0);
        let y = bb.get(i).copied().unwrap_or(0);
        diff |= usize::from(x ^ y);
    }
    diff == 0
}

fn generate_token() -> String {
    let seq = TOKEN_SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(seq);
    let mut hex = String::with_capacity(64);
    for round in 0..4u64 {
        let state = RandomState::new();
        let word = state.hash_one((nanos, seq, round));
        use std::fmt::Write;
        let _ = write!(hex, "{word:016x}");
    }
    hex
}

fn extract_token_from_headers(headers: &HeaderMap) -> Option<String> {
    if let Some(auth) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    {
        if let Some(token) = auth.strip_prefix("Bearer ") {
            let clean = token.trim();
            if !clean.is_empty() {
                return Some(clean.to_string());
            }
        }
    }

    if let Some(cookie_hdr) = headers.get(header::COOKIE).and_then(|v| v.to_str().ok()) {
        for part in cookie_hdr.split(';') {
            if let Some((k, v)) = part.trim().split_once('=') {
                if k.trim() == SESSION_COOKIE {
                    let clean = v.trim();
                    if !clean.is_empty() {
                        return Some(clean.to_string());
                    }
                }
            }
        }
    }
    None
}

impl AuthStore {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn login(&self, config: &Config, username: &str, password: &str) -> Option<String> {
        let user = username.trim();
        if !ct_eq(user, "root")
            || !ct_eq(user, &config.root_username)
            || password.is_empty()
            || !ct_eq(password, &config.root_password)
        {
            return None;
        }
        let token = generate_token();
        let now = Instant::now();
        let mut guard = self.sessions.write().unwrap();
        guard.retain(|_, exp| *exp > now);
        guard.insert(token.clone(), now + SESSION_TTL);
        Some(token)
    }

    pub fn verify_headers(&self, headers: &HeaderMap) -> bool {
        let Some(token) = extract_token_from_headers(headers) else {
            return false;
        };
        let now = Instant::now();
        let mut guard = self.sessions.write().unwrap();
        guard.retain(|_, exp| *exp > now);
        guard.get(&token).is_some_and(|exp| *exp > now)
    }

    pub fn logout_headers(&self, headers: &HeaderMap) {
        if let Some(token) = extract_token_from_headers(headers) {
            self.sessions.write().unwrap().remove(&token);
        }
    }
}

pub fn json_response(status: StatusCode, body: String) -> Response {
    (
        status,
        [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
        body,
    )
        .into_response()
}

pub fn require_root(state: &AppState, headers: &HeaderMap) -> Result<(), Box<Response>> {
    if state.auth.verify_headers(headers) {
        Ok(())
    } else {
        Err(Box::new(json_response(
            StatusCode::UNAUTHORIZED,
            r#"{"error":"Root login required."}"#.to_string(),
        )))
    }
}

pub async fn login(State(state): State<AppState>, body: String) -> Response {
    let username = json::extract_str(&body, "username").unwrap_or_default();
    let password = json::extract_str(&body, "password").unwrap_or_default();
    match state.auth.login(&state.config, &username, &password) {
        Some(token) => {
            let cookie = format!(
                "{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age=43200"
            );
            (
                StatusCode::OK,
                [
                    (
                        header::CONTENT_TYPE,
                        "application/json; charset=utf-8".to_string(),
                    ),
                    (header::SET_COOKIE, cookie),
                ],
                format!(
                    r#"{{"authenticated":true,"username":"root","role":"root","token":"{}"}}"#,
                    escape_json(&token)
                ),
            )
                .into_response()
        }
        None => json_response(
            StatusCode::UNAUTHORIZED,
            r#"{"authenticated":false,"error":"Invalid root credentials."}"#.to_string(),
        ),
    }
}

pub async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    state.auth.logout_headers(&headers);
    let clear_cookie = format!("{SESSION_COOKIE}=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0");
    (
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                "application/json; charset=utf-8".to_string(),
            ),
            (header::SET_COOKIE, clear_cookie),
        ],
        r#"{"authenticated":false}"#.to_string(),
    )
        .into_response()
}

pub async fn session(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let ok = state.auth.verify_headers(&headers);
    let body = if ok {
        r#"{"authenticated":true,"username":"root","role":"root"}"#
    } else {
        r#"{"authenticated":false}"#
    };
    json_response(StatusCode::OK, body.to_string())
}
