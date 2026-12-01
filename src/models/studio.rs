// Thread-safe softcoded state store backed by PostgreSQL migrations 0003..0006.

use std::sync::{Arc, RwLock};

use crate::db::repo;
use crate::db::DbPool;
use crate::models::{escape_json, json, sanitize_media_url, SiteCopy};

#[derive(Debug, Clone, PartialEq)]
pub struct AnimationPreset {
    pub slug: String,
    pub label: String,
    pub stiffness_k: f32,
    pub damping_c: f32,
    pub epsilon: f32,
    pub easing: String,
    pub is_builtin: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SectionAnimation {
    pub section: String,
    pub label: String,
    pub preset: String,
    pub stiffness_k: f32,
    pub damping_c: f32,
    pub easing: String,
    pub parallax_scale: f32,
    pub stagger_ms: u32,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GlobalMotionConfig {
    pub active_preset: String,
    pub scroll_k: f32,
    pub scroll_c: f32,
    pub bench_k: f32,
    pub bench_c: f32,
    pub easing: String,
    pub parallax_scale: f32,
    pub stagger_ms: u32,
    pub hero_flip_deg: f32,
    pub wave_speed: f32,
    pub smooth_scroll: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileConfig {
    pub full_name: String,
    pub display_name: String,
    pub role_tag: String,
    pub sub_badge: String,
    pub bio: String,
    pub quote: String,
    pub period: String,
    pub campus: String,
    pub email_primary: String,
    pub email_secondary: String,
    pub whatsapp: String,
    pub avatar_url: String,
    pub avatar_back_url: String,
    pub avatar_filter: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StudioSnapshot {
    pub global: GlobalMotionConfig,
    pub presets: Vec<AnimationPreset>,
    pub sections: Vec<SectionAnimation>,
    pub profile: ProfileConfig,
    pub texts: SiteCopy,
}

fn fmt_num(v: f32, decimals: usize) -> String {
    let safe = if v.is_finite() { v } else { 0.0 };
    format!("{safe:.decimals$}")
}

impl AnimationPreset {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"slug":"{}","label":"{}","stiffness_k":{},"damping_c":{},"epsilon":{},"easing":"{}","is_builtin":{}}}"#,
            escape_json(&self.slug),
            escape_json(&self.label),
            fmt_num(self.stiffness_k, 2),
            fmt_num(self.damping_c, 2),
            fmt_num(self.epsilon, 3),
            escape_json(&self.easing),
            self.is_builtin
        )
    }
}

impl SectionAnimation {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"section":"{}","label":"{}","preset":"{}","stiffness_k":{},"damping_c":{},"easing":"{}","parallax_scale":{},"stagger_ms":{},"enabled":{}}}"#,
            escape_json(&self.section),
            escape_json(&self.label),
            escape_json(&self.preset),
            fmt_num(self.stiffness_k, 2),
            fmt_num(self.damping_c, 2),
            escape_json(&self.easing),
            fmt_num(self.parallax_scale, 2),
            self.stagger_ms,
            self.enabled
        )
    }
}

impl GlobalMotionConfig {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"active_preset":"{}","scroll_k":{},"scroll_c":{},"bench_k":{},"bench_c":{},"easing":"{}","parallax_scale":{},"stagger_ms":{},"hero_flip_deg":{},"wave_speed":{},"smooth_scroll":{}}}"#,
            escape_json(&self.active_preset),
            fmt_num(self.scroll_k, 2),
            fmt_num(self.scroll_c, 2),
            fmt_num(self.bench_k, 2),
            fmt_num(self.bench_c, 2),
            escape_json(&self.easing),
            fmt_num(self.parallax_scale, 2),
            self.stagger_ms,
            fmt_num(self.hero_flip_deg, 1),
            fmt_num(self.wave_speed, 2),
            self.smooth_scroll
        )
    }
}

impl ProfileConfig {
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"full_name":"{}","display_name":"{}","role_tag":"{}","sub_badge":"{}","bio":"{}","quote":"{}","period":"{}","campus":"{}","email_primary":"{}","email_secondary":"{}","whatsapp":"{}","avatar_url":"{}","avatar_back_url":"{}","avatar_filter":"{}"}}"#,
            escape_json(&self.full_name),
            escape_json(&self.display_name),
            escape_json(&self.role_tag),
            escape_json(&self.sub_badge),
            escape_json(&self.bio),
            escape_json(&self.quote),
            escape_json(&self.period),
            escape_json(&self.campus),
            escape_json(&self.email_primary),
            escape_json(&self.email_secondary),
            escape_json(&self.whatsapp),
            escape_json(&self.avatar_url),
            escape_json(&self.avatar_back_url),
            escape_json(&self.avatar_filter)
        )
    }
}

impl StudioSnapshot {
    pub fn to_json(&self) -> String {
        let presets: Vec<String> = self.presets.iter().map(AnimationPreset::to_json).collect();
        let sections: Vec<String> = self
            .sections
            .iter()
            .map(SectionAnimation::to_json)
            .collect();
        format!(
            r#"{{"global":{},"presets":[{}],"sections":[{}],"profile":{},"texts":{}}}"#,
            self.global.to_json(),
            presets.join(","),
            sections.join(","),
            self.profile.to_json(),
            self.texts.to_values_json()
        )
    }
}

pub const SUPPORTED_EASINGS: [(&str, &str); 8] = [
    ("cubic_in_out", "Cubic In-Out"),
    ("expo_out", "Expo Out"),
    ("expo_in_out", "Expo In-Out"),
    ("quint_out", "Quint Out"),
    ("quart_in_out", "Quart In-Out"),
    ("sine_in_out", "Sine In-Out"),
    ("back_out", "Back Out"),
    ("linear", "Linear"),
];

#[derive(Clone)]
pub struct StudioStore {
    db: DbPool,
    inner: Arc<RwLock<StudioSnapshot>>,
}

impl Default for StudioStore {
    fn default() -> Self {
        Self::new()
    }
}

fn clamp_k(v: f32) -> f32 {
    v.clamp(15.0, 800.0)
}

fn clamp_c(v: f32) -> f32 {
    v.clamp(2.0, 160.0)
}

fn clamp_eps(v: f32) -> f32 {
    v.clamp(0.001, 1.0)
}

fn sanitize_easing(raw: &str) -> String {
    let normalized = raw.trim().to_ascii_lowercase();
    if SUPPORTED_EASINGS.iter().any(|(k, _)| *k == normalized) {
        normalized
    } else {
        "cubic_in_out".to_string()
    }
}

fn sanitize_slug(raw: &str) -> String {
    raw.trim()
        .to_ascii_lowercase()
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
                ch
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .chars()
        .take(40)
        .collect()
}

pub fn default_profile() -> ProfileConfig {
    ProfileConfig {
        full_name: "Dauw Bastha Fiastat Lugata".to_string(),
        display_name: "Dauw Bastha FL".to_string(),
        role_tag: "FULLSTACK DEVELOPER".to_string(),
        sub_badge: "{ RUST (PROA - LOCO - AXUM) - LARAVEL - FLUTTER }".to_string(),
        bio: "Fullstack Developer — Rust (Proa, Loco, Axum), Laravel, Flutter.".to_string(),
        quote: "Pleasure in the job puts perfection in the work.".to_string(),
        period: "2018 — 2026".to_string(),
        campus: "ITB Yadika Pasuruan - Fakultas Teknologi Informasi".to_string(),
        email_primary: "lugata.ata@gmail.com".to_string(),
        email_secondary: String::new(),
        whatsapp: "083134831328".to_string(),
        avatar_url: "/assets/images/portrait.png".to_string(),
        avatar_back_url: String::new(),
        avatar_filter: "editorial-mono".to_string(),
    }
}

fn sanitize_avatar_filter(raw: &str) -> String {
    match raw.trim() {
        "full-color" => "full-color".to_string(),
        "vector-svg" => "vector-svg".to_string(),
        _ => "editorial-mono".to_string(),
    }
}

fn preset(
    slug: &str,
    label: &str,
    stiffness_k: f32,
    damping_c: f32,
    epsilon: f32,
    easing: &str,
) -> AnimationPreset {
    AnimationPreset {
        slug: slug.to_string(),
        label: label.to_string(),
        stiffness_k,
        damping_c,
        epsilon,
        easing: easing.to_string(),
        is_builtin: true,
    }
}

fn section(
    key: &str,
    label: &str,
    pre: &str,
    k: f32,
    c: f32,
    easing: &str,
    stagger_ms: u32,
) -> SectionAnimation {
    SectionAnimation {
        section: key.to_string(),
        label: label.to_string(),
        preset: pre.to_string(),
        stiffness_k: k,
        damping_c: c,
        easing: easing.to_string(),
        parallax_scale: 1.0,
        stagger_ms,
        enabled: true,
    }
}

pub fn default_snapshot() -> StudioSnapshot {
    StudioSnapshot {
        global: GlobalMotionConfig {
            active_preset: "smooth".to_string(),
            scroll_k: 140.0,
            scroll_c: 23.66,
            bench_k: 140.0,
            bench_c: 23.66,
            easing: "cubic_in_out".to_string(),
            parallax_scale: 1.0,
            stagger_ms: 40,
            hero_flip_deg: 360.0,
            wave_speed: 1.0,
            smooth_scroll: true,
        },
        presets: vec![
            preset("smooth", "Smooth", 140.0, 23.66, 0.05, "cubic_in_out"),
            preset("snappy", "Snappy", 300.0, 30.0, 0.01, "expo_out"),
            preset("wobbly", "Wobbly", 180.0, 12.0, 0.01, "back_out"),
            preset("stiff", "Stiff", 210.0, 20.0, 0.01, "quint_out"),
            preset("gentle", "Gentle", 60.0, 14.0, 0.01, "sine_in_out"),
            preset("cinematic", "Cinematic", 95.0, 19.5, 0.02, "quart_in_out"),
        ],
        sections: vec![
            section(
                "scroll",
                "Global Scroll",
                "smooth",
                140.0,
                23.66,
                "cubic_in_out",
                40,
            ),
            section(
                "hero",
                "Hero 3D Stage",
                "smooth",
                140.0,
                23.66,
                "cubic_in_out",
                45,
            ),
            section(
                "motion",
                "Animato Bench",
                "smooth",
                140.0,
                23.66,
                "cubic_in_out",
                35,
            ),
            section(
                "projects",
                "Project Folders",
                "snappy",
                300.0,
                30.0,
                "expo_out",
                50,
            ),
            section(
                "skills",
                "Tech Stack",
                "gentle",
                60.0,
                14.0,
                "sine_in_out",
                60,
            ),
            section(
                "experience",
                "Sine Wave Track",
                "cinematic",
                95.0,
                19.5,
                "quart_in_out",
                40,
            ),
            section(
                "footer",
                "Cityscape Footer",
                "smooth",
                140.0,
                23.66,
                "cubic_in_out",
                30,
            ),
            section(
                "drawer",
                "Cuberto Drawer",
                "snappy",
                300.0,
                30.0,
                "expo_out",
                36,
            ),
        ],
        profile: default_profile(),
        texts: SiteCopy::default(),
    }
}

pub fn sync_texts_to_profile(texts: &SiteCopy, profile: &mut ProfileConfig) {
    profile.display_name = texts.get("hero.display_name").to_string();
    profile.role_tag = texts.get("hero.role_tag").to_string();
    profile.sub_badge = texts.get("hero.sub_badge").to_string();
    profile.bio = texts.get("hero.bio").to_string();
    profile.quote = texts.get("hero.quote").to_string();
    profile.period = texts.get("hero.period").to_string();
    profile.campus = texts.get("hero.campus").to_string();
    profile.email_primary = texts.get("contact.email").to_string();
    profile.whatsapp = texts.get("contact.whatsapp").to_string();
}

pub fn sync_profile_to_texts(profile: &ProfileConfig, texts: &mut SiteCopy) {
    texts.set_clean("hero.display_name", &profile.display_name);
    texts.set_clean("hero.role_tag", &profile.role_tag);
    texts.set_clean("hero.sub_badge", &profile.sub_badge);
    texts.set_clean("hero.bio", &profile.bio);
    texts.set_clean("hero.quote", &profile.quote);
    texts.set_clean("hero.period", &profile.period);
    texts.set_clean("hero.campus", &profile.campus);
    texts.set_clean("contact.email", &profile.email_primary);
    texts.set_clean("contact.whatsapp", &profile.whatsapp);
}

impl StudioStore {
    pub fn new() -> Self {
        Self {
            db: DbPool::disabled(),
            inner: Arc::new(RwLock::new(default_snapshot())),
        }
    }

    pub async fn with_db(db: DbPool) -> Self {
        let mut snap = default_snapshot();
        if let Some(pool) = db.pg() {
            if let Err(err) = repo::hydrate_studio(pool, &mut snap).await {
                tracing::warn!(error = %err, "failed to hydrate StudioStore from PostgreSQL; using defaults");
            }
        }
        Self {
            db,
            inner: Arc::new(RwLock::new(snap)),
        }
    }

    pub fn snapshot(&self) -> StudioSnapshot {
        self.inner.read().unwrap().clone()
    }

    pub async fn update_global_and_section(&self, body: &str) -> StudioSnapshot {
        let mut updated_section: Option<SectionAnimation> = None;
        let out = {
            let mut snap = self.inner.write().unwrap();

            if let Some(sec_key) = json::extract_str(body, "section").map(|s| s.trim().to_string())
            {
                let preset_match = json::extract_str(body, "preset")
                    .and_then(|slug| snap.presets.iter().find(|p| p.slug == slug).cloned());
                if let Some(sec) = snap.sections.iter_mut().find(|s| s.section == sec_key) {
                    if let Some(ref pre) = preset_match {
                        sec.preset = pre.slug.clone();
                        sec.stiffness_k = pre.stiffness_k;
                        sec.damping_c = pre.damping_c;
                        sec.easing = pre.easing.clone();
                    }
                    if let Some(k) = json::extract_f32(body, "stiffness_k") {
                        sec.stiffness_k = clamp_k(k);
                    }
                    if let Some(c) = json::extract_f32(body, "damping_c") {
                        sec.damping_c = clamp_c(c);
                    }
                    if let Some(e) = json::extract_str(body, "easing") {
                        sec.easing = sanitize_easing(&e);
                    }
                    if let Some(p) = json::extract_f32(body, "parallax_scale") {
                        sec.parallax_scale = p.clamp(0.0, 2.5);
                    }
                    if let Some(ms) = json::extract_u64(body, "stagger_ms") {
                        sec.stagger_ms = ms.min(300) as u32;
                    }
                    if let Some(on) = json::extract_bool(body, "enabled") {
                        sec.enabled = on;
                    }
                    updated_section = Some(sec.clone());
                }
                snap.clone()
            } else {
                if let Some(slug) = json::extract_str(body, "active_preset") {
                    let clean_slug = sanitize_slug(&slug);
                    if let Some(p) = snap.presets.iter().find(|p| p.slug == clean_slug).cloned() {
                        snap.global.active_preset = p.slug;
                        snap.global.scroll_k = p.stiffness_k;
                        snap.global.scroll_c = p.damping_c;
                        snap.global.bench_k = p.stiffness_k;
                        snap.global.bench_c = p.damping_c;
                        snap.global.easing = p.easing;
                    }
                }
                if let Some(v) = json::extract_f32(body, "scroll_k") {
                    snap.global.scroll_k = clamp_k(v);
                }
                if let Some(v) = json::extract_f32(body, "scroll_c") {
                    snap.global.scroll_c = clamp_c(v);
                }
                if let Some(v) = json::extract_f32(body, "bench_k") {
                    snap.global.bench_k = clamp_k(v);
                }
                if let Some(v) = json::extract_f32(body, "bench_c") {
                    snap.global.bench_c = clamp_c(v);
                }
                if let Some(e) = json::extract_str(body, "easing") {
                    snap.global.easing = sanitize_easing(&e);
                }
                if let Some(v) = json::extract_f32(body, "parallax_scale") {
                    snap.global.parallax_scale = v.clamp(0.0, 2.5);
                }
                if let Some(v) = json::extract_u64(body, "stagger_ms") {
                    snap.global.stagger_ms = v.min(300) as u32;
                }
                if let Some(v) = json::extract_f32(body, "hero_flip_deg") {
                    snap.global.hero_flip_deg = v.clamp(0.0, 720.0);
                }
                if let Some(v) = json::extract_f32(body, "wave_speed") {
                    snap.global.wave_speed = v.clamp(0.2, 3.0);
                }
                if let Some(v) = json::extract_bool(body, "smooth_scroll") {
                    snap.global.smooth_scroll = v;
                }
                snap.clone()
            }
        };

        if let Some(pool) = self.db.pg() {
            if let Some(sec) = updated_section {
                if let Err(err) = repo::save_section(pool, &sec).await {
                    tracing::warn!(error = %err, "failed to save section animation to PostgreSQL");
                }
            } else if let Err(err) = repo::save_global(pool, &out.global).await {
                tracing::warn!(error = %err, "failed to save studio_global to PostgreSQL");
            }
        }
        out
    }

    pub async fn upsert_preset(&self, body: &str) -> Result<StudioSnapshot, &'static str> {
        let raw_slug = json::extract_str(body, "slug")
            .or_else(|| json::extract_str(body, "label"))
            .unwrap_or_default();
        let slug = sanitize_slug(&raw_slug);
        if slug.is_empty() {
            return Err("Preset 'slug' or 'label' is required.");
        }
        let label = json::extract_str(body, "label")
            .map(|s| s.trim().chars().take(60).collect::<String>())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| slug.clone());
        let stiffness_k = json::extract_f32(body, "stiffness_k")
            .map(clamp_k)
            .unwrap_or(180.0);
        let damping_c = json::extract_f32(body, "damping_c")
            .map(clamp_c)
            .unwrap_or(24.0);
        let epsilon = json::extract_f32(body, "epsilon")
            .map(clamp_eps)
            .unwrap_or(0.02);
        let easing = json::extract_str(body, "easing")
            .map(|s| sanitize_easing(&s))
            .unwrap_or_else(|| "cubic_in_out".to_string());

        let (out, saved_preset) = {
            let mut snap = self.inner.write().unwrap();
            let preset_item =
                if let Some(existing) = snap.presets.iter_mut().find(|p| p.slug == slug) {
                    existing.label = label;
                    existing.stiffness_k = stiffness_k;
                    existing.damping_c = damping_c;
                    existing.epsilon = epsilon;
                    existing.easing = easing;
                    existing.clone()
                } else {
                    let p = AnimationPreset {
                        slug: slug.clone(),
                        label,
                        stiffness_k,
                        damping_c,
                        epsilon,
                        easing,
                        is_builtin: false,
                    };
                    snap.presets.push(p.clone());
                    p
                };

            if json::extract_bool(body, "activate").unwrap_or(true) {
                snap.global.active_preset = slug;
                snap.global.scroll_k = stiffness_k;
                snap.global.scroll_c = damping_c;
                snap.global.bench_k = stiffness_k;
                snap.global.bench_c = damping_c;
            }
            (snap.clone(), preset_item)
        };

        if let Some(pool) = self.db.pg() {
            if let Err(err) = repo::upsert_preset(pool, &saved_preset).await {
                tracing::warn!(error = %err, "failed to upsert animation preset in PostgreSQL");
            }
            if let Err(err) = repo::save_global(pool, &out.global).await {
                tracing::warn!(error = %err, "failed to save studio_global in PostgreSQL");
            }
        }
        Ok(out)
    }

    pub async fn update_profile(&self, body: &str) -> Result<ProfileConfig, &'static str> {
        let (prof, texts) = {
            let mut snap = self.inner.write().unwrap();
            let apply = |field: &mut String, key: &str, max_len: usize| {
                if let Some(val) = json::extract_str(body, key) {
                    let clean: String = val.trim().chars().take(max_len).collect();
                    if !clean.is_empty() {
                        *field = clean;
                    }
                }
            };
            apply(&mut snap.profile.full_name, "full_name", 150);
            apply(&mut snap.profile.display_name, "display_name", 100);
            apply(&mut snap.profile.role_tag, "role_tag", 80);
            apply(&mut snap.profile.sub_badge, "sub_badge", 100);
            apply(&mut snap.profile.bio, "bio", 400);
            apply(&mut snap.profile.quote, "quote", 240);
            apply(&mut snap.profile.period, "period", 40);
            apply(&mut snap.profile.campus, "campus", 150);
            apply(&mut snap.profile.email_primary, "email_primary", 150);
            apply(&mut snap.profile.email_secondary, "email_secondary", 150);
            apply(&mut snap.profile.whatsapp, "whatsapp", 40);

            if let Some(url) = json::extract_str(body, "avatar_url") {
                let safe = sanitize_media_url(&url);
                snap.profile.avatar_url = if safe.is_empty() {
                    "/assets/images/portrait.png".to_string()
                } else {
                    safe
                };
            }
            if let Some(back_url) = json::extract_str(body, "avatar_back_url") {
                snap.profile.avatar_back_url = sanitize_media_url(&back_url);
            }
            if let Some(filter) = json::extract_str(body, "avatar_filter") {
                snap.profile.avatar_filter = sanitize_avatar_filter(&filter);
            }

            let prof = snap.profile.clone();
            sync_profile_to_texts(&prof, &mut snap.texts);
            (prof, snap.texts.clone())
        };

        if let Some(pool) = self.db.pg() {
            if let Err(err) = repo::save_profile(pool, &prof).await {
                tracing::warn!(error = %err, "failed to save site_profile to PostgreSQL");
            }
            if let Err(err) = repo::save_texts(pool, &texts).await {
                tracing::warn!(error = %err, "failed to sync profile texts to PostgreSQL");
            }
        }
        Ok(prof)
    }

    pub async fn update_texts(&self, body: &str) -> SiteCopy {
        let (texts, prof) = {
            let mut snap = self.inner.write().unwrap();
            snap.texts.update_from_json(body);
            let texts = snap.texts.clone();
            sync_texts_to_profile(&texts, &mut snap.profile);
            (texts, snap.profile.clone())
        };

        if let Some(pool) = self.db.pg() {
            if let Err(err) = repo::save_texts(pool, &texts).await {
                tracing::warn!(error = %err, "failed to save site_texts to PostgreSQL");
            }
            if let Err(err) = repo::save_profile(pool, &prof).await {
                tracing::warn!(error = %err, "failed to save synced site_profile to PostgreSQL");
            }
        }
        texts
    }

    pub async fn reset_texts(&self) -> SiteCopy {
        let (texts, prof) = {
            let mut snap = self.inner.write().unwrap();
            snap.texts = SiteCopy::default();
            let texts = snap.texts.clone();
            sync_texts_to_profile(&texts, &mut snap.profile);
            (texts, snap.profile.clone())
        };

        if let Some(pool) = self.db.pg() {
            if let Err(err) = repo::save_texts(pool, &texts).await {
                tracing::warn!(error = %err, "failed to reset site_texts in PostgreSQL");
            }
            if let Err(err) = repo::save_profile(pool, &prof).await {
                tracing::warn!(error = %err, "failed to save profile in PostgreSQL");
            }
        }
        texts
    }

    pub async fn set_avatar_url(&self, target: &str, url: &str) -> ProfileConfig {
        let prof = {
            let mut snap = self.inner.write().unwrap();
            let clean = sanitize_media_url(url);
            if target == "portrait-back" {
                snap.profile.avatar_back_url = clean;
            } else {
                snap.profile.avatar_url = if clean.is_empty() {
                    "/assets/images/portrait.png".to_string()
                } else {
                    clean
                };
            }
            snap.profile.clone()
        };

        if let Some(pool) = self.db.pg() {
            if let Err(err) = repo::save_profile(pool, &prof).await {
                tracing::warn!(error = %err, "failed to save avatar url in PostgreSQL");
            }
        }
        prof
    }

    pub async fn reset_defaults(&self) -> StudioSnapshot {
        let snap_copy = {
            let mut snap = self.inner.write().unwrap();
            *snap = default_snapshot();
            snap.clone()
        };

        if let Some(pool) = self.db.pg() {
            if let Err(err) = repo::reset_studio(pool, &snap_copy).await {
                tracing::warn!(error = %err, "failed to reset studio snapshot in PostgreSQL");
            }
        }
        snap_copy
    }
}
