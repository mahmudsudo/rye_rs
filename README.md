# Rye Framework

Rye is a fullstack Rust framework designed to provide a cohesive development experience similar to Laravel or Phoenix, while allowing developers to choose their preferred underlying HTTP engine.

Currently, Rye supports:
- **Axum**
- **Actix Web**

It unifies configuration, database management, and project scaffolding, letting you focus on building your application logic using the native types of your chosen backend.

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

#### Using Axum
```bash
rye new my_app --backend axum
```

#### Using Actix Web
```bash
rye new my_app --backend actix
```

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
└── src/
    └── main.rs         # Application entry point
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
