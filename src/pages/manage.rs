use std::collections::HashMap;

use axum::{extract::State, http::HeaderMap, response::IntoResponse};
use proa::axum::RouteResponse;
use proa::{
    html_sync, perf_ok, render_to_string, DataLoader, UnsafeRaw, WebContext, WebRenderSync,
    WriteError,
};

use crate::app::AppState;
use crate::layouts::{base_layout_with_copy, RootDocument};
use crate::models::{AnalyticsDashboard, ContactMessage, Project, StudioSnapshot};
use crate::pages::manage_panels::{
    analytics_panel, inbox_panel, login_gate::render_root_login_body, media_panel, physics_panel,
    projects_panel, texts_panel, theme_panel, workspace_tabs,
};

pub const INPUT_CLS: &str = "w-full rounded-xl bg-white dark:bg-[#111114] border border-black/15 dark:border-white/15 px-3 py-2 text-xs text-neutral-950 dark:text-white focus:outline-none focus:border-neutral-950 dark:focus:border-white transition-colors";

#[derive(Debug, Clone)]
pub struct ManagePage {
    pub body_html: String,
}

impl<L: DataLoader> WebRenderSync<L> for ManagePage {
    fn render(self, cx: &mut WebContext<L>) -> Result<(), WriteError> {
        html_sync! {
            <div data-manage-page="">{perf_ok(UnsafeRaw(&self.body_html))}</div>
        }
        .render(cx)
    }
}

pub async fn handler(State(state): State<AppState>, headers: HeaderMap) -> impl IntoResponse {
    let snap = state.studio.snapshot();
    if !state.auth.verify_headers(&headers) {
        let body_html = render_root_login_body();
        return RouteResponse::ssr_async(
            RootDocument::new(
                "Root Login",
                snap.texts,
                proa::to_async(ManagePage { body_html }),
            )
            .with_canonical_path(None)
            .with_manage_runtime(true),
        );
    }
    let projects = state.projects.find_all();
    let images = state.projects.all_images();
    let (ga_id, ga_source) = state.effective_ga_id(&snap.texts);
    let analytics = state.analytics.dashboard(ga_id.as_deref(), ga_source).await;
    let contacts = state.contacts.list();
    let body_html = render_manage_body_full(&snap, &projects, &images, &analytics, &contacts);
    RouteResponse::ssr_async(
        RootDocument::new(
            "Manage Studio",
            snap.texts,
            proa::to_async(ManagePage { body_html }),
        )
        .with_canonical_path(None)
        .with_manage_runtime(true),
    )
}

pub fn render_manage_body_full(
    snapshot: &StudioSnapshot,
    projects: &[Project],
    images: &HashMap<u64, String>,
    analytics: &AnalyticsDashboard,
    contacts: &[ContactMessage],
) -> String {
    let sections = [
        workspace_tabs::render(&snapshot.texts),
        inbox_panel::render(contacts),
        analytics_panel::render(analytics),
        physics_panel::render(snapshot),
        theme_panel::render(&snapshot.texts),
        texts_panel::render(&snapshot.texts),
        projects_panel::render(projects, images),
        media_panel::render(&snapshot.profile),
    ]
    .join("");

    render_to_string(html_sync! {
        <section class="max-w-[1120px] mx-auto px-5 sm:px-8 pt-28 pb-24 space-y-10 font-sans">
            {perf_ok(UnsafeRaw(&sections))}
        </section>
    })
}

pub fn render_manage_body_with_analytics(
    snapshot: &StudioSnapshot,
    projects: &[Project],
    images: &HashMap<u64, String>,
    analytics: &AnalyticsDashboard,
) -> String {
    render_manage_body_full(snapshot, projects, images, analytics, &[])
}

pub fn render_manage_body(
    snapshot: &StudioSnapshot,
    projects: &[Project],
    images: &HashMap<u64, String>,
) -> String {
    render_manage_body_with_analytics(snapshot, projects, images, &AnalyticsDashboard::default())
}

pub fn render_manage_page(
    snapshot: &StudioSnapshot,
    projects: &[Project],
    images: &HashMap<u64, String>,
) -> String {
    let body = render_manage_body(snapshot, projects, images);
    base_layout_with_copy("Manage Studio", &body, &snapshot.texts)
}
