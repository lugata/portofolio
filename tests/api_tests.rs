use axum::{
    body::Body,
    http::{header, Request, StatusCode},
    response::Response,
    Router,
};
use http_body_util::BodyExt;
use tower::ServiceExt;

use portfolio_api::app::AppState;
use portfolio_api::components::{
    footer::render_footer, motion, navbar::render_navbar, Badge, Button, Card,
};
use portfolio_api::config::Config;
use portfolio_api::layouts::base_layout;
use portfolio_api::models::{
    default_snapshot, escape_html, escape_json, text, Project, ProjectDomain, ProjectStore,
    UserStore,
};
use portfolio_api::pages::home_sections::render_home_page;
use portfolio_api::pages::manage::render_manage_page;
use portfolio_api::pages::projects::{project_card_component, project_list_view};
use portfolio_api::routes;

fn test_app() -> Router {
    let state = AppState::in_memory(Config::load());
    routes::router(state, proa::BasePath::new("").unwrap()).expect("router")
}

async fn send(app: &Router, req: Request<Body>) -> Response {
    app.clone().oneshot(req).await.unwrap()
}

async fn body_bytes(res: Response) -> Vec<u8> {
    res.into_body().collect().await.unwrap().to_bytes().to_vec()
}

async fn body_text(res: Response) -> String {
    String::from_utf8(body_bytes(res).await).unwrap()
}

fn req_get(uri: &str) -> Request<Body> {
    Request::builder().uri(uri).body(Body::empty()).unwrap()
}

fn req_post(uri: &str, body: impl Into<Body>) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(uri)
        .body(body.into())
        .unwrap()
}

async fn login_root_cookie(app: &Router, cfg: &Config) -> String {
    let res = send(
        app,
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
    .await;
    assert_eq!(res.status(), StatusCode::OK);
    res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string()
}

#[test]
fn test_default_config_loading_separated() {
    let config = Config::load();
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
    assert!(footer_html.contains("id=\"footer-game-canvas\""));
    assert!(footer_html.contains("data-footer-game"));
    assert!(!footer_html.contains("STACK SLASH - &phi;"));
    assert!(!footer_html.contains("data-game-mode"));
    assert!(footer_html.contains("data-game-score"));
    assert!(!footer_html.contains("data-game-fever-bar"));
    assert!(!footer_html.contains("Swipe to chain Fibonacci"));
    assert!(footer_html.contains("data-game-sfx"));
    assert!(footer_html.contains("F1 - x1"));
    assert!(footer_html.contains("w-full"));
    assert!(footer_html.contains(text::FOOTER_WATERMARK));
    assert!(footer_html.contains(text::FOOTER_SEE_YOU));
    assert!(!footer_html.contains("main-developer"));
    assert!(!footer_html.contains("crowd-char-sway"));
    assert!(footer_html.contains(text::NAV_PROJECTS));
    assert!(footer_html.contains(text::NAV_SKILLS));
    assert!(footer_html.contains(text::FOOTER_COPYRIGHT));
}

#[test]
fn test_base_layout_integrates_navbar_and_footer() {
    let page = base_layout("Unit Test Page", "<p>Hello World</p>");
    assert!(page.contains("Hello World"));
    assert!(!page.contains("cdn.tailwindcss.com"));
    assert!(!page.contains("tailwind.config"));
    assert!(page.contains("/static/styles.css"));
    assert!(page.contains("id=\"footer-game-canvas\""));
    assert!(page.contains(text::APP_TITLE));
    assert!(page.contains(text::FOOTER_SEE_YOU));
    assert!(page.contains("fixed top-4 left-1/2"));
}

#[tokio::test]
async fn test_projects_app_store_crud() {
    let store = ProjectStore::new();
    let all = store.find_all();
    assert_eq!(all.len(), 26);

    let first = store.find_by_id(1);
    assert!(first.is_some());
    assert_eq!(first.unwrap().title, "core_banking_system");

    let created = store
        .add(
            "Modular Monolith",
            "Clean Rust App",
            vec!["Rust".to_string()],
        )
        .await;
    assert_eq!(created.id, 27);
    assert_eq!(store.find_all().len(), 27);

    let updated = store.update(27, Some("Updated Monolith"), None, None).await;
    assert_eq!(updated.unwrap().title, "Updated Monolith");
    assert!(store.delete(27).await);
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
    assert!(html.contains("id=\"theme-toggle-btn\""));
    assert!(html.contains("onclick=\"toggleTheme()\""));
    assert!(html.contains("id=\"nav-dots-btn\""));
    assert!(html.contains("id=\"nav-dots-menu\""));
    assert!(html.contains("nav-dots-icon"));
    assert!(!html.contains("eq-bar-1"));
    assert!(!html.contains("Active • 200 OK"));
}

#[test]
fn test_dark_light_mode_and_scroll_trigger_engine_in_layout_and_footer() {
    let page = base_layout("Scroll Test", "<section data-reveal=\"up\">Body</section>");
    assert!(page.contains("family=Geist"));
    assert!(page.contains("function toggleTheme()"));
    assert!(page.contains("dark:bg-[#08080a]"));
    assert!(page.contains("bg-[#f7f7f5]"));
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
    assert!(footer_html.contains(r#"data-footer-layer="back""#));
    assert!(footer_html.contains(r#"data-footer-layer="mid""#));
    assert!(footer_html.contains("data-footer-watermark"));
    assert!(!footer_html.contains("crowd-char-sway"));
    assert!(!footer_html.contains("<script"));
}

#[test]
fn test_project_blueprint_uses_dynamic_escaped_stack_and_inspector() {
    let cli_project = Project {
        id: 2,
        title: "CLI Tool".to_string(),
        description: "Fast CLI".to_string(),
        tech_stack: vec!["Rust".to_string(), "Tokio".to_string()],
    };
    let cli_html = project_card_component(&cli_project);
    assert!(cli_html.contains("RUST - TOKIO"));
    assert!(!cli_html.contains("RUST - AXUM"));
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
    let navbar_html = render_navbar();
    assert!(!navbar_html.contains("<script"));
    assert!(!navbar_html.contains("addEventListener"));

    let footer_html = render_footer();
    assert!(!footer_html.contains("<script"));

    let page = base_layout("DRY", "<div>Test</div>");
    assert_eq!(page.matches("function toggleNavMenu").count(), 1);
    assert_eq!(page.matches("function toggleAssistant").count(), 1);
    assert_eq!(page.matches("addEventListener('keydown'").count(), 1);

    assert_eq!(
        escape_json("He said \"hi\" \\ line\nend"),
        r#"He said \"hi\" \\ line\nend"#
    );
    assert_eq!(
        escape_html("<script>\"&'</script>"),
        "&lt;script&gt;&quot;&amp;&#39;&lt;/script&gt;"
    );

    // Proa hello-proa multi-target primitives render cleanly
    assert!(proa::render_to_string(Badge::new("PROA")).contains("data-badge"));
    assert!(proa::render_to_string(Button::link("Go", "/")).contains("data-button"));
    assert!(proa::render_to_string(Card {
        eyebrow: "E",
        title: "T",
        body: "B",
        class: None,
    })
    .contains("data-card"));
}

#[test]
fn test_all_local_projects_present_and_classified() {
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
        assert!(
            titles.contains(&expected),
            "Missing local project: {expected}"
        );
    }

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
    let store = ProjectStore::new();
    let html = render_home_page(&store.find_all());

    assert!(html.contains("data-spring-bench"));
    assert!(html.contains("Animato RK4 Bench"));
    assert!(html.contains("Tech stack station"));
    assert!(html.contains("data-bench-skill"));
    for stop in [
        "Axum - Laravel",
        "Flutter - Tailwind",
        "PostgreSQL - Redis",
        "ONNX - PyTorch",
    ] {
        assert!(
            html.contains(stop),
            "Missing tech-stack station stop: {stop}"
        );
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
    assert!(html.contains("filterProjects('rust')"));
    assert!(html.contains("Local Builds Index"));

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
        assert!(
            html.contains(name),
            "Homepage missing local project: {name}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn test_http_routes_media_assets_and_security_boundary() {
    let app = test_app();

    let res = send(&app, req_get("/")).await;
    assert_eq!(res.status(), StatusCode::OK);
    let html = body_text(res).await;
    assert!(html.contains("core_banking_system"));
    assert!(!html.contains("/assets/animato/"));

    let res = send(&app, req_get("/api/projects/1")).await;
    assert_eq!(res.status(), StatusCode::OK);
    let json = body_text(res).await;
    assert!(json.contains(r#""title":"core_banking_system""#));
    assert!(json.contains(r#""domain":"rust""#));
    assert!(json.contains(r#""tech_stack":["Rust","Axum","WASM","PostgreSQL"]"#));

    let res = send(&app, req_get("/api/projects/999")).await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);

    let res = send(&app, req_get("/assets/images/portrait.png")).await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()[header::CONTENT_TYPE], "image/png");
    let png = body_bytes(res).await;
    assert!(png.len() > 1000);
    assert_eq!(&png[0..4], b"\x89PNG");

    for bad in [
        "/assets/animato/lugata_animato.js",
        "/assets/animato/lugata_animato_bg.wasm",
        "/assets/images/..%2F..%2FCargo.toml",
        "/assets/images/unknown.png",
    ] {
        let res = send(&app, req_get(bad)).await;
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "Must reject {bad}");
    }

    let root = env!("CARGO_MANIFEST_DIR");
    assert!(!std::path::Path::new(&format!("{root}/animato-engine")).exists());
    assert!(!std::path::Path::new(&format!("{root}/scripts")).exists());
    assert!(!std::path::Path::new(&format!("{root}/storage/public/animato")).exists());
}

#[test]
fn test_cargo_toml_matches_hello_proa_dependency_lock() {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("read Cargo.toml");
    let deps_block = manifest
        .split("[dependencies]")
        .nth(1)
        .and_then(|s| s.split("[dev-dependencies]").next())
        .expect("[dependencies] section");
    let dep_names: Vec<&str> = deps_block
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with('['))
        .filter_map(|l| l.split_once('=').map(|(k, _)| k.trim()))
        .collect();
    assert_eq!(
        dep_names,
        vec![
            "proa",
            "anyhow",
            "axum",
            "sqlx",
            "dotenvy",
            "serde",
            "thiserror",
            "tokio",
            "tower-http",
            "tracing",
            "tracing-subscriber",
        ]
    );
    assert!(manifest.contains("tls-rustls-ring-webpki"));
    assert!(manifest.contains("migrate"));

    let dev_block = manifest
        .split("[dev-dependencies]")
        .nth(1)
        .and_then(|s| s.split("[profile.").next())
        .expect("[dev-dependencies] section");
    let dev_names: Vec<&str> = dev_block
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with('['))
        .filter_map(|l| l.split_once('=').map(|(k, _)| k.trim()))
        .collect();
    assert_eq!(dev_names, vec!["http-body-util", "tower"]);

    for forbidden_extra in [
        "tokio-postgres",
        "postgres",
        "deadpool",
        "sha2",
        "md5",
        "base64",
        "serde_json",
    ] {
        assert!(
            !dep_names.contains(&forbidden_extra) && !dev_names.contains(&forbidden_extra),
            "Cargo.toml must stay locked to configured crates without adding {forbidden_extra}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn test_proa_framework_headers_health_robots_and_csrf() {
    let app = test_app();

    for path in ["/", "/projects", "/manage"] {
        let res = send(&app, req_get(path)).await;
        assert_eq!(res.status(), StatusCode::OK, "SSR path {path}");
        assert_eq!(res.headers()["x-content-type-options"], "nosniff");
        assert_eq!(res.headers()["x-frame-options"], "DENY");
        assert!(res.headers().contains_key("referrer-policy"));
    }

    let health = send(&app, req_get("/healthz")).await;
    assert_eq!(health.status(), StatusCode::OK);
    let health_body = body_text(health).await;
    assert!(health_body.contains(r#""status":"ok""#));
    assert!(health_body.contains(r#""database":"memory-fallback""#));

    let ready = send(&app, req_get("/readyz")).await;
    assert_eq!(ready.status(), StatusCode::OK);

    let robots_res = send(&app, req_get("/robots.txt")).await;
    assert_eq!(robots_res.status(), StatusCode::OK);
    let robots = body_text(robots_res).await;
    assert!(robots.contains("Allow: /"));
    assert!(robots.contains("Disallow: /manage"));

    let md_res = send(&app, req_get("/portfolio.md")).await;
    assert_eq!(md_res.status(), StatusCode::OK);
    assert!(md_res.headers()[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .contains("text/markdown"));
    let md = body_text(md_res).await;
    assert!(md.contains("# Dauw Bastha FL"));
    assert!(md.contains("core_banking_system"));

    // Cross-origin CSRF POST rejected by Proa FrameworkBuilder
    let csrf_res = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/auth/logout")
            .header("sec-fetch-site", "cross-site")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(csrf_res.status(), StatusCode::FORBIDDEN);
}

#[tokio::test(flavor = "multi_thread")]
async fn test_projects_catalog_http_and_motion_regressions() {
    let store = ProjectStore::new();
    let home = render_home_page(&store.find_all());

    assert!(home.contains("class JsRk4Spring"));
    assert!(!home.contains("/assets/animato/"));
    assert!(home.contains("@media (min-width: 768px) {"));
    assert!(!home.contains("(min-width: 768px) and (prefers-reduced-motion: no-preference)"));
    assert!(home.contains("clearHeroStyles()"));
    assert!(!home.contains("const isPinnedHero = !reducedMotion"));
    assert!(!home.contains("if (reduced.matches)"));
    assert!(!home.contains("guideRod.innerHTML"));
    assert!(home.contains("setPointerCapture"));
    assert!(home.contains("touch-action: pan-y"));
    assert!(home.contains("hitTopWall"));
    assert!(home.contains("hitBottomWall"));
    assert!(home.contains("data-flagship-grid"));
    assert!(home.contains("data-archive-section"));
    assert!(home.contains(r#"data-nav-section="motion""#));

    let app = test_app();
    let res = send(&app, req_get("/projects")).await;
    assert_eq!(res.status(), StatusCode::OK);
    let body = body_text(res).await;
    assert!(body.contains("Featured Projects"));
    assert!(body.contains("AutoPasFoto"));
    assert!(body.contains("aria-expanded=\"false\""));

    let api_res = send(&app, req_get("/api/projects")).await;
    assert_eq!(api_res.status(), StatusCode::OK);
    let json = body_text(api_res).await;
    assert!(json.starts_with('[') && json.ends_with(']'));
    assert!(json.contains("core_banking_system"));
    assert!(json.contains("Mobile Engine Review CV"));
    assert!(json.contains("Gemini"));
}

#[test]
fn test_navbar_cuberto_side_drawer_structure() {
    let html = render_navbar();
    let btn_pos = html.find("id=\"nav-dots-btn\"").unwrap();
    let header_end = html.find("</header>").unwrap();
    let btn_slice = &html[btn_pos..header_end];
    assert_eq!(btn_slice.matches("<line ").count(), 3);
    assert!(!btn_slice.contains("<circle"));

    let backdrop_pos = html.find("id=\"nav-drawer-backdrop\"").unwrap();
    let drawer_pos = html.find("id=\"nav-dots-menu\"").unwrap();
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
    assert!(html.contains("nav-drawer-open"));

    let engine = motion::motion_script();
    assert!(engine.contains("nav-drawer-backdrop"));
    assert!(engine.contains("nav-drawer-open"));
    assert!(engine.contains("nav-drawer-close"));
}

#[test]
fn test_pdf_portfolio_projects_and_fullstack_domains() {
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
        assert!(
            titles.contains(&expected),
            "Missing PDF project: {expected}"
        );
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

#[tokio::test(flavor = "multi_thread")]
async fn test_softcoded_animation_management_api_and_manage_page() {
    let app = test_app();
    let cfg = Config::load();

    let home_html = body_text(send(&app, req_get("/")).await).await;
    assert!(home_html.contains("FULLSTACK"));
    assert!(home_html.contains("DEVELOPER"));
    assert!(home_html.contains("Dauw Bastha FL"));
    assert!(home_html.contains("motion-studio-drawer"));

    let unauth_manage = send(&app, req_get("/manage")).await;
    assert_eq!(unauth_manage.status(), StatusCode::OK);
    let unauth_html = body_text(unauth_manage).await;
    assert!(unauth_html.contains("Sign in as root"));
    assert!(!unauth_html.contains("Motion &amp; Portfolio Manager"));

    let unauth_post = send(&app, req_post("/api/animations", r#"{"scroll_k":260}"#)).await;
    assert_eq!(unauth_post.status(), StatusCode::UNAUTHORIZED);

    let bad_login = send(
        &app,
        req_post(
            "/api/auth/login",
            r#"{"username":"admin","password":"wrong"}"#,
        ),
    )
    .await;
    assert_eq!(bad_login.status(), StatusCode::UNAUTHORIZED);

    let cookie_val = login_root_cookie(&app, &cfg).await;

    let manage_res = send(
        &app,
        Request::builder()
            .uri("/manage")
            .header(header::COOKIE, &cookie_val)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(manage_res.status(), StatusCode::OK);
    let manage_html = body_text(manage_res).await;
    assert!(manage_html.contains("Motion &amp; Portfolio Manager"));
    assert!(manage_html.contains("data-osc-path"));
    assert!(manage_html.contains("Mosiga App"));

    let upd_res = send(
        &app,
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
    .await;
    assert_eq!(upd_res.status(), StatusCode::OK);

    let anim_json = body_text(send(&app, req_get("/api/animations")).await).await;
    assert!(anim_json.contains("260.00"));
    assert!(anim_json.contains("540.0"));

    let preset_res = send(
        &app,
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
    .await;
    assert_eq!(preset_res.status(), StatusCode::OK);
    let preset_json = body_text(preset_res).await;
    assert!(preset_json.contains("hyper-elastic"));
    assert!(preset_json.contains("Hyper Elastic"));

    let create_proj = send(
        &app,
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
    .await;
    assert_eq!(create_proj.status(), StatusCode::CREATED);

    let del_proj = send(
        &app,
        Request::builder()
            .method("DELETE")
            .uri("/api/projects/27")
            .header(header::COOKIE, &cookie_val)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(del_proj.status(), StatusCode::OK);

    let logout_res = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/auth/logout")
            .header(header::COOKIE, &cookie_val)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(logout_res.status(), StatusCode::OK);

    let post_logout = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/animations")
            .header(header::COOKIE, &cookie_val)
            .body(Body::from(r#"{"scroll_k":140}"#))
            .unwrap(),
    )
    .await;
    assert_eq!(post_logout.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test(flavor = "multi_thread")]
async fn test_customizable_images_upload_and_serving() {
    let cfg = Config::load();
    let app = test_app();
    let cookie_val = login_root_cookie(&app, &cfg).await;

    let unauth_upload = send(
        &app,
        req_post("/api/images/upload/project-15", b"x".to_vec()),
    )
    .await;
    assert_eq!(unauth_upload.status(), StatusCode::UNAUTHORIZED);

    let portrait_res = send(&app, req_get("/assets/images/portrait.png")).await;
    assert_eq!(portrait_res.status(), StatusCode::OK);
    assert_eq!(portrait_res.headers()[header::CONTENT_TYPE], "image/png");
    assert!(body_bytes(portrait_res)
        .await
        .starts_with(b"\x89PNG\r\n\x1a\n"));

    let traversal = send(&app, req_get("/assets/images/..%2F..%2FCargo.toml")).await;
    assert_eq!(traversal.status(), StatusCode::NOT_FOUND);

    let bad_upload = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/images/upload/project-15")
            .header(header::COOKIE, &cookie_val)
            .body(Body::from("not-an-image"))
            .unwrap(),
    )
    .await;
    assert_eq!(bad_upload.status(), StatusCode::BAD_REQUEST);

    let tiny_png: Vec<u8> = vec![
        0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, b'I', b'H', b'D',
        b'R', 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x00, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82,
    ];
    let upload_res = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/images/upload/project-15")
            .header(header::COOKIE, &cookie_val)
            .body(Body::from(tiny_png))
            .unwrap(),
    )
    .await;
    assert_eq!(upload_res.status(), StatusCode::OK);

    let served_custom = send(&app, req_get("/assets/images/project-15.png")).await;
    assert_eq!(served_custom.status(), StatusCode::OK);

    let proj15_json = body_text(send(&app, req_get("/api/projects/15")).await).await;
    assert!(proj15_json.contains(r#""image_url":"/assets/images/project-15.png""#));

    let home_html = body_text(send(&app, req_get("/")).await).await;
    assert!(home_html.contains(r#"id="hero-portrait-img""#));
    assert!(home_html.contains(r#"src="/assets/images/project-15.png""#));

    let unsafe_prof = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/profile")
            .header(header::COOKIE, &cookie_val)
            .body(Body::from(
                r#"{"avatar_url":"javascript:alert(1)","avatar_filter":"full-color"}"#,
            ))
            .unwrap(),
    )
    .await;
    let prof_json = body_text(unsafe_prof).await;
    assert!(!prof_json.contains("javascript:alert"));
    assert!(prof_json.contains("/assets/images/portrait.png"));
    assert!(prof_json.contains(r#""avatar_filter":"full-color""#));

    let _ = std::fs::remove_file("storage/public/images/project-15.png");
}

#[test]
fn test_w_full_animated_footer_and_fullstack_experience_focus() {
    let footer_html = render_footer();
    assert!(!footer_html.contains("max-w-[1120px]"));
    assert!(!footer_html.contains("max-w-[1440px]"));
    assert!(!footer_html.contains("footer-marquee-track"));
    assert!(footer_html.contains("footer-watermark-float"));
    assert!(footer_html.contains("footer-roll-link"));
    assert!(footer_html.contains("footer-offscreen"));
    assert!(footer_html.contains("data-footer-curtain"));
    assert!(footer_html.contains("data-footer-clock"));
    assert!(footer_html.contains("data-magnetic-btn"));
    assert!(footer_html.contains("data-footer-game"));
    assert!(!footer_html.contains("STACK SLASH - &phi;"));
    assert!(footer_html.contains("prefers-reduced-motion"));
    assert!(footer_html.contains("Fullstack Developer"));
    assert!(footer_html.contains("Rust (Proa, Loco, Axum)"));
    assert!(footer_html.contains("Laravel"));
    assert!(footer_html.contains("Flutter"));
    assert!(!footer_html.contains("Core Banking System"));
    assert!(!footer_html.contains("Surasari Jemput Bola"));
    assert!(!footer_html.contains("Document Template Engine"));
    assert!(footer_html.contains("lugata.ata@gmail.com"));
    assert!(!footer_html.contains("ata@lugata.dev"));

    let home = render_home_page(&ProjectStore::new().find_all());
    assert!(home.contains("Systems<br>Architecture."));
    assert!(home.contains("Rust (Proa, Loco, Axum)"));
    assert!(home.contains("Laravel"));
    assert!(home.contains("Flutter"));
    assert!(!home.contains("Core Banking System"));
    assert!(!home.contains("Document Template Engine"));
    assert!(home.contains("lugata.ata@gmail.com"));
    assert!(home.contains("Backend Frameworks"));
    assert!(home.contains("Proa"));
    assert!(home.contains("Loco"));
    assert!(home.contains("Axum"));
    assert!(home.contains("Tailwind CSS"));
    assert!(!text::FOOTER_COPYRIGHT.contains("Animato"));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_customizable_site_texts_and_menu_tabs_management() {
    let cfg = Config::load();
    let app = test_app();

    for uri in ["/api/texts", "/api/texts/reset"] {
        let res = send(&app, req_post(uri, r#"{"nav.home":"X"}"#)).await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "Must guard {uri}");
    }

    let get_res = send(&app, req_get("/api/texts")).await;
    assert_eq!(get_res.status(), StatusCode::OK);
    let get_json = body_text(get_res).await;
    for expected in [
        r#""nav.home":"Home""#,
        r#""tab.filter_rust":"Rust""#,
        r#""tab.stop_0":"Rust - Proa - Loco - Axum""#,
        r#""tab.manage_theme":"Theme Colors""#,
        r#""tab.manage_texts":"Texts & Menu Tabs""#,
        r##""theme.dark_bg":"#08080a""##,
        r#""footer.see_you":"See you around.""#,
    ] {
        assert!(
            get_json.contains(expected),
            "Missing in /api/texts: {expected}"
        );
    }

    let initial_home = body_text(send(&app, req_get("/")).await).await;
    assert!(initial_home.contains(r#"<style id="softcode-theme-vars">"#));
    assert!(initial_home.contains("--theme-dark-bg:#08080a;"));
    assert!(!initial_home.contains(r#"data-manage-panel="theme""#));
    assert!(!initial_home.contains(r#"data-theme-color-picker="theme.dark_bg""#));
    assert!(!initial_home.contains(r#"id="adobe-color-wheel""#));

    let cookie_val = login_root_cookie(&app, &cfg).await;

    let manage_html = body_text(
        send(
            &app,
            Request::builder()
                .method("GET")
                .uri("/manage")
                .header(header::COOKIE, &cookie_val)
                .body(Body::empty())
                .unwrap(),
        )
        .await,
    )
    .await;
    assert!(manage_html.contains(r#"data-manage-panel="theme""#));
    assert!(manage_html.contains(r#"data-theme-color-picker="theme.dark_bg""#));
    assert!(manage_html.contains(r#"id="adobe-color-wheel""#));
    assert!(manage_html.contains(r#"data-harmony-rule="analogous""#));
    assert!(manage_html.contains(r#"data-harmony-rule="golden-phi""#));
    assert!(manage_html.contains(r#"id="theme-live-preview""#));
    assert!(manage_html.contains(r#"id="theme-swatch-strip""#));

    let upd_res = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/texts")
            .header(header::COOKIE, &cookie_val)
            .body(Body::from(
                r##"{"nav.home":"Beranda","nav.projects":"Karya","tab.filter_rust":"Rust Core","tab.stop_0":"Rust · Axum","bench.heading":"Sistem\nUtama.","stack.col1_tags":"Axum*, Hyper*","footer.see_you":"Sampai jumpa.","hero.eyebrow":"<img src=x onerror=alert(1)>","theme.dark_bg":"#090D16","theme.light_accent":"red;}body{display:none"}"##,
            ))
            .unwrap(),
    )
    .await;
    assert_eq!(upd_res.status(), StatusCode::OK);

    let home_html = body_text(send(&app, req_get("/")).await).await;
    for expected in [
        "Beranda",
        "Karya",
        "Rust Core",
        "Rust · Axum",
        "Sistem<br>Utama.",
        "Hyper",
        "Sampai jumpa.",
        "&lt;img src=x onerror=alert(1)&gt;",
        "--theme-dark-bg:#090d16;",
        "--theme-light-accent:#0a0a0c;",
    ] {
        assert!(
            home_html.contains(expected),
            "SSR / missing customized copy: {expected}"
        );
    }
    assert!(!home_html.contains("<img src=x onerror=alert(1)>"));
    assert!(!home_html.contains("body{display:none"));

    let proj_html = body_text(send(&app, req_get("/projects")).await).await;
    assert!(proj_html.contains("Beranda"));
    assert!(proj_html.contains("Rust Core"));

    let reset_res = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/texts/reset")
            .header(header::COOKIE, &cookie_val)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(reset_res.status(), StatusCode::OK);

    let restored_home = body_text(send(&app, req_get("/")).await).await;
    assert!(restored_home.contains("Systems<br>Architecture."));
    assert!(restored_home.contains("See you around."));
    assert!(restored_home.contains(">Home<"));
}

#[test]
fn test_hello_proa_architecture_layout() {
    let root = env!("CARGO_MANIFEST_DIR");

    for rel in [
        "proa.config.rs",
        "proa.lock.json",
        ".github/workflows/ci.yml",
        "styles/input.css",
        "styles/starter.css",
        "public/favicon.svg",
        "public/styles.css",
        "src/main.rs",
        "src/lib.rs",
        "src/app.rs",
        "src/config.rs",
        "src/error.rs",
        "src/routes.rs",
        "src/static_assets.rs",
        "src/db/mod.rs",
        "src/db/repo.rs",
        "src/layouts/mod.rs",
        "src/layouts/root.rs",
        "src/components/mod.rs",
        "src/components/badge/mod.rs",
        "src/components/button/mod.rs",
        "src/components/card/mod.rs",
        "src/components/navbar.rs",
        "src/components/footer.rs",
        "src/components/motion.rs",
        "src/pages/mod.rs",
        "src/pages/home.rs",
        "src/pages/projects.rs",
        "src/pages/manage.rs",
        "src/endpoints/mod.rs",
        "src/endpoints/health.rs",
        "src/endpoints/auth.rs",
        "src/endpoints/projects.rs",
        "src/endpoints/users.rs",
        "src/endpoints/animations.rs",
        "src/endpoints/texts.rs",
        "src/endpoints/media.rs",
        "src/models/mod.rs",
        "src/models/copy.rs",
        "src/models/json.rs",
        "src/models/project.rs",
        "src/models/studio.rs",
        "src/models/text.rs",
        "src/models/user.rs",
        "database/migrations/0006_create_studio_global_table.sql",
    ] {
        assert!(
            std::path::Path::new(&format!("{root}/{rel}")).exists(),
            "Missing hello-proa/DB architecture file: {rel}"
        );
    }

    let snap = default_snapshot();
    let projs = ProjectStore::new().find_all();
    let html = render_manage_page(&snap, &projs, &std::collections::HashMap::new());
    assert!(html.contains("1. Live Animato Physics (Softcode)"));
    assert!(html.contains("4. Site Texts &amp; Menu Tabs Customizer"));
    assert!(html.contains("5. Add Project to DB"));
    assert!(html.contains("6. Portrait &amp; Media Customizer"));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_research_credentials_and_https_url_sanitization() {
    use portfolio_api::models::copy::sanitize_https_url;

    assert_eq!(
        sanitize_https_url("  https://www.dicoding.com/certificates/12345  ").as_deref(),
        Some("https://www.dicoding.com/certificates/12345")
    );
    for bad in [
        "javascript:alert(1)",
        "http://insecure.example/cert",
        "data:text/html,<script>alert(1)</script>",
        "https://bad.example/\"onclick=\"alert(1)",
        "https://",
        "",
    ] {
        assert!(sanitize_https_url(bad).is_none(), "Must reject: {bad}");
    }

    let cfg = Config::load();
    let app = test_app();
    let home = body_text(send(&app, req_get("/")).await).await;
    for expected in [
        r#"id="credentials""#,
        "10.53567/spirit.v15i1.279",
        "Google Play Academy Study Jams",
        "Google Play Store Listing Certificate",
        "https://www.credential.net/82864fbc-6c83-40c7-815c-5ee8832ba679#acc.X3K19lAh",
        "Top Project - Juara Android 2024 (Google Nest 2 Winner)",
        "Python GAN",
        "Google IT Support Specialist",
        "https://www.coursera.org/account/accomplishments/specialization/certificate/YQC5LPUHLTAH",
        "Google Data Analytics",
        "https://www.coursera.org/account/accomplishments/specialization/certificate/C4V4R3RH7FVC",
        "https://contentguardian-ai.web.app/",
        "https://github.com/lugata",
        "Work In Tech",
    ] {
        assert!(
            home.contains(expected),
            "Missing credential content: {expected}"
        );
    }
    assert!(!home.contains("Best Graduate"));
    assert!(!home.contains("3.84"));
    assert!(!home.contains("SEVIMA"));
    assert!(!home.contains("SEMESTA"));

    let cookie_val = login_root_cookie(&app, &cfg).await;
    let upd = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/texts")
            .header(header::COOKIE, &cookie_val)
            .body(Body::from(
                r#"{"social.linkedin_url":"https://www.linkedin.com/in/dauwbastha","cred.c1_url":"javascript:alert(1)","cred.c5_title":"Belajar Dasar Rust","cred.c5_issuer":"Dicoding","cred.c5_meta":"Credential ID ABC123","cred.c5_url":"https://www.dicoding.com/certificates/ABC123","cred.c3_url":""}"#,
            ))
            .unwrap(),
    )
    .await;
    assert_eq!(upd.status(), StatusCode::OK);

    let updated_home = body_text(send(&app, req_get("/")).await).await;
    assert!(updated_home.contains("https://www.linkedin.com/in/dauwbastha"));
    assert!(updated_home.contains("Belajar Dasar Rust"));
    assert!(updated_home.contains("https://www.dicoding.com/certificates/ABC123"));
    assert!(!updated_home.contains("javascript:alert(1)"));
    assert!(updated_home
        .contains("https://www.credential.net/82864fbc-6c83-40c7-815c-5ee8832ba679#acc.X3K19lAh"));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_ask_lugata_mini_rag_context_and_safety() {
    let cfg = Config::load();
    let app = test_app();

    let ctx_res = send(&app, req_get("/api/ask/context")).await;
    assert_eq!(ctx_res.status(), StatusCode::OK);
    let ctx_body = body_text(ctx_res).await;
    assert!(!ctx_body.contains("huggingface.co"));
    for needle in [
        r#""engine":"rust-wasm-micro-lm""#,
        r#""passages_tsv":"#,
        "Dauw Bastha",
        "10.53567/spirit.v15i1.279",
        "YQC5LPUHLTAH",
        "C4V4R3RH7FVC",
        "https://www.credential.net/82864fbc-6c83-40c7-815c-5ee8832ba679#acc.X3K19lAh",
        "Bening App",
        "Google Nest 2",
        "Python GAN",
        "Proa",
        "Loco",
        "Axum",
    ] {
        assert!(
            ctx_body.contains(needle),
            "Missing {needle} in /api/ask/context body"
        );
    }

    let cookie_val = login_root_cookie(&app, &cfg).await;
    let upd = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/texts")
            .header(header::COOKIE, &cookie_val)
            .body(Body::from(
                r#"{"cred.c5_title":"Live Managed Security Audit","cred.c5_url":"javascript:alert(1)"}"#,
            ))
            .unwrap(),
    )
    .await;
    assert_eq!(upd.status(), StatusCode::OK);

    let live_ctx_res = send(&app, req_get("/api/ask/context")).await;
    assert_eq!(live_ctx_res.status(), StatusCode::OK);
    let live_ctx_body = body_text(live_ctx_res).await;
    assert!(live_ctx_body.contains("Live Managed Security Audit"));
    assert!(!live_ctx_body.contains("javascript:alert(1)"));

    let worker_res = send(&app, req_get("/static/ask-llm-worker.js")).await;
    assert_eq!(worker_res.status(), StatusCode::OK);
    let worker_body = body_text(worker_res).await;
    assert!(worker_body.contains("LugataMicroLm"));
    assert!(!worker_body.contains("/static/wasm/"));
    assert!(!worker_body.contains("huggingface.co"));

    let wasm_js_res = send(&app, req_get("/static/wasm/lugata_llm.js")).await;
    assert_eq!(wasm_js_res.status(), StatusCode::OK);
    let wasm_js_body = body_text(wasm_js_res).await;
    assert!(!wasm_js_body.contains("lugata_llm.d.ts"));
    assert!(!wasm_js_body.contains("lugata_llm_bg.wasm"));

    let wasm_bin_res = send(&app, req_get("/static/wasm/lugata_llm_bg.wasm")).await;
    assert_eq!(wasm_bin_res.status(), StatusCode::OK);
    let wasm_bytes = body_bytes(wasm_bin_res).await;
    assert!(
        wasm_bytes.starts_with(b"\0asm"),
        "Invalid WASM binary header"
    );
    assert!(
        wasm_bytes.len() < 120_000,
        "WASM binary must stay compact (<120KB), got {} bytes",
        wasm_bytes.len()
    );

    let home_html = body_text(send(&app, req_get("/")).await).await;
    assert!(home_html.contains("data-llm-worker="));
    assert!(home_html.contains("data-llm-js="));
    assert!(home_html.contains("data-llm-wasm="));
    assert!(home_html.contains("Rust WASM"));
    assert!(!home_html.contains("fallbackPresetText"));

    let env_example = std::fs::read_to_string(".env.example").expect("read .env.example");
    assert!(!env_example.contains("LLM_HOST"));
    assert!(!env_example.contains("LLM_PORT"));
    assert!(env_example.contains("GA_MEASUREMENT_ID="));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_analytics_tracking_ask_chat_logging_ga4_and_root_guard() {
    use portfolio_api::models::copy::sanitize_ga_measurement_id;

    assert!(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/database/migrations/0008_create_analytics_and_chat_logs.sql"
    ))
    .exists());
    assert_eq!(
        sanitize_ga_measurement_id(" g-lugata2026 ").as_deref(),
        Some("G-LUGATA2026")
    );
    for bad in ["", "UA-12345-1", "G-SHORT", "G-<script>", "G-ABC DEF12"] {
        assert!(
            sanitize_ga_measurement_id(bad).is_none(),
            "Must reject {bad}"
        );
    }

    let cfg = Config::load();
    let app = test_app();

    assert_eq!(
        send(&app, req_get("/api/analytics/dashboard"))
            .await
            .status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        send(
            &app,
            req_post(
                "/api/analytics/ga",
                r#"{"ga_measurement_id":"G-LUGATA2026"}"#
            )
        )
        .await
        .status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        send(&app, req_post("/api/analytics/clear", ""))
            .await
            .status(),
        StatusCode::UNAUTHORIZED
    );

    // Reject oversized (>8KB), invalid event_type, /manage tracking, and cross-site CSRF
    let big_payload = format!(
        r#"{{"visitor_id":"v_big","event_type":"pageview","path":"/","meta":"{}"}}"#,
        "x".repeat(9000)
    );
    assert_eq!(
        send(&app, req_post("/api/analytics/event", big_payload))
            .await
            .status(),
        StatusCode::PAYLOAD_TOO_LARGE
    );
    assert_eq!(
        send(
            &app,
            req_post(
                "/api/analytics/event",
                r#"{"visitor_id":"v_1","event_type":"evil_evt","path":"/"}"#,
            )
        )
        .await
        .status(),
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        send(
            &app,
            req_post(
                "/api/analytics/event",
                r#"{"visitor_id":"v_1","event_type":"pageview","path":"/manage"}"#,
            )
        )
        .await
        .status(),
        StatusCode::BAD_REQUEST
    );
    let csrf_res = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/analytics/event")
            .header("sec-fetch-site", "cross-site")
            .body(Body::from(
                r#"{"visitor_id":"v_1","event_type":"pageview","path":"/"}"#,
            ))
            .unwrap(),
    )
    .await;
    assert_eq!(csrf_res.status(), StatusCode::FORBIDDEN);

    // Record visitor 1 telemetry + Ask Lugata transcript with XSS attempt
    for payload in [
        r#"{"visitor_id":"v_one","session_id":"s_one","event_type":"pageview","path":"/","section":"top","scroll_pct":10,"device":"desktop"}"#,
        r#"{"visitor_id":"v_one","session_id":"s_one","event_type":"scroll","path":"/","section":"projects","scroll_pct":50,"device":"desktop","meta":"milestone:50%"}"#,
        r#"{"visitor_id":"v_one","session_id":"s_one","event_type":"section_dwell","path":"/","section":"credentials","scroll_pct":75,"duration_ms":14500,"device":"desktop"}"#,
        r#"{"visitor_id":"v_one","session_id":"s_one","event_type":"ask_chat","path":"/","section":"contact","scroll_pct":95,"device":"desktop","prompt":"skripsi anda? <script>alert(1)</script>","reply":"Bening App di Juara Android 2024","engine":"rust-wasm-micro-lm","latency_ms":12}"#,
        r#"{"visitor_id":"v_two","session_id":"s_two","event_type":"pageview","path":"/projects","section":"top","scroll_pct":40,"device":"mobile"}"#,
    ] {
        let res = send(&app, req_post("/api/analytics/event", payload)).await;
        assert_eq!(
            res.status(),
            StatusCode::ACCEPTED,
            "Failed payload: {payload}"
        );
    }

    let cookie_val = login_root_cookie(&app, &cfg).await;
    let dash_res = send(
        &app,
        Request::builder()
            .uri("/api/analytics/dashboard")
            .header(header::COOKIE, &cookie_val)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(dash_res.status(), StatusCode::OK);
    let dash_json = body_text(dash_res).await;
    for expected in [
        r#""unique_visitors":2"#,
        r#""total_visits":2"#,
        r#""total_pageviews":2"#,
        r#""total_chats":1"#,
        r#""section":"credentials""#,
        r#""total_dwell_ms":14500"#,
        "Bening App di Juara Android 2024",
    ] {
        assert!(
            dash_json.contains(expected),
            "Missing {expected} in dashboard JSON: {dash_json}"
        );
    }

    // Verify /manage SSR escapes logged prompt & hides XSS
    let manage_res = send(
        &app,
        Request::builder()
            .uri("/manage")
            .header(header::COOKIE, &cookie_val)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(manage_res.status(), StatusCode::OK);
    let manage_html = body_text(manage_res).await;
    assert!(manage_html.contains("data-manage-panel=\"analytics\""));
    assert!(manage_html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(!manage_html.contains("skripsi anda? <script>alert(1)</script>"));
    assert!(!manage_html.contains("googletagmanager.com/gtag/js"));

    // Configure GA4 Measurement ID via root endpoint
    let bad_ga = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/analytics/ga")
            .header(header::COOKIE, &cookie_val)
            .body(Body::from(r#"{"ga_measurement_id":"G-BAD<script>"}"#))
            .unwrap(),
    )
    .await;
    assert_eq!(bad_ga.status(), StatusCode::BAD_REQUEST);

    let ok_ga = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/analytics/ga")
            .header(header::COOKIE, &cookie_val)
            .body(Body::from(r#"{"ga_measurement_id":"g-lugata2026"}"#))
            .unwrap(),
    )
    .await;
    assert_eq!(ok_ga.status(), StatusCode::OK);
    let ok_ga_body = body_text(ok_ga).await;
    assert!(ok_ga_body.contains(r#""ga_measurement_id":"G-LUGATA2026""#));
    assert!(ok_ga_body.contains(r#""active":true"#));

    let home_html = body_text(send(&app, req_get("/")).await).await;
    assert!(home_html.contains("https://www.googletagmanager.com/gtag/js?id=G-LUGATA2026"));
    let projects_html = body_text(send(&app, req_get("/projects")).await).await;
    assert!(projects_html.contains("https://www.googletagmanager.com/gtag/js?id=G-LUGATA2026"));
    let manage_after_ga = body_text(
        send(
            &app,
            Request::builder()
                .uri("/manage")
                .header(header::COOKIE, &cookie_val)
                .body(Body::empty())
                .unwrap(),
        )
        .await,
    )
    .await;
    assert!(!manage_after_ga.contains("googletagmanager.com/gtag/js"));

    // Clear GA4 & analytics logs
    let clear_ga = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/analytics/ga")
            .header(header::COOKIE, &cookie_val)
            .body(Body::from(r#"{"ga_measurement_id":""}"#))
            .unwrap(),
    )
    .await;
    assert_eq!(clear_ga.status(), StatusCode::OK);
    let home_cleared = body_text(send(&app, req_get("/")).await).await;
    assert!(!home_cleared.contains("googletagmanager.com/gtag/js"));

    let clear_logs = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/analytics/clear")
            .header(header::COOKIE, &cookie_val)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(clear_logs.status(), StatusCode::OK);
    let dash_after_clear = body_text(
        send(
            &app,
            Request::builder()
                .uri("/api/analytics/dashboard")
                .header(header::COOKIE, &cookie_val)
                .body(Body::empty())
                .unwrap(),
        )
        .await,
    )
    .await;
    assert!(dash_after_clear.contains(r#""unique_visitors":0"#));
    assert!(dash_after_clear.contains(r#""total_chats":0"#));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_lets_talk_contact_inbox_persistence_and_notifications() {
    let cfg = Config::load();
    let app = test_app();

    assert_eq!(
        send(&app, req_get("/api/contact")).await.status(),
        StatusCode::UNAUTHORIZED
    );

    assert_eq!(
        send(
            &app,
            req_post(
                "/api/contact",
                r#"{"name":"Tester","email":"not-an-email","message":"Hello"}"#,
            )
        )
        .await
        .status(),
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        send(
            &app,
            req_post(
                "/api/contact",
                r#"{"name":"Tester","email":"tester@example.com","message":"   "}"#,
            )
        )
        .await
        .status(),
        StatusCode::BAD_REQUEST
    );

    let created = send(
        &app,
        req_post(
            "/api/contact",
            r#"{"name":"Budi","email":"budi@example.com","message":"Halo, mau diskusi proyek Rust."}"#,
        ),
    )
    .await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let created_body = body_text(created).await;
    assert!(created_body.contains(r#""saved":true"#));
    assert!(created_body.contains(r#""is_read":false"#));

    let cookie_val = login_root_cookie(&app, &cfg).await;

    let inbox_res = send(
        &app,
        Request::builder()
            .uri("/api/contact")
            .header(header::COOKIE, &cookie_val)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(inbox_res.status(), StatusCode::OK);
    let inbox_body = body_text(inbox_res).await;
    assert!(inbox_body.contains(r#""unread_count":1"#));
    assert!(inbox_body.contains("Halo, mau diskusi proyek Rust."));

    let manage_html = body_text(
        send(
            &app,
            Request::builder()
                .uri("/manage")
                .header(header::COOKIE, &cookie_val)
                .body(Body::empty())
                .unwrap(),
        )
        .await,
    )
    .await;
    assert!(manage_html.contains("manage-inbox-panel"));
    assert!(manage_html.contains("data-inbox-badge"));
    assert!(manage_html.contains("manage-inbox-notif"));
    assert!(manage_html.contains("budi@example.com"));

    let mark_read = send(
        &app,
        Request::builder()
            .method("POST")
            .uri("/api/contact/1/read")
            .header(header::COOKIE, &cookie_val)
            .body(Body::from(r#"{"is_read":true}"#))
            .unwrap(),
    )
    .await;
    assert_eq!(mark_read.status(), StatusCode::OK);
    assert!(body_text(mark_read).await.contains(r#""unread_count":0"#));

    let deleted = send(
        &app,
        Request::builder()
            .method("DELETE")
            .uri("/api/contact/1")
            .header(header::COOKIE, &cookie_val)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(deleted.status(), StatusCode::OK);
    let del_body = body_text(deleted).await;
    assert!(del_body.contains(r#""deleted":true"#));
    assert!(del_body.contains(r#""unread_count":0"#));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_doc_template_engine_flagship_links_in_html_api_and_ask() {
    let app = test_app();

    let home_html = body_text(send(&app, req_get("/")).await).await;
    let projects_html = body_text(send(&app, req_get("/projects")).await).await;
    let md_home = body_text(send(&app, req_get("/index.md")).await).await;
    let project_json = body_text(send(&app, req_get("/api/projects/3")).await).await;
    let ask_ctx = body_text(send(&app, req_get("/api/ask/context")).await).await;

    for url in [
        "https://lugata.github.io/doc-template-engine-demo/",
        "https://crates.io/crates/doc-template-engine",
        "https://docs.rs/doc-template-engine",
        "https://github.com/lugata/doc-template-engine",
    ] {
        assert!(home_html.contains(url), "Homepage missing {url}");
        assert!(projects_html.contains(url), "/projects missing {url}");
        assert!(md_home.contains(url), "/index.md missing {url}");
    }

    assert!(project_json.contains(r#""links":"#));
    assert!(project_json.contains("https://lugata.github.io/doc-template-engine-demo/"));
    assert!(ask_ctx.contains("doc-template-engine"));
    assert!(ask_ctx.contains("https://lugata.github.io/doc-template-engine-demo/"));
}

#[tokio::test(flavor = "multi_thread")]
async fn test_seo_root_origin_crawlability_jsonld_sitemap_robots_and_antislop() {
    use portfolio_api::layouts::seo::public_origin_from_site_url;
    use portfolio_api::models::copy::sanitize_google_site_verification;

    assert_eq!(
        sanitize_google_site_verification("  AbC_123-xyz  ").as_deref(),
        Some("AbC_123-xyz")
    );
    for bad in [
        "",
        "bad token",
        "<script>",
        "a\"b",
        "x".repeat(200).as_str(),
    ] {
        assert!(
            sanitize_google_site_verification(bad).is_none(),
            "Must reject invalid GSC token: {bad}"
        );
    }
    assert_eq!(
        public_origin_from_site_url("https://lugata.github.io/portofolio"),
        "https://lugata.github.io"
    );
    assert_eq!(
        public_origin_from_site_url("https://lugata.github.io/"),
        "https://lugata.github.io"
    );

    let mut cfg = Config::load();
    cfg.google_site_verification = "gsc_test_token_123".to_string();
    let app =
        routes::router(AppState::in_memory(cfg), proa::BasePath::new("").unwrap()).expect("router");

    let home = body_text(send(&app, req_get("/")).await).await;
    let projects = body_text(send(&app, req_get("/projects")).await).await;
    let sitemap = body_text(send(&app, req_get("/sitemap.xml")).await).await;
    let robots = body_text(send(&app, req_get("/robots.txt")).await).await;
    let index_md = body_text(send(&app, req_get("/index.md")).await).await;
    let llms_txt = body_text(send(&app, req_get("/llms.txt")).await).await;
    let llms_full = body_text(send(&app, req_get("/llms-full.txt")).await).await;
    let ask_ctx = body_text(send(&app, req_get("/api/ask/context")).await).await;

    // 1. Root origin, titles, meta, GSC verification, favicons, and zero em dashes
    assert!(home.contains(r#"<html lang="en""#));
    assert!(
        home.contains("<title>Dauw Bastha Fiastat Lugata (Lugata) | Fullstack Developer</title>")
    );
    assert!(home.contains(r#"<link rel="canonical" href="https://lugata.github.io/" />"#));
    assert!(
        home.contains(r#"<meta name="google-site-verification" content="gsc_test_token_123" />"#)
    );
    assert!(home.contains(r#"<meta property="og:locale" content="en_US" />"#));
    assert!(home.contains(r#"<meta property="og:locale:alternate" content="id_ID" />"#));
    assert!(home.contains(r#"https://lugata.github.io/assets/images/portrait-og.jpg"#));
    assert!(home.contains("favicon-48.png"));
    assert!(home.contains("favicon-192.png"));
    assert!(home.contains("apple-touch-icon.png"));
    assert!(home.contains("manifest.webmanifest"));
    assert!(home.contains(r#"name="theme-color""#));
    assert!(home.contains("Send message"));
    assert!(!home.contains("Draft email"));
    assert!(!home.contains("Add or update LinkedIn certificate links"));
    assert!(!home.contains("—"), "Home HTML must contain zero em dashes");
    assert!(
        !home.contains("&mdash;"),
        "Home HTML must contain zero &mdash;"
    );
    assert!(
        !projects.contains("—"),
        "/projects HTML must contain zero em dashes"
    );
    assert!(
        !index_md.contains("—"),
        "/index.md must contain zero em dashes"
    );
    assert!(
        !llms_txt.contains("—"),
        "/llms.txt must contain zero em dashes"
    );
    assert!(
        !llms_full.contains("—"),
        "/llms-full.txt must contain zero em dashes"
    );
    assert!(
        !ask_ctx.contains("—"),
        "/api/ask/context must contain zero em dashes"
    );

    // 2. Tall-viewport Googlebot bounds, compact-mobile safety & bot guards
    assert!(home.contains("@media (min-height: 520px) and (max-height: 1500px)"));
    assert!(home.contains("@media (max-height: 519px), (min-height: 1501px)"));
    assert!(home.contains("@media (max-width: 767px) and (max-height: 700px)"));
    assert!(home.contains(".js [data-hero-meta] { position: static; margin-top: 1.5rem; }"));
    assert!(home.contains("const isPinnedHero = viewH >= 520 && viewH <= 1500;"));
    assert!(home.contains("window.innerHeight > 1500"));
    assert!(home.contains("rootMargin: '0px'"));
    assert!(home.contains("function isAutomatedBot()"));
    assert!(home.contains("const isSearchCrawler ="));
    assert!(home.contains(r#"<span>- <span data-copy="cred.quote_author">"#));
    assert!(home.contains("Sending message..."));
    assert!(!home.contains("Mengirim pesan"));
    assert!(!home.contains("Gagal menyimpan"));
    assert!(home.contains(r#"data-filter-count="all" class="font-mono text-[10px] opacity-85""#));
    assert!(
        home.contains("Dauw Bastha Fiastat Lugata (Dauw Bastha FL / Lugata), Rust, Laravel, Flutter in Pasuruan, Indonesia. ITB Yadika, Google Play Academy, doc-template-engine.")
    );

    // 3. Verified identity links, E-E-A-T press links, and flagship repos
    for expected in [
        "https://www.linkedin.com/in/dauw-bastha-fiastat-lugata-8a1166222/",
        "https://scholar.google.com/citations?user=Q_4QJ88AAAAJ",
        "https://developers.google.com/profile/u/lugata_ata",
        "https://blog.google/intl/id-id/products/cloud/google-play-academy-study-jam-kembali/",
        "https://radarbromo.jawapos.com/pasuruan/2411180014/itb-yadika-pasuruan-sukses-gelar-wisuda-ke-xxii-sebanyak-199-mahasiswa-diwisuda",
        "https://github.com/lugata/unblurapp",
        "https://github.com/lugata/mosiga_user",
        r#"lang="id""#,
    ] {
        assert!(home.contains(expected), "Home HTML missing {expected}");
    }

    // 4. Clean Person.sameAs (personal profiles only) & distinct /projects schema
    let same_as_start = home.find(r#""sameAs":["#).expect("sameAs array in JSON-LD");
    let same_as_end = home[same_as_start..].find(']').unwrap() + same_as_start;
    let same_as_slice = &home[same_as_start..=same_as_end];
    assert!(same_as_slice.contains("https://github.com/lugata"));
    assert!(
        same_as_slice.contains("https://www.linkedin.com/in/dauw-bastha-fiastat-lugata-8a1166222/")
    );
    assert!(same_as_slice.contains("https://scholar.google.com/citations?user=Q_4QJ88AAAAJ"));
    assert!(same_as_slice.contains("https://developers.google.com/profile/u/lugata_ata"));
    assert!(!same_as_slice.contains("doi.org"));
    assert!(!same_as_slice.contains("crates.io"));
    assert!(!same_as_slice.contains("doc-template-engine"));

    assert!(projects.contains(
        "<title>Projects | Dauw Bastha Fiastat Lugata (Lugata) - Rust, Flutter, AI</title>"
    ));
    assert!(
        projects.contains(r#"<link rel="canonical" href="https://lugata.github.io/projects/" />"#)
    );
    assert!(projects.contains(r#""@type":"BreadcrumbList""#));
    assert!(projects.contains(r#""@type":"ItemList""#));
    assert!(!projects.contains(r#""@type":"ScholarlyArticle""#));
    assert!(projects.contains("<h2 class=\"text-lg font-bold"));

    // 5. No empty <img> tags without src on default homepage/projects
    for chunk in home.split("<img ").skip(1) {
        let tag = chunk.split('>').next().unwrap_or("");
        assert!(
            tag.contains("src=\""),
            "Found <img> without src: <img {tag}>"
        );
        assert!(
            tag.contains("width=\""),
            "Found <img> without width: <img {tag}>"
        );
        assert!(
            tag.contains("height=\""),
            "Found <img> without height: <img {tag}>"
        );
    }

    // 6. Proa native sitemap.xml & robots.txt
    assert!(sitemap.contains("<loc>https://lugata.github.io/</loc>"));
    assert!(sitemap.contains("<loc>https://lugata.github.io/projects/</loc>"));
    assert!(sitemap.contains("<lastmod>"));
    assert!(!sitemap.contains("/manage"));
    assert!(!sitemap.contains("/llms.txt"));
    assert!(!sitemap.contains("/index.md"));

    assert!(robots.contains("Allow: /"));
    assert!(robots.contains("Disallow: /manage"));
    assert!(robots.contains("Disallow: /api/"));
    assert!(robots.contains("Disallow: /portfolio.md"));
    assert!(robots.contains("Sitemap: https://lugata.github.io/sitemap.xml"));

    // 7. Clean Markdown, llms.txt & ask context
    assert!(index_md.contains("https://doi.org/10.53567/spirit.v15i1.279"));
    assert!(index_md.contains("lugata.ata@gmail.com"));
    assert!(index_md.contains("Dauw Bastha Fiastat Lugata"));
    assert!(!index_md.contains(r"https\://"));
    assert!(!index_md.contains(r"lugata\.ata"));
    assert!(!llms_txt.contains("/api/projects"));
    assert!(llms_txt.contains("https://developers.google.com/profile/u/lugata_ata"));
    assert!(!ask_ctx.contains("dapat diganti lewat /manage"));
    assert!(!ask_ctx.contains("/projects/1"));
    assert!(ask_ctx.contains("/projects#project-1"));

    // 8. Branded OG image served under 70 KiB
    let og_res = send(&app, req_get("/assets/images/portrait-og.jpg")).await;
    assert_eq!(og_res.status(), StatusCode::OK);
    let og_bytes = body_bytes(og_res).await;
    assert_eq!(&og_bytes[0..3], &[0xFF, 0xD8, 0xFF]);
    assert!(
        og_bytes.len() < 71_680,
        "portrait-og.jpg must be < 70 KiB, got {} bytes",
        og_bytes.len()
    );
}
