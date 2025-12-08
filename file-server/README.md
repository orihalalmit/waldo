# File Server (Python/FastAPI)

A simple REST API server that receives and stores file metadata from agents.

## Features

- FastAPI-based REST API
- In-memory storage (no database required)
- Endpoints for receiving, retrieving, and clearing file metadata
- Comprehensive test coverage

## Endpoints

- `GET /` - Health check
- `POST /files` - Receive file metadata (array of objects)
- `GET /files` - Retrieve all stored metadata
- `DELETE /files` - Clear all stored data

## Usage

```bash
# Install dependencies
pip install -r requirements.txt

# Run server
python main.py

# Or with uvicorn directly
uvicorn main:app --reload
```

## Running Tests

```bash
pytest test_main.py -v
```

## Docker

```bash
# Build image
docker build -t file-server .

# Run container
docker run -p 8000:8000 file-server
```

## GitHub Actions Workflows

This component is tested by:
- `python-ci.yml` - Basic CI with pytest, ruff, black
- `matrix-ci.yml` - Multi-version Python testing
- `docker.yml` - Docker image builds
- `integration.yml` - End-to-end testing with agent

