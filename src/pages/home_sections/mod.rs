pub mod contact;
pub mod credentials;
pub mod hero;
pub mod projects_section;
pub mod spring_bench;
pub mod stack;
pub mod timeline;

use std::collections::HashMap;

use proa::{html_sync, perf_ok, render_to_string, UnsafeRaw};

use crate::layouts::base_layout_with_copy;
use crate::models::{default_profile, sync_profile_to_texts, ProfileConfig, Project, SiteCopy};

/// Vertical scroll-drawn thread connecting adjacent sections smoothly.
pub fn scroll_connector(chapter: &str, label: &str) -> String {
    render_to_string(html_sync! {
        <div
            data-scroll-connector=""
            class="w-full max-w-[1120px] mx-auto px-5 sm:px-8 flex flex-col items-center py-2 select-none"
            aria-hidden="true"
        >
            <div class="relative w-px h-14 sm:h-20 bg-black/10 dark:bg-white/12 overflow-hidden">
                <div
                    data-scroll-connector-fill=""
                    class="w-full h-full bg-neutral-950 dark:bg-white"
                ></div>
            </div>
            <div class="mt-2.5 flex items-center gap-2 text-[10px] font-mono tracking-[0.18em] uppercase text-neutral-500 dark:text-neutral-400">
                <span>{chapter}</span>
                <span class="opacity-40">"/"</span>
                <span>{label}</span>
            </div>
        </div>
    })
}

fn scroll_connector_with_copy(chapter: &str, copy_key: &str, copy: &SiteCopy) -> String {
    let label = copy.get(copy_key);
    let inner = render_to_string(html_sync! {
        <span data-copy={copy_key}>{label}</span>
    });
    render_to_string(html_sync! {
        <div
            data-scroll-connector=""
            class="w-full max-w-[1120px] mx-auto px-5 sm:px-8 flex flex-col items-center py-2 select-none"
            aria-hidden="true"
        >
            <div class="relative w-px h-14 sm:h-20 bg-black/10 dark:bg-white/12 overflow-hidden">
                <div
                    data-scroll-connector-fill=""
                    class="w-full h-full bg-neutral-950 dark:bg-white"
                ></div>
            </div>
            <div class="mt-2.5 flex items-center gap-2 text-[10px] font-mono tracking-[0.18em] uppercase text-neutral-500 dark:text-neutral-400">
                <span>{chapter}</span>
                <span class="opacity-40">"/"</span>
                {perf_ok(UnsafeRaw(&inner))}
            </div>
        </div>
    })
}

/// Composes the inner homepage HTML sections (without the outer shell).
pub fn render_home_content_with_copy(
    projects: &[Project],
    images: &HashMap<u64, String>,
    profile: &ProfileConfig,
    copy: &SiteCopy,
) -> String {
    [
        hero::render_with_state(profile, copy),
        scroll_connector_with_copy("01", "conn.c1", copy),
        spring_bench::render_with_copy(copy),
        scroll_connector_with_copy("02", "conn.c2", copy),
        projects_section::render_with_state(projects, images, copy),
        scroll_connector_with_copy("03", "conn.c3", copy),
        stack::render_with_copy(copy),
        scroll_connector_with_copy("04", "conn.c4", copy),
        timeline::render_with_copy(copy),
        scroll_connector_with_copy("05", "conn.c5_cred", copy),
        credentials::render_with_copy(copy),
        scroll_connector_with_copy("06", "conn.c5", copy),
        contact::render_with_copy(copy),
        scroll_connector_with_copy("07", "conn.c6", copy),
    ]
    .join("")
}

pub fn render_home_page_with_copy(
    projects: &[Project],
    images: &HashMap<u64, String>,
    profile: &ProfileConfig,
    copy: &SiteCopy,
) -> String {
    let content = render_home_content_with_copy(projects, images, profile, copy);
    base_layout_with_copy("Home", &content, copy)
}

pub fn render_home_page_full(
    projects: &[Project],
    images: &HashMap<u64, String>,
    profile: &ProfileConfig,
) -> String {
    let mut copy = SiteCopy::default();
    sync_profile_to_texts(profile, &mut copy);
    render_home_page_with_copy(projects, images, profile, &copy)
}

pub fn render_home_page_with_profile(projects: &[Project], profile: &ProfileConfig) -> String {
    render_home_page_full(projects, &HashMap::new(), profile)
}

pub fn render_home_page(projects: &[Project]) -> String {
    render_home_page_full(projects, &HashMap::new(), &default_profile())
}
