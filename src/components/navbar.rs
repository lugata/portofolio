// src/common/components/navbar.rs
// Komponen Floating Minimal Pill Navbar â€” Hanya Logo ("lugata."), Toggle Dark/Light Mode, dan Tombol Titik 3
// Template statis di-cache sekali dengan LazyLock (tanpa re-render & tanpa <script> terpisah di komponen).

use std::sync::LazyLock;

use crate::layouts::seo::{
    DEFAULT_GITHUB_URL, DEFAULT_LINKEDIN_URL, DEFAULT_SCHOLAR_URL, GOOGLE_DEV_PROFILE_URL,
};
use crate::models::{escape_html, SiteCopy};

static NAVBAR_HTML: LazyLock<String> =
    LazyLock::new(|| render_navbar_with_copy(&SiteCopy::default()));

/// Renders the floating minimal navbar and Cuberto side drawer using customizable copy.
pub fn render_navbar_with_copy(copy: &SiteCopy) -> String {
    let nav_items = [
        ("/", "nav.home", copy.esc("nav.home"), "home"),
        ("/#about", "nav.about", copy.esc("nav.about"), "about"),
        ("/#motion", "nav.motion", copy.esc("nav.motion"), "motion"),
        (
            "/#projects",
            "nav.projects",
            copy.esc("nav.projects"),
            "projects",
        ),
        ("/#skills", "nav.skills", copy.esc("nav.skills"), "skills"),
        (
            "/#experience",
            "nav.experience",
            copy.esc("nav.experience"),
            "experience",
        ),
        (
            "/#credentials",
            "nav.credentials",
            copy.esc("nav.credentials"),
            "credentials",
        ),
        (
            "/#contact",
            "nav.contact",
            copy.esc("nav.contact"),
            "contact",
        ),
        (
            "/projects",
            "nav.catalog",
            copy.esc("nav.catalog"),
            "catalog",
        ),
    ];

    let links: String = nav_items
        .into_iter()
        .enumerate()
        .map(|(i, (href, copy_key, label, sec))| {
            let aria_attr = match href {
                "/#projects" => r#" aria-label="Scroll to featured projects""#,
                "/projects" => r#" aria-label="Open all projects archive""#,
                _ => "",
            };
            // proa-perf-ok: pre-escaped static navbar link template
            format!(
                r###"<a href="{href}"{aria_attr} data-nav-section="{sec}" style="--stagger:{i}" class="cuberto-link drawer-stagger py-0.5 text-[24px] sm:text-[28px] leading-[1.14] tracking-[-0.03em] font-medium text-neutral-900 dark:text-neutral-100 hover:text-neutral-950 dark:hover:text-white transition-colors"><span class="cuberto-active-dot" aria-hidden="true"></span><span class="cuberto-link-mask"><span class="cuberto-link-track" data-copy-dual="{copy_key}"><span>{label}</span><span aria-hidden="true">{label}</span></span></span></a>"###
            )
        })
        .collect();

    // proa-perf-ok: pre-escaped static navbar & drawer template
    format!(
        r###"
<!-- Minimal Floating Pill Header: Logo + Dark/Light Mode + Garis 3 Drawer Trigger -->
<header id="site-navbar" class="fixed top-4 left-1/2 -translate-x-1/2 z-50 max-w-[calc(100vw-1rem)] pointer-events-auto select-none">
    <style>
        .nav-pill {{
            transition: background-color 260ms ease, border-color 260ms ease, box-shadow 260ms ease, transform 260ms cubic-bezier(0.22, 1, 0.36, 1);
        }}
        #site-navbar.is-scrolled .nav-pill {{
            box-shadow: 0 14px 36px -10px rgba(0, 0, 0, 0.22);
        }}
        html.dark #site-navbar.is-scrolled .nav-pill {{
            box-shadow: 0 18px 46px -8px rgba(0, 0, 0, 0.88);
        }}

        /* Cuberto Backdrop & Full-Height Right Side Drawer */
        .nav-drawer-backdrop {{
            opacity: 0;
            pointer-events: none;
            transition: opacity 360ms cubic-bezier(0.22, 1, 0.36, 1);
        }}
        .nav-drawer-backdrop.is-open {{
            opacity: 1;
            pointer-events: auto;
        }}
        .nav-drawer-panel {{
            transform: translate3d(100%, 0, 0);
            visibility: hidden;
            pointer-events: none;
            transition: transform 480ms cubic-bezier(0.22, 1, 0.36, 1),
                        visibility 0s linear 480ms;
        }}
        .nav-drawer-panel.is-open {{
            transform: translate3d(0, 0, 0);
            visibility: visible;
            pointer-events: auto;
            transition: transform 480ms cubic-bezier(0.22, 1, 0.36, 1),
                        visibility 0s linear 0s;
        }}
        html.nav-drawer-open,
        html.nav-drawer-open body {{
            overflow: hidden;
        }}

        /* Staggered item entrance inside drawer */
        .nav-drawer-panel .drawer-stagger {{
            opacity: 0;
            transform: translate3d(20px, 0, 0);
            transition: opacity 300ms ease,
                        transform 420ms cubic-bezier(0.22, 1, 0.36, 1);
            transition-delay: 0ms;
        }}
        .nav-drawer-panel.is-open .drawer-stagger {{
            opacity: 1;
            transform: translate3d(0, 0, 0);
            transition-delay: calc(80ms + var(--stagger, 0) * 36ms);
        }}

        /* Cuberto dual-line vertical slot-roll link hover */
        .cuberto-link {{
            display: inline-flex;
            align-items: center;
            gap: 0.65rem;
            text-decoration: none;
        }}
        .cuberto-link-mask {{
            position: relative;
            display: inline-block;
            overflow: hidden;
            line-height: 1.18;
        }}
        .cuberto-link-track {{
            display: flex;
            flex-direction: column;
            transition: transform 400ms cubic-bezier(0.22, 1, 0.36, 1);
        }}
        .cuberto-link-track > span:last-child {{
            position: absolute;
            top: 100%;
            left: 0;
            white-space: nowrap;
        }}
        .cuberto-link:hover .cuberto-link-track,
        .cuberto-link:focus-visible .cuberto-link-track {{
            transform: translate3d(0, -100%, 0);
        }}
        .cuberto-active-dot {{
            width: 0.4rem;
            height: 0.4rem;
            border-radius: 9999px;
            background: currentColor;
            opacity: 0;
            transform: scale(0.4);
            transition: opacity 220ms ease, transform 240ms cubic-bezier(0.22, 1, 0.36, 1);
            flex-shrink: 0;
        }}
        .cuberto-link.is-active .cuberto-active-dot,
        .cuberto-link:hover .cuberto-active-dot {{
            opacity: 1;
            transform: scale(1);
        }}
    </style>

    <!-- Main Pill: Logo, Dark/Light Toggle, dan Garis 3 Drawer Trigger -->
    <nav aria-label="Primary navigation" class="nav-pill min-w-0 w-[min(calc(100vw-1.5rem),304px)] sm:w-auto sm:min-w-[304px] h-10 pl-3.5 sm:pl-4 pr-1.5 rounded-full backdrop-blur-2xl bg-white/88 text-neutral-950 border border-black/[0.11] shadow-[0_8px_28px_-8px_rgba(0,0,0,0.12)] dark:bg-[#101013]/88 dark:text-white dark:border-white/[0.13] dark:shadow-[0_12px_36px_-8px_rgba(0,0,0,0.75)] flex items-center justify-between gap-3 sm:gap-8">
            <!-- 1. Logo: lugata. -->
            <a href="/" class="font-sans font-bold text-[14px] tracking-[-0.03em] text-neutral-950 dark:text-white hover:opacity-70 transition-opacity no-underline">
                <span data-copy="brand.app_title">{app_title}</span><span aria-hidden="true" class="opacity-75">.</span>
            </a>

            <!-- 2. Dark/Light Mode Toggle & 3. Titik 3 Menu Button -->
            <div class="flex items-center gap-1.5">
                <!-- Dark / Light Mode Toggle -->
                <button
                    type="button"
                    id="theme-toggle-btn"
                    onclick="toggleTheme()"
                    aria-label="Toggle dark and light mode"
                    aria-pressed="true"
                    title="Dark / Light Mode"
                    class="w-7 h-7 rounded-full flex items-center justify-center border border-black/10 dark:border-white/15 bg-black/[0.04] dark:bg-white/[0.06] text-neutral-800 dark:text-neutral-200 hover:bg-black/10 dark:hover:bg-white/15 active:scale-95 transition-all"
                >
                    <svg class="theme-icon-sun hidden w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <circle cx="12" cy="12" r="4.5"></circle>
                        <path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"></path>
                    </svg>
                    <svg class="theme-icon-moon w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"></path>
                    </svg>
                </button>

                <!-- Tombol Garis 3 (Cuberto Hamburger Pill) -->
                <button
                    type="button"
                    id="nav-dots-btn"
                    onclick="toggleNavMenu()"
                    aria-expanded="false"
                    aria-controls="nav-dots-menu"
                    aria-label="Open navigation menu"
                    title="Menu"
                    class="h-7 px-2.5 rounded-full flex items-center justify-center bg-neutral-950 text-white dark:bg-white dark:text-neutral-950 hover:opacity-85 active:scale-95 transition-all"
                >
                    <svg class="nav-dots-icon w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
                        <line x1="4" y1="7" x2="20" y2="7"></line>
                        <line x1="4" y1="12" x2="20" y2="12"></line>
                        <line x1="4" y1="17" x2="20" y2="17"></line>
                    </svg>
                    <svg class="nav-close-icon hidden w-3.5 h-3.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" aria-hidden="true">
                        <path d="M18 6 6 18M6 6l12 12"></path>
                    </svg>
                </button>
            </div>
        </nav>
</header>

<!-- Backdrop Overlay (Sibling di luar <header> agar position:fixed terikat viewport, bukan transform pill) -->
<div
    id="nav-drawer-backdrop"
    onclick="closeNavMenu()"
    aria-hidden="true"
    class="nav-drawer-backdrop fixed inset-0 z-[55] bg-black/40 dark:bg-black/65 backdrop-blur-sm"
></div>

<!-- Cuberto-Style Full-Height Right Side Drawer -->
<div
    id="nav-dots-menu"
    role="dialog"
    aria-modal="true"
    aria-hidden="true"
    aria-label="Site navigation"
    class="nav-drawer-panel fixed top-0 right-0 bottom-0 z-[60] h-[100dvh] w-full sm:w-[520px] md:w-[620px] lg:w-[660px] flex flex-col justify-between px-5 sm:px-12 md:px-14 py-5 sm:py-10 overflow-y-auto bg-white text-neutral-950 border-l border-black/10 shadow-[-24px_0_80px_rgba(0,0,0,0.22)] dark:bg-[#0c0c0f] dark:text-white dark:border-white/10 dark:shadow-[-28px_0_90px_rgba(0,0,0,0.85)] sm:rounded-l-[24px] select-none"
>
    <!-- Top Header Strip: Label + Close Button -->
    <div class="flex items-center justify-between pb-6 border-b border-black/10 dark:border-white/10">
        <span data-copy="nav.drawer_title" class="text-[11px] font-mono uppercase tracking-[0.18em] text-neutral-500 dark:text-neutral-400">{drawer_title}</span>
        <button
            type="button"
            id="nav-drawer-close"
            onclick="closeNavMenu()"
            aria-label="Close navigation menu"
            class="w-10 h-10 rounded-full flex items-center justify-center border border-black/15 dark:border-white/15 text-neutral-900 dark:text-white hover:bg-neutral-950 hover:text-white dark:hover:bg-white dark:hover:text-neutral-950 active:scale-95 transition-all"
        >
            <svg class="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true">
                <path d="M18 6 6 18M6 6l12 12"></path>
            </svg>
        </button>
    </div>

    <!-- Main 2-Column Body: Social (Left) & Menu (Right) -->
    <div class="my-auto py-8 grid grid-cols-1 sm:grid-cols-12 gap-8 sm:gap-10 items-start">
        <div class="sm:col-span-4 space-y-4 order-2 sm:order-1">
            <p data-copy="nav.social_heading" class="text-[11px] font-mono uppercase tracking-[0.16em] text-neutral-400 dark:text-neutral-500">{social_heading}</p>
            <div class="flex sm:flex-col flex-wrap gap-x-5 gap-y-2.5 text-[15px] font-medium">
                <a href="{github_url}" target="_blank" rel="noopener noreferrer" aria-label="GitHub profile" style="--stagger:0" class="cuberto-link drawer-stagger text-neutral-700 dark:text-neutral-300 hover:text-neutral-950 dark:hover:text-white transition-colors">
                    <span class="cuberto-link-mask"><span class="cuberto-link-track" data-copy-dual="nav.github"><span>{nav_github}</span><span aria-hidden="true">{nav_github}</span></span></span>
                </a>
                <a href="{linkedin_url}" target="_blank" rel="noopener noreferrer" aria-label="LinkedIn profile" style="--stagger:1" class="cuberto-link drawer-stagger text-neutral-700 dark:text-neutral-300 hover:text-neutral-950 dark:hover:text-white transition-colors">
                    <span class="cuberto-link-mask"><span class="cuberto-link-track" data-copy-dual="nav.linkedin"><span>{nav_linkedin}</span><span aria-hidden="true">{nav_linkedin}</span></span></span>
                </a>
                <a href="{scholar_url}" target="_blank" rel="noopener noreferrer" aria-label="Google Scholar profile" style="--stagger:2" class="cuberto-link drawer-stagger text-neutral-700 dark:text-neutral-300 hover:text-neutral-950 dark:hover:text-white transition-colors">
                    <span class="cuberto-link-mask"><span class="cuberto-link-track"><span>Scholar</span><span aria-hidden="true">Scholar</span></span></span>
                </a>
                <a href="{GOOGLE_DEV_PROFILE_URL}" target="_blank" rel="noopener noreferrer" aria-label="Google Developers profile" style="--stagger:3" class="cuberto-link drawer-stagger text-neutral-700 dark:text-neutral-300 hover:text-neutral-950 dark:hover:text-white transition-colors">
                    <span class="cuberto-link-mask"><span class="cuberto-link-track"><span>Google Dev</span><span aria-hidden="true">Google Dev</span></span></span>
                </a>
                <a href="/api/projects" rel="nofollow" style="--stagger:4" class="cuberto-link drawer-stagger font-mono text-[13px] text-neutral-600 dark:text-neutral-400 hover:text-neutral-950 dark:hover:text-white transition-colors">
                    <span class="cuberto-link-mask"><span class="cuberto-link-track" data-copy-api-dual="nav.api"><span>{nav_api} / JSON</span><span aria-hidden="true">{nav_api} / JSON</span></span></span>
                </a>
            </div>
        </div>

        <nav aria-label="Drawer navigation" class="sm:col-span-8 space-y-4 order-1 sm:order-2">
            <p data-copy="nav.menu_heading" class="text-[11px] font-mono uppercase tracking-[0.16em] text-neutral-400 dark:text-neutral-500">{menu_heading}</p>
            <div class="flex flex-col items-start gap-1.5">
                {links}
            </div>
        </nav>
    </div>

    <!-- Bottom Get In Touch Strip -->
    <div class="pt-6 border-t border-black/10 dark:border-white/10 flex flex-col gap-1.5">
        <p data-copy="nav.touch_heading" class="text-[11px] font-mono uppercase tracking-[0.16em] text-neutral-400 dark:text-neutral-500">{touch_heading}</p>
        <a href="mailto:{contact_email}" data-copy-mailto="1" class="cuberto-link w-fit text-base sm:text-lg font-medium text-neutral-950 dark:text-white hover:opacity-80 transition-opacity">
            <span class="cuberto-link-mask"><span class="cuberto-link-track" data-copy-email-dual="contact.email"><span>{contact_email} &nearr;</span><span aria-hidden="true">{contact_email} &nearr;</span></span></span>
        </a>
    </div>
</div>
"###,
        app_title = copy.esc("brand.app_title"),
        drawer_title = copy.esc("nav.drawer_title"),
        social_heading = copy.esc("nav.social_heading"),
        menu_heading = copy.esc("nav.menu_heading"),
        touch_heading = copy.esc("nav.touch_heading"),
        nav_github = copy.esc("nav.github"),
        nav_linkedin = copy.esc("nav.linkedin"),
        github_url = escape_html(
            &copy
                .safe_https_url("social.github_url")
                .unwrap_or_else(|| DEFAULT_GITHUB_URL.to_string()),
        ),
        linkedin_url = escape_html(
            &copy
                .safe_https_url("social.linkedin_url")
                .unwrap_or_else(|| DEFAULT_LINKEDIN_URL.to_string()),
        ),
        scholar_url = escape_html(
            &copy
                .safe_https_url("social.scholar_url")
                .unwrap_or_else(|| DEFAULT_SCHOLAR_URL.to_string()),
        ),
        nav_api = copy.esc("nav.api"),
        links = links,
        contact_email = copy.esc("contact.email"),
    )
}

/// Mengembalikan HTML navbar ter-cache (zero allocation pada render halaman).
pub fn navbar_html() -> &'static str {
    &NAVBAR_HTML
}

/// Merender komponen floating pill navbar minimal.
pub fn render_navbar() -> String {
    navbar_html().to_string()
}
