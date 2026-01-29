use config::{Config, ConfigError, File, Environment};
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub url: String,
}

impl Settings {
    pub fn new() -> Result<Self, ConfigError> {
        let run_mode = std::env::var("RUN_MODE").unwrap_or_else(|_| "development".into());

        let s = Config::builder()
            // Start with default "Settings.toml"
            .add_source(File::with_name("config/default"))
            // Add run mode config
            .add_source(File::with_name(&format!("config/{}", run_mode)).required(false))
            // Add environment overrides
            .add_source(Environment::with_prefix("rye"))
            .build()?;

        s.try_deserialize()
    }
}
