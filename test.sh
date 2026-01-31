#!/bin/bash
set -e

echo "Building rye-cli..."
cargo build --bin rye-cli

CLI=./target/debug/rye-cli

echo "--- Testing Postgres Generation ---"
rm -rf demo_pg
$CLI new demo_pg --backend axum --db postgres --local-path $(pwd)/crates/rye
if [ ! -f "demo_pg/docker-compose.yml" ]; then
    echo "FAIL: docker-compose.yml not found for Postgres"
    exit 1
fi
if ! grep -q "postgres" "demo_pg/docker-compose.yml"; then
    echo "FAIL: docker-compose.yml does not contain postgres"
    exit 1
fi
echo "PASS: Postgres generation"

echo "--- Testing MySQL Generation ---"
rm -rf demo_mysql
$CLI new demo_mysql --backend actix --db mysql --local-path $(pwd)/crates/rye
if [ ! -f "demo_mysql/docker-compose.yml" ]; then
    echo "FAIL: docker-compose.yml not found for MySQL"
    exit 1
fi
if ! grep -q "mysql" "demo_mysql/docker-compose.yml"; then
    echo "FAIL: docker-compose.yml does not contain mysql"
    exit 1
fi
echo "PASS: MySQL generation"

echo "--- Testing SQLite Generation ---"
rm -rf demo_sqlite
$CLI new demo_sqlite --backend axum --db sqlite --local-path $(pwd)/crates/rye
if [ -f "demo_sqlite/docker-compose.yml" ]; then
    echo "FAIL: docker-compose.yml found for SQLite (should not exist)"
    exit 1
fi
if ! grep -q "sqlite" "demo_sqlite/.env"; then
    echo "FAIL: .env does not contain sqlite connection string"
    exit 1
fi
echo "PASS: SQLite generation"

echo "--- Verifying Compilation (MySQL Project) ---"
# Fix workspace issue for nested verification
echo "" >> demo_mysql/Cargo.toml
echo "[workspace]" >> demo_mysql/Cargo.toml

cd demo_mysql
cargo check
cd ..

echo "--- ALL TESTS PASSED ---"
