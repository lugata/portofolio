mod analytics_client;
mod bench_runtime;
mod footer_game;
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
        footer_game::script(),
        scroll_engine::script(),
        analytics_client::script(),
    ]
    .join("\n")
});

pub fn motion_styles() -> &'static str {
    styles::css()
}

pub fn motion_script() -> &'static str {
    &COMBINED_SCRIPT
}
