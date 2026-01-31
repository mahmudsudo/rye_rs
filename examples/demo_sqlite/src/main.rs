use rye::{Application, Settings};
use axum::{Router, routing::get};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Load config
    let settings = Settings::new().expect("Failed to load settings");
    let app_instance = Application::new(settings.clone());

    // Build Axum Router
    let app = Router::new()
        .route("/", get(|| async { "Hello from Rye (Axum)!" }));

    // Run server
    app_instance.run_axum(app).await?;

    Ok(())
}
