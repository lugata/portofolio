use std::collections::HashMap;

use axum::{extract::State, response::IntoResponse};
use proa::axum::RouteResponse;
use proa::{
    html_sync, perf_ok, render_to_string, DataLoader, UnsafeRaw, WebContext, WebRenderSync,
    WriteError,
};

use crate::app::AppState;
use crate::layouts::{base_layout_with_copy, RootDocument};
use crate::models::{escape_html, project_links, Project, ProjectDomain, SiteCopy};

#[derive(Debug, Clone)]
pub struct ProjectsPage {
    pub body_html: String,
}

impl<L: DataLoader> WebRenderSync<L> for ProjectsPage {
    fn render(self, cx: &mut WebContext<L>) -> Result<(), WriteError> {
        html_sync! {
            <div data-projects-page="">{perf_ok(UnsafeRaw(&self.body_html))}</div>
        }
        .render(cx)
    }
}

const PROJECTS_PAGE_TITLE: &str =
    "Projects | Dauw Bastha Fiastat Lugata (Lugata) - Rust, Flutter, AI";
const PROJECTS_PAGE_DESC: &str = "Software projects by Dauw Bastha Fiastat Lugata (Lugata): Rust (Proa, Loco, Axum, doc-template-engine), Laravel, Flutter mobile apps, and AI vision systems.";

pub async fn handler(State(state): State<AppState>) -> impl IntoResponse {
    let projects = state.projects.find_all();
    let images = state.projects.all_images();
    let texts = state.studio.snapshot().texts;
    let (ga_id, _) = state.effective_ga_id(&texts);
    let gsc = (!state.config.google_site_verification.is_empty())
        .then(|| state.config.google_site_verification.clone());
    let body_html = project_list_body_with_state(&projects, &images, &texts);
    RouteResponse::ssr_async(
        RootDocument::new(
            PROJECTS_PAGE_TITLE,
            texts,
            proa::to_async(ProjectsPage { body_html }),
        )
        .with_projects(projects)
        .with_ga_measurement_id(ga_id)
        .with_google_site_verification(gsc)
        .with_canonical_path(Some("/projects"))
        .with_description(PROJECTS_PAGE_DESC),
    )
}

pub fn domain_filter_bar(projects: &[Project]) -> String {
    domain_filter_bar_with_copy(projects, &SiteCopy::default())
}

pub fn domain_filter_bar_with_copy(projects: &[Project], copy: &SiteCopy) -> String {
    let total = projects.len();
    let count_of = |d: ProjectDomain| -> usize {
        projects
            .iter()
            .filter(|p| ProjectDomain::from_project(p) == d)
            .count()
    };

    let tabs = [
        ("all", "tab.filter_all", total),
        (
            ProjectDomain::Rust.slug(),
            "tab.filter_rust",
            count_of(ProjectDomain::Rust),
        ),
        (
            ProjectDomain::Fullstack.slug(),
            "tab.filter_fullstack",
            count_of(ProjectDomain::Fullstack),
        ),
        (
            ProjectDomain::Ai.slug(),
            "tab.filter_ai",
            count_of(ProjectDomain::Ai),
        ),
        (
            ProjectDomain::Mobile.slug(),
            "tab.filter_mobile",
            count_of(ProjectDomain::Mobile),
        ),
        (
            ProjectDomain::Design.slug(),
            "tab.filter_design",
            count_of(ProjectDomain::Design),
        ),
        (
            ProjectDomain::Ops.slug(),
            "tab.filter_ops",
            count_of(ProjectDomain::Ops),
        ),
    ];

    let buttons: String = tabs
        .into_iter()
        .filter(|(slug, _, count)| *slug == "all" || *count > 0)
        .map(|(slug, copy_key, count)| {
            let label = copy.esc(copy_key);
            let active = slug == "all";
            let cls = if active {
                "project-filter-btn is-active px-3.5 py-1.5 rounded-full text-xs font-medium bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 transition-all cursor-pointer"
            } else {
                "project-filter-btn px-3.5 py-1.5 rounded-full text-xs font-medium border border-black/15 dark:border-white/15 text-neutral-700 dark:text-neutral-300 hover:border-black/35 dark:hover:border-white/35 transition-all cursor-pointer"
            };
            // proa-perf-ok: pre-escaped static filter button template
            format!(
                r###"<button type="button" data-filter-btn="{slug}" onclick="filterProjects('{slug}')" aria-pressed="{active}" class="{cls}"><span data-copy="{copy_key}">{label}</span> <span data-filter-count="{slug}" class="font-mono text-[10px] opacity-85">{count}</span></button>"###
            )
        })
        .collect();

    // proa-perf-ok: pre-escaped static filter bar wrapper template
    format!(
        r###"<div role="group" aria-label="Filter projects by domain" class="flex flex-wrap items-center gap-2 mb-8">{buttons}</div>"###
    )
}

pub fn project_card_component(project: &Project) -> String {
    project_card_component_with_image(project, None)
}

pub fn project_card_component_with_image(project: &Project, image_url: Option<&str>) -> String {
    project_card_component_with_state(project, image_url, &SiteCopy::default())
}

fn render_project_links(title: &str) -> String {
    let links = project_links(title);
    if links.is_empty() {
        return String::new();
    }
    let safe_title = escape_html(title);
    let anchors: String = links
        .iter()
        .enumerate()
        .map(|(idx, (label, url))| {
            let cls = if idx == 0 {
                "inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 text-[11px] font-semibold hover:opacity-85 transition-opacity no-underline"
            } else {
                "inline-flex items-center gap-1 px-2.5 py-1 rounded-full border border-black/15 dark:border-white/15 text-[11px] font-mono text-neutral-700 dark:text-neutral-300 hover:border-black/40 dark:hover:border-white/40 transition-colors no-underline"
            };
            let safe_label = escape_html(label);
            // proa-perf-ok: pre-escaped static project external link anchor
            format!(
                r###"<a href="{href}" target="_blank" rel="noopener noreferrer" data-project-link="{idx}" aria-label="{safe_label} - {safe_title}" class="{cls}">{safe_label} <span aria-hidden="true">&nearr;</span></a>"###,
                href = escape_html(url),
            )
        })
        .collect();
    // proa-perf-ok: static flex wrapper around pre-escaped project links
    format!(r###"<div class="flex items-center gap-1.5 flex-wrap mt-3">{anchors}</div>"###)
}

pub fn project_card_component_with_state(
    project: &Project,
    image_url: Option<&str>,
    copy: &SiteCopy,
) -> String {
    project_card_component_with_heading(project, image_url, copy, "h3")
}

pub fn project_card_component_with_heading(
    project: &Project,
    image_url: Option<&str>,
    copy: &SiteCopy,
    heading_tag: &str,
) -> String {
    let title = escape_html(&project.title);
    let description = escape_html(&project.description);
    let domain = ProjectDomain::from_project(project);
    let domain_slug = domain.slug();
    let domain_label = domain.label();
    let motif = domain.motif_svg();
    let delay_ms = (project.id.saturating_sub(1) % 4) * 75;
    let raw_img = image_url.unwrap_or("").trim();
    let media_html = if raw_img.is_empty() {
        String::new()
    } else {
        // proa-perf-ok: pre-escaped project card image tag with explicit dimensions
        format!(
            r###"<img data-project-img="{id}" src="{src}" width="640" height="360" alt="{title}" loading="lazy" decoding="async" class="w-full h-full object-cover transition-transform duration-500 group-hover:scale-[1.03]">"###,
            id = project.id,
            src = escape_html(raw_img),
        )
    };
    let media_wrap_cls = if raw_img.is_empty() {
        "hidden"
    } else {
        "block"
    };
    let h_tag = if heading_tag == "h2" { "h2" } else { "h3" };

    let blueprint_stack = if project.tech_stack.is_empty() {
        "SYSTEMS".to_string()
    } else {
        project
            .tech_stack
            .iter()
            .take(3)
            .map(|t| escape_html(&t.to_uppercase()))
            .collect::<Vec<String>>()
            .join(" - ")
    };

    let tags: Vec<String> = project
        .tech_stack
        .iter()
        .map(|tech| {
            // proa-perf-ok: pre-escaped static tech badge template
            format!(
                r###"<span class="bg-black/[0.06] text-neutral-800 dark:bg-white/[0.08] dark:text-neutral-200 text-[11px] font-mono px-2.5 py-0.5 rounded-full">{}</span>"###,
                escape_html(tech)
            )
        })
        .collect();
    let links_html = render_project_links(&project.title);

    // proa-perf-ok: pre-escaped static project card template
    format!(
        r###"
        <article id="project-{id}" data-project-card="{id}" data-project-domain="{domain_slug}" data-reveal="folder" style="--delay: {delay_ms}ms" class="group relative pt-6 scroll-mt-24 select-none font-sans">
            <!-- Folder Back Tab -->
            <div class="relative z-10 flex items-end justify-between pr-2">
                <div class="h-7 px-3.5 rounded-t-xl bg-[#e3e3df] dark:bg-[#19191d] border-t border-l border-r border-black/10 dark:border-white/10 flex items-center gap-2 text-[11px] font-mono text-neutral-600 dark:text-neutral-400">
                    <span>CASE #{id:02}</span>
                    <span aria-hidden="true" class="opacity-65">/</span>
                    <span>{domain_label}</span>
                </div>
            </div>

            <!-- Folder Shell Container -->
            <div class="relative rounded-b-2xl rounded-tr-2xl bg-[#e3e3df] dark:bg-[#141418] border border-black/10 dark:border-white/15 pt-16 overflow-visible transition-colors duration-300 group-hover:border-black/25 dark:group-hover:border-white/25">
                <!-- Secondary Back Sheet -->
                <div aria-hidden="true" class="absolute left-6 right-6 top-5 z-[4] h-14 rounded-xl bg-black/10 dark:bg-white/15 border border-black/10 dark:border-white/15 transition-transform duration-500 ease-[cubic-bezier(0.16,1,0.3,1)] rotate-[0.9deg] group-hover:-translate-y-3.5 group-hover:rotate-[1.4deg] group-focus-within:-translate-y-3.5"></div>

                <!-- Peeking Inner Blueprint Sheet -->
                <div class="folder-sheet absolute left-4 right-4 top-4 z-[5] rounded-xl bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 p-4 shadow-[0_10px_28px_-10px_rgba(0,0,0,0.45)] transition-transform duration-500 ease-[cubic-bezier(0.16,1,0.3,1)] group-hover:-translate-y-3 group-hover:-rotate-[0.55deg] group-focus-within:-translate-y-3">
                    <div class="flex items-center justify-between gap-2 text-[10px] font-mono opacity-75 mb-2">
                        <span class="inline-flex items-center gap-1.5 shrink-0">{motif}<span>BLUEPRINT // {id:02}</span></span>
                        <span class="truncate min-w-0 text-right">{blueprint_stack}</span>
                    </div>
                    <div class="space-y-1.5 opacity-80">
                        <div class="h-1.5 w-3/4 rounded-full bg-current opacity-30"></div>
                        <div class="h-1.5 w-1/2 rounded-full bg-current opacity-20"></div>
                    </div>
                </div>

                <div class="relative z-10 rounded-b-2xl rounded-t-xl bg-[#f4f4f1] dark:bg-[#111114] border-t border-black/10 dark:border-white/15 p-5 sm:p-6 min-h-[164px] flex flex-col justify-between transition-colors duration-300">
                    <div>
                        <div data-project-media-wrap="{id}" class="{media_wrap_cls} mb-3.5 rounded-xl overflow-hidden border border-black/10 dark:border-white/10 bg-black/[0.03] dark:bg-white/[0.04] aspect-[16/9]">
                            {media_html}
                        </div>
                        <div class="flex items-start justify-between gap-4 mb-2">
                            <{h_tag} class="text-lg font-bold tracking-[-0.02em] text-neutral-950 dark:text-white leading-snug break-words">
                                {title}
                            </{h_tag}>
                            <a
                                href="/projects#project-{id}"
                                data-inline-inspect="1"
                                aria-expanded="false"
                                aria-controls="project-spec-{id}"
                                onclick="return inspectProject(event, {id})"
                                aria-label="Open {title} spec"
                                class="w-8 h-8 rounded-full shrink-0 flex items-center justify-center bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 transition-transform duration-300 group-hover:scale-105 group-hover:translate-x-0.5 no-underline"
                            >
                                <span aria-hidden="true" class="text-xs">&rarr;</span>
                            </a>
                        </div>
                        <p class="text-neutral-600 dark:text-neutral-400 text-sm leading-relaxed mb-4">
                            {description}
                        </p>
                        <div class="flex gap-1.5 flex-wrap">{tags}</div>
                        {links_html}
                    </div>

                    <div class="flex items-center justify-between pt-4 mt-5 border-t border-black/10 dark:border-white/10 text-xs">
                        <a href="/api/projects/{id}" rel="nofollow" class="text-neutral-600 hover:text-neutral-950 dark:text-neutral-400 dark:hover:text-white font-mono transition-colors no-underline">
                            /api/projects/{id}
                        </a>
                        <a
                            href="/projects#project-{id}"
                            data-inline-inspect="1"
                            aria-expanded="false"
                            aria-controls="project-spec-{id}"
                            onclick="return inspectProject(event, {id})"
                            class="text-neutral-950 dark:text-white font-medium inline-flex items-center gap-1 hover:underline underline-offset-4 transition-colors no-underline"
                        >
                            <span class="project-action-label" data-copy="projects.card_action">{card_action}</span>
                            <span class="inline-block transition-transform duration-200 group-hover:translate-x-0.5">&rarr;</span>
                        </a>
                    </div>

                    <div id="project-spec-{id}" class="hidden mt-4 pt-3.5 border-t border-black/10 dark:border-white/10 select-text">
                        <div class="flex items-center justify-between gap-2 text-[11px] font-mono text-neutral-500 dark:text-neutral-400 mb-2">
                            <span class="truncate">LIVE PAYLOAD // GET /api/projects/{id}</span>
                            <a href="/api/projects/{id}" rel="nofollow" class="shrink-0 whitespace-nowrap underline underline-offset-2 hover:text-neutral-950 dark:hover:text-white">Raw JSON &nearr;</a>
                        </div>
                        <pre id="project-spec-json-{id}" class="text-[11px] font-mono leading-relaxed p-3 rounded-xl bg-black/[0.04] dark:bg-white/[0.05] text-neutral-800 dark:text-neutral-200 overflow-x-auto whitespace-pre-wrap break-words">Loading live spec...</pre>
                    </div>
                </div>
            </div>
        </article>
        "###,
        delay_ms = delay_ms,
        id = project.id,
        domain_slug = domain_slug,
        domain_label = domain_label,
        motif = motif,
        blueprint_stack = blueprint_stack,
        title = title,
        description = description,
        tags = tags.join(""),
        card_action = copy.esc("projects.card_action"),
    )
}

pub fn project_archive_row_with_state(
    project: &Project,
    image_url: Option<&str>,
    copy: &SiteCopy,
) -> String {
    let title = escape_html(&project.title);
    let description = escape_html(&project.description);
    let domain = ProjectDomain::from_project(project);
    let domain_slug = domain.slug();
    let domain_label = domain.label();
    let delay_ms = (project.id.saturating_sub(1) % 5) * 45;
    let raw_img = image_url.unwrap_or("").trim();
    let thumb_html = if raw_img.is_empty() {
        String::new()
    } else {
        // proa-perf-ok: pre-escaped project row thumbnail image tag with explicit dimensions
        format!(
            r###"<img data-project-img="{id}" src="{src}" width="40" height="40" alt="{title}" loading="lazy" decoding="async" class="block w-10 h-10 rounded-lg object-cover border border-black/10 dark:border-white/10 shrink-0">"###,
            id = project.id,
            src = escape_html(raw_img),
        )
    };
    let thumb_slot_cls = if raw_img.is_empty() {
        "hidden shrink-0"
    } else {
        "block shrink-0"
    };

    let tags: String = project
        .tech_stack
        .iter()
        .take(3)
        .map(|tech| {
            // proa-perf-ok: pre-escaped static row tech badge template
            format!(
                r###"<span class="px-2 py-0.5 rounded-md text-[10px] font-mono bg-black/[0.05] dark:bg-white/[0.07] text-neutral-700 dark:text-neutral-300">{}</span>"###,
                escape_html(tech)
            )
        })
        .collect();
    let links_html = render_project_links(&project.title);

    // proa-perf-ok: pre-escaped static project archive row template
    format!(
        r###"
        <article id="project-{id}" data-project-card="{id}" data-project-domain="{domain_slug}" data-reveal="up" style="--delay: {delay_ms}ms" class="group border-b border-black/10 dark:border-white/10 py-4 transition-colors hover:bg-black/[0.02] dark:hover:bg-white/[0.025] px-2 -mx-2 rounded-xl">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div class="min-w-0 flex items-center gap-3.5">
                    <span class="font-mono text-[11px] text-neutral-400 dark:text-neutral-500 shrink-0">{id:02}</span>
                    <span data-project-thumb-slot="{id}" class="{thumb_slot_cls}">{thumb_html}</span>
                    <div class="min-w-0">
                        <div class="flex items-center gap-2.5 flex-wrap">
                            <h4 class="text-base font-bold tracking-[-0.02em] text-neutral-950 dark:text-white leading-snug">{title}</h4>
                            <span class="text-[10px] font-mono text-neutral-500 dark:text-neutral-400">{domain_label}</span>
                        </div>
                        <p class="text-xs text-neutral-600 dark:text-neutral-400 mt-0.5 leading-relaxed">{description}</p>
                        {links_html}
                    </div>
                </div>

                <div class="flex items-center gap-2.5 flex-wrap sm:flex-nowrap shrink-0 pl-7 sm:pl-0">
                    <div class="flex items-center gap-1.5 flex-wrap">{tags}</div>
                    <button
                        type="button"
                        data-inline-inspect="1"
                        onclick="return inspectProject(event, {id}, true)"
                        aria-expanded="false"
                        aria-controls="project-spec-{id}"
                        class="px-3 py-1 rounded-full border border-black/15 dark:border-white/15 text-[11px] font-medium text-neutral-800 dark:text-neutral-200 hover:bg-neutral-950 hover:text-white dark:hover:bg-white dark:hover:text-neutral-950 transition-colors cursor-pointer"
                    >
                        <span class="project-action-label" data-copy="projects.row_action">{row_action}</span>
                    </button>
                </div>
            </div>

            <div id="project-spec-{id}" class="hidden mt-3.5 pl-0 sm:pl-7 select-text">
                <div class="flex items-center justify-between text-[11px] font-mono text-neutral-500 dark:text-neutral-400 mb-1.5">
                    <span>GET /api/projects/{id}</span>
                    <a href="/api/projects/{id}" rel="nofollow" class="underline underline-offset-2 hover:text-neutral-950 dark:hover:text-white">Raw JSON &nearr;</a>
                </div>
                <pre id="project-spec-json-{id}" class="text-[11px] font-mono leading-relaxed p-3 rounded-xl bg-black/[0.04] dark:bg-white/[0.05] text-neutral-800 dark:text-neutral-200 overflow-x-auto whitespace-pre-wrap break-words">Loading live spec...</pre>
            </div>
        </article>
        "###,
        id = project.id,
        domain_slug = domain_slug,
        domain_label = domain_label,
        delay_ms = delay_ms,
        title = title,
        description = description,
        tags = tags,
        row_action = copy.esc("projects.row_action"),
    )
}

pub fn project_list_view(projects: &[Project]) -> String {
    project_list_view_with_images(projects, &HashMap::new())
}

pub fn project_list_view_with_images(
    projects: &[Project],
    images: &HashMap<u64, String>,
) -> String {
    project_list_view_with_state(projects, images, &SiteCopy::default())
}

pub fn project_list_body_with_state(
    projects: &[Project],
    images: &HashMap<u64, String>,
    copy: &SiteCopy,
) -> String {
    let filter_bar = if projects.is_empty() {
        String::new()
    } else {
        domain_filter_bar_with_copy(projects, copy)
    };

    let empty_text = copy.get("projects.empty_state");
    let cards_html = if projects.is_empty() {
        render_to_string(html_sync! {
            <div
                data-copy="projects.empty_state"
                class="md:col-span-2 rounded-2xl border border-black/10 dark:border-white/15 bg-white dark:bg-[#111114] p-10 text-center text-sm text-neutral-600 dark:text-neutral-400"
            >
                {empty_text}
            </div>
        })
    } else {
        projects
            .iter()
            .map(|p| {
                project_card_component_with_heading(
                    p,
                    images.get(&p.id).map(String::as_str),
                    copy,
                    "h2",
                )
            })
            .collect::<Vec<String>>()
            .join("")
    };

    let total = projects.len();
    let catalog_heading = copy.get("projects.catalog_heading");
    let catalog_subtitle = copy.get("projects.catalog_subtitle");
    let catalog_back = copy.get("projects.catalog_back");

    render_to_string(html_sync! {
        <section class="max-w-[1120px] mx-auto px-5 sm:px-8 pt-28 pb-24 font-sans">
            <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 pb-8 mb-8 border-b border-black/10 dark:border-white/10">
                <div>
                    <h1
                        class="text-4xl sm:text-5xl font-bold tracking-[-0.03em] text-neutral-950 dark:text-white leading-none"
                        data-reveal="line"
                    >
                        <span class="reveal-line-inner" data-copy="projects.catalog_heading">
                            {catalog_heading}
                        </span>
                    </h1>
                    <p class="text-neutral-600 dark:text-neutral-400 text-sm mt-3 leading-relaxed">
                        <span data-projects-total="">{total}</span>
                        " "
                        <span data-copy="projects.catalog_subtitle">{catalog_subtitle}</span>
                    </p>
                </div>
                <a
                    href="/"
                    class="text-xs font-medium text-neutral-600 hover:text-neutral-950 dark:text-neutral-400 dark:hover:text-white transition-colors no-underline inline-flex items-center gap-1.5"
                >
                    <span>"←"</span>
                    <span data-copy="projects.catalog_back">{catalog_back}</span>
                </a>
            </div>
            {perf_ok(UnsafeRaw(&filter_bar))}
            <div class="grid grid-cols-1 md:grid-cols-2 gap-7 items-start">
                {perf_ok(UnsafeRaw(&cards_html))}
            </div>
        </section>
    })
}

pub fn project_list_view_with_state(
    projects: &[Project],
    images: &HashMap<u64, String>,
    copy: &SiteCopy,
) -> String {
    let body = project_list_body_with_state(projects, images, copy);
    base_layout_with_copy("Projects", &body, copy)
}
