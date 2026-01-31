# Rye Framework

[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A full-stack Rust web framework providing a unified development experience with support for multiple backends and databases.

## Features

- **Dual Backend Support**: Choose between Axum or Actix Web
- **Database Integration**: PostgreSQL, MySQL, and SQLite support
- **Template Rendering**: Built-in Tera template engine
- **Configuration Management**: Environment-based configuration with TOML
- **CLI Scaffolding**: Quick project generation with `rye new`
- **Database Tools**: Built-in migration and setup commands

## Quick Start

### Installation

Add Rye to your project:

```toml
[dependencies]
rye = { version = "0.1", features = ["axum", "postgres"] }
```

Or use the CLI to create a new project:

```bash
cargo install rye-cli
rye new my_app --backend axum --db postgres
```

### Usage

```rust
use rye::{Application, Settings, TemplateEngine};
use axum::{Router, routing::get, response::Html};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let settings = Settings::new()?;
    let app = Application::new(settings);
    
    let router = Router::new()
        .route("/", get(|| async { "Hello, Rye!" }));
    
    app.run_axum(router).await?;
    Ok(())
}
```

## Documentation

- [Getting Started Guide](docs/getting-started.md)
- [Configuration](docs/configuration.md)
- [Database Management](docs/database.md)
- [Template Rendering](docs/templates.md)
- [Examples](examples/)

## Examples

Check out the [examples/](examples/) directory for complete working examples.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
