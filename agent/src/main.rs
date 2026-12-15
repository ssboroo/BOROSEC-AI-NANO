use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{fs::File, io::Read, path::{Path, PathBuf}, time::UNIX_EPOCH};
use walkdir::WalkDir;

#[cfg(windows)]
mod windows_service;
mod engines;
mod ransomware;
mod telemetry;

#[derive(Parser)]
#[command(name = "borosec", version, about = "BOROSEC AI NANO local security tools")]
struct Cli { #[command(subcommand)] command: Commands }

#[derive(Subcommand)]
enum Commands {
    /// Build a read-only file inventory with SHA-256 hashes.
    Scan { path: PathBuf },
    /// Scan one file with installed YARA-X and/or ClamAV engines.
    ScanEngines(engines::EngineArgs),
    /// Monitor a directory for rapid ransomware-like file activity (alert only).
    Monitor(ransomware::MonitorArgs),
    /// Print a metadata-only process and removable-drive snapshot.
    Telemetry,
    /// Watch for new processes and removable USB drive mount/unmount events.
    MonitorDevices,
    /// Print agent version and safety status.
    Status,
}

#[derive(Serialize)]
struct FileRecord { path: String, size: u64, sha256: String, modified_unix: Option<u64> }
#[derive(Serialize)]
struct ScanSummary { scanned: usize, errors: usize, records: Vec<FileRecord>, note: &'static str }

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
    for entry in WalkDir::new(root).follow_links(false).into_iter().filter_map(|entry| entry.ok()) {
        if !entry.file_type().is_file() { continue; }
        let path = entry.path();
        let record = (|| -> Result<FileRecord> {
            let metadata = path.metadata()?;
            let modified_unix = metadata.modified().ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|duration| duration.as_secs());
            Ok(FileRecord {
                path: path.display().to_string(),
                size: metadata.len(),
                sha256: hash_file(path)?,
                modified_unix,
            })
        })();
        match record { Ok(record) => records.push(record), Err(_) => errors += 1 }
    }
    let scanned = records.len();
    Ok(ScanSummary {
        scanned, errors, records,
        note: "Read-only inventory only; a hash is not a malware verdict. No files were modified or deleted.",
    })
}

fn main() -> Result<()> {
    #[cfg(windows)]
    if std::env::args().nth(1).as_deref() == Some("service") {
        return windows_service::run();
    }
    let cli = Cli::parse();
    match cli.command {
        Commands::Scan { path } => println!("{}", serde_json::to_string_pretty(&scan(&path)?)?),
        Commands::ScanEngines(args) => println!("{}", serde_json::to_string_pretty(&engines::run(args)?)?),
        Commands::Monitor(args) => ransomware::run(args)?,
        Commands::Telemetry => println!("{}", serde_json::to_string_pretty(&telemetry::snapshot())?),
        Commands::MonitorDevices => telemetry::run_monitor()?,
        Commands::Status => println!("{}", serde_json::json!({
            "product":"BOROSEC AI NANO", "version":env!("CARGO_PKG_VERSION"),
            "mode":"local", "protection_status":"development", "safe_mode":true
        })),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, time::{SystemTime, UNIX_EPOCH}};

    #[test]
    fn hashes_known_content() {
        let path = std::env::temp_dir().join(format!("borosec-hash-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        fs::write(&path, b"hello").unwrap();
        let hash = hash_file(&path).unwrap();
        let _ = fs::remove_file(&path);
        assert_eq!(hash, "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824");
    }

    #[test]
    fn scan_is_read_only_and_counts_files() {
        let dir = std::env::temp_dir().join(format!("borosec-scan-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("sample.txt"), b"safe test data").unwrap();
        let result = scan(&dir).unwrap();
        let _ = fs::remove_dir_all(&dir);
        assert_eq!(result.scanned, 1);
        assert_eq!(result.errors, 0);
        assert_eq!(result.records[0].size, 14);
    }
}
