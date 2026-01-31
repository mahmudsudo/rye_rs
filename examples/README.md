# Rye Framework Examples

This directory contains example projects demonstrating various features of the Rye framework.

## Available Examples

### demo_templates
A complete example showing template rendering with Tera.

**Features:**
- Axum backend
- SQLite database
- Template rendering with base layouts
- Static CSS files

**Run:**
```bash
cd demo_templates
cargo run
```

Visit `http://localhost:3000` to see the rendered template.

### demo_pg
PostgreSQL database example.

**Features:**
- Axum backend
- PostgreSQL database with Docker Compose
- Database configuration

**Run:**
```bash
cd demo_pg
docker-compose up -d
cargo run
```

### demo_mysql
MySQL database example.

**Features:**
- Actix Web backend
- MySQL database with Docker Compose

**Run:**
```bash
cd demo_mysql
docker-compose up -d
cargo run
```

### demo_sqlite
SQLite database example (minimal setup).

**Features:**
- Axum backend
- SQLite database (no Docker required)

**Run:**
```bash
cd demo_sqlite
cargo run
```

## Creating Your Own Project

Use the Rye CLI to create a new project:

```bash
# From the rye_rs root directory
cargo run --bin rye-cli -- new my_app --backend axum --db postgres
```

Available options:
- `--backend`: `axum` or `actix`
- `--db`: `postgres`, `mysql`, or `sqlite`
