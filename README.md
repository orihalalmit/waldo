# GitHub Actions Learning Project

A comprehensive hands-on project to learn GitHub Actions through building and testing a simple agent-server system in Rust and Python.

## 🏗️ Project Architecture

```
┌─────────────────┐         HTTP POST        ┌─────────────────┐
│   File Agent    │  ──────────────────────> │   File Server   │
│   (Rust CLI)    │    {file metadata}       │  (Python/FastAPI)│
└─────────────────┘                          └─────────────────┘
```

### Components

- **File Agent** (Rust): A CLI tool that scans directories for files and sends metadata (name, size, modified time) to the server
- **File Server** (Python/FastAPI): A simple REST API that receives and stores file metadata in memory

## 🚀 Quick Start

### Running Locally

**Python Server:**
```bash
cd file-server
pip install -r requirements.txt
python main.py
# Server runs on http://localhost:8000
```

**Rust Agent:**
```bash
cd file-agent
cargo run -- --dir /path/to/scan --server http://localhost:8000
```

### Using Docker

```bash
# Build images
docker build -t file-server ./file-server
docker build -t file-agent ./file-agent

# Run server
docker run -p 8000:8000 file-server

# Run agent
docker run -v /path/to/scan:/data file-agent --dir /data --server http://host.docker.internal:8000
```

## 📚 Learning Path

This project contains 10+ GitHub Actions workflows demonstrating various CI/CD concepts. Here's the recommended learning path:

### 1. **Start Here: Basic CI** (30 minutes)
- [`rust-ci.yml`](.github/workflows/rust-ci.yml) - Learn workflow basics with Rust
- [`python-ci.yml`](.github/workflows/python-ci.yml) - Understand Python-specific CI

**Key Concepts:** Triggers, jobs, steps, actions, path filters

### 2. **Multi-Platform Testing** (20 minutes)
- [`matrix-ci.yml`](.github/workflows/matrix-ci.yml) - Test across multiple versions and platforms

**Key Concepts:** Matrix strategy, fail-fast, conditional execution

### 3. **Artifacts & Binaries** (30 minutes)
- [`artifacts.yml`](.github/workflows/artifacts.yml) - Build and store artifacts

**Key Concepts:** Cross-platform builds, artifact upload/download, retention policies

### 4. **Docker Images** (45 minutes)
- [`docker.yml`](.github/workflows/docker.yml) - Build and push Docker images

**Key Concepts:** Container registry, layer caching, metadata, multi-stage builds

### 5. **Performance: Caching** (30 minutes)
- [`caching.yml`](.github/workflows/caching.yml) - Speed up builds with caching

**Key Concepts:** Cache keys, restore-keys, cache strategies

### 6. **Security** (45 minutes)
- [`security.yml`](.github/workflows/security.yml) - Security scanning and audits
- [`dependabot.yml`](.github/dependabot.yml) - Automated dependency updates

**Key Concepts:** Security scanning, vulnerability detection, CodeQL, dependency review

### 7. **Integration Testing** (30 minutes)
- [`integration.yml`](.github/workflows/integration.yml) - End-to-end testing

**Key Concepts:** Service containers, job dependencies, background processes

### 8. **Release Automation** (45 minutes)
- [`release.yml`](.github/workflows/release.yml) - Automated releases

**Key Concepts:** Tag triggers, release creation, asset uploads, versioning

### 9. **Reusable Workflows** (30 minutes)
- [`reusable-rust-build.yml`](.github/workflows/reusable-rust-build.yml)
- [`reusable-docker.yml`](.github/workflows/reusable-docker.yml)
- [`use-reusable-workflows.yml`](.github/workflows/use-reusable-workflows.yml)

**Key Concepts:** workflow_call, inputs, outputs, secrets passing

### 10. **Advanced Topics**
- See [`GITHUB_ACTIONS_GUIDE.md`](GITHUB_ACTIONS_GUIDE.md) for comprehensive documentation

## 📖 Workflow Reference

| Workflow | Purpose | Triggers | Key Features |
|----------|---------|----------|--------------|
| `rust-ci.yml` | Rust CI pipeline | Push/PR to file-agent | Build, test, clippy, fmt |
| `python-ci.yml` | Python CI pipeline | Push/PR to file-server | Test, ruff, black |
| `matrix-ci.yml` | Multi-platform testing | Push/PR | Matrix builds, multiple versions |
| `artifacts.yml` | Build artifacts | Push/PR/Manual | Cross-platform binaries |
| `docker.yml` | Docker images | Push/PR | GHCR push, layer caching |
| `caching.yml` | Caching demo | Push/PR | Cargo & pip caching |
| `security.yml` | Security scanning | Push/PR/Schedule | audit, deny, bandit, CodeQL |
| `integration.yml` | E2E tests | Push/PR | Live server testing |
| `release.yml` | Release pipeline | Tags (v*) | Multi-platform release |
| `reusable-*.yml` | Reusable workflows | Called by other workflows | Parameterized builds |

## 🎯 Most Important Actions to Know

### Essential Actions (Must Know)
1. **`actions/checkout@v4`** - Check out your repository
2. **`actions/cache@v4`** - Cache dependencies
3. **`actions/upload-artifact@v4`** - Upload build artifacts
4. **`actions/download-artifact@v4`** - Download artifacts between jobs
5. **`actions/setup-python@v5`** - Setup Python environment
6. **`docker/build-push-action@v5`** - Build and push Docker images
7. **`docker/login-action@v3`** - Login to container registries

### Rust-Specific
- **`dtolnay/rust-toolchain@stable`** - Setup Rust toolchain
- **`Swatinem/rust-cache@v2`** - Smart Rust caching

### Docker-Specific
- **`docker/setup-buildx-action@v3`** - Advanced Docker builds
- **`docker/metadata-action@v5`** - Extract metadata for tagging

### Security
- **`github/codeql-action/*@v3`** - Code scanning
- **`actions/dependency-review-action@v4`** - Review dependencies in PRs

## 🔐 Best Practices Demonstrated

✅ Pin actions to specific versions (e.g., `@v4`)  
✅ Use minimal permissions (`permissions:` blocks)  
✅ Use path filters to reduce unnecessary runs  
✅ Cache dependencies for faster builds  
✅ Use matrix builds for multi-platform testing  
✅ Separate concerns (build, test, deploy in different jobs)  
✅ Use secrets for sensitive data  
✅ Run security scans regularly  
✅ Tag Docker images with commit SHA  
✅ Use reusable workflows to avoid duplication  

## 📚 Further Reading

- **[GITHUB_ACTIONS_GUIDE.md](GITHUB_ACTIONS_GUIDE.md)** - Comprehensive guide covering all concepts
- **[file-agent/README.md](file-agent/README.md)** - Rust agent documentation
- **[file-server/README.md](file-server/README.md)** - Python server documentation
- [Official GitHub Actions Documentation](https://docs.github.com/en/actions)

## 🧪 Testing the Workflows

1. Fork this repository
2. Workflows will run automatically on push
3. Check the "Actions" tab in GitHub to see results
4. Try making changes and see workflows trigger
5. Create a tag (`git tag v1.0.0 && git push --tags`) to trigger release workflow

## 💡 Tips

- **Start Simple**: Begin with basic-ci workflows, understand them fully before moving on
- **Read the Logs**: When workflows fail, read the logs carefully
- **Experiment**: Modify workflows and see what happens
- **Use Workflow Dispatch**: Many workflows have `workflow_dispatch` for manual testing
- **Check the Runs**: Each workflow has comments explaining what it demonstrates

## 🤝 Contributing

This is a learning project! Feel free to:
- Add more workflow examples
- Improve documentation
- Fix bugs
- Add more features to the agent/server

## 📝 License

This project is for educational purposes. Feel free to use and modify as needed.

