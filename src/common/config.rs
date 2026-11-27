// src/config.rs
// Konfigurasi aplikasi yang terpisah per komponen (human-friendly).
// Murni menggunakan Rust std (100% safe, 0 dependencies).

use std::collections::HashMap;
use std::env;
use std::fs;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct AppConfig {
    // App Network
    pub app_host: String,
    pub app_port: u16,
    pub app_env: String,

    // Database terpisah
    pub db_host: String,
    pub db_port: u16,
    pub db_user: String,
    pub db_password: String,
    pub db_name: String,

    // Redis terpisah
    pub redis_host: String,
    pub redis_port: u16,
    pub redis_password: Option<String>,
    pub redis_db: u32,

    // Paths
    pub rsa_private_key_path: String,
    pub rsa_public_key_path: String,
    pub image_public_path: String,
    pub image_private_path: String,

    // Root Studio Auth
    pub root_username: String,
    pub root_password: String,
}

impl AppConfig {
    pub fn load() -> Self {
        // 1. Baca file .env jika ada
        let mut map = HashMap::new();
        if let Ok(content) = fs::read_to_string(".env") {
            for line in content.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if let Some((k, v)) = line.split_once('=') {
                    map.insert(k.trim().to_string(), v.trim().to_string());
                }
            }
        }

        // Helper: Ambil dari OS env dulu -> .env -> fallback default
        let get = |key: &str, default: &str| -> String {
            env::var(key)
                .ok()
                .or_else(|| map.get(key).cloned())
                .unwrap_or_else(|| default.to_string())
        };

        let redis_pass_str = get("REDIS_PASSWORD", "");
        let redis_password = if redis_pass_str.is_empty() {
            None
        } else {
            Some(redis_pass_str)
        };

        Self {
            app_host: get("APP_HOST", "127.0.0.1"),
            app_port: get("APP_PORT", "3000").parse().unwrap_or(3000),
            app_env: get("APP_ENV", "development"),

            db_host: get("DB_HOST", "127.0.0.1"),
            db_port: get("DB_PORT", "5432").parse().unwrap_or(5432),
            db_user: get("DB_USER", "postgres"),
            db_password: get("DB_PASSWORD", "secret"),
            db_name: get("DB_NAME", "portfolio_db"),

            redis_host: get("REDIS_HOST", "127.0.0.1"),
            redis_port: get("REDIS_PORT", "6379").parse().unwrap_or(6379),
            redis_password,
            redis_db: get("REDIS_DB", "0").parse().unwrap_or(0),

            rsa_private_key_path: get("RSA_PRIVATE_KEY_PATH", "storage/private/certs/private.pem"),
            rsa_public_key_path: get("RSA_PUBLIC_KEY_PATH", "storage/private/certs/public.pem"),
            image_public_path: get("IMAGE_PUBLIC_PATH", "storage/public/images"),
            image_private_path: get("IMAGE_PRIVATE_PATH", "storage/private/images"),

            root_username: get("ROOT_USERNAME", "root"),
            root_password: get("ROOT_PASSWORD", "root2026"),
        }
    }

    /// Merakit connection URL lengkap untuk PostgreSQL saat dibutuhkan
    #[allow(dead_code)]
    pub fn db_url(&self) -> String {
        format!(
            "postgres://{}:{}@{}:{}/{}",
            self.db_user, self.db_password, self.db_host, self.db_port, self.db_name
        )
    }

    /// Merakit connection URL lengkap untuk Redis saat dibutuhkan
    #[allow(dead_code)]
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
