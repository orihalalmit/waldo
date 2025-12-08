# File Agent (Rust)

A simple CLI agent that scans directories for files and sends metadata to the file server.

## Features

- Scans a directory for files
- Collects metadata (name, size, modified time)
- Sends data to server via HTTP POST
- Written in Rust for performance and safety

## Usage

```bash
# Build the project
cargo build --release

# Run with default server (http://localhost:8000)
cargo run -- --dir /path/to/scan

# Run with custom server
cargo run -- --dir /path/to/scan --server http://example.com:8000
```

## Running Tests

```bash
cargo test
```

## Docker

```bash
# Build image
docker build -t file-agent .

# Run (requires server to be accessible)
docker run file-agent --dir /data --server http://host.docker.internal:8000
```

## GitHub Actions Workflows

This component is tested by:
- `rust-ci.yml` - Basic CI with build, test, clippy, fmt
- `matrix-ci.yml` - Multi-version and multi-OS testing
- `artifacts.yml` - Cross-platform binary builds
- `docker.yml` - Docker image builds
- `integration.yml` - End-to-end testing with server

