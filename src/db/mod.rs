#![forbid(unsafe_code)]
//! PostgreSQL persistence manager powered by `sqlx::PgPool` + `sqlx::migrate!`.

pub mod repo;

use std::time::Duration;

use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{Connection, PgConnection, PgPool};

#[derive(Debug, Clone)]
pub struct PgConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub database: String,
    pub connect_timeout: Duration,
}

impl PgConfig {
    pub fn connect_options(&self) -> PgConnectOptions {
        PgConnectOptions::new()
            .host(&self.host)
            .port(self.port)
            .username(&self.user)
            .password(&self.password)
            .database(&self.database)
    }
}

#[derive(Clone)]
pub struct DbPool {
    pool: Option<PgPool>,
}

impl DbPool {
    pub fn disabled() -> Self {
        Self { pool: None }
    }

    pub async fn connect_and_migrate(cfg: PgConfig) -> Self {
        match connect_with_autocreate(&cfg).await {
            Ok(pool) => {
                if let Err(err) = sqlx::migrate!("./database/migrations").run(&pool).await {
                    tracing::warn!(
                        error = %err,
                        "PostgreSQL migration failed; falling back to in-memory store"
                    );
                    return Self::disabled();
                }
                tracing::info!(
                    host = %cfg.host,
                    port = cfg.port,
                    database = %cfg.database,
                    "Connected to PostgreSQL via sqlx::PgPool"
                );
                Self { pool: Some(pool) }
            }
            Err(err) => {
                tracing::warn!(
                    error = %err,
                    host = %cfg.host,
                    port = cfg.port,
                    database = %cfg.database,
                    "PostgreSQL unreachable; running in graceful memory-fallback mode"
                );
                Self { pool: None }
            }
        }
    }

    pub fn is_connected(&self) -> bool {
        self.pool.is_some()
    }

    pub fn mode_label(&self) -> &'static str {
        if self.is_connected() {
            "postgresql"
        } else {
            "memory-fallback"
        }
    }

    pub fn pg(&self) -> Option<&PgPool> {
        self.pool.as_ref()
    }
}

pub fn is_safe_pg_identifier(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 63
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

async fn connect_with_autocreate(cfg: &PgConfig) -> Result<PgPool, sqlx::Error> {
    let options = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(cfg.connect_timeout)
        .idle_timeout(Duration::from_secs(600))
        .max_lifetime(Duration::from_secs(1800))
        .test_before_acquire(true);

    match options.clone().connect_with(cfg.connect_options()).await {
        Ok(pool) => Ok(pool),
        Err(sqlx::Error::Database(db_err))
            if db_err.code().as_deref() == Some("3D000")
                && is_safe_pg_identifier(&cfg.database) =>
        {
            let admin_opts = cfg.connect_options().database("postgres");
            let mut admin = PgConnection::connect_with(&admin_opts).await?;
            let create_sql = format!(r#"CREATE DATABASE "{}""#, cfg.database);
            sqlx::query(&create_sql).execute(&mut admin).await?;
            options.connect_with(cfg.connect_options()).await
        }
        Err(err) => Err(err),
    }
}
