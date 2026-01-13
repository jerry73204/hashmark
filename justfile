# Default recipe: list available commands
default:
    @just --list

# Build the project
build:
    cargo build --workspace

# Build in release mode
build-release:
    cargo build --workspace --release

# Format code
format:
    cargo fmt --all

# Check formatting without modifying files
format-check:
    cargo fmt --all --check

# Run tests
test:
    cargo test --workspace

# Run tests with output
test-verbose:
    cargo test --workspace -- --nocapture

# Run lints
lint:
    cargo clippy --workspace --all-targets -- -D warnings

# Clean build artifacts
clean:
    cargo clean

# Run all checks (format, lint, test)
check: format-check lint test

# Run example
example name="simple":
    cargo run --example {{name}}
