pub mod config;
#[cfg(any(feature = "postgres", feature = "sqlite", feature = "mysql"))]
pub mod db;
pub mod server;
pub mod templates;

// Re-export common types
pub use config::Settings;
pub use server::Application;
pub use templates::TemplateEngine;

// Re-export tera for convenience
pub use tera;
