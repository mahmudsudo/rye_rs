use rye::{Application, Settings, TemplateEngine};
use axum::{Router, routing::get, response::Html};
use tower_http::services::ServeDir;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Load config
    let settings = Settings::new().expect("Failed to load settings");
    let app_instance = Application::new(settings.clone());

    // Initialize template engine
    let templates = TemplateEngine::new("templates")?;

    // Build Axum Router
    let app = Router::new()
        .nest_service("/static", ServeDir::new("static"))
        .route("/", get(move || async move {
            let mut context = rye::tera::Context::new();
            context.insert("title", "Home");
            
            match templates.render("index.html", &context) {
                Ok(html) => Html(html),
                Err(e) => Html(format!("Template error: {}", e)),
            }
        }));

    // Run server
    app_instance.run_axum(app).await?;

    Ok(())
}
