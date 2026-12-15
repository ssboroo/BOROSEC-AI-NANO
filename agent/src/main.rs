use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{fs::File, io::Read, path::{Path, PathBuf}, time::UNIX_EPOCH};
use walkdir::WalkDir;

#[derive(Parser)]
#[command(name = "borosec", version, about = "BOROSEC AI NANO local security tools")]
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
        if count == 0 { break; }
        hasher.update(&buffer[..count]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn scan(root: &Path) -> Result<ScanSummary> {
    anyhow::ensure!(root.exists(), "path does not exist: {}", root.display());
    let mut records = Vec::new();
    let mut errors = 0usize;

    for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(Result::ok) {
        if !entry.file_type().is_file() { continue; }
        let path = entry.path();
        match (|| -> Result<FileRecord> {
            let metadata = path.metadata()?;
            let modified_unix = metadata.modified().ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs());
            Ok(FileRecord {
                path: path.display().to_string(),
                size: metadata.len(),
                sha256: hash_file(path)?,
                modified_unix,
            })
        })() {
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
            println!("{}", serde_json::json!({
                "product": "BOROSEC AI NANO",
                "version": env!("CARGO_PKG_VERSION"),
                "mode": "local",
                "protection_status": "development",
                "safe_mode": true
            }));
        }
    }
    Ok(())
}
