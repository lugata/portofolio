use axum::{
    routing::{delete, get, post},
    Router,
};
use proa::axum::{router_from_spec, FrameworkBuildError, FrameworkBuilder, Route};
use proa::framework::{ChangeFreq, RobotsTxt, SitemapPriority, SitemapUrl};
use tower_http::trace::TraceLayer;

use crate::{app::AppState, endpoints, pages, static_assets};

pub fn router(state: AppState, base_path: proa::BasePath) -> Result<Router, FrameworkBuildError> {
    let (router, metadata) = router_from_spec(vec![
        // proa:route-specs:start
        Route::endpoint("/", get(pages::home::handler)),
        Route::endpoint("/projects", get(pages::projects::handler)),
        Route::endpoint("/manage", get(pages::manage::handler)),
        // proa:route-specs:end
    ]);

    let router = router
        .route("/healthz", get(endpoints::health::live))
        .route("/readyz", get(endpoints::health::ready))
        // proa:explicit-routes:start
        .route("/index.md", get(pages::home::markdown))
        .route("/portfolio.md", get(pages::home::markdown))
        .route("/llms.txt", get(pages::home::llms_txt))
        .route("/llms-full.txt", get(pages::home::llms_full_txt))
        .route("/assets/images/{file}", get(static_assets::image_asset))
        .route(
            "/assets/studio-admin.js",
            get(static_assets::studio_admin_script),
        )
        .route(
            "/assets/footer-game.js",
            get(static_assets::footer_game_script),
        )
        .route("/assets/bench.svg", get(static_assets::bench_svg))
        .route(
            "/api/projects",
            get(endpoints::projects::list).post(endpoints::projects::create),
        )
        .route("/api/projects/view", get(pages::projects::handler))
        .route(
            "/api/projects/{id}",
            get(endpoints::projects::get_one)
                .put(endpoints::projects::update)
                .delete(endpoints::projects::delete),
        )
        .route("/api/users", get(endpoints::users::list))
        .route("/api/users/{id}", get(endpoints::users::get_one))
        .route("/api/auth/login", post(endpoints::auth::login))
        .route("/api/auth/logout", post(endpoints::auth::logout))
        .route("/api/auth/session", get(endpoints::auth::session))
        .route(
            "/api/animations",
            get(endpoints::animations::get_all).post(endpoints::animations::update),
        )
        .route(
            "/api/animations/presets",
            post(endpoints::animations::upsert_preset),
        )
        .route("/api/animations/reset", post(endpoints::animations::reset))
        .route(
            "/api/profile",
            get(endpoints::media::get_profile).post(endpoints::media::update_profile),
        )
        .route(
            "/api/texts",
            get(endpoints::texts::get_all).post(endpoints::texts::update),
        )
        .route("/api/texts/reset", post(endpoints::texts::reset))
        .route("/api/ask/context", get(endpoints::ask::context))
        .route(
            "/api/analytics/event",
            post(endpoints::analytics::collect_event),
        )
        .route(
            "/api/analytics/dashboard",
            get(endpoints::analytics::dashboard),
        )
        .route("/api/analytics/ga", post(endpoints::analytics::update_ga))
        .route("/api/analytics/clear", post(endpoints::analytics::clear))
        .route(
            "/api/contact",
            get(endpoints::contacts::list).post(endpoints::contacts::submit),
        )
        .route(
            "/api/contact/read-all",
            post(endpoints::contacts::mark_all_read),
        )
        .route(
            "/api/contact/{id}/read",
            post(endpoints::contacts::mark_read),
        )
        .route("/api/contact/{id}", delete(endpoints::contacts::delete_one))
        .route("/api/images", get(endpoints::media::list_images))
        .route(
            "/api/images/upload/{target}",
            post(endpoints::media::upload_image),
        )
        // proa:explicit-routes:end
        .with_state(state);

    let router = if !proa::axum::PublicAssets::configured() {
        // Fallback when running bare `cargo test` without `proa` publishing `public/`.
        router.nest_service("/static", static_assets::service(base_path.clone()))
    } else {
        router
    };

    let robots = RobotsTxt::new()
        .group("*")?
        .allow("/")?
        .disallow("/manage")?
        .disallow("/api/")?
        .disallow("/portfolio.md")?;

    let public_origin =
        crate::layouts::seo::public_origin_from_site_url(crate::layouts::site_url());
    let sitemap_urls = [
        SitemapUrl::new("/")?
            .lastmod(crate::layouts::seo::SITEMAP_LASTMOD)?
            .changefreq(ChangeFreq::Weekly)
            .priority(SitemapPriority::ONE),
        SitemapUrl::new("/projects/")?
            .lastmod(crate::layouts::seo::SITEMAP_LASTMOD)?
            .changefreq(ChangeFreq::Weekly)
            .priority(SitemapPriority::tenths(9).expect("valid sitemap priority")),
    ];

    let app = FrameworkBuilder::new()
        .with_base_path(base_path)
        .with_public_origin(&public_origin)?
        .with_sitemap(sitemap_urls)
        .with_body_limit(8 * 1024 * 1024)
        .with_robots(robots)
        .with_dynamic_routes_and_metadata(router, metadata)
        .try_build()?;

    Ok(app.layer(TraceLayer::new_for_http()))
}
