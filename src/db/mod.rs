#![forbid(unsafe_code)]
//! PostgreSQL persistence manager powered by `sqlx::PgPool` + `sqlx::migrate!`.

pub mod repo;

use std::str::FromStr;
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
            Ok(pool) => Self::migrate_or_fallback(pool, &cfg.host, cfg.port, &cfg.database).await,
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

    pub async fn connect_url_and_migrate(url: &str, connect_timeout: Duration) -> Self {
        let Ok(opts) = PgConnectOptions::from_str(url) else {
            tracing::warn!("Invalid DATABASE_URL; falling back to in-memory store");
            return Self::disabled();
        };

        match pool_options(connect_timeout).connect_with(opts).await {
            Ok(pool) => {
                if let Err(err) = sqlx::migrate!("./database/migrations").run(&pool).await {
                    tracing::warn!(
                        error = %err,
                        "PostgreSQL migration failed; falling back to in-memory store"
                    );
                    return Self::disabled();
                }
                tracing::info!("Connected to PostgreSQL via DATABASE_URL");
                Self { pool: Some(pool) }
            }
            Err(err) => {
                tracing::warn!(
                    error = %err,
                    "PostgreSQL unreachable via DATABASE_URL; running in graceful memory-fallback mode"
                );
                Self::disabled()
            }
        }
    }

    async fn migrate_or_fallback(pool: PgPool, host: &str, port: u16, database: &str) -> Self {
        if let Err(err) = sqlx::migrate!("./database/migrations").run(&pool).await {
            tracing::warn!(
                error = %err,
                "PostgreSQL migration failed; falling back to in-memory store"
            );
            return Self::disabled();
        }
        tracing::info!(
            host = %host,
            port = port,
            database = %database,
            "Connected to PostgreSQL via sqlx::PgPool"
        );
        Self { pool: Some(pool) }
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

fn pool_options(connect_timeout: Duration) -> PgPoolOptions {
    PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(connect_timeout)
        .idle_timeout(Duration::from_secs(600))
        .max_lifetime(Duration::from_secs(1800))
        .test_before_acquire(true)
}

async fn connect_with_autocreate(cfg: &PgConfig) -> Result<PgPool, sqlx::Error> {
    let options = pool_options(cfg.connect_timeout);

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
