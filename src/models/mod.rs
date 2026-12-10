pub mod analytics;
pub mod contact;
pub mod copy;
pub mod json;
pub mod project;
pub mod studio;
pub mod text;
pub mod user;

pub use analytics::{
    AnalyticsDashboard, AnalyticsEvent, AnalyticsStore, AskChatLog, PathStat, SectionStat,
};
pub use contact::{
    contact_list_to_json, sanitize_contact_email, sanitize_contact_text, ContactMessage,
    ContactStore,
};
pub use copy::{SiteCopy, COPY_GROUPS, COPY_SPECS};
pub use project::{project_links, Project, ProjectDomain, ProjectStore};
pub use studio::{
    default_profile, default_snapshot, sync_profile_to_texts, sync_texts_to_profile,
    AnimationPreset, GlobalMotionConfig, ProfileConfig, SectionAnimation, StudioSnapshot,
    StudioStore, SUPPORTED_EASINGS,
};
pub use user::{User, UserStore};

/// Sanitizes a customizable image/media URL (allows relative `/` or `http(s)://`, rejects `javascript:`).
pub fn sanitize_media_url(raw: &str) -> String {
    let trimmed: String = raw.trim().chars().take(255).collect();
    if trimmed.is_empty() {
        return String::new();
    }
    let lower = trimmed.to_ascii_lowercase();
    if trimmed.starts_with('/') || lower.starts_with("https://") || lower.starts_with("http://") {
        trimmed
    } else {
        String::new()
    }
}

/// Escapes special HTML characters for safe interpolation inside HTML text/attributes.
pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Escapes a string for safe embedding inside a JSON string literal.
pub fn escape_json(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}
