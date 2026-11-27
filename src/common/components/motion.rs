// src/common/components/motion.rs
// Modular Motion & Interaction Runtime — 1 file per frontend subsystem so juniors
// can read, debug, or extend any behavior without scrolling a 1,000-line monolith.
//
// Submodules:
//   styles.rs         -> Theme/Anatomy CSS tokens, hero stage, reveals & reduced-motion
//   rk4_spring.rs     -> Pure-JS RK4 spring physics & easing runtime
//   bench_runtime.rs  -> Anatomy Isometric Animato RK4 Bench controller
//   scroll_engine.rs  -> Scroll reveals, Hero/Wave/Footer scrub & spring smooth-scroll
//   ui_controls.rs    -> Theme toggle, domain filter, live JSON spec, navbar & drawer

mod bench_runtime;
mod rk4_spring;
mod scroll_engine;
mod studio_runtime;
mod styles;
mod ui_controls;

use std::sync::LazyLock;

static COMBINED_SCRIPT: LazyLock<String> = LazyLock::new(|| {
    [
        rk4_spring::script(),
        ui_controls::script(),
        bench_runtime::script(),
        studio_runtime::script(),
        scroll_engine::script(),
    ]
    .join("\n")
});

/// Global motion styles + Anatomy isometric four-tone shading (auto-syncs Light & Dark mode).
pub fn motion_styles() -> &'static str {
    styles::css()
}

/// Centralized client runtime assembled once from modular subsystems (zero per-request concat).
pub fn motion_script() -> &'static str {
    &COMBINED_SCRIPT
}

