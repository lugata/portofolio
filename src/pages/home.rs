use std::collections::HashMap;
use std::fmt::Write as _;

use axum::{extract::State, http::HeaderMap, response::IntoResponse};
use proa::axum::{explicit_markdown, negotiate, MarkdownAlternate, RouteResponse};
use proa::{
    html_sync, md_sync, perf_ok, DataLoader, MdRenderSync, TrustedMarkdown, UnsafeRaw, WebContext,
    WebRenderSync, WriteBuf, WriteError,
};

use crate::app::AppState;
use crate::error::AppError;
use crate::layouts::seo::{
    DEFAULT_GITHUB_URL, DEFAULT_LINKEDIN_URL, DEFAULT_SCHOLAR_URL, GOOGLE_DEV_PROFILE_URL,
    PRESS_GOOGLE_BLOG_URL, PRESS_RADAR_BROMO_URL,
};
use crate::layouts::RootDocument;
use crate::models::{project_links, ProfileConfig, Project, SiteCopy};
use crate::pages::home_sections::render_home_content_with_copy;

const HOME_PAGE_TITLE: &str = "Dauw Bastha Fiastat Lugata (Lugata) | Fullstack Developer";

fn clean_md_inline(raw: &str) -> String {
    raw.replace(['\r', '\n'], " ").trim().to_string()
}

#[derive(Debug, Clone)]
pub struct HomePage {
    pub projects: Vec<Project>,
    pub images: HashMap<u64, String>,
    pub profile: ProfileConfig,
    pub texts: SiteCopy,
}

impl HomePage {
    pub fn from_state(state: &AppState) -> Self {
        let projects = state.projects.find_all();
        let images = state.projects.all_images();
        let snap = state.studio.snapshot();
        Self {
            projects,
            images,
            profile: snap.profile,
            texts: snap.texts,
        }
    }
}

impl<L: DataLoader> WebRenderSync<L> for HomePage {
    fn render(self, cx: &mut WebContext<L>) -> Result<(), WriteError> {
        let content =
            render_home_content_with_copy(&self.projects, &self.images, &self.profile, &self.texts);
        let home_url = cx.url("/");
        let md_url = cx.url("/index.md");
        html_sync! {
            <div data-home-page="">
                {perf_ok(UnsafeRaw(&content))}
                <div
                    data-proa-representations=""
                    class="w-full max-w-[1120px] mx-auto px-5 sm:px-8 pb-8 flex items-center justify-between text-[11px] font-mono text-neutral-600 dark:text-neutral-400"
                >
                    <a href={home_url} class="hover:underline no-underline">"lugata. // Home"</a>
                    <a href={md_url} class="hover:underline no-underline">
                        "Read Markdown Representation →"
                    </a>
                </div>
            </div>
        }
        .render(cx)
    }
}

impl<L: DataLoader, B: WriteBuf> MdRenderSync<L, B> for HomePage {
    fn render_md(self, cx: &mut WebContext<L, B>) -> Result<(), WriteError> {
        let display_name = clean_md_inline(&self.profile.display_name);
        let full_name = clean_md_inline(&self.profile.full_name);
        let role = clean_md_inline(self.texts.get("hero.role_tag"));
        let bio = clean_md_inline(self.texts.get("hero.bio"));
        let email = clean_md_inline(self.texts.get("contact.email"));
        let whatsapp = clean_md_inline(self.texts.get("contact.whatsapp"));
        let paper_title = clean_md_inline(self.texts.get("cred.paper_title"));
        let paper_url = self
            .texts
            .safe_https_url("cred.paper_url")
            .unwrap_or_else(|| "https://doi.org/10.53567/spirit.v15i1.279".to_string());
        let quote_text = clean_md_inline(self.texts.get("cred.quote_text"));
        let quote_source = clean_md_inline(self.texts.get("cred.quote_source"));
        let github = self
            .texts
            .safe_https_url("social.github_url")
            .unwrap_or_else(|| DEFAULT_GITHUB_URL.to_string());
        let linkedin = self
            .texts
            .safe_https_url("social.linkedin_url")
            .unwrap_or_else(|| DEFAULT_LINKEDIN_URL.to_string());
        let scholar = self
            .texts
            .safe_https_url("social.scholar_url")
            .unwrap_or_else(|| DEFAULT_SCHOLAR_URL.to_string());

        let mut doc = String::with_capacity(2800);
        let _ = writeln!(doc, "# {display_name} ({full_name}) - {role}");
        let _ = writeln!(doc);
        let _ = writeln!(doc, "{bio}");
        let _ = writeln!(doc);
        let _ = writeln!(doc, "## Research, Press & Credentials");
        let _ = writeln!(doc);
        let _ = writeln!(doc, "- Paper: [{paper_title}]({paper_url})");
        let _ = writeln!(
            doc,
            "- {quote_source} ([Google Indonesia Blog]({PRESS_GOOGLE_BLOG_URL})): \"{quote_text}\""
        );
        let _ = writeln!(
            doc,
            "- Wisudawan Terbaik ITB Yadika Pasuruan ([Radar Bromo / Jawa Pos]({PRESS_RADAR_BROMO_URL}))"
        );
        for i in 1..=6 {
            let title = clean_md_inline(self.texts.get(&format!("cred.c{i}_title")));
            if title.is_empty() {
                continue;
            }
            match self.texts.safe_https_url(&format!("cred.c{i}_url")) {
                Some(url) => {
                    let _ = writeln!(doc, "- [{title}]({url})");
                }
                None => {
                    let _ = writeln!(doc, "- {title}");
                }
            }
        }
        let _ = writeln!(doc);
        let _ = writeln!(doc, "## Profiles & Contact");
        let _ = writeln!(doc);
        let _ = writeln!(doc, "- Location: Pasuruan, Jawa Timur, Indonesia");
        let _ = writeln!(doc, "- Email: {email}");
        let _ = writeln!(doc, "- WhatsApp: {whatsapp}");
        let _ = writeln!(doc, "- GitHub: {github}");
        let _ = writeln!(doc, "- LinkedIn: {linkedin}");
        let _ = writeln!(doc, "- Google Scholar: {scholar}");
        let _ = writeln!(doc, "- Google Developers: {GOOGLE_DEV_PROFILE_URL}");
        let _ = writeln!(doc);
        let _ = writeln!(doc, "## Projects");
        let _ = writeln!(doc);
        for p in &self.projects {
            let _ = write!(
                doc,
                "- `{}` (`{}`): {}",
                p.title.replace('`', "'"),
                p.tech_stack.join(", ").replace('`', "'"),
                clean_md_inline(&p.description),
            );
            let links = project_links(&p.title);
            if !links.is_empty() {
                doc.push_str(" - ");
                for (idx, (label, url)) in links.iter().enumerate() {
                    if idx > 0 {
                        doc.push_str(", ");
                    }
                    let _ = write!(doc, "[{label}]({url})");
                }
            }
            doc.push('\n');
        }

        let body_md = TrustedMarkdown(&doc);
        md_sync! { "{body_md}" }.render_md(cx)
    }
}

pub async fn handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let page = HomePage::from_state(&state);
    let (ga_id, _) = state.effective_ga_id(&page.texts);
    let gsc = (!state.config.google_site_verification.is_empty())
        .then(|| state.config.google_site_verification.clone());
    let html = RouteResponse::ssr_async(
        RootDocument::new(
            HOME_PAGE_TITLE,
            page.texts.clone(),
            proa::to_async(page.clone()),
        )
        .with_ga_measurement_id(ga_id)
        .with_google_site_verification(gsc)
        .with_canonical_path(Some("/"))
        .with_preload_lcp_portrait(true),
    );
    Ok(negotiate(
        &headers,
        html,
        page,
        MarkdownAlternate::new("/index.md"),
    )?)
}

pub async fn markdown(State(state): State<AppState>) -> Result<impl IntoResponse, AppError> {
    let page = HomePage::from_state(&state);
    Ok(explicit_markdown(page)?)
}

pub async fn llms_txt(State(state): State<AppState>) -> impl IntoResponse {
    let snap = state.studio.snapshot();
    let projects = state.projects.find_all();
    let body =
        crate::layouts::seo::render_llms_txt(crate::layouts::site_url(), &snap.texts, &projects);
    (
        [(
            axum::http::header::CONTENT_TYPE,
            "text/plain; charset=utf-8",
        )],
        body,
    )
}

pub async fn llms_full_txt(State(state): State<AppState>) -> impl IntoResponse {
    let snap = state.studio.snapshot();
    let projects = state.projects.find_all();
    let body = crate::layouts::seo::render_llms_full_txt(
        crate::layouts::site_url(),
        &snap.profile,
        &snap.texts,
        &projects,
    );
    (
        [(
            axum::http::header::CONTENT_TYPE,
            "text/plain; charset=utf-8",
        )],
        body,
    )
}
