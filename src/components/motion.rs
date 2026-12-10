mod analytics_client;
mod bench_runtime;
mod footer_game;
mod rk4_spring;
mod scroll_engine;
mod studio_runtime;
mod styles;
mod ui_controls;

use std::sync::LazyLock;

static COMBINED_PUBLIC_SCRIPT: LazyLock<String> = LazyLock::new(|| {
    [
        rk4_spring::script(),
        ui_controls::script(),
        bench_runtime::script(),
        studio_runtime::public_script(),
        scroll_engine::script(),
        analytics_client::script(),
    ]
    .join("\n")
});

static COMBINED_SCRIPT: LazyLock<String> = LazyLock::new(|| {
    [
        COMBINED_PUBLIC_SCRIPT.as_str(),
        footer_game::script(),
        studio_runtime::admin_script(),
    ]
    .join("\n")
});

pub fn motion_styles() -> &'static str {
    styles::css()
}

pub fn motion_public_script() -> &'static str {
    &COMBINED_PUBLIC_SCRIPT
}

pub fn motion_footer_game_script() -> &'static str {
    footer_game::script()
}

pub fn motion_admin_script() -> &'static str {
    studio_runtime::admin_script()
}

pub fn motion_script() -> &'static str {
    &COMBINED_SCRIPT
}
