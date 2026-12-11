// proa:document-root
use std::future::Future;
use std::sync::LazyLock;

use proa::{
    html, html_sync, perf_ok, raw_text_ok, render_to_string, DataLoader, RenderOutcome, StaticRaw,
    UnsafeRaw, WebContext, WebRender, WebRenderSync, WriteError,
};

use crate::components::footer::render_footer_with_copy;
use crate::components::motion::{motion_public_script, motion_styles};
use crate::components::navbar::render_navbar_with_copy;
use crate::models::copy::{
    sanitize_ga_measurement_id, sanitize_google_site_verification, sanitize_hex_color,
};
use crate::models::{Project, SiteCopy};
use crate::pages::manage_panels::floating_drawer::render_floating_studio_drawer_with_copy;

const DEFAULT_META_DESC: &str = "Dauw Bastha Fiastat Lugata (Dauw Bastha FL / Lugata), Rust, Laravel, Flutter in Pasuruan, Indonesia. ITB Yadika, Google Play Academy, doc-template-engine.";
const DEFAULT_SITE_URL: &str = "https://lugata.github.io";

const GOOGLE_FONTS_TAGS: &str = r#"<link rel="preload" as="style" href="https://fonts.googleapis.com/css2?family=Geist:wght@300;400;500;600;700;800;900&family=Geist+Mono:wght@400;500;600;700&display=swap" onload="this.onload=null;this.rel='stylesheet'" /><noscript><link href="https://fonts.googleapis.com/css2?family=Geist:wght@300;400;500;600;700;800;900&family=Geist+Mono:wght@400;500;600;700&display=swap" rel="stylesheet" /></noscript>"#;
const LCP_PORTRAIT_PRELOAD_TAG: &str = r#"<link rel="preload" as="image" type="image/avif" imagesrcset="/assets/images/portrait-480.avif 480w, /assets/images/portrait-960.avif 960w" imagesizes="(max-width: 639px) 196px, (max-width: 767px) 214px, 244px" fetchpriority="high" />"#;
const MANAGE_RUNTIME_TAG: &str = r#"<script defer src="/assets/studio-admin.js"></script>"#;

const THEME_BOOT_TAG: &str = "<script>document.documentElement.classList.add('js');try{if(localStorage.theme==='light'){document.documentElement.classList.remove('dark');}else{document.documentElement.classList.add('dark');}}catch(_){document.documentElement.classList.add('dark');}</script>";

static MOTION_STYLE_TAG: LazyLock<String> =
    LazyLock::new(|| format!("<style>{}</style>", motion_styles()));

static MOTION_PUBLIC_SCRIPT_TAG: LazyLock<String> = LazyLock::new(|| {
    format!(
        r#"<script id="lugata-motion-runtime">{}</script>"#,
        motion_public_script()
    )
});

static SITE_URL: LazyLock<String> = LazyLock::new(|| {
    std::env::var("SITE_URL")
        .ok()
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| s.starts_with("https://") || s.starts_with("http://"))
        .unwrap_or_else(|| DEFAULT_SITE_URL.to_string())
});

static ENV_GOOGLE_SITE_VERIFICATION: LazyLock<Option<String>> = LazyLock::new(|| {
    std::env::var("GOOGLE_SITE_VERIFICATION")
        .ok()
        .and_then(|v| sanitize_google_site_verification(&v))
});

pub fn site_url() -> &'static str {
    SITE_URL.as_str()
}

static CANONICAL_HOME_TAG: LazyLock<String> = LazyLock::new(|| {
    // proa-perf-ok: cached once at startup
    format!(r#"<link rel="canonical" href="{}/" />"#, SITE_URL.as_str())
});

static CANONICAL_PROJECTS_TAG: LazyLock<String> = LazyLock::new(|| {
    // proa-perf-ok: cached once at startup
    format!(
        r#"<link rel="canonical" href="{}/projects/" />"#,
        SITE_URL.as_str()
    )
});

const ROBOTS_NOINDEX_TAG: &str = r#"<meta name="robots" content="noindex, nofollow" />"#;

fn canonical_or_robots_tag(canonical_path: Option<&'static str>) -> &'static str {
    match canonical_path {
        Some("/") => CANONICAL_HOME_TAG.as_str(),
        Some("/projects") => CANONICAL_PROJECTS_TAG.as_str(),
        _ => ROBOTS_NOINDEX_TAG,
    }
}

const BODY_CLS: &str = "bg-[#f7f7f5] text-[#0a0a0c] dark:bg-[#08080a] dark:text-[#f5f5f7] font-sans m-0 p-0 min-h-screen flex flex-col justify-between overflow-x-clip antialiased selection:bg-neutral-950 selection:text-white dark:selection:bg-white dark:selection:text-neutral-950 transition-colors duration-300";

fn resolve_theme_hex(
    copy: &SiteCopy,
    key: &str,
    fallback: &'static str,
) -> std::borrow::Cow<'static, str> {
    sanitize_hex_color(copy.get(key))
        .map(std::borrow::Cow::Owned)
        .unwrap_or(std::borrow::Cow::Borrowed(fallback))
}

fn contrast_on_hex(hex: &str) -> &'static str {
    let bytes = hex.as_bytes();
    if bytes.len() == 7 && bytes[0] == b'#' {
        let r = u8::from_str_radix(&hex[1..3], 16).unwrap_or(0) as u32;
        let g = u8::from_str_radix(&hex[3..5], 16).unwrap_or(0) as u32;
        let b = u8::from_str_radix(&hex[5..7], 16).unwrap_or(0) as u32;
        if (r * 299 + g * 587 + b * 114) / 1000 > 152 {
            return "#0a0a0c";
        }
    }
    "#ffffff"
}

fn render_theme_style_tag(copy: &SiteCopy) -> String {
    let l_bg = resolve_theme_hex(copy, "theme.light_bg", "#f7f7f5");
    let l_sf = resolve_theme_hex(copy, "theme.light_surface", "#ffffff");
    let l_tx = resolve_theme_hex(copy, "theme.light_text", "#0a0a0c");
    let l_ac = resolve_theme_hex(copy, "theme.light_accent", "#0a0a0c");
    let l_on_ac = contrast_on_hex(&l_ac);
    let d_bg = resolve_theme_hex(copy, "theme.dark_bg", "#08080a");
    let d_sf = resolve_theme_hex(copy, "theme.dark_surface", "#111114");
    let d_tx = resolve_theme_hex(copy, "theme.dark_text", "#f5f5f7");
    let d_ac = resolve_theme_hex(copy, "theme.dark_accent", "#ffffff");
    let d_on_ac = contrast_on_hex(&d_ac);

    // proa-perf-ok: pre-validated hex color CSS custom properties (<style id="softcode-theme-vars">)
    format!(
        r###"<style id="softcode-theme-vars">:root{{--theme-light-bg:{l_bg};--theme-light-surface:{l_sf};--theme-light-text:{l_tx};--theme-light-accent:{l_ac};--theme-light-on-accent:{l_on_ac};--theme-dark-bg:{d_bg};--theme-dark-surface:{d_sf};--theme-dark-text:{d_tx};--theme-dark-accent:{d_ac};--theme-dark-on-accent:{d_on_ac};}}html:not(.dark) body,html:not(.dark) main,html:not(.dark) .bg-\[\#f7f7f5\]{{background-color:var(--theme-light-bg)!important;color:var(--theme-light-text)!important;}}html.dark body,html.dark main,html.dark .dark\:bg-\[\#08080a\]{{background-color:var(--theme-dark-bg)!important;color:var(--theme-dark-text)!important;}}html:not(.dark) .bg-white:not(.footer-crowd-stage),html:not(.dark) .bg-\[\#fbfbfa\],html:not(.dark) .bg-\[\#f4f4f1\]{{background-color:var(--theme-light-surface)!important;}}html.dark .dark\:bg-\[\#111114\],html.dark .dark\:bg-\[\#141418\]{{background-color:var(--theme-dark-surface)!important;}}html:not(.dark) .bg-\[\#e3e3df\]{{background-color:color-mix(in srgb,var(--theme-light-bg) 88%,var(--theme-light-text) 12%)!important;}}html:not(.dark) [data-site-footer],html:not(.dark) .bg-\[\#eeeeea\]{{background-color:color-mix(in srgb,var(--theme-light-bg) 94%,var(--theme-light-text) 6%)!important;color:var(--theme-light-text)!important;}}html:not(.dark) .footer-game-stage{{background-color:color-mix(in srgb,var(--theme-light-bg) 90%,var(--theme-light-text) 10%)!important;}}html.dark .dark\:bg-\[\#0c0c0f\]{{background-color:color-mix(in srgb,var(--theme-dark-bg) 52%,var(--theme-dark-surface) 48%)!important;}}html.dark .dark\:bg-\[\#19191d\]{{background-color:color-mix(in srgb,var(--theme-dark-surface) 84%,var(--theme-dark-text) 16%)!important;}}html.dark [data-site-footer]{{background-color:var(--theme-dark-bg)!important;color:var(--theme-dark-text)!important;}}html.dark .footer-game-stage,html.dark .dark\:bg-\[\#0b0b0f\]{{background-color:color-mix(in srgb,var(--theme-dark-bg) 65%,var(--theme-dark-surface) 35%)!important;}}html:not(.dark) .bg-white\/85,html:not(.dark) .bg-white\/88,html:not(.dark) .bg-white\/95{{background-color:color-mix(in srgb,var(--theme-light-surface) 90%,transparent)!important;}}html.dark .dark\:bg-\[\#101013\]\/88,html.dark .dark\:bg-\[\#111114\]\/95{{background-color:color-mix(in srgb,var(--theme-dark-surface) 92%,transparent)!important;}}html:not(.dark) .text-neutral-950,html:not(.dark) .text-neutral-900,html:not(.dark) .text-neutral-800,html:not(.dark) .text-\[\#0a0a0c\]{{color:var(--theme-light-text)!important;}}html:not(.dark) .text-neutral-700,html:not(.dark) .text-neutral-600{{color:color-mix(in srgb,var(--theme-light-text) 74%,var(--theme-light-bg))!important;}}html:not(.dark) .text-neutral-500,html:not(.dark) .text-neutral-400{{color:color-mix(in srgb,var(--theme-light-text) 62%,var(--theme-light-bg))!important;}}html.dark .dark\:text-white,html.dark .dark\:text-neutral-100,html.dark .dark\:text-neutral-200,html.dark .dark\:text-\[\#f5f5f7\]{{color:var(--theme-dark-text)!important;}}html.dark .dark\:text-neutral-300,html.dark .dark\:text-neutral-400{{color:color-mix(in srgb,var(--theme-dark-text) 72%,var(--theme-dark-bg))!important;}}html.dark .dark\:text-neutral-500{{color:color-mix(in srgb,var(--theme-dark-text) 60%,var(--theme-dark-bg))!important;}}html:not(.dark) .border-black\/10,html:not(.dark) .border-black\/12,html:not(.dark) .border-black\/15,html:not(.dark) .border-black\/20{{border-color:color-mix(in srgb,var(--theme-light-text) 14%,transparent)!important;}}html.dark .dark\:border-white\/10,html.dark .dark\:border-white\/12,html.dark .dark\:border-white\/14,html.dark .dark\:border-white\/15,html.dark .dark\:border-white\/20{{border-color:color-mix(in srgb,var(--theme-dark-text) 15%,transparent)!important;}}html:not(.dark) #scroll-progress-bar,html:not(.dark) .bg-neutral-950{{background-color:var(--theme-light-accent)!important;color:var(--theme-light-on-accent)!important;}}html:not(.dark) .bg-neutral-950 .text-white,html:not(.dark) .bg-neutral-950.text-white{{color:var(--theme-light-on-accent)!important;}}html.dark #scroll-progress-bar,html.dark .dark\:bg-white{{background-color:var(--theme-dark-accent)!important;color:var(--theme-dark-on-accent)!important;}}html.dark .dark\:bg-white .dark\:text-neutral-950,html.dark .dark\:bg-white.dark\:text-neutral-950{{color:var(--theme-dark-on-accent)!important;}}html:not(.dark) ::selection{{background:var(--theme-light-accent);color:var(--theme-light-on-accent);}}html.dark ::selection{{background:var(--theme-dark-accent);color:var(--theme-dark-on-accent);}}</style>"###
    )
}

fn render_ga4_head_tags(ga_id: Option<&str>) -> String {
    let Some(clean_id) = ga_id.and_then(sanitize_ga_measurement_id) else {
        // proa-perf-ok: GA4 disabled when unconfigured
        return String::new();
    };
    // proa-perf-ok: pre-validated Google Analytics 4 gtag snippet (G-[A-Z0-9]{6,20})
    format!(
        r#"<script async src="https://www.googletagmanager.com/gtag/js?id={clean_id}"></script><script>window.dataLayer=window.dataLayer||[];function gtag(){{dataLayer.push(arguments);}}gtag('js',new Date());gtag('config','{clean_id}',{{anonymize_ip:true}});</script>"#
    )
}

/// Official `hello-proa` pattern RootDocument implementing `WebRender<L>` with `html!`
/// and Managed PublicAssets resolution (`cx.url(...)`) + complete portfolio shell.
pub struct RootDocument<C> {
    pub title: &'static str,
    pub copy: SiteCopy,
    pub content: C,
    pub projects: Vec<Project>,
    pub ga_measurement_id: Option<String>,
    pub google_site_verification: Option<String>,
    pub description: &'static str,
    pub canonical_path: Option<&'static str>,
    pub preload_lcp_portrait: bool,
    pub include_manage_runtime: bool,
}

impl<C> RootDocument<C> {
    pub fn new(title: &'static str, copy: SiteCopy, content: C) -> Self {
        Self {
            title,
            copy,
            content,
            projects: Vec::new(),
            ga_measurement_id: None,
            google_site_verification: None,
            description: DEFAULT_META_DESC,
            canonical_path: Some("/"),
            preload_lcp_portrait: false,
            include_manage_runtime: false,
        }
    }

    pub fn with_projects(mut self, projects: Vec<Project>) -> Self {
        self.projects = projects;
        self
    }

    pub fn with_ga_measurement_id(mut self, ga_id: Option<String>) -> Self {
        self.ga_measurement_id = ga_id;
        self
    }

    pub fn with_google_site_verification(mut self, token: Option<String>) -> Self {
        self.google_site_verification = token;
        self
    }

    pub fn with_description(mut self, description: &'static str) -> Self {
        self.description = description;
        self
    }

    pub fn with_canonical_path(mut self, canonical_path: Option<&'static str>) -> Self {
        self.canonical_path = canonical_path;
        self
    }

    pub fn with_preload_lcp_portrait(mut self, preload: bool) -> Self {
        self.preload_lcp_portrait = preload;
        self
    }

    pub fn with_manage_runtime(mut self, include: bool) -> Self {
        self.include_manage_runtime = include;
        self
    }
}

impl<L, C> WebRender<L> for RootDocument<C>
where
    L: DataLoader,
    C: WebRender<L> + Send + 'static,
{
    fn render(
        self,
        cx: &mut WebContext<L>,
    ) -> RenderOutcome<impl Future<Output = Result<(), WriteError>>> {
        RenderOutcome::pending(async move {
            let RootDocument {
                title,
                copy,
                content,
                projects,
                ga_measurement_id,
                google_site_verification,
                description,
                canonical_path,
                preload_lcp_portrait,
                include_manage_runtime,
            } = self;
            let navbar_html = render_navbar_with_copy(&copy);
            let studio_drawer_html = render_floating_studio_drawer_with_copy(&copy);
            let footer_html = render_footer_with_copy(&copy);
            let theme_style_tag = render_theme_style_tag(&copy);
            let ga_head_tags = render_ga4_head_tags(ga_measurement_id.as_deref());
            let canonical_tag = canonical_or_robots_tag(canonical_path);
            let app_title = copy.get("brand.app_title");
            let has_title_sep = title.contains('|');
            let gsc_token = google_site_verification
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .or(ENV_GOOGLE_SITE_VERIFICATION.as_deref());
            let seo_head_tags =
                crate::layouts::seo::render_seo_head_tags(crate::layouts::seo::SeoHeadInput {
                    site_url: SITE_URL.as_str(),
                    canonical_path,
                    page_title: title,
                    app_title,
                    description,
                    copy: &copy,
                    projects: &projects,
                    google_site_verification: gsc_token,
                });
            let lcp_preload_tag = if preload_lcp_portrait {
                LCP_PORTRAIT_PRELOAD_TAG
            } else {
                ""
            };
            let manage_script_tag = if include_manage_runtime {
                MANAGE_RUNTIME_TAG
            } else {
                ""
            };

            let (
                favicon,
                favicon_48,
                favicon_192,
                apple_touch_icon,
                manifest,
                stylesheet,
                llm_worker,
                llm_js,
                llm_wasm,
            ) = if cx.request().has_public_assets() {
                (
                    "public/favicon.svg",
                    "public/favicon-48.png",
                    "public/favicon-192.png",
                    "public/apple-touch-icon.png",
                    "public/manifest.webmanifest",
                    "public/styles.css",
                    "public/ask-llm-worker.js",
                    "public/wasm/lugata_llm.js",
                    "public/wasm/lugata_llm_bg.wasm",
                )
            } else {
                (
                    "/static/favicon.svg",
                    "/static/favicon-48.png",
                    "/static/favicon-192.png",
                    "/static/apple-touch-icon.png",
                    "/static/manifest.webmanifest",
                    "/static/styles.css",
                    "/static/ask-llm-worker.js",
                    "/static/wasm/lugata_llm.js",
                    "/static/wasm/lugata_llm_bg.wasm",
                )
            };
            let favicon = cx.url(favicon);
            let favicon_48 = cx.url(favicon_48);
            let favicon_192 = cx.url(favicon_192);
            let apple_touch_icon = cx.url(apple_touch_icon);
            let manifest = cx.url(manifest);
            let stylesheet = cx.url(stylesheet);
            let llm_worker = cx.url(llm_worker);
            let llm_js = cx.url(llm_js);
            let llm_wasm = cx.url(llm_wasm);

            html! {
                <!DOCTYPE html>
                <html lang="en" class="dark scroll-smooth">
                    <head>
                        <meta charset="UTF-8" />
                        <meta
                            name="viewport"
                            content="width=device-width, initial-scale=1.0, viewport-fit=cover"
                        />
                        <meta name="color-scheme" content="dark light" />
                        <meta
                            name="theme-color"
                            content="#08080a"
                            media="(prefers-color-scheme: dark)"
                        />
                        <meta
                            name="theme-color"
                            content="#f7f7f5"
                            media="(prefers-color-scheme: light)"
                        />
                        <meta name="description" content={description} />
                        {StaticRaw(canonical_tag)}
                        {perf_ok(UnsafeRaw(&seo_head_tags))}
                        <title>
                            {raw_text_ok(title)}
                            {if !has_title_sep { " | " } else { "" }}
                            {if !has_title_sep { raw_text_ok(app_title) } else { raw_text_ok("") }}
                        </title>
                        <link rel="icon" type="image/svg+xml" href={favicon} />
                        <link rel="icon" type="image/png" sizes="48x48" href={favicon_48} />
                        <link rel="icon" type="image/png" sizes="192x192" href={favicon_192} />
                        <link rel="apple-touch-icon" sizes="180x180" href={apple_touch_icon} />
                        <link rel="manifest" href={manifest} />
                        {StaticRaw(lcp_preload_tag)}
                        <link rel="stylesheet" href={stylesheet} />
                        <link rel="preconnect" href="https://fonts.googleapis.com" />
                        <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="" />
                        {StaticRaw(GOOGLE_FONTS_TAGS)}
                        {perf_ok(UnsafeRaw(&ga_head_tags))}
                        {StaticRaw(THEME_BOOT_TAG)}
                        {perf_ok(UnsafeRaw(&theme_style_tag))}
                        {perf_ok(UnsafeRaw(MOTION_STYLE_TAG.as_str()))}
                    </head>
                    <body
                        class={BODY_CLS}
                        data-llm-worker={llm_worker}
                        data-llm-js={llm_js}
                        data-llm-wasm={llm_wasm}
                    >
                        <div class="fixed top-0 left-0 right-0 h-[2px] z-[60] pointer-events-none bg-transparent">
                            <div
                                id="scroll-progress-bar"
                                class="h-full w-full bg-neutral-950 dark:bg-white"
                            ></div>
                        </div>
                        {perf_ok(UnsafeRaw(&navbar_html))}
                        <main class="relative z-10 w-full flex-1 bg-[#f7f7f5] dark:bg-[#08080a]">
                            {content}
                        </main>
                        {perf_ok(UnsafeRaw(&studio_drawer_html))}
                        {perf_ok(UnsafeRaw(&footer_html))}
                        {perf_ok(UnsafeRaw(MOTION_PUBLIC_SCRIPT_TAG.as_str()))}
                        {StaticRaw(manage_script_tag)}
                    </body>
                </html>
            }
            .render(cx)
            .resolve()
            .await
        })
    }
}

/// Zero-copy borrowed HTML document helper used directly by unit tests and sync HTML views.
pub struct PortfolioDocument<'a> {
    title: &'a str,
    app_title: &'a str,
    theme_style_tag: &'a str,
    navbar_html: &'a str,
    content: &'a str,
    studio_drawer_html: &'a str,
    footer_html: &'a str,
}

impl<L: DataLoader> WebRenderSync<L> for PortfolioDocument<'_> {
    fn render(self, cx: &mut WebContext<L>) -> Result<(), WriteError> {
        let canonical_tag = CANONICAL_HOME_TAG.as_str();
        WebRenderSync::render(
            html_sync! {
                <!DOCTYPE html>
                <html lang="en" class="dark scroll-smooth">
                    <head>
                        <meta charset="UTF-8" />
                        <meta
                            name="viewport"
                            content="width=device-width, initial-scale=1.0, viewport-fit=cover"
                        />
                        <meta name="color-scheme" content="dark light" />
                        <meta
                            name="theme-color"
                            content="#08080a"
                            media="(prefers-color-scheme: dark)"
                        />
                        <meta
                            name="theme-color"
                            content="#f7f7f5"
                            media="(prefers-color-scheme: light)"
                        />
                        <meta name="description" content={DEFAULT_META_DESC} />
                        {StaticRaw(canonical_tag)}
                        <title>{raw_text_ok(self.title)}" | "{raw_text_ok(self.app_title)}</title>
                        <link rel="icon" type="image/svg+xml" href="/static/favicon.svg" />
                        <link
                            rel="icon"
                            type="image/png"
                            sizes="48x48"
                            href="/static/favicon-48.png"
                        />
                        <link
                            rel="icon"
                            type="image/png"
                            sizes="192x192"
                            href="/static/favicon-192.png"
                        />
                        <link
                            rel="apple-touch-icon"
                            sizes="180x180"
                            href="/static/apple-touch-icon.png"
                        />
                        <link rel="manifest" href="/static/manifest.webmanifest" />
                        {StaticRaw(LCP_PORTRAIT_PRELOAD_TAG)}
                        <link rel="stylesheet" href="/static/styles.css" />
                        <link rel="preconnect" href="https://fonts.googleapis.com" />
                        <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin="" />
                        {StaticRaw(GOOGLE_FONTS_TAGS)}
                        {StaticRaw(THEME_BOOT_TAG)}
                        {perf_ok(UnsafeRaw(self.theme_style_tag))}
                        {perf_ok(UnsafeRaw(MOTION_STYLE_TAG.as_str()))}
                    </head>
                    <body
                        class={BODY_CLS}
                        data-llm-worker="/static/ask-llm-worker.js"
                        data-llm-js="/static/wasm/lugata_llm.js"
                        data-llm-wasm="/static/wasm/lugata_llm_bg.wasm"
                    >
                        <div class="fixed top-0 left-0 right-0 h-[2px] z-[60] pointer-events-none bg-transparent">
                            <div
                                id="scroll-progress-bar"
                                class="h-full w-full bg-neutral-950 dark:bg-white"
                            ></div>
                        </div>
                        {perf_ok(UnsafeRaw(self.navbar_html))}
                        <main class="relative z-10 w-full flex-1 bg-[#f7f7f5] dark:bg-[#08080a]">
                            {perf_ok(UnsafeRaw(self.content))}
                        </main>
                        {perf_ok(UnsafeRaw(self.studio_drawer_html))}
                        {perf_ok(UnsafeRaw(self.footer_html))}
                        {perf_ok(UnsafeRaw(MOTION_PUBLIC_SCRIPT_TAG.as_str()))}
                    </body>
                </html>
            },
            cx,
        )
    }
}

pub fn base_layout(title: &str, content: &str) -> String {
    base_layout_with_copy(title, content, &SiteCopy::default())
}

pub fn base_layout_with_copy(title: &str, content: &str, copy: &SiteCopy) -> String {
    let navbar_html = render_navbar_with_copy(copy);
    let studio_drawer_html = render_floating_studio_drawer_with_copy(copy);
    let footer_html = render_footer_with_copy(copy);
    let theme_style_tag = render_theme_style_tag(copy);
    render_to_string(PortfolioDocument {
        title,
        app_title: copy.get("brand.app_title"),
        theme_style_tag: &theme_style_tag,
        navbar_html: &navbar_html,
        content,
        studio_drawer_html: &studio_drawer_html,
        footer_html: &footer_html,
    })
}
