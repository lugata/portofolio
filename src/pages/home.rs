use std::collections::HashMap;

use axum::{extract::State, http::HeaderMap, response::IntoResponse};
use proa::axum::{explicit_markdown, negotiate, MarkdownAlternate, RouteResponse};
use proa::{
    html_sync, md_sync, perf_ok, DataLoader, MdRenderSync, TrustedMarkdown, UnsafeRaw, WebContext,
    WebRenderSync, WriteBuf, WriteError,
};

use crate::app::AppState;
use crate::error::AppError;
use crate::layouts::RootDocument;
use crate::models::{project_links, ProfileConfig, Project, SiteCopy};
use crate::pages::home_sections::render_home_content_with_copy;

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
        let name = self.profile.display_name;
        let role = self.texts.get("hero.role_tag");
        let bio = self.texts.get("hero.bio");
        let email = self.texts.get("contact.email");
        let whatsapp = self.texts.get("contact.whatsapp");
        let paper_title = self.texts.get("cred.paper_title");
        let paper_url = self.texts.get("cred.paper_url");
        let quote_text = self.texts.get("cred.quote_text");
        let quote_source = self.texts.get("cred.quote_source");
        let cert_lines: String = (1..=6)
            .filter_map(|i| {
                let title = self.texts.get(&format!("cred.c{i}_title")).trim();
                if title.is_empty() {
                    return None;
                }
                Some(match self.texts.safe_https_url(&format!("cred.c{i}_url")) {
                    Some(url) => format!("- {title}: {url}"),
                    None => format!("- {title}"),
                })
            })
            .collect::<Vec<_>>()
            .join("\n");
        let certs_md = TrustedMarkdown(&cert_lines);
        let project_lines: String = self
            .projects
            .iter()
            .map(|p| {
                let links = project_links(&p.title);
                let suffix = if links.is_empty() {
                    String::new()
                } else {
                    let md_links: Vec<String> = links
                        .iter()
                        .map(|(label, url)| format!("[{label}]({url})"))
                        .collect();
                    format!(" — {}", md_links.join(", "))
                };
                format!(
                    "- `{}` (`{}`): {}{suffix}",
                    p.title.replace('`', "'"),
                    p.tech_stack.join(", ").replace('`', "'"),
                    p.description.replace(['\r', '\n'], " "),
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let projects_md = TrustedMarkdown(&project_lines);

        md_sync! { r###"
            # {name} — {role}

            {bio}

            ## Research & Credentials

            - Paper: {paper_title} ({paper_url})
            - {quote_source}: "{quote_text}"
            {certs_md}

            ## Contact

            - Email: {email}
            - WhatsApp: {whatsapp}

            ## Projects

            {projects_md}
            "###
        }
        .render_md(cx)
    }
}

pub async fn handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let page = HomePage::from_state(&state);
    let (ga_id, _) = state.effective_ga_id(&page.texts);
    let html = RouteResponse::ssr_async(
        RootDocument::new("Home", page.texts.clone(), proa::to_async(page.clone()))
            .with_ga_measurement_id(ga_id)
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
