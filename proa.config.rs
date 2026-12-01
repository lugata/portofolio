use proa::config::{Config, Result};

pub async fn config() -> Result<Config> {
    Ok(Config {
        application: Some(proa::config::ApplicationConfig {
            binary: "portfolio-api",
            ..Default::default()
        }),
        scripts: proa::config::ScriptsConfig {
            dev: "proa dev",
            build: "proa build",
            ..Default::default()
        },
        registries: proa::config::RegistriesConfig::public_only(),
        ..Config::default()
    })
}