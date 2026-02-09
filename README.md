# Rye_rs

Rye is a fullstack Rust framework designed to provide a cohesive development experience similar to Laravel or Phoenix, while allowing developers to choose their preferred underlying HTTP engine.

Currently, Rye supports:
- **Backends**: Axum, Actix Web
- **Databases**: PostgreSQL, MySQL, SQLite

It unifies configuration, database management, and project scaffolding, letting you focus on building your application logic using the native types of your chosen backend.
- **Middleware**: Implement middleware support for both backends.
- **ORM Integration**: Add support for popular ORMs like SeaORM or Diesel.
- **Authentication**: Built-in authentication and authorization helpers.
- **API Documentation**: Auto-generate OpenAPI/Swagger docs.

## Examples

Check out the [examples/](examples/) directory for complete working examples:

- **demo_templates**: Template rendering with Tera (Axum + SQLite)
- **demo_pg**: PostgreSQL database example (Axum)
- **demo_mysql**: MySQL database example (Actix Web)
- **demo_sqlite**: SQLite minimal example (Axum)

See [examples/README.md](examples/README.md) for detailed instructions.

## Installation

Rye provides a CLI tool for scaffolding new projects. You can install it from source:

```bash
git clone https://github.com/mahmudsudo/rye_rs
cd rye_rs
cargo install --path crates/rye-cli
```

## Usage

### Creating a New Project

To create a new project, use the `rye new` command. You must specify the backend you wish to use.

#### Using Axum with PostgreSQL (default)
```bash
rye new my_app --backend axum
```

#### Using Actix Web with MySQL
```bash
rye new my_app --backend actix --db mysql
```

#### Using SQLite
```bash
rye new my_app --backend axum --db sqlite
```

### Frontend Framework Bootstrapping

Rye can bootstrap a frontend for your application using [Vite](https://vitejs.dev/).

#### With React
```bash
rye new my_app --backend axum --frontend react
```

#### With Vue
```bash
rye new my_app --backend axum --frontend vue
```

#### With Svelte
```bash
rye new my_app --backend axum --frontend svelte
```

This command will create a `frontend` folder inside your project directory. To start the frontend:

```bash
cd my_app/frontend
npm install
npm run dev
```

### Database Management

Rye provides CLI commands for database operations:

```bash
# Create the database
rye db setup

# Run migrations
rye db migrate

# Reset database (drop and recreate)
rye db reset
```

For PostgreSQL and MySQL, Rye generates a `docker-compose.yml` file:

```bash
# Start the database
docker-compose up -d

# Create and migrate
rye db setup
rye db migrate
```

## Template Rendering

Rye includes built-in template rendering using the Tera template engine (similar to Jinja2/Django templates).

### Using Templates

Templates are automatically loaded from the `templates/` directory:

```rust
use rye::TemplateEngine;
use tera::Context;

// Initialize template engine
let templates = TemplateEngine::new("templates")?;

// Create context
let mut context = Context::new();
context.insert("title", "Home");
context.insert("user", "Alice");

// Render template
let html = templates.render("index.html", &context)?;
```

### Template Syntax

Rye uses Tera's template syntax:

```html
{%extends "base.html" %}

{%block title %}{{ title }}{%endblock %}

{%block content %}
<h1>Hello {{ user }}!</h1>
{%endblock %}
```

### Static Files

Static assets (CSS, JS, images) go in the `static/` directory. Serve them using your backend's static file middleware.

### Running the Project

Navigate to your project directory and run it using Cargo:

```bash
cd my_app
cargo run
```

By default, the server will start on `127.0.0.1:3000`.

## Project Structure

Rye enforces a standard directory structure to keep your projects organized:

```
my_app/
├── Cargo.toml          # Project dependencies
├── config/
│   ├── default.toml    # Default configuration
│   └── development.toml # Environment-specific overrides
├── src/
│   └── main.rs         # Application entry point
├── frontend/           # (Optional) Frontend application
├── templates/          # (Optional) Backend templates
└── static/             # (Optional) Static assets
```

### Configuration (`config/`)

Rye uses a hierarchical configuration system. It loads settings in the following order:
1. `config/default.toml`
2. `config/{RUN_MODE}.toml` (where `RUN_MODE` defaults to `development`)
3. Environment variables prefixed with `RYE_` (e.g., `RYE_SERVER__PORT=8080`)

Example `default.toml`:
```toml
[server]
host = "127.0.0.1"
port = 3000

[database]
url = "postgres://postgres:password@localhost:5432/mydb"
```

### Database

Rye provides a built-in database module located at `rye::db`, which wraps `sqlx`. The connection pool is automatically configured based on your `database.url` setting.

## Architecture

Rye uses a "Thin Facade" architecture.

1.  **rye**: The main library crate. It handles bootstrapping (Config, DB, Tracing) and provides the `Application` struct.
2.  **Adapters**: `rye` contains adapters for `axum` and `actix`. When you call `app.run_axum()`, it hands off control to the native Axum server.

This approach means your handlers (controllers) are written in **pure Axum** or **pure Actix**. You are not locked into a "Rye-specific" handler syntax, giving you full access to the ecosystem of your chosen backend.

### Example: Axum Handler

```rust
use axum::{Router, routing::get};
use rye::{Application, Settings};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let settings = Settings::new()?;
    let app_instance = Application::new(settings);

    // Standard Axum Router
    let app = Router::new()
        .route("/", get(|| async { "Hello from Axum!" }));

    app_instance.run_axum(app).await?;
    Ok(())
}
```
