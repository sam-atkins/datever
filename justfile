linux_target := "aarch64-unknown-linux-musl"
devvm_bins_dir := env("DEVVM_BINS_DIR", env("HOME") / ".local/share/devvm-bins")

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

# Install the release binary
install: install-linux
    cargo install --path . --locked

# Cross-build stgu for the arm64 devvm VMs and stage it for devvm_push_bins
install-linux:
    cargo zigbuild --release --locked --target {{linux_target}}
    mkdir -p {{devvm_bins_dir}}
    cp target/{{linux_target}}/release/datever {{devvm_bins_dir}}/

# Print the app's current DateVer version
show-version:
    cargo run -- --version

# Run the CLI against a version, e.g. `just dev 2026.12.20.0`
dev version="2026.12.20.0":
    cargo run -- {{version}}
