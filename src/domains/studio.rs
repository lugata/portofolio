// Private internal layers enforce Domain-First Clean Architecture encapsulation.
mod api;
mod domain;
mod infra;
mod views;

pub use api::{
    animations_router, auth_router, images_api_router, manage_page_handler, profile_router,
    texts_router,
};
pub use domain::{
    AnimationPreset, GlobalMotionConfig, ProfileConfig, SectionAnimation, SiteCopy, StudioSnapshot,
};
pub use infra::{
    default_profile, default_snapshot, require_root, sync_profile_to_texts, sync_texts_to_profile,
    AuthErrorResponse, AuthStore, StudioStore, SESSION_COOKIE, SUPPORTED_EASINGS,
};
pub use views::{
    render_floating_studio_drawer, render_floating_studio_drawer_with_copy, render_manage_page,
    render_root_login_page, render_root_login_page_with_copy,
};

