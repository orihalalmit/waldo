use anyhow::Result;
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "file-agent")]
#[command(about = "A file metadata collection agent", long_about = None)]
struct Args {
    /// Directory to scan
    #[arg(short, long)]
    dir: PathBuf,

    /// Server URL
    #[arg(short, long, default_value = "http://localhost:8000")]
    server: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct FileMetadata {
    name: String,
    size: u64,
    modified: String,
}

fn scan_directory(path: &PathBuf) -> Result<Vec<FileMetadata>> {
    let mut files = Vec::new();

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let metadata = entry.metadata()?;

        if metadata.is_file() {
            let modified = metadata
                .modified()?
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();

            files.push(FileMetadata {
                name: entry.file_name().to_string_lossy().to_string(),
                size: metadata.len(),
                modified: modified.to_string(),
            });
        }
    }

    Ok(files)
}

fn send_to_server(server_url: &str, files: Vec<FileMetadata>) -> Result<()> {
    let client = reqwest::blocking::Client::new();
    let url = format!("{}/files", server_url);

    let response = client.post(&url).json(&files).send()?;

    if response.status().is_success() {
        println!("Successfully sent {} files to server", files.len());
    } else {
        anyhow::bail!("Server returned error: {}", response.status());
    }

    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();

    println!("Scanning directory: {:?}", args.dir);
    let files = scan_directory(&args.dir)?;
    println!("Found {} files", files.len());

    println!("Sending data to server: {}", args.server);
    send_to_server(&args.server, files)?;
    println!("Data sent to server");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn test_scan_directory() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.txt");
        let mut file = File::create(&file_path).unwrap();
        writeln!(file, "test content").unwrap();
        // Flush and close the file to ensure it's written (especially on Windows)
        drop(file);

        let result = scan_directory(&dir.path().to_path_buf()).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].name, "test.txt");
        assert!(result[0].size > 0);
    }

    #[test]
    fn test_scan_empty_directory() {
        let dir = tempdir().unwrap();
        let result = scan_directory(&dir.path().to_path_buf()).unwrap();
        assert_eq!(result.len(), 0);
    }
}
