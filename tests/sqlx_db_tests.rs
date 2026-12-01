use std::time::Duration;

use portfolio_api::db::{is_safe_pg_identifier, DbPool, PgConfig};

#[test]
fn test_pg_identifier_guard_and_disabled_pool() {
    assert!(is_safe_pg_identifier("portfolio_db"));
    assert!(is_safe_pg_identifier("app_prod_1"));
    assert!(!is_safe_pg_identifier(""));
    assert!(!is_safe_pg_identifier("bad-name"));
    assert!(!is_safe_pg_identifier("bad; DROP TABLE users;--"));
    assert!(!is_safe_pg_identifier(&"a".repeat(64)));

    let disabled = DbPool::disabled();
    assert!(!disabled.is_connected());
    assert_eq!(disabled.mode_label(), "memory-fallback");
    assert!(disabled.pg().is_none());

    let cfg = PgConfig {
        host: "127.0.0.1".to_string(),
        port: 5432,
        user: "postgres".to_string(),
        password: "secret".to_string(),
        database: "portfolio_db".to_string(),
        connect_timeout: Duration::from_secs(2),
    };
    let _opts = cfg.connect_options();
}

#[tokio::test]
async fn test_sqlx_pool_graceful_fallback_when_postgres_unreachable() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let unused_port = listener.local_addr().unwrap().port();
    drop(listener);

    let fallback = DbPool::connect_and_migrate(PgConfig {
        host: "127.0.0.1".to_string(),
        port: unused_port,
        user: "postgres".to_string(),
        password: "secret".to_string(),
        database: "portfolio_db".to_string(),
        connect_timeout: Duration::from_millis(250),
    })
    .await;

    assert!(!fallback.is_connected());
    assert_eq!(fallback.mode_label(), "memory-fallback");
    assert!(fallback.pg().is_none());
}

#[tokio::test]
async fn test_sqlx_database_url_graceful_fallback() {
    let invalid = DbPool::connect_url_and_migrate("not-a-url", Duration::from_millis(250)).await;
    assert!(!invalid.is_connected());
    assert_eq!(invalid.mode_label(), "memory-fallback");
    assert!(invalid.pg().is_none());

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let unused_port = listener.local_addr().unwrap().port();
    drop(listener);

    let url = format!("postgres://postgres:secret@127.0.0.1:{unused_port}/portfolio_db");
    let unreachable = DbPool::connect_url_and_migrate(&url, Duration::from_millis(250)).await;
    assert!(!unreachable.is_connected());
    assert_eq!(unreachable.mode_label(), "memory-fallback");
    assert!(unreachable.pg().is_none());
}
