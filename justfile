default:
    @just --list

# Run the test suite
test:
    cargo test

# Lint with clippy
lint:
    cargo clippy

# Format the code
fmt:
    cargo fmt

# Run code quality checks
tidy: lint fmt test

# Install the release binary to CARGO_HOME/bin
install:
    cargo install --locked --path .

# Print the app's current DateVer version
show-version:
    cargo run -- --version

# Run the CLI against a version, e.g. `just dev 2026.12.20.0`
dev version="2026.12.20.0":
    cargo run -- {{version}}
