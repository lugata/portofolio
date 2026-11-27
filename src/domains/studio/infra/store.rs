// src/apps/studio/store.rs
// Thread-safe softcoded state store matching database migrations 0003 & 0004.

use std::sync::{Arc, RwLock};

use crate::domains::studio::domain::{
    AnimationPreset, GlobalMotionConfig, ProfileConfig, SectionAnimation, SiteCopy, StudioSnapshot,
};
use crate::common::json;

#[derive(Clone)]
pub struct StudioStore {
    inner: Arc<RwLock<StudioSnapshot>>,
}

impl Default for StudioStore {
    fn default() -> Self {
        Self::new()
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
        sub_badge: "{ CORE BANKING · JEMPUT BOLA · DOC ENGINE · FULLSTACK }".to_string(),
        bio: "Fullstack developer building Core Banking Systems, BPR Jemput Bola mobile apps, and high-speed Document Engines.".to_string(),
        quote: "Pleasure in the job puts perfection in the work.".to_string(),
        period: "2018 — 2026".to_string(),
        campus: "ITB Yadika Pasuruan · Fakultas Teknologi Informasi".to_string(),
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
            section("scroll", "Global Scroll", "smooth", 140.0, 23.66, "cubic_in_out", 40),
            section("hero", "Hero 3D Stage", "smooth", 140.0, 23.66, "cubic_in_out", 45),
            section("motion", "Animato Bench", "smooth", 140.0, 23.66, "cubic_in_out", 35),
            section("projects", "Project Folders", "snappy", 300.0, 30.0, "expo_out", 50),
            section("skills", "Tech Stack", "gentle", 60.0, 14.0, "sine_in_out", 60),
            section("experience", "Sine Wave Track", "cinematic", 95.0, 19.5, "quart_in_out", 40),
            section("footer", "Cityscape Footer", "smooth", 140.0, 23.66, "cubic_in_out", 30),
            section("drawer", "Cuberto Drawer", "snappy", 300.0, 30.0, "expo_out", 36),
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
            inner: Arc::new(RwLock::new(default_snapshot())),
        }
    }

    pub fn snapshot(&self) -> StudioSnapshot {
        self.inner.read().unwrap().clone()
    }

    pub fn update_global_and_section(&self, body: &str) -> StudioSnapshot {
        let mut snap = self.inner.write().unwrap();

        if let Some(sec_key) = json::extract_str(body, "section").map(|s| s.trim().to_string()) {
            let preset_match = json::extract_str(body, "preset").and_then(|slug| {
                snap.presets.iter().find(|p| p.slug == slug).cloned()
            });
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
            }
            return snap.clone();
        }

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

    pub fn upsert_preset(&self, body: &str) -> Result<StudioSnapshot, &'static str> {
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
        let stiffness_k = json::extract_f32(body, "stiffness_k").map(clamp_k).unwrap_or(180.0);
        let damping_c = json::extract_f32(body, "damping_c").map(clamp_c).unwrap_or(24.0);
        let epsilon = json::extract_f32(body, "epsilon").map(clamp_eps).unwrap_or(0.02);
        let easing = json::extract_str(body, "easing")
            .map(|s| sanitize_easing(&s))
            .unwrap_or_else(|| "cubic_in_out".to_string());

        let mut snap = self.inner.write().unwrap();
        if let Some(existing) = snap.presets.iter_mut().find(|p| p.slug == slug) {
            existing.label = label;
            existing.stiffness_k = stiffness_k;
            existing.damping_c = damping_c;
            existing.epsilon = epsilon;
            existing.easing = easing;
        } else {
            snap.presets.push(AnimationPreset {
                slug: slug.clone(),
                label,
                stiffness_k,
                damping_c,
                epsilon,
                easing,
                is_builtin: false,
            });
        }

        // Apply custom preset immediately if caller requests activation or by default
        if json::extract_bool(body, "activate").unwrap_or(true) {
            snap.global.active_preset = slug;
            snap.global.scroll_k = stiffness_k;
            snap.global.scroll_c = damping_c;
            snap.global.bench_k = stiffness_k;
            snap.global.bench_c = damping_c;
        }

        Ok(snap.clone())
    }

    pub fn update_profile(&self, body: &str) -> Result<ProfileConfig, &'static str> {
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
            let safe = crate::common::sanitize_media_url(&url);
            snap.profile.avatar_url = if safe.is_empty() {
                "/assets/images/portrait.png".to_string()
            } else {
                safe
            };
        }
        if let Some(back_url) = json::extract_str(body, "avatar_back_url") {
            snap.profile.avatar_back_url = crate::common::sanitize_media_url(&back_url);
        }
        if let Some(filter) = json::extract_str(body, "avatar_filter") {
            snap.profile.avatar_filter = sanitize_avatar_filter(&filter);
        }

        let prof = snap.profile.clone();
        sync_profile_to_texts(&prof, &mut snap.texts);

        Ok(prof)
    }

    pub fn update_texts(&self, body: &str) -> SiteCopy {
        let mut snap = self.inner.write().unwrap();
        snap.texts.update_from_json(body);
        let texts = snap.texts.clone();
        sync_texts_to_profile(&texts, &mut snap.profile);
        texts
    }

    pub fn reset_texts(&self) -> SiteCopy {
        let mut snap = self.inner.write().unwrap();
        snap.texts = SiteCopy::default();
        let texts = snap.texts.clone();
        sync_texts_to_profile(&texts, &mut snap.profile);
        texts
    }

    pub fn set_avatar_url(&self, target: &str, url: &str) -> ProfileConfig {
        let mut snap = self.inner.write().unwrap();
        let clean = crate::common::sanitize_media_url(url);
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
    }

    pub fn reset_defaults(&self) -> StudioSnapshot {
        let mut snap = self.inner.write().unwrap();
        *snap = default_snapshot();
        snap.clone()
    }
}

