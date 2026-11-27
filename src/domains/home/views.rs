// Modular Home Page Orchestrator — 1 file per UI section so juniors can navigate fast.
//
// Section map:
//   hero.rs             -> Connected Hero -> About 3D flip stage
//   spring_bench.rs     -> Anatomy Isometric Animato RK4 hardware bench
//   projects_section.rs -> Flagship folders + Local Builds Index + domain filter
//   stack.rs            -> Stepped 3-column real tech stack
//   timeline.rs         -> Scroll-drawn sine-wave build track
//   contact.rs          -> Minimal contact + compact Ask drawer

mod contact;
mod hero;
mod projects_section;
mod spring_bench;
mod stack;
mod timeline;

use std::collections::HashMap;

use crate::common::components::layout::base_layout_with_copy;
use crate::common::escape_html;
use crate::domains::projects::Project;
use crate::domains::studio::{default_profile, sync_profile_to_texts, ProfileConfig, SiteCopy};

/// Vertical scroll-drawn thread connecting adjacent sections smoothly.
pub fn scroll_connector(chapter: &str, label: &str) -> String {
    let safe_label = escape_html(label);
    format!(
        r###"
        <div data-scroll-connector class="w-full max-w-[1120px] mx-auto px-5 sm:px-8 flex flex-col items-center py-2 select-none" aria-hidden="true">
            <div class="relative w-px h-14 sm:h-20 bg-black/10 dark:bg-white/12 overflow-hidden">
                <div data-scroll-connector-fill class="w-full h-full bg-neutral-950 dark:bg-white"></div>
            </div>
            <div class="mt-2.5 flex items-center gap-2 text-[10px] font-mono tracking-[0.18em] uppercase text-neutral-500 dark:text-neutral-400">
                <span>{chapter}</span>
                <span class="opacity-40">/</span>
                <span>{safe_label}</span>
            </div>
        </div>
        "###
    )
}

fn scroll_connector_with_copy(chapter: &str, copy_key: &str, copy: &SiteCopy) -> String {
    let safe_label = copy.esc(copy_key);
    format!(
        r###"
        <div data-scroll-connector class="w-full max-w-[1120px] mx-auto px-5 sm:px-8 flex flex-col items-center py-2 select-none" aria-hidden="true">
            <div class="relative w-px h-14 sm:h-20 bg-black/10 dark:bg-white/12 overflow-hidden">
                <div data-scroll-connector-fill class="w-full h-full bg-neutral-950 dark:bg-white"></div>
            </div>
            <div class="mt-2.5 flex items-center gap-2 text-[10px] font-mono tracking-[0.18em] uppercase text-neutral-500 dark:text-neutral-400">
                <span>{chapter}</span>
                <span class="opacity-40">/</span>
                <span data-copy="{copy_key}">{safe_label}</span>
            </div>
        </div>
        "###
    )
}

/// Composes the full homepage HTML using softcoded profile, images & site copy.
pub fn render_home_page_with_copy(
    projects: &[Project],
    images: &HashMap<u64, String>,
    profile: &ProfileConfig,
    copy: &SiteCopy,
) -> String {
    let content = [
        hero::render_with_state(profile, copy),
        scroll_connector_with_copy("01", "conn.c1", copy),
        spring_bench::render_with_copy(copy),
        scroll_connector_with_copy("02", "conn.c2", copy),
        projects_section::render_with_state(projects, images, copy),
        scroll_connector_with_copy("03", "conn.c3", copy),
        stack::render_with_copy(copy),
        scroll_connector_with_copy("04", "conn.c4", copy),
        timeline::render_with_copy(copy),
        scroll_connector_with_copy("05", "conn.c5", copy),
        contact::render_with_copy(copy),
        scroll_connector_with_copy("06", "conn.c6", copy),
    ]
    .join("");

    base_layout_with_copy("Home", &content, copy)
}

/// Composes the full homepage HTML using softcoded profile + custom project images.
pub fn render_home_page_full(
    projects: &[Project],
    images: &HashMap<u64, String>,
    profile: &ProfileConfig,
) -> String {
    let mut copy = SiteCopy::default();
    sync_profile_to_texts(profile, &mut copy);
    render_home_page_with_copy(projects, images, profile, &copy)
}

/// Composes the full homepage HTML using the softcoded profile configuration.
pub fn render_home_page_with_profile(projects: &[Project], profile: &ProfileConfig) -> String {
    render_home_page_full(projects, &HashMap::new(), profile)
}

/// Composes the full homepage HTML from independent UI modules with default profile.
pub fn render_home_page(projects: &[Project]) -> String {
    render_home_page_full(projects, &HashMap::new(), &default_profile())
}

