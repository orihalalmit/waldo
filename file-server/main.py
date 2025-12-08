"""Simple file metadata server."""
from typing import List
from fastapi import FastAPI
from pydantic import BaseModel

app = FastAPI(title="File Metadata Server")

# In-memory storage
file_storage: List[dict] = []


class FileMetadata(BaseModel):
    """File metadata model."""

    name: str
    size: int
    modified: str


@app.get("/")
async def root():
    """Health check endpoint."""
    return {"status": "ok", "message": "File metadata server is running"}


@app.post("/files")
async def receive_files(files: List[FileMetadata]):
    """Receive and store file metadata."""
    for file in files:
        file_storage.append(file.model_dump())
    return {
        "status": "success",
        "received": len(files),
        "total_stored": len(file_storage),
    }


@app.get("/files")
async def get_files():
    """Retrieve all stored file metadata."""
    return {"files": file_storage, "count": len(file_storage)}


@app.delete("/files")
async def clear_files():
    """Clear all stored file metadata."""
    file_storage.clear()
    return {"status": "success", "message": "All files cleared"}


if __name__ == "__main__":
    import uvicorn

    uvicorn.run(app, host="0.0.0.0", port=8000)

