"""Tests for file metadata server."""
from fastapi.testclient import TestClient
from main import app, file_storage

client = TestClient(app)


def setup_function():
    """Clear storage before each test."""
    file_storage.clear()


def test_root():
    """Test health check endpoint."""
    response = client.get("/")
    assert response.status_code == 200
    assert response.json()["status"] == "ok"


def test_post_files():
    """Test posting file metadata."""
    files = [
        {"name": "test.txt", "size": 100, "modified": "1234567890"},
        {"name": "test2.txt", "size": 200, "modified": "1234567891"},
    ]
    response = client.post("/files", json=files)
    assert response.status_code == 200
    data = response.json()
    assert data["status"] == "success"
    assert data["received"] == 2
    assert data["total_stored"] == 2


def test_get_files():
    """Test retrieving file metadata."""
    # First post some files
    files = [{"name": "test.txt", "size": 100, "modified": "1234567890"}]
    client.post("/files", json=files)

    # Then retrieve them
    response = client.get("/files")
    assert response.status_code == 200
    data = response.json()
    assert data["count"] == 1
    assert len(data["files"]) == 1
    assert data["files"][0]["name"] == "test.txt"


def test_clear_files():
    """Test clearing file metadata."""
    # Post some files
    files = [{"name": "test.txt", "size": 100, "modified": "1234567890"}]
    client.post("/files", json=files)

    # Clear them
    response = client.delete("/files")
    assert response.status_code == 200

    # Verify they're gone
    response = client.get("/files")
    assert response.json()["count"] == 0

