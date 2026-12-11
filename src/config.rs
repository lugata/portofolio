use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use crate::db::PgConfig;
use crate::models::copy::{sanitize_ga_measurement_id, sanitize_google_site_verification};

#[derive(Debug, Clone)]
pub struct Config {
    pub address: SocketAddr,
    pub base_path: proa::BasePath,
    pub app_host: String,
    pub app_port: u16,
    pub app_env: String,
    pub database_url: Option<String>,
    pub db_host: String,
    pub db_port: u16,
    pub db_user: String,
    pub db_password: String,
    pub db_name: String,
    pub redis_host: String,
    pub redis_port: u16,
    pub redis_password: Option<String>,
    pub redis_db: u32,
    pub rsa_private_key_path: String,
    pub rsa_public_key_path: String,
    pub image_public_path: String,
    pub image_private_path: String,
    pub root_username: String,
    pub root_password: String,
    pub ga_measurement_id: String,
    pub google_site_verification: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();

        let base_path = proa::BasePath::new(&std::env::var("PROA_BASE_PATH").unwrap_or_default())?;
        let app_host = std::env::var("PROA_HOST")
            .or_else(|_| std::env::var("APP_HOST"))
            .unwrap_or_else(|_| "127.0.0.1".to_string());
        let app_port: u16 = std::env::var("PORT")
            .or_else(|_| std::env::var("APP_PORT"))
            .unwrap_or_else(|_| "3000".to_string())
            .parse()?;
        let ip: IpAddr = app_host.parse()?;

        let get = |key: &str, default: &str| -> String {
            std::env::var(key).unwrap_or_else(|_| default.to_string())
        };
        let redis_pass = get("REDIS_PASSWORD", "");
        let database_url = std::env::var("DATABASE_URL")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        Ok(Self {
            address: SocketAddr::new(ip, app_port),
            base_path,
            app_host,
            app_port,
            app_env: get("APP_ENV", "development"),
            database_url,
            db_host: get("DB_HOST", "127.0.0.1"),
            db_port: get("DB_PORT", "5432").parse().unwrap_or(5432),
            db_user: get("DB_USER", "postgres"),
            db_password: get("DB_PASSWORD", "secret"),
            db_name: get("DB_NAME", "portfolio_db"),
            redis_host: get("REDIS_HOST", "127.0.0.1"),
            redis_port: get("REDIS_PORT", "6379").parse().unwrap_or(6379),
            redis_password: if redis_pass.is_empty() {
                None
            } else {
                Some(redis_pass)
            },
            redis_db: get("REDIS_DB", "0").parse().unwrap_or(0),
            rsa_private_key_path: get("RSA_PRIVATE_KEY_PATH", "storage/private/certs/private.pem"),
            rsa_public_key_path: get("RSA_PUBLIC_KEY_PATH", "storage/private/certs/public.pem"),
            image_public_path: get("IMAGE_PUBLIC_PATH", "storage/public/images"),
            image_private_path: get("IMAGE_PRIVATE_PATH", "storage/private/images"),
            root_username: get("ROOT_USERNAME", "root"),
            root_password: get("ROOT_PASSWORD", "root2026"),
            ga_measurement_id: sanitize_ga_measurement_id(&get("GA_MEASUREMENT_ID", ""))
                .unwrap_or_default(),
            google_site_verification: sanitize_google_site_verification(&get(
                "GOOGLE_SITE_VERIFICATION",
                "",
            ))
            .unwrap_or_default(),
        })
    }

    pub fn load() -> Self {
        Self::from_env().unwrap_or_else(|_| Self {
            address: SocketAddr::from(([127, 0, 0, 1], 3000)),
            base_path: proa::BasePath::new("").expect("root base path"),
            app_host: "127.0.0.1".to_string(),
            app_port: 3000,
            app_env: "development".to_string(),
            database_url: None,
            db_host: "127.0.0.1".to_string(),
            db_port: 5432,
            db_user: "postgres".to_string(),
            db_password: "secret".to_string(),
            db_name: "portfolio_db".to_string(),
            redis_host: "127.0.0.1".to_string(),
            redis_port: 6379,
            redis_password: None,
            redis_db: 0,
            rsa_private_key_path: "storage/private/certs/private.pem".to_string(),
            rsa_public_key_path: "storage/private/certs/public.pem".to_string(),
            image_public_path: "storage/public/images".to_string(),
            image_private_path: "storage/private/images".to_string(),
            root_username: "root".to_string(),
            root_password: "root2026".to_string(),
            ga_measurement_id: String::new(),
            google_site_verification: String::new(),
        })
    }

    pub fn pg_config(&self) -> PgConfig {
        PgConfig {
            host: self.db_host.clone(),
            port: self.db_port,
            user: self.db_user.clone(),
            password: self.db_password.clone(),
            database: self.db_name.clone(),
            connect_timeout: Duration::from_secs(2),
        }
    }

    pub fn db_url(&self) -> String {
        if let Some(url) = &self.database_url {
            return url.clone();
        }
        format!(
            "postgres://{}:{}@{}:{}/{}",
            self.db_user, self.db_password, self.db_host, self.db_port, self.db_name
        )
    }

    pub fn redis_url(&self) -> String {
        match &self.redis_password {
            Some(pass) => format!(
                "redis://:{}@{}:{}/{}",
                pass, self.redis_host, self.redis_port, self.redis_db
            ),
            None => format!(
                "redis://{}:{}/{}",
                self.redis_host, self.redis_port, self.redis_db
            ),
        }
    }
}
