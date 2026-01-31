use rye::{Application, Settings};
use actix_web::{App, web, HttpResponse};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize tracing
    std::env::set_var("RUST_LOG", "info");
    env_logger::init(); 

    let settings = Settings::new().expect("Failed to load settings");
    let app_instance = Application::new(settings.clone());

    app_instance.run_actix(|| {
        App::new()
            .route("/", web::get().to(|| async { HttpResponse::Ok().body("Hello from Rye (Actix)!") }))
    }).await
}
