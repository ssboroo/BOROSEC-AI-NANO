use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};
use walkdir::WalkDir;

#[derive(Parser)]
#[command(\n    name = "borosec",\n    version,\n    about = "BOROSEC AI NANO local security tools"\n)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Build a read-only file inventory with SHA-256 hashes.
    Scan { path: PathBuf },
    /// Print agent version and safety status.
    Status,
}

#[derive(Serialize)]
struct FileRecord {
    path: String,
    size: u64,
    sha256: String,
    modified_unix: Option<u64>,
}

#[derive(Serialize)]
struct ScanSummary {
    scanned: usize,
    errors: usize,
    records: Vec<FileRecord>,
    note: &'static str,
}

fn hash_file(path: &Path) -> Result<String> {
    let mut file = File::open(path).with_context(|| format!("open {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn scan(root: &Path) -> Result<ScanSummary> {
    anyhow::ensure!(root.exists(), "path does not exist: {}", root.display());
    let mut records = Vec::new();
    let mut errors = 0usize;

    for entry in WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_map(|entry| entry.ok())
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let record = (|| -> Result<FileRecord> {
            let metadata = path.metadata()?;
            let modified_unix = metadata
                .modified()
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|duration| duration.as_secs());
            Ok(FileRecord {
                path: path.display().to_string(),
                size: metadata.len(),
                sha256: hash_file(path)?,
                modified_unix,
            })
        })();

        match record {
            Ok(record) => records.push(record),
            Err(_) => errors += 1,
        }
    }

    let scanned = records.len();
    Ok(ScanSummary {
        scanned,
        errors,
        records,
        note: "Read-only inventory only; a hash is not a malware verdict. No files were modified or deleted.",
    })
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Scan { path } => {
            let report = scan(&path)?;
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        Commands::Status => {
            println!(
                "{}",
                serde_json::json!({
                    "product": "BOROSEC AI NANO",
                    "version": env!("CARGO_PKG_VERSION"),
                    "mode": "local",
                    "protection_status": "development",
                    "safe_mode": true
                })
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{\n        fs,\n        time::{SystemTime, UNIX_EPOCH},\n    };

    #[test]
    fn hashes_known_content() {
        let path = std::env::temp_dir().join(format!(
            "borosec-hash-{}.txt",
            SystemTime::now()\n                .duration_since(UNIX_EPOCH)\n                .unwrap()\n                .as_nanos()
        ));
        fs::write(&path, b"hello").unwrap();
        let hash = hash_file(&path).unwrap();
        let _ = fs::remove_file(&path);
        assert_eq!(\n            hash,\n            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"\n        );
    }

    #[test]
    fn scan_is_read_only_and_counts_files() {
        let dir = std::env::temp_dir().join(format!(
            "borosec-scan-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("sample.txt"), b"safe test data").unwrap();
        let result = scan(&dir).unwrap();
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(result.scanned, 1);
        assert_eq!(result.errors, 0);
        assert_eq!(result.records[0].size, 14);
    }
}
