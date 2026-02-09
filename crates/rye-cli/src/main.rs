use clap::{Parser, Subcommand, ValueEnum};
use std::path::{Path};
use std::fs;
use console::style;
use std::process::Command;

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

        /// Database to use
        #[arg(long, value_enum, default_value_t = Database::Postgres)]
        db: Database,
        
        /// Frontend framework to bootstrap
        #[arg(long, value_enum)]
        frontend: Option<Frontend>,

        /// Update dependency to point to local path (for dev)
        #[arg(long)]
        local_path: Option<String>,
    },
    /// Database management commands
    Db {
        #[command(subcommand)]
        command: DbCommands,
    }
}

#[derive(Subcommand)]
enum DbCommands {
    /// Run database migrations
    Migrate,
    /// Setup the database (create)
    Setup,
    /// Reset the database (drop and recreate)
    Reset,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Backend {
    Axum,
    Actix,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Database {
    Postgres,
    Mysql,
    Sqlite,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
enum Frontend {
    React,
    Vue,
    Svelte,
    None,
}


fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::New { name, backend, db, frontend, local_path } => {
            create_project(name, *backend, *db, *frontend, local_path.as_deref())?;
        }
        Commands::Db { command } => {
            handle_db_command(command)?;
        }
    }

    Ok(())
}

fn handle_db_command(cmd: &DbCommands) -> anyhow::Result<()> {
    // Check if .env exists
    if !Path::new(".env").exists() {
         println!("{}", style("Warning: .env file not found. Database URL might be missing.").yellow());
    } else {
        // Load .env file manually to ensure variables are set for the child process
        // straightforward way without adding dotenv dependency: just read and set env vars
        // purely for the current process and its children
        if let Ok(content) = fs::read_to_string(".env") {
            for line in content.lines() {
                if let Some((key, value)) = line.split_once('=') {
                     std::env::set_var(key.trim(), value.trim());
                }
            }
        }
    }

    match cmd {
        DbCommands::Migrate => {
            println!("Running migrations... (Wrapper around sqlx migrate run)");
            let status = std::process::Command::new("sqlx")
                .arg("migrate")
                .arg("run")
                .status();

            match status {
                Ok(s) => {
                    if !s.success() {
                         anyhow::bail!("Migration failed. Make sure database is running and sqlx-cli is installed.");
                    }
                }
                Err(_) => anyhow::bail!("Failed to execute sqlx. Is sqlx-cli installed? (cargo install sqlx-cli)"),
            }
        }
        DbCommands::Setup => {
             println!("Setting up database... (Wrapper around sqlx database create)");
             let status = std::process::Command::new("sqlx")
                .arg("database")
                .arg("create")
                .status();
            
             match status {
                 Ok(s) => {
                     if !s.success() {
                          anyhow::bail!("Database setup failed.");
                     }
                 }
                 Err(_) => anyhow::bail!("Failed to execute sqlx. Is sqlx-cli installed?"),
             }
        }
        DbCommands::Reset => {
             println!("Resetting database... (Wrapper around sqlx database reset)");
             let status = std::process::Command::new("sqlx")
                .arg("database")
                .arg("reset")
                .arg("-y")
                .status();

             match status {
                 Ok(s) => {
                     if !s.success() {
                          anyhow::bail!("Database reset failed.");
                     }
                 }
                 Err(_) => anyhow::bail!("Failed to execute sqlx. Is sqlx-cli installed?"),
             }
        }
    }
    Ok(())
}

fn create_project(name: &str, backend: Backend, db: Database, frontend: Option<Frontend>, local_path: Option<&str>) -> anyhow::Result<()> {
    let path = Path::new(name);
    if path.exists() {
        anyhow::bail!("Directory '{}' already exists", name);
    }

    fs::create_dir_all(path.join("src"))?;
    fs::create_dir_all(path.join("config"))?;
    fs::create_dir_all(path.join("migrations"))?;
    fs::create_dir_all(path.join("templates"))?;
    fs::create_dir_all(path.join("templates").join("layouts"))?;
    fs::create_dir_all(path.join("static").join("css"))?;
    fs::create_dir_all(path.join("static").join("js"))?;

    println!("{} Creating project {}", style("[+]").green(), name);

    // Cargo.toml
    let backend_feature = match backend {
        Backend::Axum => "axum",
        Backend::Actix => "actix",
    };

    let db_feature = match db {
        Database::Postgres => "postgres",
        Database::Mysql => "mysql",
        Database::Sqlite => "sqlite",
    };
    
    let dep_line = if let Some(p) = local_path {
        format!(r#"rye = {{ path = "{}", features = ["{}", "{}"] }}"#, p, backend_feature, db_feature)
    } else {
        format!(r#"rye = {{ version = "0.1", features = ["{}", "{}"] }}"#, backend_feature, db_feature)
    };
    
    let extra_deps = match backend {
        Backend::Axum => r#"axum = "0.7"
tokio = { version = "1.0", features = ["full"] }
tracing = "0.1"
tracing-subscriber = "0.3"
serde = { version = "1.0", features = ["derive"] }"#,
        Backend::Actix => r#"actix-web = "4"
tracing = "0.1"
env_logger = "0.10"
serde = { version = "1.0", features = ["derive"] }"#,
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

    // docker-compose.yml and .env
    generate_db_files(path, db, name)?;

    // Settings
    let db_url = match db {
        Database::Postgres => format!("postgres://postgres:password@localhost:5432/{}", name),
        Database::Mysql => format!("mysql://root:password@localhost:3306/{}", name),
        Database::Sqlite => format!("sqlite://{}.db", name),
    };

    let settings_toml = format!(r#"[server]
host = "127.0.0.1"
port = 3000

[database]
url = "{}"
"#, db_url);
    fs::write(path.join("config").join("default.toml"), settings_toml)?;

    // Main.rs
    let main_rs = match backend {
        Backend::Axum => generate_axum_main(),
        Backend::Actix => generate_actix_main(),
    };
    
    fs::write(path.join("src").join("main.rs"), main_rs)?;

    // Generate template files only if no frontend framework is selected or user wants existing templates too
    if frontend.is_none() || matches!(frontend, Some(Frontend::None)) {
        generate_template_files(path, name)?;
    }

    // Bootstrap frontend if selected
    if let Some(fe) = frontend {
        if !matches!(fe, Frontend::None) {
            bootstrap_frontend(path, fe)?;
        }
    }

    println!("{} Project created successfully!", style("[+]").green());
    println!("   cd {}\n   cargo run", name);
    if let Some(fe) = frontend {
        if !matches!(fe, Frontend::None) {
            println!("   cd frontend\n   npm install\n   npm run dev");
            println!("{}", style("   (Make sure to proxy API requests to backend port 3000)").yellow());
        }
    }

    Ok(())
}

fn bootstrap_frontend(project_path: &Path, frontend: Frontend) -> anyhow::Result<()> {
    println!("{} Bootstrapping frontend...", style("[*]").cyan());

    // Check for npm/npx
    let npm_check = Command::new("npm").arg("--version").output();
    if npm_check.is_err() {
        println!("{}", style("Warning: npm/npx not found. Skipping frontend bootstrap.").yellow());
        return Ok(());
    }

    let template = match frontend {
        Frontend::React => "react",
        Frontend::Vue => "vue",
        Frontend::Svelte => "svelte",
        Frontend::None => return Ok(()),
    };

    let status = Command::new("npx")
        .arg("create-vite@latest")
        .arg("frontend")
        .arg("--template")
        .arg(template) // react, vue, svelte
        .current_dir(project_path)
        .status()?;

    if !status.success() {
        anyhow::bail!("Failed to bootstrap frontend");
    }

    Ok(())
}

fn generate_db_files(path: &Path, db: Database, name: &str) -> anyhow::Result<()> {
    match db {
        Database::Postgres => {
            let docker_compose = format!(r#"version: '3.8'
services:
  db:
    image: postgres:15
    environment:
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: password
      POSTGRES_DB: {}
    ports:
      - "5432:5432"
    volumes:
      - postgres_data:/var/lib/postgresql/data

volumes:
  postgres_data:
"#, name);
            fs::write(path.join("docker-compose.yml"), docker_compose)?;
            fs::write(path.join(".env"), format!("DATABASE_URL=postgres://postgres:password@localhost:5432/{}\n", name))?;
        },
        Database::Mysql => {
             let docker_compose = format!(r#"version: '3.8'
services:
  db:
    image: mysql:8
    environment:
      MYSQL_ROOT_PASSWORD: password
      MYSQL_DATABASE: {}
    ports:
      - "3306:3306"
    volumes:
      - mysql_data:/var/lib/mysql

volumes:
  mysql_data:
"#, name);
            fs::write(path.join("docker-compose.yml"), docker_compose)?;
            fs::write(path.join(".env"), format!("DATABASE_URL=mysql://root:password@localhost:3306/{}\n", name))?;
        },
        Database::Sqlite => {
             fs::write(path.join(".env"), format!("DATABASE_URL=sqlite://{}.db\n", name))?;
        }
    }
    Ok(())
}

fn generate_template_files(path: &Path, name: &str) -> anyhow::Result<()> {
    // base.html
    let base_html = r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>{% block title %}{{ title }}{% endblock %}</title>
    <link rel="stylesheet" href="/static/css/style.css">
</head>
<body>
    {% include "layouts/header.html" %}
    
    <main>
        {% block content %}{% endblock %}
    </main>
    
    <footer>
        <p>&copy; 2026 Rye Framework</p>
    </footer>
</body>
</html>
"#;
    fs::write(path.join("templates").join("base.html"), base_html)?;

    // index.html
    let index_html = format!(r#"{{%extends "base.html" %}}

{{%block title %}}Welcome to {}{{%endblock %}}

{{%block content %}}
<div class="container">
    <h1>Welcome to {}</h1>
    <p>Your Rye application is running!</p>
    
    <div class="features">
        <h2>Features</h2>
        <ul>
            <li>Template rendering with Tera</li>
            <li>Database integration</li>
            <li>Configuration management</li>
        </ul>
    </div>
</div>
{{%endblock %}}
"#, name, name);
    fs::write(path.join("templates").join("index.html"), index_html)?;

    // layouts/header.html
    let header_html = r#"<header>
    <nav>
        <h1>Rye App</h1>
        <ul>
            <li><a href="/">Home</a></li>
            <li><a href="/about">About</a></li>
        </ul>
    </nav>
</header>
"#;
    fs::write(path.join("templates").join("layouts").join("header.html"), header_html)?;

    // static/css/style.css
    let style_css = r#"* {
    margin: 0;
    padding: 0;
    box-sizing: border-box;
}

body {
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, sans-serif;
    line-height: 1.6;
    color: #333;
}

header {
    background: #2c3e50;
    color: white;
    padding: 1rem 0;
}

header nav {
    max-width: 1200px;
    margin: 0 auto;
    padding: 0 2rem;
    display: flex;
    justify-content: space-between;
    align-items: center;
}

header nav ul {
    list-style: none;
    display: flex;
    gap: 2rem;
}

header nav a {
    color: white;
    text-decoration: none;
}

main {
    max-width: 1200px;
    margin: 2rem auto;
    padding: 0 2rem;
}

.container {
    padding: 2rem;
}

.features {
    margin-top: 2rem;
    padding: 1.5rem;
    background: #f4f4f4;
    border-radius: 8px;
}

.features ul {
    margin-left: 2rem;
    margin-top: 1rem;
}

footer {
    background: #34495e;
    color: white;
    text-align: center;
    padding: 1rem;
    margin-top: 3rem;
}
"#;
    fs::write(path.join("static").join("css").join("style.css"), style_css)?;

    Ok(())
}

fn generate_axum_main() -> String {
    r#"use rye::{Application, Settings, TemplateEngine};
use axum::{Router, routing::get, response::Html};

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
"#.to_string()
}

fn generate_actix_main() -> String {
    r#"use rye::{Application, Settings, TemplateEngine};
use actix_web::{App, web, HttpResponse};
use std::sync::Arc;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize tracing
    std::env::set_var("RUST_LOG", "info");
    env_logger::init(); 

    let settings = Settings::new().expect("Failed to load settings");
    let app_instance = Application::new(settings.clone());

    // Initialize template engine
    let templates = Arc::new(TemplateEngine::new("templates").expect("Failed to load templates"));

    app_instance.run_actix(move || {
        let templates = templates.clone();
        App::new()
            .route("/", web::get().to(move || {
                let templates = templates.clone();
                async move {
                    let mut context = rye::tera::Context::new();
                    context.insert("title", "Home");
                    
                    match templates.render("index.html", &context) {
                        Ok(html) => HttpResponse::Ok().content_type("text/html").body(html),
                        Err(e) => HttpResponse::InternalServerError().body(format!("Template error: {}", e)),
                    }
                }
            }))
    }).await
}
"#.to_string()
}
