set fallback := true

default:
    @just --list

# Build the release binary
build:
    cargo build --release

# Build and install to ~/.cargo/bin
install: build
    cargo install --path . --force

# Run tests
test:
    cargo test

# Clean build artifacts
clean:
    cargo clean
