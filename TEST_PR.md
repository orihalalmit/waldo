# Test PR for Workflow Validation

This is a test pull request to validate that our PR-only workflows are working correctly.

## Workflows Expected to Run:

- ✅ artifacts.yml - Cross-platform binary builds
- ✅ caching.yml - Caching demonstration  
- ✅ matrix-ci.yml - Multi-OS, multi-version testing
- ✅ integration.yml - End-to-end integration tests
- ✅ security.yml - Security scanning
- ✅ use-reusable-workflows.yml - Reusable workflow examples

## Workflows That Should NOT Run:

- ❌ rust-ci.yml (only on push to main, or if rust files changed)
- ❌ python-ci.yml (only on push to main, or if python files changed)
- ❌ docker.yml (only on push to main/develop)

## Test Date

Created: $(date)

This file can be deleted after PR testing is complete.

