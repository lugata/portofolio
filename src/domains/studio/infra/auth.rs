// src/apps/studio/auth.rs
// Zero-dependency Root Authentication & Session Gate (`std` + `axum::http`).
// Only username `"root"` with configured `ROOT_PASSWORD` can access `/manage` and mutating APIs.

use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::hash::BuildHasher;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::http::{header, HeaderMap, StatusCode};

use crate::common::config::AppConfig;
use crate::AppState;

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

/// Constant-time string byte comparison to resist timing side-channels.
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
        && let Some(token) = auth.strip_prefix("Bearer ")
    {
        let clean = token.trim();
        if !clean.is_empty() {
            return Some(clean.to_string());
        }
    }

    if let Some(cookie_hdr) = headers.get(header::COOKIE).and_then(|v| v.to_str().ok()) {
        for part in cookie_hdr.split(';') {
            if let Some((k, v)) = part.trim().split_once('=')
                && k.trim() == SESSION_COOKIE
            {
                let clean = v.trim();
                if !clean.is_empty() {
                    return Some(clean.to_string());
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

    /// Authenticates strictly as `root` against `AppConfig` credentials and issues a session token.
    pub fn login(&self, config: &AppConfig, username: &str, password: &str) -> Option<String> {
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

pub type AuthErrorResponse = (StatusCode, [(&'static str, &'static str); 1], String);

/// Guard helper for all mutating management & upload endpoints (`401 Unauthorized`).
pub fn require_root(state: &AppState, headers: &HeaderMap) -> Result<(), AuthErrorResponse> {
    if state.auth.verify_headers(headers) {
        Ok(())
    } else {
        Err((
            StatusCode::UNAUTHORIZED,
            [("content-type", "application/json")],
            r#"{"error":"Root login required."}"#.to_string(),
        ))
    }
}
