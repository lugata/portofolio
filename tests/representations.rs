use axum::{
    body::Body,
    http::{header, Request, StatusCode},
    response::Response,
};
use http_body_util::BodyExt;
use portfolio_api::{app::AppState, config::Config, routes};
use tower::ServiceExt;

async fn body(response: Response) -> Vec<u8> {
    response
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes()
        .to_vec()
}

#[tokio::test(flavor = "multi_thread")]
async fn canonical_and_explicit_markdown_share_one_page_policy() {
    let state = AppState::in_memory(Config::load());
    let app = routes::router(state, proa::BasePath::new("/apps/demo").unwrap()).unwrap();

    let html = app
        .clone()
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(html.status(), StatusCode::OK);
    assert!(html.headers()[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .starts_with("text/html"));
    assert_eq!(html.headers()[header::VARY], "Accept");
    assert!(html.headers()[header::LINK]
        .to_str()
        .unwrap()
        .contains("/apps/demo/index.md"));
    let document = String::from_utf8(body(html).await).unwrap();

    let stylesheet = if std::env::var_os("PROA_PUBLIC_ASSETS").is_some() {
        let start = document
            .find("href=\"/apps/demo/_proa/immutable/styles.")
            .expect("hashed stylesheet link")
            + "href=\"/apps/demo".len();
        &document[start..start + document[start..].find('"').unwrap()]
    } else {
        assert!(document.contains("href=\"/apps/demo/static/styles.css\""));
        "/static/styles.css"
    };
    let css = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(stylesheet)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(css.status(), StatusCode::OK);
    assert!(css.headers()[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .starts_with("text/css"));
    assert!(document.contains("href=\"/apps/demo/\""));
    assert!(document.contains("href=\"/apps/demo/index.md\""));

    let refused_markdown = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/")
                .header(header::ACCEPT, "text/markdown;q=0, text/html")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(refused_markdown.headers()[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .starts_with("text/html"));

    let negotiated = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/")
                .header(header::ACCEPT, "text/markdown")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(negotiated.headers()[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .starts_with("text/markdown"));
    let negotiated = body(negotiated).await;

    let explicit = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/index.md")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(explicit.headers()[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .starts_with("text/markdown"));
    let explicit = body(explicit).await;
    assert_eq!(negotiated, explicit);

    let alias = app
        .oneshot(
            Request::builder()
                .uri("/portfolio.md")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(body(alias).await, explicit);

    let markdown = String::from_utf8(explicit).unwrap();
    assert!(!markdown.contains("<html"));
    assert!(!markdown.contains("/static/"));
    assert!(markdown.contains("# Dauw Bastha FL"));
    assert!(markdown.contains("core_banking_system"));
}
