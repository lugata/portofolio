// src/apps/home/projects_section.rs
// UI 3: Featured Local & 2024 Portfolio Projects + Complete Builds Index.
// Flagship tactile folders showcase Rust, AI, Mobile & Fullstack highlights.

use std::collections::HashMap;

use crate::models::{Project, SiteCopy};
use crate::pages::projects::{
    domain_filter_bar_with_copy, project_archive_row_with_state, project_card_component_with_state,
};

const FLAGSHIP_IDS: [u64; 6] = [1, 4, 3, 15, 16, 19];

pub fn render_with_state(
    projects: &[Project],
    images: &HashMap<u64, String>,
    copy: &SiteCopy,
) -> String {
    let total = projects.len();
    let filter_bar = domain_filter_bar_with_copy(projects, copy);

    let has_flagship_ids = projects.len() >= 19;
    let (flagship, archive): (Vec<&Project>, Vec<&Project>) = if has_flagship_ids {
        (
            FLAGSHIP_IDS
                .iter()
                .filter_map(|id| projects.iter().find(|p| p.id == *id))
                .collect(),
            projects
                .iter()
                .filter(|p| !FLAGSHIP_IDS.contains(&p.id))
                .collect(),
        )
    } else {
        (
            projects.iter().take(6).collect(),
            projects.iter().skip(6).collect(),
        )
    };

    let flagship_cards: String = flagship
        .into_iter()
        .map(|p| project_card_component_with_state(p, images.get(&p.id).map(String::as_str), copy))
        .collect();
    let archive_rows: String = archive
        .into_iter()
        .map(|p| project_archive_row_with_state(p, images.get(&p.id).map(String::as_str), copy))
        .collect();

    let archive_heading = copy.esc("projects.archive_heading");
    let archive_badge = copy.esc("projects.archive_badge");
    let archive_block = if archive_rows.is_empty() {
        String::new()
    } else {
        // proa-perf-ok: pre-escaped static archive container template
        format!(
            r###"
            <div data-archive-section class="mt-14 pt-8 border-t border-black/10 dark:border-white/10">
                <div class="flex items-baseline justify-between gap-4 mb-4">
                    <h3 data-copy="projects.archive_heading" class="text-sm font-mono uppercase tracking-[0.14em] text-neutral-600 dark:text-neutral-400">{archive_heading}</h3>
                    <span data-copy="projects.archive_badge" class="text-xs font-mono text-neutral-600 dark:text-neutral-400">{archive_badge}</span>
                </div>
                <div class="divide-y-0">
                    {archive_rows}
                </div>
            </div>
            "###
        )
    };

    let heading = copy.esc_lines("projects.heading");
    let subtitle = copy.esc("projects.subtitle");
    let all_link = copy.esc("projects.all_link");

    // proa-perf-ok: pre-escaped static projects showcase template
    format!(
        r###"
        <section id="projects" class="w-full max-w-[1120px] mx-auto px-5 sm:px-8 pt-10 pb-16 sm:pt-14 sm:pb-24">
            <div data-reveal="rule" class="h-px w-full bg-black/10 dark:bg-white/15 mb-12"></div>

            <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 mb-8">
                <div>
                    <h2 class="text-4xl sm:text-5xl font-bold tracking-[-0.035em] text-neutral-950 dark:text-white leading-none" data-reveal="line">
                        <span class="reveal-line-inner" data-copy-lines="projects.heading">{heading}</span>
                    </h2>
                    <p data-reveal="up" style="--delay: 70ms" class="text-xs sm:text-sm text-neutral-600 dark:text-neutral-400 mt-3 leading-relaxed">
                        <span data-projects-total>{total}</span> <span data-copy="projects.subtitle">{subtitle}</span>
                    </p>
                </div>
                <div class="flex items-center gap-4">
                    <a href="/projects" data-reveal="up" style="--delay: 110ms" class="text-xs font-medium text-neutral-800 dark:text-neutral-200 hover:text-neutral-950 dark:hover:text-white inline-flex items-center gap-1.5 hover:underline underline-offset-4 transition-colors no-underline">
                        <span data-copy="projects.all_link">{all_link}</span>
                        <span aria-hidden="true">&rarr;</span>
                    </a>
                </div>
            </div>

            {filter_bar}

            <div data-flagship-grid class="grid grid-cols-1 md:grid-cols-2 gap-8 items-start">
                {flagship_cards}
            </div>

            {archive_block}
        </section>
        "###,
    )
}
