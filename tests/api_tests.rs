use portfolio_api::domains::projects::ProjectStore;
use portfolio_api::domains::users::UserStore;
use portfolio_api::common::components::footer::render_footer;
use portfolio_api::common::components::layout::base_layout;
use portfolio_api::common::components::navbar::render_navbar;
use portfolio_api::common::config::AppConfig;
use portfolio_api::common::text;

#[test]
fn test_default_config_loading_separated() {
    let config = AppConfig::load();
    assert_eq!(config.app_host, "127.0.0.1");
    assert_eq!(config.app_port, 3000);
    assert_eq!(config.db_host, "127.0.0.1");
    assert_eq!(config.db_port, 5432);
    assert_eq!(config.db_name, "portfolio_db");
    assert_eq!(
        config.db_url(),
        "postgres://postgres:secret@127.0.0.1:5432/portfolio_db"
    );
}

#[test]
fn test_text_constants_consistency() {
    assert_eq!(text::APP_TITLE, "lugata");
    assert_eq!(text::BRAND_NAME, "lugata.");
    assert_eq!(text::HERO_TAG, "SOFTWARE ENGINEER");
    assert!(!text::HERO_BIO.is_empty());
    assert!(!text::ERR_NOT_FOUND.is_empty());
    assert_eq!(text::FOOTER_SEE_YOU, "See you around.");
    assert_eq!(text::FOOTER_WATERMARK, "LUGATA");
}

#[test]
fn test_navbar_component_dynamic_island() {
    let navbar_html = render_navbar();

    // Memastikan struktur Dynamic Island terpisah sebagai komponen
    assert!(navbar_html.contains("fixed top-4 left-1/2 -translate-x-1/2"));
    assert!(navbar_html.contains("rounded-full"));
    assert!(navbar_html.contains("backdrop-blur-2xl"));
    assert!(navbar_html.contains(text::APP_TITLE));
    assert!(navbar_html.contains("lugata"));
    assert!(navbar_html.contains(text::NAV_HOME));
    assert!(navbar_html.contains(text::NAV_PROJECTS));
    assert!(navbar_html.contains(text::NAV_API));
}

#[test]
fn test_footer_component_svg_and_clean() {
    let footer_html = render_footer();

    // SVG viewbox dan wrapper w-full
    assert!(footer_html.contains("viewBox=\"0 0 1200 420\""));
    assert!(footer_html.contains("w-full"));

    // Watermark raksasa LUGATA & Slogan See you around
    assert!(footer_html.contains(text::FOOTER_WATERMARK));
    assert!(footer_html.contains(text::FOOTER_SEE_YOU));

    // Elemen ilustrasi kerumunan karakter & developer tengah
    assert!(footer_html.contains("main-developer"));
    assert!(footer_html.contains("crowd-char-sway"));
    assert!(footer_html.contains("interactive-speech-bubble"));

    // Navigasi eksplorasi di footer
    assert!(footer_html.contains(text::NAV_PROJECTS));
    assert!(footer_html.contains(text::NAV_SKILLS));
    assert!(footer_html.contains(text::FOOTER_COPYRIGHT));
}

#[test]
fn test_base_layout_integrates_navbar_and_footer() {
    let page = base_layout("Unit Test Page", "<p>Hello World</p>");
    assert!(page.contains("Hello World"));
    assert!(page.contains("cdn.tailwindcss.com"));
    assert!(page.contains("viewBox=\"0 0 1200 420\""));
    assert!(page.contains(text::APP_TITLE));
    assert!(page.contains(text::FOOTER_SEE_YOU));
    assert!(page.contains("fixed top-4 left-1/2"));
}

#[test]
fn test_projects_app_store_crud() {
    let store = ProjectStore::new();
    let all = store.find_all();
    assert_eq!(all.len(), 26);

    let first = store.find_by_id(1);
    assert!(first.is_some());
    assert_eq!(first.unwrap().title, "core_banking_system");

    let created = store.add("Modular Monolith", "Clean Rust App", vec!["Rust".to_string()]);
    assert_eq!(created.id, 27);
    assert_eq!(store.find_all().len(), 27);

    let updated = store.update(27, Some("Updated Monolith"), None, None);
    assert_eq!(updated.unwrap().title, "Updated Monolith");
    assert!(store.delete(27));
    assert_eq!(store.find_all().len(), 26);
}

#[test]
fn test_users_app_store() {
    let store = UserStore::new();
    let all = store.find_all();
    assert_eq!(all.len(), 2);

    let admin = store.find_by_id(1);
    assert!(admin.is_some());
    assert_eq!(admin.unwrap().role, "admin");
}

#[test]
fn test_navbar_minimal_logo_three_dots_and_theme_toggle() {
    let html = render_navbar();

    // Hanya logo, tombol dark/light mode, dan tombol titik 3 (plus dropdown tersembunyi)
    assert!(html.contains("id=\"theme-toggle-btn\""));
    assert!(html.contains("onclick=\"toggleTheme()\""));
    assert!(html.contains("id=\"nav-dots-btn\""));
    assert!(html.contains("id=\"nav-dots-menu\""));
    assert!(html.contains("nav-dots-icon"));

    // Pastikan tidak ada elemen bloat lama di pill navbar
    assert!(!html.contains("eq-bar-1"));
    assert!(!html.contains("Active • 200 OK"));
}

#[test]
fn test_dark_light_mode_and_scroll_trigger_engine_in_layout_and_footer() {
    let page = base_layout("Scroll Test", "<section data-reveal=\"up\">Body</section>");

    // Font Geist + toggle dark/light mode
    assert!(page.contains("family=Geist"));
    assert!(page.contains("function toggleTheme()"));
    assert!(page.contains("dark:bg-[#08080a]"));
    assert!(page.contains("bg-[#f7f7f5]"));

    // Scroll-trigger engine & reduced motion safeguard
    assert!(page.contains("initScrollEngine"));
    assert!(page.contains("IntersectionObserver"));
    assert!(page.contains("prefers-reduced-motion"));
    assert!(page.contains("scroll-progress-bar"));
    assert!(page.contains("data-footer-stage"));
    assert!(page.contains("data-footer-watermark"));
    assert!(page.contains("data-footer-layer=\"mid\""));
}

#[test]
fn test_project_views_escape_html_and_handle_empty_list() {
    use portfolio_api::domains::projects::{project_card_component, project_list_view, Project};

    let malicious = Project {
        id: 99,
        title: "<script>alert(1)</script>".to_string(),
        description: "Fast & \"safe\" <engine>".to_string(),
        tech_stack: vec!["Rust<2024>".to_string()],
    };
    let card = project_card_component(&malicious);
    assert!(!card.contains("<script>alert(1)</script>"));
    assert!(card.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(card.contains("Fast &amp; &quot;safe&quot; &lt;engine&gt;"));
    assert!(card.contains("Rust&lt;2024&gt;"));
    assert!(card.contains("data-reveal=\"folder\""));

    let empty_page = project_list_view(&[]);
    assert!(empty_page.contains("Featured Projects"));
    assert!(empty_page.contains("id=\"nav-dots-btn\""));
    assert!(empty_page.contains("No projects published yet."));
}

#[test]
fn test_footer_parallax_layers_decoupled_from_css_crowd_animation() {
    let footer_html = render_footer();

    // Outer parallax wrapper <g data-footer-layer="..."> tidak boleh membawa class animasi CSS
    // agar inline style.transform dari JS scroll parallax tidak ditimpa CSS @keyframes.
    assert!(footer_html.contains(r#"<g data-footer-layer="back">"#));
    assert!(footer_html.contains(r#"<g data-footer-layer="mid">"#));
    assert!(!footer_html.contains(r#"data-footer-layer="back" class="crowd-char-sway"#));
    assert!(!footer_html.contains(r#"data-footer-layer="mid" class="crowd-char-sway"#));

    // Speech bubble hanya aktif saat hover/focus pada #main-developer, bukan seluruh stage footer
    assert!(!footer_html.contains(".footer-crowd-stage:hover .interactive-speech-bubble"));
    assert!(footer_html.contains("#main-developer:hover .interactive-speech-bubble"));
}

#[test]
fn test_project_blueprint_uses_dynamic_escaped_stack_and_inspector() {
    use portfolio_api::domains::projects::{project_card_component, Project};

    let cli_project = Project {
        id: 2,
        title: "CLI Tool".to_string(),
        description: "Fast CLI".to_string(),
        tech_stack: vec!["Rust".to_string(), "Tokio".to_string()],
    };
    let cli_html = project_card_component(&cli_project);
    assert!(cli_html.contains("RUST • TOKIO"));
    assert!(!cli_html.contains("RUST • AXUM"));
    assert!(cli_html.contains(r#"href="/projects#project-2""#));
    assert!(cli_html.contains(r#"id="project-spec-2""#));

    let empty_stack_project = Project {
        id: 5,
        title: "Minimal".to_string(),
        description: "No tags".to_string(),
        tech_stack: vec![],
    };
    let empty_stack_html = project_card_component(&empty_stack_project);
    assert!(empty_stack_html.contains("SYSTEMS"));
}

#[test]
fn test_layout_escapes_title_and_supports_route_aware_nav_and_connectors() {
    let page = base_layout(
        "<script>bad()</script>",
        "<div data-scroll-connector><div data-scroll-connector-fill></div></div>",
    );
    assert!(!page.contains("<title><script>bad()</script>"));
    assert!(page.contains("&lt;script&gt;bad()&lt;/script&gt;"));
    assert!(page.contains("window.location.pathname.startsWith('/projects')"));
    assert!(page.contains("function inspectProject(e, id)"));
    assert!(page.contains("data-scroll-connector-fill"));
    assert!(page.contains("experience-mobile-rail"));
}

#[test]
fn test_smooth_scroll_engine_in_layout_and_footer() {
    let page = base_layout("Smooth Scroll", "<div>Body</div>");
    assert!(page.contains("js-smooth-scroll"));
    assert!(page.contains("initSmoothScroll"));
    assert!(page.contains("window.smoothScrollTo"));
    assert!(page.contains("hasScrollableAncestor"));
    assert!(page.contains("addEventListener('wheel'"));

    let footer_html = render_footer();
    assert!(footer_html.contains("window.smoothScrollTo(0)"));
}

#[test]
fn test_dry_centralized_scripts_and_json_escaping() {
    // Pastikan komponen navbar & footer bebas dari blok <script> berulang
    let navbar_html = render_navbar();
    assert!(!navbar_html.contains("<script"));
    assert!(!navbar_html.contains("addEventListener"));

    let footer_html = render_footer();
    assert!(!footer_html.contains("<script"));

    // Pastikan script terpusat di base_layout tidak menduplikasi listener Escape/keydown
    let page = base_layout("DRY", "<div>Test</div>");
    assert_eq!(page.matches("function toggleNavMenu").count(), 1);
    assert_eq!(page.matches("function toggleAssistant").count(), 1);
    assert_eq!(page.matches("addEventListener('keydown'").count(), 1);

    // Pastikan helper bersama escape_html & escape_json aman terhadap XSS / broken JSON
    assert_eq!(
        portfolio_api::common::escape_json("He said \"hi\" \\ line\nend"),
        r#"He said \"hi\" \\ line\nend"#
    );
    assert_eq!(
        portfolio_api::common::escape_html("<script>\"&'</script>"),
        "&lt;script&gt;&quot;&amp;&#39;&lt;/script&gt;"
    );
}


#[test]
fn test_all_local_projects_present_and_classified() {
    use portfolio_api::domains::projects::{Project, ProjectDomain};

    let store = ProjectStore::new();
    let all = store.find_all();
    let titles: Vec<&str> = all.iter().map(|p| p.title.as_str()).collect();

    for expected in [
        "core_banking_system",
        "AutoPasFotoWeb",
        "doc-template-engine",
        "Surasari Jemput Bola",
        "AutoPasFoto",
        "TemplateFileEngine",
        "KTP OCR",
        "Batik Generator",
        "music-separation",
        "Mobile Engine Review CV",
        "Andal Project",
        "botwa_broadcast",
        "ImageScrollMagic",
        "SSIM",
    ] {
        assert!(titles.contains(&expected), "Missing local project: {expected}");
    }

    // Classification checks including edge cases
    assert_eq!(ProjectDomain::from_project(&all[0]), ProjectDomain::Rust);
    assert_eq!(ProjectDomain::from_project(&all[3]), ProjectDomain::Mobile);
    assert_eq!(ProjectDomain::from_project(&all[6]), ProjectDomain::Ai);
    assert_eq!(ProjectDomain::from_project(&all[11]), ProjectDomain::Ops);

    let empty = Project {
        id: 100,
        title: "Unknown".to_string(),
        description: "Edge case".to_string(),
        tech_stack: vec![],
    };
    assert_eq!(ProjectDomain::from_project(&empty), ProjectDomain::Ops);
}

#[test]
fn test_modular_home_sections_and_anatomy_spring_bench() {
    use portfolio_api::domains::home::render_home_page;

    let store = ProjectStore::new();
    let html = render_home_page(&store.find_all());

    // Anatomy Isometric Animato Bench (tech stack / skill stations, not project titles)
    assert!(html.contains("data-spring-bench"));
    assert!(html.contains("Animato RK4 Bench"));
    assert!(html.contains("Tech stack station"));
    assert!(html.contains("data-bench-skill"));
    for stop in [
        "Axum · Laravel",
        "Flutter · Tailwind",
        "PostgreSQL · Redis",
        "ONNX · PyTorch",
    ] {
        assert!(html.contains(stop), "Missing tech-stack station stop: {stop}");
    }
    assert!(html.contains("STOP_SKILLS"));
    assert!(!html.contains(">Core Banking</button>"));
    assert!(!html.contains(">Jemput Bola</button>"));
    assert!(!html.contains(">Doc Engine</button>"));
    assert!(!html.contains("'Core Banking'"));
    assert!(!html.contains("'Jemput Bola'"));
    assert!(html.contains("setAnimatoPreset('smooth')"));
    assert!(html.contains("setAnimatoPreset('snappy')"));
    assert!(html.contains("setAnimatoPreset('wobbly')"));
    assert!(html.contains(r#"data-part="coil-front""#));
    assert!(html.contains(r#"data-part="carriage""#));
    assert!(html.contains(r#"data-part="needle""#));

    // Domain filter bar + differentiated Local Builds Index
    assert!(html.contains("filterProjects('rust')"));
    assert!(html.contains("Local Builds Index"));

    // All 14 local projects rendered on homepage
    for name in [
        "core_banking_system",
        "AutoPasFotoWeb",
        "doc-template-engine",
        "Surasari Jemput Bola",
        "AutoPasFoto",
        "TemplateFileEngine",
        "KTP OCR",
        "Batik Generator",
        "music-separation",
        "Mobile Engine Review CV",
        "Andal Project",
        "botwa_broadcast",
        "ImageScrollMagic",
        "SSIM",
    ] {
        assert!(html.contains(name), "Homepage missing local project: {name}");
    }
}

#[tokio::test]
async fn test_http_routes_media_assets_and_security_boundary() {
    use axum::body::{to_bytes, Body};
    use axum::http::{header, Request, StatusCode};
    use portfolio_api::{build_router, AppState};
    use tower::ServiceExt;

    let app = build_router(AppState::new(AppConfig::load()));

    // 1. GET /
    let res = app
        .clone()
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = to_bytes(res.into_body(), 2 * 1024 * 1024).await.unwrap();
    let html = String::from_utf8(body.to_vec()).unwrap();
    assert!(html.contains("core_banking_system"));
    assert!(!html.contains("/assets/animato/"));

    // 2. GET /api/projects/1 (includes tech_stack & domain)
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/projects/1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let json = String::from_utf8(
        to_bytes(res.into_body(), 64 * 1024).await.unwrap().to_vec(),
    )
    .unwrap();
    assert!(json.contains(r#""title":"core_banking_system""#));
    assert!(json.contains(r#""domain":"rust""#));
    assert!(json.contains(r#""tech_stack":["Rust","Axum","WASM","PostgreSQL"]"#));

    // 3. GET /api/projects/999 -> 404
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/projects/999")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);

    // 4. GET /assets/images/portrait.png -> 200 valid embedded default PNG
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/assets/images/portrait.png")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers().get(header::CONTENT_TYPE).unwrap(), "image/png");
    let png = to_bytes(res.into_body(), 4 * 1024 * 1024).await.unwrap();
    assert!(png.len() > 1000);
    assert_eq!(&png[0..4], b"\x89PNG");

    // 5. Removed WASM assets + image path traversal / unknown asset -> 404
    for bad in [
        "/assets/animato/lugata_animato.js",
        "/assets/animato/lugata_animato_bg.wasm",
        "/assets/images/..%2F..%2FCargo.toml",
        "/assets/images/unknown.png",
    ] {
        let res = app
            .clone()
            .oneshot(Request::builder().uri(bad).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "Must reject {bad}");
    }

    // 6. External animato-engine crate and scripts folder are completely removed
    let root = env!("CARGO_MANIFEST_DIR");
    assert!(!std::path::Path::new(&format!("{root}/animato-engine")).exists());
    assert!(!std::path::Path::new(&format!("{root}/scripts")).exists());
    assert!(!std::path::Path::new(&format!("{root}/storage/public/animato")).exists());
}

#[test]
fn test_root_cargo_toml_respects_strict_three_crate_lock() {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("read root Cargo.toml");
    let deps_section = manifest
        .split("[dependencies]")
        .nth(1)
        .expect("[dependencies] section");
    let dep_names: Vec<&str> = deps_section
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with('['))
        .filter_map(|l| l.split_once('=').map(|(k, _)| k.trim()))
        .collect();
    assert_eq!(dep_names, vec!["axum", "tokio", "tower"]);
}

#[tokio::test]
async fn test_projects_catalog_http_and_motion_regressions() {
    use axum::body::{to_bytes, Body};
    use axum::http::{Request, StatusCode};
    use portfolio_api::domains::home::render_home_page;
    use portfolio_api::{build_router, AppState};
    use tower::ServiceExt;

    let store = ProjectStore::new();
    let home = render_home_page(&store.find_all());

    // 1. Built-in pure-JS RK4 spring solver (zero external WASM fetches)
    assert!(home.contains("class JsRk4Spring"));
    assert!(!home.contains("/assets/animato/"));

    // 2. Desktop Hero scroll-trigger stage stays active on Windows (MinAnimate=0) while mobile clears transforms
    assert!(home.contains("@media (min-width: 768px) {"));
    assert!(!home.contains("(min-width: 768px) and (prefers-reduced-motion: no-preference)"));
    assert!(home.contains("clearHeroStyles()"));
    assert!(!home.contains("if (reduced.matches)"));

    // 3. Zero per-frame innerHTML thrashing in Spring Bench & touch-safe pointer capture
    assert!(!home.contains("guideRod.innerHTML"));
    assert!(home.contains("setPointerCapture"));
    assert!(home.contains("touch-action: pan-y"));

    // 4. Hard scroll wall clamping prevents top/bottom overshoot rebound
    assert!(home.contains("hitTopWall"));
    assert!(home.contains("hitBottomWall"));

    // 5. Empty homepage filter tier collapse hooks & navbar Animato section link
    assert!(home.contains("data-flagship-grid"));
    assert!(home.contains("data-archive-section"));
    assert!(home.contains(r#"data-nav-section="motion""#));

    // 6. GET /projects & GET /api/projects return 200 with all 14 local builds
    let app = build_router(AppState::new(AppConfig::load()));
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/projects")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = String::from_utf8(
        to_bytes(res.into_body(), 2 * 1024 * 1024)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(body.contains("Featured Projects"));
    assert!(body.contains("AutoPasFoto"));
    assert!(body.contains("aria-expanded=\"false\""));

    let api_res = app
        .oneshot(
            Request::builder()
                .uri("/api/projects")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(api_res.status(), StatusCode::OK);
    let json = String::from_utf8(
        to_bytes(api_res.into_body(), 256 * 1024)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(json.starts_with('[') && json.ends_with(']'));
    assert!(json.contains("core_banking_system"));
    assert!(json.contains("Mobile Engine Review CV"));
    assert!(json.contains("Gemini"));
}

#[test]
fn test_navbar_cuberto_side_drawer_structure() {
    let html = render_navbar();

    // 3 horizontal bars inside #nav-dots-btn (no 3-dot circles)
    let btn_pos = html
        .find("id=\"nav-dots-btn\"")
        .expect("navbar must include #nav-dots-btn");
    let header_end = html
        .find("</header>")
        .expect("navbar must close </header> before drawer");
    let btn_slice = &html[btn_pos..header_end];
    assert_eq!(btn_slice.matches("<line ").count(), 3);
    assert!(!btn_slice.contains("<circle"));

    // Backdrop and side drawer must be siblings AFTER </header> (avoid transformed fixed ancestor)
    let backdrop_pos = html
        .find("id=\"nav-drawer-backdrop\"")
        .expect("navbar must include #nav-drawer-backdrop");
    let drawer_pos = html
        .find("id=\"nav-dots-menu\"")
        .expect("navbar must include #nav-dots-menu");
    assert!(backdrop_pos > header_end);
    assert!(drawer_pos > backdrop_pos);

    let drawer_slice = &html[drawer_pos..];
    assert!(drawer_slice.contains("role=\"dialog\""));
    assert!(drawer_slice.contains("aria-modal=\"true\""));
    assert!(drawer_slice.contains("id=\"nav-drawer-close\""));
    assert!(drawer_slice.contains("cuberto-link"));
    assert!(drawer_slice.contains("cuberto-link-track"));
    assert!(drawer_slice.contains("cuberto-active-dot"));
    assert!(drawer_slice.contains("Social"));
    assert!(drawer_slice.contains("Menu"));
    assert!(drawer_slice.contains("Get in touch"));
    assert!(drawer_slice.contains("lugata.ata@gmail.com"));
    assert!(!drawer_slice.contains("ata@lugata.dev"));
    assert!(!drawer_slice.contains("ata040602@gmail.com"));
    assert!(html.contains("nav-drawer-open"));

    let engine = portfolio_api::common::components::motion::motion_script();
    assert!(engine.contains("nav-drawer-backdrop"));
    assert!(engine.contains("nav-drawer-open"));
    assert!(engine.contains("nav-drawer-close"));
}

#[test]
fn test_pdf_portfolio_projects_and_fullstack_domains() {
    use portfolio_api::domains::projects::ProjectDomain;

    let store = ProjectStore::new();
    let all = store.find_all();
    assert_eq!(all.len(), 26);

    let titles: Vec<&str> = all.iter().map(|p| p.title.as_str()).collect();
    for expected in [
        "Mosiga App",
        "Bening App",
        "Anti NSFW AI",
        "RT Sejahtera App",
        "Web Car CRUD",
        "Web SPMI App",
        "Chat Wae App",
        "Dealer App",
        "Perpus App",
        "HIMATEKLIS 13th Brand Kit",
        "LTWOND E-Sport Identity",
        "Logo FTI ITB Yadika",
    ] {
        assert!(titles.contains(&expected), "Missing PDF project: {expected}");
    }

    assert_eq!(
        ProjectDomain::from_project(&store.find_by_id(19).unwrap()),
        ProjectDomain::Fullstack
    );
    assert_eq!(
        ProjectDomain::from_project(&store.find_by_id(24).unwrap()),
        ProjectDomain::Design
    );
    assert_eq!(
        ProjectDomain::from_project(&store.find_by_id(15).unwrap()),
        ProjectDomain::Mobile
    );
    assert_eq!(
        ProjectDomain::from_project(&store.find_by_id(17).unwrap()),
        ProjectDomain::Ai
    );
}

#[tokio::test]
async fn test_softcoded_animation_management_api_and_manage_page() {
    use axum::body::{to_bytes, Body};
    use axum::http::{header, Request, StatusCode};
    use portfolio_api::{build_router, AppState};
    use tower::ServiceExt;

    // 1. Check structured SQL migrations & seeds exist
    let mig3 = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/database/migrations/0003_create_animation_configs_table.sql"
    ))
    .expect("migration 0003");
    let mig4 = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/database/migrations/0004_seed_portfolio_and_animations.sql"
    ))
    .expect("migration 0004");
    assert!(mig3.contains("animation_presets") && mig3.contains("section_animations"));
    assert!(mig4.contains("Mosiga App") && mig4.contains("Logo FTI ITB Yadika"));

    let app = build_router(AppState::new(AppConfig::load()));

    // 2. GET / renders FULLSTACK DEVELOPER & Dauw Bastha FL & floating studio drawer
    let home_res = app
        .clone()
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(home_res.status(), StatusCode::OK);
    let home_html = String::from_utf8(
        to_bytes(home_res.into_body(), 2 * 1024 * 1024)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(home_html.contains("FULLSTACK"));
    assert!(home_html.contains("DEVELOPER"));
    assert!(home_html.contains("Dauw Bastha FL"));
    assert!(home_html.contains("motion-studio-drawer"));

    // 3. Unauthenticated GET /manage renders Root Login Gate; mutating APIs reject with 401
    let unauth_manage = app
        .clone()
        .oneshot(Request::builder().uri("/manage").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(unauth_manage.status(), StatusCode::OK);
    let unauth_html = String::from_utf8(
        to_bytes(unauth_manage.into_body(), 2 * 1024 * 1024)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(unauth_html.contains("Sign in as root"));
    assert!(!unauth_html.contains("Motion &amp; Portfolio Manager"));

    let unauth_post = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/animations")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"scroll_k":260}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unauth_post.status(), StatusCode::UNAUTHORIZED);

    // Non-root or wrong password rejected
    let bad_login = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"username":"admin","password":"wrong"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_login.status(), StatusCode::UNAUTHORIZED);

    // Valid root login unlocks /manage and mutating APIs
    let cfg = AppConfig::load();
    let login_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(format!(
                    r#"{{"username":"{}","password":"{}"}}"#,
                    cfg.root_username, cfg.root_password
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(login_res.status(), StatusCode::OK);
    let cookie_val = login_res
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();

    let manage_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/manage")
                .header(header::COOKIE, &cookie_val)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(manage_res.status(), StatusCode::OK);
    let manage_html = String::from_utf8(
        to_bytes(manage_res.into_body(), 2 * 1024 * 1024)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(manage_html.contains("Motion &amp; Portfolio Manager"));
    assert!(manage_html.contains("data-osc-path"));
    assert!(manage_html.contains("Mosiga App"));

    // 4. POST /api/animations persists custom softcoded parameters in AppState when logged in as root
    let upd_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/animations")
                .header(header::COOKIE, &cookie_val)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"scroll_k":260,"scroll_c":16.5,"hero_flip_deg":540,"parallax_scale":1.4}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(upd_res.status(), StatusCode::OK);

    let anim_get = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/animations")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let anim_json = String::from_utf8(
        to_bytes(anim_get.into_body(), 256 * 1024)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(anim_json.contains("260.00"));
    assert!(anim_json.contains("540.0"));

    // 5. POST /api/animations/presets creates & activates a custom preset
    let preset_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/animations/presets")
                .header(header::COOKIE, &cookie_val)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"slug":"hyper-elastic","label":"Hyper Elastic","stiffness_k":320,"damping_c":14,"easing":"back_out"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(preset_res.status(), StatusCode::OK);
    let preset_json = String::from_utf8(
        to_bytes(preset_res.into_body(), 256 * 1024)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(preset_json.contains("hyper-elastic"));
    assert!(preset_json.contains("Hyper Elastic"));

    // 6. POST /api/projects creates project #27 & DELETE /api/projects/27 removes it
    let create_proj = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/projects")
                .header(header::COOKIE, &cookie_val)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"title":"Test Fullstack API","description":"CRUD test item","tech_stack":["Rust","PostgreSQL"]}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(create_proj.status(), StatusCode::CREATED);

    let del_proj = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/api/projects/27")
                .header(header::COOKIE, &cookie_val)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(del_proj.status(), StatusCode::OK);

    // Logout revokes session
    let logout_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/logout")
                .header(header::COOKIE, &cookie_val)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(logout_res.status(), StatusCode::OK);

    let post_logout = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/animations")
                .header(header::COOKIE, &cookie_val)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"scroll_k":140}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(post_logout.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_customizable_images_upload_and_serving() {
    use axum::body::{to_bytes, Body};
    use axum::http::{header, Request, StatusCode};
    use portfolio_api::{build_router, AppState};
    use tower::ServiceExt;

    let cfg = AppConfig::load();
    let app = build_router(AppState::new(cfg.clone()));

    let login_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(format!(
                    r#"{{"username":"{}","password":"{}"}}"#,
                    cfg.root_username, cfg.root_password
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    let cookie_val = login_res
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();

    // Unauthenticated image upload is rejected (401)
    let unauth_upload = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/images/upload/project-15")
                .body(Body::from("x"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unauth_upload.status(), StatusCode::UNAUTHORIZED);

    // 1. Default embedded portrait served at /assets/images/portrait.png
    let portrait_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/assets/images/portrait.png")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(portrait_res.status(), StatusCode::OK);
    assert_eq!(
        portrait_res.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/png"
    );
    let portrait_bytes = to_bytes(portrait_res.into_body(), 10 * 1024 * 1024)
        .await
        .unwrap();
    assert!(portrait_bytes.starts_with(b"\x89PNG\r\n\x1a\n"));

    // 2. Security boundary: rejects traversal & non-image uploads
    let traversal = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/assets/images/..%2F..%2FCargo.toml")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(traversal.status(), StatusCode::NOT_FOUND);

    let bad_upload = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/images/upload/project-15")
                .header(header::COOKIE, &cookie_val)
                .body(Body::from("not-an-image"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bad_upload.status(), StatusCode::BAD_REQUEST);

    // 3. Upload valid PNG bytes for project-15 & verify GET /, GET /api/projects/15 & /assets/images/
    let tiny_png: Vec<u8> = vec![
        0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, b'I', b'H', b'D',
        b'R', 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x00, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82,
    ];
    let upload_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/images/upload/project-15")
                .header(header::COOKIE, &cookie_val)
                .body(Body::from(tiny_png))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(upload_res.status(), StatusCode::OK);

    let served_custom = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/assets/images/project-15.png")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(served_custom.status(), StatusCode::OK);

    let proj15 = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/projects/15")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let proj15_json = String::from_utf8(
        to_bytes(proj15.into_body(), 64 * 1024)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(proj15_json.contains(r#""image_url":"/assets/images/project-15.png""#));

    let home_html = String::from_utf8(
        to_bytes(
            app.clone()
                .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
                .await
                .unwrap()
                .into_body(),
            2 * 1024 * 1024,
        )
        .await
        .unwrap()
        .to_vec(),
    )
    .unwrap();
    assert!(home_html.contains(r#"id="hero-portrait-img""#));
    assert!(home_html.contains(r#"src="/assets/images/project-15.png""#));

    // 4. Unsafe javascript: media URL is rejected on /api/profile update
    let unsafe_prof = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/profile")
                .header(header::COOKIE, &cookie_val)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"avatar_url":"javascript:alert(1)","avatar_filter":"full-color"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let prof_json = String::from_utf8(
        to_bytes(unsafe_prof.into_body(), 64 * 1024)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    assert!(!prof_json.contains("javascript:alert"));
    assert!(prof_json.contains("/assets/images/portrait.png"));
    assert!(prof_json.contains(r#""avatar_filter":"full-color""#));

    // Clean up temporary test upload file
    let _ = std::fs::remove_file("storage/public/images/project-15.png");
}

#[test]
fn test_w_full_animated_footer_and_fullstack_experience_focus() {
    use portfolio_api::domains::home::render_home_page;

    let footer_html = render_footer();
    assert!(!footer_html.contains("max-w-[1120px]"));
    assert!(!footer_html.contains("max-w-[1440px]"));
    assert!(footer_html.contains("footer-marquee-track"));
    assert!(footer_html.contains("footer-watermark-float"));
    assert!(footer_html.contains("dev-breathe"));
    assert!(footer_html.contains("Fullstack Developer"));
    assert!(footer_html.contains("Core Banking System"));
    assert!(footer_html.contains("Surasari Jemput Bola"));
    assert!(footer_html.contains("Document Template Engine"));
    assert!(footer_html.contains("lugata.ata@gmail.com"));
    assert!(!footer_html.contains("ata@lugata.dev"));
    assert!(!footer_html.contains("ata040602@gmail.com"));

    let home = render_home_page(&ProjectStore::new().find_all());
    assert!(home.contains("Systems<br>Architecture."));
    assert!(home.contains("Core Banking System"));
    assert!(home.contains("Surasari Jemput Bola"));
    assert!(home.contains("Document Template Engine"));
    assert!(home.contains("lugata.ata@gmail.com"));
    assert!(!home.contains("ata@lugata.dev"));
    assert!(!home.contains("ata040602@gmail.com"));
    assert!(home.contains("Backend Frameworks"));
    assert!(home.contains("Axum"));
    assert!(home.contains("Laravel"));
    assert!(home.contains("Flutter"));
    assert!(home.contains("Tailwind CSS"));
    assert!(!text::FOOTER_COPYRIGHT.contains("Animato"));
}

#[tokio::test]
async fn test_customizable_site_texts_and_menu_tabs_management() {
    use axum::body::{to_bytes, Body};
    use axum::http::{header, Request, StatusCode};
    use portfolio_api::{build_router, AppState};
    use tower::ServiceExt;

    let mig5 = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/database/migrations/0005_create_site_texts_table.sql"
    ))
    .expect("migration 0005");
    assert!(mig5.contains("CREATE TABLE IF NOT EXISTS site_texts"));
    assert!(mig5.contains("nav.home") && mig5.contains("tab.filter_rust"));

    let cfg = AppConfig::load();
    let app = build_router(AppState::new(cfg.clone()));

    // 1. Unauthenticated POST /api/texts & /api/texts/reset rejected with 401
    for uri in ["/api/texts", "/api/texts/reset"] {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(uri)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(r#"{"nav.home":"X"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "Must guard {uri}");
    }

    // 2. GET /api/texts exposes menu tabs & section copy keys
    let get_res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/texts")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(get_res.status(), StatusCode::OK);
    let get_json = String::from_utf8(
        to_bytes(get_res.into_body(), 256 * 1024)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    for expected in [
        r#""nav.home":"Home""#,
        r#""tab.filter_rust":"Rust""#,
        r#""tab.stop_0":"Axum · Laravel""#,
        r#""tab.manage_texts":"Texts & Menu Tabs""#,
        r#""footer.see_you":"See you around.""#,
    ] {
        assert!(get_json.contains(expected), "Missing in /api/texts: {expected}");
    }

    // 3. Root login & update menu tabs, bench tabs, headings, stack tags, footer copy & XSS probe
    let login_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(format!(
                    r#"{{"username":"{}","password":"{}"}}"#,
                    cfg.root_username, cfg.root_password
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    let cookie_val = login_res
        .headers()
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();

    let upd_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/texts")
                .header(header::COOKIE, &cookie_val)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"nav.home":"Beranda","nav.projects":"Karya","tab.filter_rust":"Rust Core","tab.stop_0":"Axum · Tokio","bench.heading":"Sistem\nUtama.","stack.col1_tags":"Axum*, Hyper*","footer.see_you":"Sampai jumpa.","hero.eyebrow":"<img src=x onerror=alert(1)>"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(upd_res.status(), StatusCode::OK);

    // 4. SSR GET / and GET /projects reflect updated menu tabs & copy + escape XSS safely
    let home_html = String::from_utf8(
        to_bytes(
            app.clone()
                .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
                .await
                .unwrap()
                .into_body(),
            2 * 1024 * 1024,
        )
        .await
        .unwrap()
        .to_vec(),
    )
    .unwrap();
    for expected in [
        "Beranda",
        "Karya",
        "Rust Core",
        "Axum · Tokio",
        "Sistem<br>Utama.",
        "Hyper",
        "Sampai jumpa.",
        "&lt;img src=x onerror=alert(1)&gt;",
    ] {
        assert!(home_html.contains(expected), "SSR / missing customized copy: {expected}");
    }
    assert!(!home_html.contains("<img src=x onerror=alert(1)>"));

    let proj_html = String::from_utf8(
        to_bytes(
            app.clone()
                .oneshot(Request::builder().uri("/projects").body(Body::empty()).unwrap())
                .await
                .unwrap()
                .into_body(),
            2 * 1024 * 1024,
        )
        .await
        .unwrap()
        .to_vec(),
    )
    .unwrap();
    assert!(proj_html.contains("Beranda"));
    assert!(proj_html.contains("Rust Core"));

    // 5. Reset texts as root restores default UI copy & menu tabs
    let reset_res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/texts/reset")
                .header(header::COOKIE, &cookie_val)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reset_res.status(), StatusCode::OK);

    let restored_home = String::from_utf8(
        to_bytes(
            app.oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
                .await
                .unwrap()
                .into_body(),
            2 * 1024 * 1024,
        )
        .await
        .unwrap()
        .to_vec(),
    )
    .unwrap();
    assert!(restored_home.contains("Systems<br>Architecture."));
    assert!(restored_home.contains("See you around."));
    assert!(restored_home.contains(">Home<"));
}

#[test]
fn test_studio_modular_architecture_separation() {
    fn contains_mod_rs(dir: &std::path::Path) -> bool {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return false;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() && contains_mod_rs(&path) {
                return true;
            }
            if path.file_name().and_then(|n| n.to_str()) == Some("mod.rs") {
                return true;
            }
        }
        false
    }

    let root = env!("CARGO_MANIFEST_DIR");

    // 1. Zero legacy mod.rs anywhere in src/ (Rust 2018+/2024 module style)
    assert!(
        !contains_mod_rs(std::path::Path::new(&format!("{root}/src"))),
        "Found legacy mod.rs in src/"
    );

    // 2. Core Domain-First layout files + strict private domain gate encapsulation
    for rel in [
        "src/app.rs",
        "src/common.rs",
        "src/common/app_state.rs",
        "src/common/components.rs",
        "src/common/components/motion.rs",
        "src/domains.rs",
    ] {
        assert!(
            std::path::Path::new(&format!("{root}/{rel}")).exists(),
            "Missing architecture file: {rel}"
        );
    }

    for gate in [
        "src/domains/home.rs",
        "src/domains/projects.rs",
        "src/domains/studio.rs",
        "src/domains/users.rs",
    ] {
        let src = std::fs::read_to_string(format!("{root}/{gate}"))
            .unwrap_or_else(|e| panic!("read {gate}: {e}"));
        assert!(
            !src.contains("pub mod "),
            "Domain gate {gate} must keep internal layers private (no `pub mod `)"
        );
    }

    // 3. Pure routing in api/routes.rs (no inline HTML sections or file-write IO)
    for route_file in [
        "src/domains/studio/api/routes.rs",
        "src/domains/projects/api/routes.rs",
    ] {
        let routes_src = std::fs::read_to_string(format!("{root}/{route_file}"))
            .unwrap_or_else(|e| panic!("read {route_file}: {e}"));
        assert!(routes_src.contains("Router::new()"), "{route_file} must build Router");
        assert!(routes_src.contains("handlers::"), "{route_file} must delegate to handlers::");
        assert!(!routes_src.contains("<section"), "{route_file} must not contain HTML");
        assert!(!routes_src.contains("std::fs::write"), "{route_file} must not perform file IO");
    }

    // 4. Modular separation into api/, domain/, infra/, and views/ under domains/
    for rel in [
        "src/domains/projects/api.rs",
        "src/domains/projects/api/routes.rs",
        "src/domains/projects/api/handlers.rs",
        "src/domains/projects/domain.rs",
        "src/domains/projects/infra.rs",
        "src/domains/projects/views.rs",
        "src/domains/studio/api.rs",
        "src/domains/studio/api/routes.rs",
        "src/domains/studio/api/handlers.rs",
        "src/domains/studio/api/handlers/dashboard.rs",
        "src/domains/studio/api/handlers/auth.rs",
        "src/domains/studio/api/handlers/animations.rs",
        "src/domains/studio/api/handlers/texts.rs",
        "src/domains/studio/api/handlers/media.rs",
        "src/domains/studio/domain.rs",
        "src/domains/studio/domain/motion.rs",
        "src/domains/studio/domain/profile.rs",
        "src/domains/studio/domain/copy.rs",
        "src/domains/studio/infra.rs",
        "src/domains/studio/infra/auth.rs",
        "src/domains/studio/infra/store.rs",
        "src/domains/studio/views.rs",
        "src/domains/studio/views/workspace_tabs.rs",
        "src/domains/studio/views/physics_panel.rs",
        "src/domains/studio/views/texts_panel.rs",
        "src/domains/studio/views/projects_panel.rs",
        "src/domains/studio/views/media_panel.rs",
        "src/domains/studio/views/floating_drawer.rs",
        "src/domains/studio/views/login_gate.rs",
    ] {
        assert!(
            std::path::Path::new(&format!("{root}/{rel}")).exists(),
            "Missing Domain-First file: {rel}"
        );
    }

    // 5. Partial composition through public domain gate produces complete /manage HTML cleanly
    let snap = portfolio_api::domains::studio::default_snapshot();
    let projs = ProjectStore::new().find_all();
    let html = portfolio_api::domains::studio::render_manage_page(
        &snap,
        &projs,
        &std::collections::HashMap::new(),
    );
    assert!(html.contains("1. Live Animato Physics (Softcode)"));
    assert!(html.contains("4. Site Texts &amp; Menu Tabs Customizer"));
    assert!(html.contains("5. Add Project to DB"));
    assert!(html.contains("6. Portrait &amp; Media Customizer"));
}
