// src/apps/studio/models/motion.rs
// Domain structs & zero-dependency JSON serialization for Animato presets,
// per-section animation overrides, and global RK4 spring physics config.

use crate::common::escape_json;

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

