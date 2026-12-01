#![forbid(unsafe_code)]
//! Behavioral analytics & Ask Lugata chat log store (`std` + optional `sqlx::PgPool`).

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::db::{repo, DbPool};
use crate::models::escape_json;

const MAX_MEM_EVENTS: usize = 2000;
const MAX_MEM_CHATS: usize = 500;
const RATE_WINDOW: Duration = Duration::from_secs(60);
const RATE_LIMIT_PER_MIN: u16 = 120;

#[derive(Debug, Clone)]
pub struct AnalyticsEvent {
    pub id: u64,
    pub visitor_id: String,
    pub session_id: String,
    pub event_type: String,
    pub path: String,
    pub section: String,
    pub scroll_pct: u8,
    pub duration_ms: u32,
    pub referrer: String,
    pub device: String,
    pub meta: String,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct AskChatLog {
    pub id: u64,
    pub visitor_id: String,
    pub session_id: String,
    pub path: String,
    pub prompt: String,
    pub reply: String,
    pub engine: String,
    pub latency_ms: u32,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct SectionStat {
    pub section: String,
    pub views: u64,
    pub unique_visitors: u64,
    pub total_dwell_ms: u64,
    pub avg_dwell_ms: u64,
}

#[derive(Debug, Clone)]
pub struct PathStat {
    pub path: String,
    pub pageviews: u64,
    pub unique_visitors: u64,
    pub avg_scroll_pct: u8,
    pub avg_dwell_ms: u64,
}

#[derive(Debug, Clone)]
pub struct AnalyticsDashboard {
    pub storage_mode: String,
    pub ga_measurement_id: String,
    pub ga_source: String,
    pub unique_visitors: u64,
    pub total_visits: u64,
    pub total_pageviews: u64,
    pub total_events: u64,
    pub total_chats: u64,
    pub avg_session_dwell_ms: u64,
    pub avg_max_scroll_pct: u8,
    /// Distinct sessions reaching `>=25%`, `>=50%`, `>=75%`, `>=95%`.
    pub scroll_milestones: [u64; 4],
    /// Distinct sessions by device: `[desktop, tablet, mobile]`.
    pub device_counts: [u64; 3],
    pub sections: Vec<SectionStat>,
    pub paths: Vec<PathStat>,
    pub recent_chats: Vec<AskChatLog>,
    pub recent_events: Vec<AnalyticsEvent>,
}

impl Default for AnalyticsDashboard {
    fn default() -> Self {
        Self {
            storage_mode: "memory-fallback".to_string(),
            ga_measurement_id: String::new(),
            ga_source: "unconfigured".to_string(),
            unique_visitors: 0,
            total_visits: 0,
            total_pageviews: 0,
            total_events: 0,
            total_chats: 0,
            avg_session_dwell_ms: 0,
            avg_max_scroll_pct: 0,
            scroll_milestones: [0; 4],
            device_counts: [0; 3],
            sections: Vec::new(),
            paths: Vec::new(),
            recent_chats: Vec::new(),
            recent_events: Vec::new(),
        }
    }
}

impl AnalyticsDashboard {
    pub fn to_json(&self) -> String {
        let sections_json: Vec<String> = self
            .sections
            .iter()
            .map(|s| {
                format!(
                    r#"{{"section":"{}","views":{},"unique_visitors":{},"total_dwell_ms":{},"avg_dwell_ms":{}}}"#,
                    escape_json(&s.section),
                    s.views,
                    s.unique_visitors,
                    s.total_dwell_ms,
                    s.avg_dwell_ms,
                )
            })
            .collect();

        let paths_json: Vec<String> = self
            .paths
            .iter()
            .map(|p| {
                format!(
                    r#"{{"path":"{}","pageviews":{},"unique_visitors":{},"avg_scroll_pct":{},"avg_dwell_ms":{}}}"#,
                    escape_json(&p.path),
                    p.pageviews,
                    p.unique_visitors,
                    p.avg_scroll_pct,
                    p.avg_dwell_ms,
                )
            })
            .collect();

        let chats_json: Vec<String> = self
            .recent_chats
            .iter()
            .map(|c| {
                format!(
                    r#"{{"id":{},"visitor_id":"{}","session_id":"{}","path":"{}","prompt":"{}","reply":"{}","engine":"{}","latency_ms":{},"created_at":"{}"}}"#,
                    c.id,
                    escape_json(&c.visitor_id),
                    escape_json(&c.session_id),
                    escape_json(&c.path),
                    escape_json(&c.prompt),
                    escape_json(&c.reply),
                    escape_json(&c.engine),
                    c.latency_ms,
                    escape_json(&c.created_at),
                )
            })
            .collect();

        let events_json: Vec<String> = self
            .recent_events
            .iter()
            .map(|e| {
                format!(
                    r#"{{"id":{},"visitor_id":"{}","session_id":"{}","event_type":"{}","path":"{}","section":"{}","scroll_pct":{},"duration_ms":{},"referrer":"{}","device":"{}","meta":"{}","created_at":"{}"}}"#,
                    e.id,
                    escape_json(&e.visitor_id),
                    escape_json(&e.session_id),
                    escape_json(&e.event_type),
                    escape_json(&e.path),
                    escape_json(&e.section),
                    e.scroll_pct,
                    e.duration_ms,
                    escape_json(&e.referrer),
                    escape_json(&e.device),
                    escape_json(&e.meta),
                    escape_json(&e.created_at),
                )
            })
            .collect();

        format!(
            r#"{{"storage_mode":"{}","ga_measurement_id":"{}","ga_source":"{}","unique_visitors":{},"total_visits":{},"total_pageviews":{},"total_events":{},"total_chats":{},"avg_session_dwell_ms":{},"avg_max_scroll_pct":{},"scroll_milestones":[{},{},{},{}],"device_counts":{{"desktop":{},"tablet":{},"mobile":{}}},"sections":[{}],"paths":[{}],"recent_chats":[{}],"recent_events":[{}]}}"#,
            escape_json(&self.storage_mode),
            escape_json(&self.ga_measurement_id),
            escape_json(&self.ga_source),
            self.unique_visitors,
            self.total_visits,
            self.total_pageviews,
            self.total_events,
            self.total_chats,
            self.avg_session_dwell_ms,
            self.avg_max_scroll_pct,
            self.scroll_milestones[0],
            self.scroll_milestones[1],
            self.scroll_milestones[2],
            self.scroll_milestones[3],
            self.device_counts[0],
            self.device_counts[1],
            self.device_counts[2],
            sections_json.join(","),
            paths_json.join(","),
            chats_json.join(","),
            events_json.join(","),
        )
    }
}

/// Howard Hinnant civil-from-days UTC formatter (`YYYY-MM-DD HH:MM:SS UTC`).
pub fn format_utc_timestamp(unix_secs: u64) -> String {
    let days = (unix_secs / 86_400) as i64;
    let secs_of_day = unix_secs % 86_400;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    let hh = secs_of_day / 3600;
    let mm = (secs_of_day % 3600) / 60;
    let ss = secs_of_day % 60;
    format!("{year:04}-{m:02}-{d:02} {hh:02}:{mm:02}:{ss:02} UTC")
}

pub fn now_utc_timestamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_utc_timestamp(secs)
}

pub fn sanitize_token_id(raw: &str) -> String {
    raw.trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(64)
        .collect()
}

pub fn sanitize_event_type(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "pageview" => Some("pageview"),
        "scroll" => Some("scroll"),
        "section_dwell" => Some("section_dwell"),
        "click" => Some("click"),
        "ask_chat" => Some("ask_chat"),
        "session_ping" => Some("session_ping"),
        _ => None,
    }
}

pub fn sanitize_path(raw: &str) -> Option<String> {
    let base = raw.split(['?', '#']).next().unwrap_or("").trim();
    if !base.starts_with('/')
        || base.starts_with("//")
        || base.contains("..")
        || base.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return None;
    }
    let clean: String = base.chars().take(120).collect();
    if clean == "/manage" || clean.starts_with("/manage/") || clean.starts_with("/api/") {
        return None;
    }
    Some(clean)
}

pub fn sanitize_section(raw: &str) -> String {
    raw.trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(40)
        .collect()
}

pub fn sanitize_device(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "mobile" => "mobile",
        "tablet" => "tablet",
        _ => "desktop",
    }
}

pub fn sanitize_text_field(raw: &str, max_chars: usize) -> String {
    let collapsed: String = raw
        .chars()
        .map(|c| {
            if c == '\r' || c == '\n' || c == '\t' {
                ' '
            } else {
                c
            }
        })
        .filter(|c| !c.is_control())
        .collect();
    collapsed.trim().chars().take(max_chars).collect()
}

#[derive(Clone)]
pub struct AnalyticsStore {
    db: DbPool,
    events: Arc<RwLock<VecDeque<AnalyticsEvent>>>,
    chats: Arc<RwLock<VecDeque<AskChatLog>>>,
    next_event_id: Arc<AtomicU64>,
    next_chat_id: Arc<AtomicU64>,
    rate: Arc<RwLock<HashMap<String, (Instant, u16)>>>,
}

impl Default for AnalyticsStore {
    fn default() -> Self {
        Self::new()
    }
}

impl AnalyticsStore {
    pub fn new() -> Self {
        Self::with_db(DbPool::disabled())
    }

    pub fn with_db(db: DbPool) -> Self {
        Self {
            db,
            events: Arc::new(RwLock::new(VecDeque::with_capacity(256))),
            chats: Arc::new(RwLock::new(VecDeque::with_capacity(128))),
            next_event_id: Arc::new(AtomicU64::new(1)),
            next_chat_id: Arc::new(AtomicU64::new(1)),
            rate: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Bounds unauthenticated telemetry ingest per `visitor_id` per 60s window.
    pub fn check_rate(&self, visitor_id: &str) -> bool {
        let now = Instant::now();
        let mut guard = self.rate.write().unwrap();
        if guard.len() > 2048 {
            guard.retain(|_, (start, _)| now.duration_since(*start) < RATE_WINDOW);
        }
        if !guard.contains_key(visitor_id) && guard.len() >= 4096 {
            return false;
        }
        let entry = guard.entry(visitor_id.to_string()).or_insert((now, 0));
        if now.duration_since(entry.0) >= RATE_WINDOW {
            *entry = (now, 1);
            return true;
        }
        if entry.1 >= RATE_LIMIT_PER_MIN {
            return false;
        }
        entry.1 += 1;
        true
    }

    fn push_event_mem(&self, mut ev: AnalyticsEvent) -> u64 {
        let id = self.next_event_id.fetch_add(1, Ordering::Relaxed);
        ev.id = id;
        let mut guard = self.events.write().unwrap();
        if guard.len() >= MAX_MEM_EVENTS {
            guard.pop_front();
        }
        guard.push_back(ev);
        id
    }

    fn push_chat_mem(&self, mut chat: AskChatLog) -> u64 {
        let id = self.next_chat_id.fetch_add(1, Ordering::Relaxed);
        chat.id = id;
        let mut guard = self.chats.write().unwrap();
        if guard.len() >= MAX_MEM_CHATS {
            guard.pop_front();
        }
        guard.push_back(chat);
        id
    }

    pub async fn record_event(&self, mut ev: AnalyticsEvent) -> u64 {
        if ev.created_at.is_empty() {
            ev.created_at = now_utc_timestamp();
        }
        let db_ev = ev.clone();
        let mem_id = self.push_event_mem(ev);
        if let Some(pool) = self.db.pg() {
            match repo::insert_analytics_event(pool, &db_ev).await {
                Ok(pg_id) => return pg_id,
                Err(err) => {
                    tracing::warn!(error = %err, "failed to insert analytics_events row");
                }
            }
        }
        mem_id
    }

    pub async fn record_chat(
        &self,
        mut chat: AskChatLog,
        section: &str,
        scroll_pct: u8,
        device: &str,
    ) -> u64 {
        if chat.created_at.is_empty() {
            chat.created_at = now_utc_timestamp();
        }
        let ev = AnalyticsEvent {
            id: 0,
            visitor_id: chat.visitor_id.clone(),
            session_id: chat.session_id.clone(),
            event_type: "ask_chat".to_string(),
            path: chat.path.clone(),
            section: sanitize_section(section),
            scroll_pct: scroll_pct.min(100),
            duration_ms: chat.latency_ms,
            referrer: String::new(),
            device: sanitize_device(device).to_string(),
            meta: sanitize_text_field(&chat.prompt, 120),
            created_at: chat.created_at.clone(),
        };
        let db_chat = chat.clone();
        let mem_id = self.push_chat_mem(chat);
        let db_ev = ev.clone();
        self.push_event_mem(ev);

        if let Some(pool) = self.db.pg() {
            let pg_chat_id = match repo::insert_ask_chat_log(pool, &db_chat).await {
                Ok(id) => Some(id),
                Err(err) => {
                    tracing::warn!(error = %err, "failed to insert ask_chat_logs row");
                    None
                }
            };
            if let Err(err) = repo::insert_analytics_event(pool, &db_ev).await {
                tracing::warn!(error = %err, "failed to insert ask_chat analytics event");
            }
            if let Some(id) = pg_chat_id {
                return id;
            }
        }
        mem_id
    }

    pub async fn dashboard(&self, ga_id: Option<&str>, ga_source: &str) -> AnalyticsDashboard {
        let clean_ga = ga_id.unwrap_or("").to_string();
        if let Some(pool) = self.db.pg() {
            match repo::load_analytics_dashboard_pg(pool, &clean_ga, ga_source).await {
                Ok(dash) => return dash,
                Err(err) => {
                    tracing::warn!(error = %err, "failed to query PostgreSQL analytics; falling back to memory");
                }
            }
        }
        self.dashboard_from_memory(&clean_ga, ga_source)
    }

    pub fn dashboard_from_memory(&self, ga_id: &str, ga_source: &str) -> AnalyticsDashboard {
        let events_snap: Vec<AnalyticsEvent> =
            self.events.read().unwrap().iter().cloned().collect();
        let chats_snap: Vec<AskChatLog> = self.chats.read().unwrap().iter().cloned().collect();

        let mut visitors: HashSet<&str> = HashSet::new();
        let mut sessions: HashSet<&str> = HashSet::new();
        let mut session_max_scroll: HashMap<&str, u8> = HashMap::new();
        let mut session_dwell: HashMap<&str, u64> = HashMap::new();
        let mut session_device: HashMap<&str, &str> = HashMap::new();

        #[derive(Default)]
        struct PathAcc<'a> {
            pageviews: u64,
            visitors: HashSet<&'a str>,
            scroll_sum: u64,
            scroll_n: u64,
            dwell_sum: u64,
        }

        // Keyed by section -> (views, distinct visitors, total dwell ms, dwell count)
        let mut sec_map: HashMap<&str, (u64, HashSet<&str>, u64, u64)> = HashMap::new();
        let mut path_map: HashMap<&str, PathAcc<'_>> = HashMap::new();

        let mut total_pageviews = 0u64;

        for ev in &events_snap {
            visitors.insert(ev.visitor_id.as_str());
            sessions.insert(ev.session_id.as_str());
            session_device
                .entry(ev.session_id.as_str())
                .or_insert(ev.device.as_str());

            let scroll_entry = session_max_scroll
                .entry(ev.session_id.as_str())
                .or_insert(0);
            if ev.scroll_pct > *scroll_entry {
                *scroll_entry = ev.scroll_pct;
            }

            if ev.event_type == "section_dwell" {
                *session_dwell.entry(ev.session_id.as_str()).or_insert(0) +=
                    u64::from(ev.duration_ms);
            }
            if ev.event_type == "pageview" {
                total_pageviews += 1;
            }

            if !ev.section.is_empty() {
                let sec = sec_map
                    .entry(ev.section.as_str())
                    .or_insert_with(|| (0, HashSet::new(), 0, 0));
                sec.0 += 1;
                sec.1.insert(ev.visitor_id.as_str());
                if ev.event_type == "section_dwell" && ev.duration_ms > 0 {
                    sec.2 += u64::from(ev.duration_ms);
                    sec.3 += 1;
                }
            }

            let pe = path_map.entry(ev.path.as_str()).or_default();
            pe.visitors.insert(ev.visitor_id.as_str());
            if ev.event_type == "pageview" {
                pe.pageviews += 1;
            }
            if ev.scroll_pct > 0 {
                pe.scroll_sum += u64::from(ev.scroll_pct);
                pe.scroll_n += 1;
            }
            if ev.event_type == "section_dwell" && ev.duration_ms > 0 {
                pe.dwell_sum += u64::from(ev.duration_ms);
            }
        }

        for c in &chats_snap {
            visitors.insert(c.visitor_id.as_str());
            sessions.insert(c.session_id.as_str());
        }

        let mut milestones = [0u64; 4];
        let mut scroll_sum = 0u64;
        for &pct in session_max_scroll.values() {
            scroll_sum += u64::from(pct);
            if pct >= 25 {
                milestones[0] += 1;
            }
            if pct >= 50 {
                milestones[1] += 1;
            }
            if pct >= 75 {
                milestones[2] += 1;
            }
            if pct >= 95 {
                milestones[3] += 1;
            }
        }
        let avg_max_scroll_pct = if session_max_scroll.is_empty() {
            0
        } else {
            (scroll_sum / session_max_scroll.len() as u64) as u8
        };

        let total_dwell: u64 = session_dwell.values().sum();
        let total_visits = sessions.len() as u64;
        let avg_session_dwell_ms = total_dwell.checked_div(total_visits).unwrap_or(0);

        let mut device_counts = [0u64; 3];
        for dev in session_device.values() {
            match *dev {
                "tablet" => device_counts[1] += 1,
                "mobile" => device_counts[2] += 1,
                _ => device_counts[0] += 1,
            }
        }

        let mut sections: Vec<SectionStat> = sec_map
            .into_iter()
            .map(|(section, (views, uniq, total_ms, dwell_n))| SectionStat {
                section: section.to_string(),
                views,
                unique_visitors: uniq.len() as u64,
                total_dwell_ms: total_ms,
                avg_dwell_ms: total_ms.checked_div(dwell_n).unwrap_or(0),
            })
            .collect();
        sections.sort_by(|a, b| {
            b.total_dwell_ms
                .cmp(&a.total_dwell_ms)
                .then_with(|| b.views.cmp(&a.views))
        });

        let mut paths: Vec<PathStat> = path_map
            .into_iter()
            .map(|(path, acc)| {
                let uniq_n = acc.visitors.len() as u64;
                PathStat {
                    path: path.to_string(),
                    pageviews: acc.pageviews,
                    unique_visitors: uniq_n,
                    avg_scroll_pct: acc.scroll_sum.checked_div(acc.scroll_n).unwrap_or(0) as u8,
                    avg_dwell_ms: acc.dwell_sum.checked_div(uniq_n).unwrap_or(0),
                }
            })
            .collect();
        paths.sort_by_key(|a| std::cmp::Reverse(a.pageviews));

        let recent_chats: Vec<AskChatLog> = chats_snap.iter().rev().take(100).cloned().collect();
        let recent_events: Vec<AnalyticsEvent> =
            events_snap.iter().rev().take(100).cloned().collect();

        AnalyticsDashboard {
            storage_mode: self.db.mode_label().to_string(),
            ga_measurement_id: ga_id.to_string(),
            ga_source: ga_source.to_string(),
            unique_visitors: visitors.len() as u64,
            total_visits,
            total_pageviews,
            total_events: events_snap.len() as u64,
            total_chats: chats_snap.len() as u64,
            avg_session_dwell_ms,
            avg_max_scroll_pct,
            scroll_milestones: milestones,
            device_counts,
            sections,
            paths,
            recent_chats,
            recent_events,
        }
    }

    pub async fn clear(&self) {
        self.events.write().unwrap().clear();
        self.chats.write().unwrap().clear();
        if let Some(pool) = self.db.pg() {
            if let Err(err) = repo::clear_analytics_logs(pool).await {
                tracing::warn!(error = %err, "failed to clear PostgreSQL analytics tables");
            }
        }
    }
}
