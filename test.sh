#!/bin/bash
set -e

echo "Building rye-cli..."
cargo build --bin rye-cli

echo "Generating demo_axum..."
# Clean up if exists
rm -rf demo_axum

# Generate
./target/debug/rye-cli new demo_axum --backend axum --local-path $(pwd)/crates/rye

# Fix workspace issue for nested verification by making it a standalone workspace
echo "" >> demo_axum/Cargo.toml
echo "[workspace]" >> demo_axum/Cargo.toml

if [ ! -d "demo_axum" ]; then
    echo "Failed to generate demo_axum"
    exit 1
fi

echo "Verifying generated files..."
ls -F demo_axum/src/main.rs
ls -F demo_axum/config/default.toml

echo "Checking compilation of generated project..."
cd demo_axum
# Use cargo check to verify it compiles. 
# We don't run it because it needs to compile all deps again, which is slow, but check is faster.
cargo check

echo "Done!"
