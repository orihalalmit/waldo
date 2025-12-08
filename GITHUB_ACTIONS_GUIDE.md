# The Complete GitHub Actions Guide

A comprehensive guide to GitHub Actions, from basics to advanced topics, with practical examples from this repository.

## Table of Contents

1. [Basics](#basics)
2. [Workflow Syntax](#workflow-syntax)
3. [Essential Actions](#essential-actions)
4. [Language-Specific Setup](#language-specific-setup)
5. [Artifacts vs Cache](#artifacts-vs-cache)
6. [Docker in GitHub Actions](#docker-in-github-actions)
7. [Matrix Builds](#matrix-builds)
8. [Secrets and Security](#secrets-and-security)
9. [Reusable Workflows](#reusable-workflows)
10. [Best Practices](#best-practices)
11. [Debugging](#debugging)
12. [Cost Optimization](#cost-optimization)

---

## Basics

### What are GitHub Actions?

GitHub Actions is a CI/CD platform that allows you to automate your build, test, and deployment pipeline. Workflows run in response to events in your repository.

### Key Concepts

- **Workflow**: A configurable automated process made up of one or more jobs
- **Event**: A specific activity that triggers a workflow (push, pull_request, schedule, etc.)
- **Job**: A set of steps that execute on the same runner
- **Step**: An individual task that can run commands or actions
- **Action**: A reusable unit of code (can be from marketplace or custom)
- **Runner**: A server that runs your workflows (GitHub-hosted or self-hosted)

### Workflow Structure

```yaml
name: My Workflow                # Workflow name (shown in Actions tab)

on:                              # Events that trigger the workflow
  push:
    branches: [ main ]

permissions:                     # Minimal permissions for security
  contents: read

jobs:                            # One or more jobs
  my-job:
    runs-on: ubuntu-latest       # Runner to use
    
    steps:                       # Steps to execute
      - name: Checkout code
        uses: actions/checkout@v4
      
      - name: Run a command
        run: echo "Hello World"
```

---

## Workflow Syntax

### Events (Triggers)

**On Push:**
```yaml
on:
  push:
    branches: [ main, develop ]
    paths:
      - 'src/**'
      - '!src/docs/**'  # Exclude paths
```

**On Pull Request:**
```yaml
on:
  pull_request:
    branches: [ main ]
    types: [opened, synchronize, reopened]
```

**On Schedule (Cron):**
```yaml
on:
  schedule:
    - cron: '0 2 * * *'  # Daily at 2 AM UTC
```

**On Tag:**
```yaml
on:
  push:
    tags:
      - 'v*'  # Matches v1.0.0, v2.1.3, etc.
```

**Manual Trigger:**
```yaml
on:
  workflow_dispatch:
    inputs:
      environment:
        description: 'Environment to deploy'
        required: true
        type: choice
        options:
          - dev
          - staging
          - prod
```

**Multiple Events:**
```yaml
on: [push, pull_request, workflow_dispatch]
```

### Jobs

**Basic Job:**
```yaml
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: npm test
```

**Job Dependencies:**
```yaml
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - run: echo "Building..."
  
  test:
    needs: build              # Waits for build to complete
    runs-on: ubuntu-latest
    steps:
      - run: echo "Testing..."
  
  deploy:
    needs: [build, test]      # Waits for both
    runs-on: ubuntu-latest
    steps:
      - run: echo "Deploying..."
```

**Conditional Jobs:**
```yaml
jobs:
  deploy:
    if: github.ref == 'refs/heads/main'
    runs-on: ubuntu-latest
    steps:
      - run: echo "Deploying to production"
```

### Steps

**Using Actions:**
```yaml
- name: Checkout code
  uses: actions/checkout@v4
  with:
    fetch-depth: 0
```

**Running Commands:**
```yaml
- name: Run tests
  run: |
    npm install
    npm test
  working-directory: ./frontend
```

**Conditional Steps:**
```yaml
- name: Deploy (only on main)
  if: github.ref == 'refs/heads/main'
  run: ./deploy.sh
```

**Continue on Error:**
```yaml
- name: Optional step
  run: ./might-fail.sh
  continue-on-error: true
```

### Environment Variables

**Set for Entire Workflow:**
```yaml
env:
  NODE_ENV: production

jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - run: echo $NODE_ENV
```

**Set for Job:**
```yaml
jobs:
  build:
    env:
      BUILD_TYPE: release
    steps:
      - run: echo $BUILD_TYPE
```

**Set for Step:**
```yaml
- name: Build
  env:
    RUST_BACKTRACE: 1
  run: cargo build
```

**Using Secrets:**
```yaml
- name: Deploy
  env:
    API_KEY: ${{ secrets.API_KEY }}
  run: ./deploy.sh
```

### Outputs

**Set Output in Step:**
```yaml
- name: Get version
  id: get_version
  run: echo "version=1.2.3" >> $GITHUB_OUTPUT

- name: Use version
  run: echo "Version is ${{ steps.get_version.outputs.version }}"
```

**Job Outputs:**
```yaml
jobs:
  build:
    outputs:
      version: ${{ steps.get_version.outputs.version }}
    steps:
      - id: get_version
        run: echo "version=1.2.3" >> $GITHUB_OUTPUT
  
  deploy:
    needs: build
    steps:
      - run: echo "Deploying ${{ needs.build.outputs.version }}"
```

---

## Essential Actions

### actions/checkout@v4

Checks out your repository so the workflow can access it.

```yaml
- uses: actions/checkout@v4
  with:
    fetch-depth: 0        # Fetch all history (default is 1)
    submodules: true      # Checkout submodules
    ref: develop          # Checkout specific branch
```

**Example:** [`rust-ci.yml`](.github/workflows/rust-ci.yml)

### actions/cache@v4

Cache dependencies and build outputs to speed up workflows.

```yaml
- uses: actions/cache@v4
  with:
    path: ~/.cargo/registry
    key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
    restore-keys: |
      ${{ runner.os }}-cargo-
```

**Key Points:**
- `key`: Unique identifier for the cache
- `restore-keys`: Fallback keys if exact match not found
- `path`: What to cache
- Cache hits can save minutes per run

**Example:** [`caching.yml`](.github/workflows/caching.yml)

### actions/upload-artifact@v4

Upload files to be used by later jobs or downloaded from the UI.

```yaml
- uses: actions/upload-artifact@v4
  with:
    name: my-artifact
    path: dist/
    retention-days: 7
```

**Example:** [`artifacts.yml`](.github/workflows/artifacts.yml)

### actions/download-artifact@v4

Download artifacts uploaded in previous jobs.

```yaml
- uses: actions/download-artifact@v4
  with:
    name: my-artifact
    path: ./downloaded
```

**Example:** [`artifacts.yml`](.github/workflows/artifacts.yml)

### actions/setup-python@v5

Set up Python environment with pip caching.

```yaml
- uses: actions/setup-python@v5
  with:
    python-version: '3.12'
    cache: 'pip'
    cache-dependency-path: '**/requirements.txt'
```

**Example:** [`python-ci.yml`](.github/workflows/python-ci.yml)

### actions/setup-node@v4

Set up Node.js environment.

```yaml
- uses: actions/setup-node@v4
  with:
    node-version: '20'
    cache: 'npm'
```

---

## Language-Specific Setup

### Rust

**Using dtolnay/rust-toolchain:**

```yaml
- uses: dtolnay/rust-toolchain@stable
  with:
    components: rustfmt, clippy
    targets: wasm32-unknown-unknown

- run: cargo build --release
```

**Smart Caching with Swatinem/rust-cache:**

```yaml
- uses: dtolnay/rust-toolchain@stable

- uses: Swatinem/rust-cache@v2
  with:
    workspaces: "path/to/project -> target"
    cache-on-failure: true

- run: cargo build
```

**Benefits:**
- Caches `~/.cargo/registry`, `~/.cargo/git`, and `target/`
- Automatically cleans old cache entries
- Much simpler than manual caching

**Example:** [`rust-ci.yml`](.github/workflows/rust-ci.yml)

### Python

**With Built-in Caching:**

```yaml
- uses: actions/setup-python@v5
  with:
    python-version: '3.12'
    cache: 'pip'

- run: pip install -r requirements.txt
```

**Running Tests:**

```yaml
- run: |
    pip install pytest
    pytest tests/ -v
```

**Linting:**

```yaml
- run: |
    pip install ruff black
    black --check .
    ruff check .
```

**Example:** [`python-ci.yml`](.github/workflows/python-ci.yml)

### Node.js

```yaml
- uses: actions/setup-node@v4
  with:
    node-version: '20'
    cache: 'npm'

- run: npm ci
- run: npm test
```

### Go

```yaml
- uses: actions/setup-go@v5
  with:
    go-version: '1.21'
    cache: true

- run: go test ./...
```

---

## Artifacts vs Cache

### When to Use Artifacts

✅ Passing data between jobs  
✅ Storing build outputs (binaries, packages)  
✅ Keeping test results/logs  
✅ Sharing with users (downloadable from UI)  

**Characteristics:**
- Stored for 1-90 days (configurable)
- Can be downloaded from GitHub UI
- Slower than cache (not optimized for restoration)

```yaml
- uses: actions/upload-artifact@v4
  with:
    name: release-binary
    path: target/release/myapp
    retention-days: 7
```

### When to Use Cache

✅ Dependencies that don't change often  
✅ Compiled dependencies  
✅ Package manager caches  
✅ Speeding up builds  

**Characteristics:**
- Stored for 7 days or until 10GB limit
- Not accessible from UI
- Optimized for fast restoration
- Can be evicted if not used

```yaml
- uses: actions/cache@v4
  with:
    path: ~/.cargo/registry
    key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
```

### Comparison

| Feature | Cache | Artifact |
|---------|-------|----------|
| Purpose | Speed up builds | Store outputs |
| Retention | 7 days / 10GB limit | 1-90 days |
| Download from UI | ❌ | ✅ |
| Pass between jobs | ✅ | ✅ |
| Restore speed | Fast | Slower |
| Use case | Dependencies | Build results |

---

## Docker in GitHub Actions

### Building Docker Images

**Basic Build:**

```yaml
- name: Build image
  run: docker build -t myapp:latest .
```

**Using docker/build-push-action:**

```yaml
- uses: docker/setup-buildx-action@v3

- uses: docker/build-push-action@v5
  with:
    context: .
    file: ./Dockerfile
    push: false
    tags: myapp:latest
```

### Pushing to GitHub Container Registry (GHCR)

```yaml
- uses: docker/login-action@v3
  with:
    registry: ghcr.io
    username: ${{ github.actor }}
    password: ${{ secrets.GITHUB_TOKEN }}

- uses: docker/build-push-action@v5
  with:
    push: true
    tags: ghcr.io/${{ github.repository }}/myapp:latest
```

### Multi-Stage Builds

**Dockerfile:**
```dockerfile
# Build stage
FROM rust:1.75 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim
COPY --from=builder /app/target/release/myapp /usr/local/bin/
ENTRYPOINT ["myapp"]
```

**Benefits:**
- Smaller final images
- Faster builds with caching
- More secure (no build tools in final image)

### Layer Caching

```yaml
- uses: docker/build-push-action@v5
  with:
    context: .
    push: true
    tags: myapp:latest
    cache-from: type=gha
    cache-to: type=gha,mode=max
```

**Caching Modes:**
- `min`: Only cache final layers
- `max`: Cache all layers (slower but better caching)

### Tagging Strategy

```yaml
- uses: docker/metadata-action@v5
  id: meta
  with:
    images: ghcr.io/${{ github.repository }}/myapp
    tags: |
      type=ref,event=branch
      type=ref,event=pr
      type=sha,prefix={{branch}}-
      type=semver,pattern={{version}}
      type=raw,value=latest,enable={{is_default_branch}}

- uses: docker/build-push-action@v5
  with:
    tags: ${{ steps.meta.outputs.tags }}
    labels: ${{ steps.meta.outputs.labels }}
```

**Generates tags like:**
- `main-abc1234` (branch + commit)
- `pr-123` (pull request)
- `v1.2.3` (semver from tags)
- `latest` (only on main branch)

**Example:** [`docker.yml`](.github/workflows/docker.yml)

---

## Matrix Builds

Matrix strategies let you test across multiple versions, platforms, or configurations.

### Basic Matrix

```yaml
jobs:
  test:
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
        python-version: ['3.10', '3.11', '3.12']
    
    runs-on: ${{ matrix.os }}
    
    steps:
      - uses: actions/setup-python@v5
        with:
          python-version: ${{ matrix.python-version }}
      
      - run: python --version
```

**Creates 9 jobs:** 3 OS × 3 Python versions

### Matrix with Includes

```yaml
strategy:
  matrix:
    os: [ubuntu-latest, macos-latest]
    rust: [stable, beta]
    include:
      # Add extra configuration
      - os: ubuntu-latest
        rust: nightly
        experimental: true
```

### Matrix with Excludes

```yaml
strategy:
  matrix:
    os: [ubuntu-latest, macos-latest, windows-latest]
    rust: [stable, beta, nightly]
    exclude:
      # Skip these combinations
      - os: macos-latest
        rust: beta
      - os: windows-latest
        rust: nightly
```

### Fail-Fast

```yaml
strategy:
  fail-fast: false  # Continue other jobs even if one fails
  matrix:
    os: [ubuntu-latest, macos-latest, windows-latest]
```

**When to use:**
- `fail-fast: true` (default): Stop all jobs if one fails (saves CI minutes)
- `fail-fast: false`: Run all combinations to see all failures

### Using Matrix Values

```yaml
strategy:
  matrix:
    include:
      - os: ubuntu-latest
        target: x86_64-unknown-linux-gnu
        artifact: myapp-linux
      - os: macos-latest
        target: x86_64-apple-darwin
        artifact: myapp-macos

steps:
  - name: Build for ${{ matrix.target }}
    run: cargo build --target ${{ matrix.target }}
  
  - uses: actions/upload-artifact@v4
    with:
      name: ${{ matrix.artifact }}
      path: target/${{ matrix.target }}/release/myapp
```

**Example:** [`matrix-ci.yml`](.github/workflows/matrix-ci.yml)

---

## Secrets and Security

### Using Secrets

**Add secrets in:** Repository Settings → Secrets and variables → Actions

**In workflow:**
```yaml
steps:
  - name: Deploy
    env:
      API_TOKEN: ${{ secrets.API_TOKEN }}
      DATABASE_URL: ${{ secrets.DATABASE_URL }}
    run: ./deploy.sh
```

**Important:**
- Secrets are masked in logs
- Never print secrets directly
- Use for: API keys, tokens, passwords, certificates

### GITHUB_TOKEN

Automatically provided token for each workflow run.

```yaml
permissions:
  contents: read        # Read repository contents
  packages: write       # Push to GitHub Packages
  pull-requests: write  # Comment on PRs
  issues: write         # Manage issues

steps:
  - name: Create release
    env:
      GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
    run: gh release create v1.0.0
```

**Default permissions:** Read-only for `contents` and `packages`

**Principle of Least Privilege:** Only request permissions you need!

### Environment Secrets

**Create environments in:** Repository Settings → Environments

```yaml
jobs:
  deploy:
    environment: production
    steps:
      - name: Deploy to production
        env:
          PROD_API_KEY: ${{ secrets.PROD_API_KEY }}
        run: ./deploy.sh
```

**Benefits:**
- Different secrets per environment
- Approval requirements before running
- Environment-specific protection rules

### Security Best Practices

#### 1. Pin Actions to SHA

❌ **Bad:**
```yaml
- uses: actions/checkout@v4
```

✅ **Better:**
```yaml
- uses: actions/checkout@b4ffde65f46336ab88eb53be808477a3936bae11 # v4.1.1
```

**Why:** Prevents supply chain attacks if action is compromised

#### 2. Minimal Permissions

```yaml
permissions:
  contents: read  # Only what you need
```

#### 3. Code Scanning

```yaml
- uses: github/codeql-action/init@v3
  with:
    languages: python

- uses: github/codeql-action/analyze@v3
```

#### 4. Dependency Review

```yaml
- uses: actions/dependency-review-action@v4
  with:
    fail-on-severity: high
```

#### 5. Secret Scanning

Enable in: Repository Settings → Code security and analysis → Secret scanning

**Example:** [`security.yml`](.github/workflows/security.yml)

---

## Reusable Workflows

Extract common workflow logic into reusable workflows.

### Creating a Reusable Workflow

**File:** `.github/workflows/reusable-build.yml`

```yaml
name: Reusable Build

on:
  workflow_call:
    inputs:
      node-version:
        required: true
        type: string
      working-directory:
        required: false
        type: string
        default: '.'
    outputs:
      build-status:
        description: "Build status"
        value: ${{ jobs.build.outputs.status }}
    secrets:
      NPM_TOKEN:
        required: true

jobs:
  build:
    runs-on: ubuntu-latest
    outputs:
      status: ${{ steps.build.outputs.status }}
    
    steps:
      - uses: actions/checkout@v4
      
      - uses: actions/setup-node@v4
        with:
          node-version: ${{ inputs.node-version }}
      
      - name: Build
        id: build
        working-directory: ${{ inputs.working-directory }}
        env:
          NPM_TOKEN: ${{ secrets.NPM_TOKEN }}
        run: |
          npm ci
          npm run build
          echo "status=success" >> $GITHUB_OUTPUT
```

### Calling a Reusable Workflow

```yaml
name: Main Workflow

on: [push]

jobs:
  call-build:
    uses: ./.github/workflows/reusable-build.yml
    with:
      node-version: '20'
      working-directory: './frontend'
    secrets:
      NPM_TOKEN: ${{ secrets.NPM_TOKEN }}
  
  deploy:
    needs: call-build
    if: needs.call-build.outputs.build-status == 'success'
    runs-on: ubuntu-latest
    steps:
      - run: echo "Deploying..."
```

### Benefits

✅ DRY (Don't Repeat Yourself)  
✅ Centralized maintenance  
✅ Reusable across repositories  
✅ Easier testing and debugging  

### Limitations

- Reusable workflows can only call other reusable workflows (max 4 levels deep)
- Can't use `env` context in `workflow_call`
- All secrets must be explicitly passed

**Example:** [`reusable-rust-build.yml`](.github/workflows/reusable-rust-build.yml), [`use-reusable-workflows.yml`](.github/workflows/use-reusable-workflows.yml)

---

## Best Practices

### 1. Use Path Filters

Only run workflows when relevant files change.

```yaml
on:
  push:
    paths:
      - 'src/**'
      - 'Cargo.toml'
      - '.github/workflows/rust-ci.yml'
```

**Saves:** CI minutes, faster feedback

### 2. Concurrency Control

Prevent multiple workflow runs from interfering.

```yaml
concurrency:
  group: ${{ github.workflow }}-${{ github.ref }}
  cancel-in-progress: true  # Cancel old runs
```

**Use case:** Deploying to same environment

### 3. Job Timeouts

Prevent runaway jobs.

```yaml
jobs:
  build:
    timeout-minutes: 30  # Fail after 30 minutes
    runs-on: ubuntu-latest
```

**Default:** 360 minutes (6 hours)

### 4. Separate Build and Test

```yaml
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - run: cargo build --release
      - uses: actions/upload-artifact@v4
        with:
          name: binary
          path: target/release/myapp
  
  test:
    needs: build
    runs-on: ubuntu-latest
    steps:
      - uses: actions/download-artifact@v4
        with:
          name: binary
      - run: ./myapp --test
```

**Benefits:**
- Test on artifact, not rebuild
- Can test on different OS
- Faster feedback

### 5. Use Outputs Instead of Artifacts

For small data, use outputs (faster).

```yaml
jobs:
  build:
    outputs:
      version: ${{ steps.version.outputs.value }}
    steps:
      - id: version
        run: echo "value=1.2.3" >> $GITHUB_OUTPUT
  
  deploy:
    needs: build
    steps:
      - run: echo "Deploying ${{ needs.build.outputs.version }}"
```

### 6. Cache Dependencies

Always cache when possible.

```yaml
- uses: actions/cache@v4
  with:
    path: ~/.cargo/registry
    key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
    restore-keys: ${{ runner.os }}-cargo-
```

### 7. Use Appropriate Runners

- `ubuntu-latest`: Most cost-effective, fastest
- `macos-latest`: For Mac-specific tests, 10x more expensive
- `windows-latest`: For Windows-specific tests, 2x more expensive

**Tip:** Use matrix builds only when needed, prefer ubuntu for most jobs

### 8. Status Badges

Add to README:

```markdown
![CI](https://github.com/username/repo/actions/workflows/ci.yml/badge.svg)
```

### 9. Workflow Naming

Use descriptive names:

```yaml
name: "Rust CI - Build, Test, Lint"
```

### 10. Comment Your Workflows

```yaml
# This job builds release binaries for all platforms
- name: Build release binary
  run: cargo build --release
```

---

## Debugging

### View Workflow Runs

1. Go to "Actions" tab in GitHub
2. Click on workflow run
3. Click on job to see logs
4. Click on step to see details

### Enable Debug Logging

Add secrets in repository:
- `ACTIONS_STEP_DEBUG`: `true` (detailed logs)
- `ACTIONS_RUNNER_DEBUG`: `true` (runner diagnostic logs)

### Use tmate for Interactive Debugging

```yaml
- name: Setup tmate session
  if: failure()
  uses: mxschmitt/action-tmate@v3
```

**Connect via SSH when job fails!**

### Common Issues

#### Cache Not Restoring

❌ **Problem:** Cache key changed

✅ **Solution:** Use `restore-keys` for fallback

```yaml
key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
restore-keys: |
  ${{ runner.os }}-cargo-
```

#### Workflow Not Triggering

❌ **Problem:** Path filters too restrictive

✅ **Solution:** Include workflow file itself

```yaml
paths:
  - 'src/**'
  - '.github/workflows/ci.yml'  # Add this!
```

#### Out of Disk Space

❌ **Problem:** Large artifacts or builds

✅ **Solution:** Clean up before/after

```yaml
- name: Free disk space
  run: |
    docker system prune -af
    sudo rm -rf /usr/local/lib/android
```

#### Permissions Denied

❌ **Problem:** Missing permissions

✅ **Solution:** Add required permissions

```yaml
permissions:
  contents: write
  packages: write
```

---

## Cost Optimization

### Understanding Costs

**GitHub Actions minutes (for private repos):**
- Public repos: Unlimited free
- Private repos: 2,000-50,000 minutes/month (depending on plan)

**Multipliers:**
- Linux: 1x
- Windows: 2x
- macOS: 10x

**Example:** 100 minutes on macOS = 1,000 minutes charged

### Optimization Strategies

#### 1. Use Path Filters

```yaml
on:
  push:
    paths:
      - 'src/**'  # Only run when src changes
```

**Saves:** Unnecessary workflow runs

#### 2. Cache Aggressively

```yaml
- uses: actions/cache@v4
  with:
    path: target/
    key: ${{ runner.os }}-${{ hashFiles('**/*.rs') }}
```

**Saves:** 50-90% build time

#### 3. Fail Fast

```yaml
strategy:
  fail-fast: true  # Stop all jobs on first failure
```

**Saves:** Minutes on failing builds

#### 4. Optimize Matrix Builds

```yaml
strategy:
  matrix:
    os: [ubuntu-latest]  # Only test on Linux by default
    include:
      # Test other OS only on main branch
      - os: macos-latest
        if: github.ref == 'refs/heads/main'
```

#### 5. Use Concurrency

```yaml
concurrency:
  group: ${{ github.ref }}
  cancel-in-progress: true  # Cancel old runs
```

**Saves:** Duplicate workflow runs

#### 6. Schedule Expensive Jobs

```yaml
on:
  push:
    branches: [ main ]
  schedule:
    - cron: '0 2 * * *'  # Expensive tests run nightly only
```

#### 7. Self-Hosted Runners

For heavy usage, consider self-hosted runners (free minutes).

**Pros:**
- No minute charges
- Faster (better hardware)
- Custom tools pre-installed

**Cons:**
- Maintenance overhead
- Security considerations
- Hardware costs

### Monitoring Usage

View usage: Settings → Billing → Actions usage

---

## Summary

### Key Takeaways

1. **Start Simple**: Begin with basic CI, add complexity gradually
2. **Cache Everything**: Dependencies, builds, Docker layers
3. **Fail Fast**: Stop on first error in matrices
4. **Minimal Permissions**: Only grant what's needed
5. **Pin Actions**: Use SHA for security
6. **Reuse Workflows**: DRY principle
7. **Path Filters**: Reduce unnecessary runs
8. **Monitor Costs**: Especially macOS minutes
9. **Test Locally**: Use `act` to test workflows locally
10. **Read Logs**: Best debugging tool is the logs

### Most Essential Actions

Must know:
- `actions/checkout@v4`
- `actions/cache@v4`
- `actions/upload-artifact@v4` / `actions/download-artifact@v4`
- Language setup actions (`setup-python`, `setup-node`, etc.)
- Docker actions (`docker/build-push-action`, `docker/login-action`)

### Next Steps

1. **Explore workflows in this repo**: Each demonstrates specific concepts
2. **Modify and experiment**: Break things, learn from failures
3. **Read official docs**: [docs.github.com/en/actions](https://docs.github.com/en/actions)
4. **Browse Actions Marketplace**: [github.com/marketplace?type=actions](https://github.com/marketplace?type=actions)
5. **Share knowledge**: Help others learn GitHub Actions

---

## Additional Resources

- [GitHub Actions Documentation](https://docs.github.com/en/actions)
- [GitHub Actions Marketplace](https://github.com/marketplace?type=actions)
- [Awesome Actions](https://github.com/sdras/awesome-actions)
- [act - Run workflows locally](https://github.com/nektos/act)
- [GitHub Actions Toolkit](https://github.com/actions/toolkit)

---

**Happy CI/CD! 🚀**

