use clap::{Parser, Subcommand, ValueEnum};
use std::path::{Path};
use std::fs;
use console::style;

#[derive(Parser)]
#[command(name = "rye")]
#[command(about = "Rye Framework CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new Rye project
    New {
        /// Project name
        name: String,

        /// Backend framework to use
        #[arg(short, long, value_enum)]
        backend: Backend,
        
        /// Update dependency to point to local path (for dev)
        #[arg(long)]
        local_path: Option<String>,
    },
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Backend {
    Axum,
    Actix,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::New { name, backend, local_path } => {
            create_project(name, *backend, local_path.as_deref())?;
        }
    }

    Ok(())
}

fn create_project(name: &str, backend: Backend, local_path: Option<&str>) -> anyhow::Result<()> {
    let path = Path::new(name);
    if path.exists() {
        anyhow::bail!("Directory '{}' already exists", name);
    }

    fs::create_dir_all(path.join("src"))?;
    fs::create_dir_all(path.join("config"))?;

    println!("{} Creating project {}", style("[+]").green(), name);

    // Cargo.toml
    let backend_feature = match backend {
        Backend::Axum => "axum",
        Backend::Actix => "actix",
    };
    
    let dep_line = if let Some(p) = local_path {
        format!(r#"rye = {{ path = "{}", features = ["{}"] }}"#, p, backend_feature)
    } else {
        format!(r#"rye = {{ version = "0.1", features = ["{}"] }}"#, backend_feature)
    };
    
    let extra_deps = match backend {
        Backend::Axum => r#"axum = "0.7"
tokio = { version = "1.0", features = ["full"] }
tracing = "0.1"
tracing-subscriber = "0.3""#,
        Backend::Actix => r#"actix-web = "4"
tracing = "0.1"
env_logger = "0.10""#,
    };

    let cargo_toml = format!(r#"[package]
name = "{}"
version = "0.1.0"
edition = "2021"

[dependencies]
{}
{}
"#, name, dep_line, extra_deps);

    fs::write(path.join("Cargo.toml"), cargo_toml)?;

    // Settings
    let settings_toml = r#"[server]
host = "127.0.0.1"
port = 3000

[database]
url = "postgres://postgres:password@localhost:5432/mydb"
"#;
    fs::write(path.join("config").join("default.toml"), settings_toml)?;

    // Main.rs
    let main_rs = match backend {
        Backend::Axum => generate_axum_main(),
        Backend::Actix => generate_actix_main(),
    };
    
    fs::write(path.join("src").join("main.rs"), main_rs)?;

    println!("{} Project created successfully!", style("[+]").green());
    println!("   cd {}\n   cargo run", name);

    Ok(())
}

fn generate_axum_main() -> String {
    r#"use rye::{Application, Settings};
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
"#.to_string()
}

fn generate_actix_main() -> String {
    r#"use rye::{Application, Settings};
use actix_web::{App, web, HttpResponse};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize tracing
    std::env::set_var("RUST_LOG", "info");
    env_logger::init(); // Note: User might need env_logger dep, but let's stick to basic for now or add it.
    // Actually rye uses tracing, so let's stick to tracing subscriber if possible, 
    // but actix usually plays nice with env_logger. 
    // For now, let's just assume standard output.

    let settings = Settings::new().expect("Failed to load settings");
    let app_instance = Application::new(settings.clone());

    app_instance.run_actix(|| {
        App::new()
            .route("/", web::get().to(|| async { HttpResponse::Ok().body("Hello from Rye (Actix)!") }))
    }).await
}
"#.to_string()
}
