use anyhow::Result;
use serde::Serialize;
use std::{collections::HashSet, thread, time::Duration};
use sysinfo::{ProcessesToUpdate, System};

#[derive(Debug, Serialize, Clone)]
pub struct ProcessRecord {
    pub pid: u32,
    pub name: String,
    pub executable: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TelemetrySnapshot {
    pub processes: Vec<ProcessRecord>,
    pub removable_drives: Vec<String>,
    pub note: &'static str,
}

pub fn snapshot() -> TelemetrySnapshot {
    let mut system = System::new();
    system.refresh_processes(ProcessesToUpdate::All, true);
    let mut processes: Vec<ProcessRecord> = system.processes().iter().map(|(pid, process)| {
        ProcessRecord {
            pid: pid.as_u32(),
            name: process.name().to_string_lossy().into_owned(),
            executable: process.exe().map(|path| path.display().to_string()),
        }
    }).collect();
    processes.sort_by_key(|process| process.pid);
    TelemetrySnapshot {
        processes,
        removable_drives: removable_drives(),
        note: "Metadata-only local telemetry. No process is terminated and no USB content is read.",
    }
}

#[cfg(windows)]
fn removable_drives() -> Vec<String> {
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives, DRIVE_REMOVABLE};
    let mut drives = Vec::new();
    // The API reads the mounted drive-letter bitmap; it does not open or inspect file contents.
    let mask = unsafe { GetLogicalDrives() };
    for index in 0..26 {
        if mask & (1 << index) == 0 { continue; }
        let letter = (b'A' + index as u8) as char;
        let root: Vec<u16> = format!("{letter}:\\").encode_utf16().chain(std::iter::once(0)).collect();
        let drive_type = unsafe { GetDriveTypeW(root.as_ptr()) };
        // DRIVE_REMOVABLE is the documented GetDriveTypeW value 2.\n        if drive_type == 2 {
            drives.push(format!("{letter}:"));
        }
    }
    drives
}

#[cfg(not(windows))]
fn removable_drives() -> Vec<String> { Vec::new() }

#[derive(Debug, Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
enum DeviceEvent {
    ProcessStarted { pid: u32, name: String, executable: Option<String> },
    UsbMounted { drive: String },
    UsbRemoved { drive: String },
}

pub fn run_monitor() -> Result<()> {
    let initial = snapshot();
    println!("{}", serde_json::to_string(&initial)?);
    let mut known_pids: HashSet<u32> = initial.processes.into_iter().map(|process| process.pid).collect();
    let mut known_drives: HashSet<String> = removable_drives().into_iter().collect();

    loop {
        thread::sleep(Duration::from_secs(5));
        let current = snapshot();
        for process in &current.processes {
            if known_pids.insert(process.pid) {
                println!("{}", serde_json::to_string(&DeviceEvent::ProcessStarted {
                    pid: process.pid, name: process.name.clone(), executable: process.executable.clone()
                })?);
            }
        }
        let drives: HashSet<String> = current.removable_drives.into_iter().collect();
        for drive in drives.difference(&known_drives) {
            println!("{}", serde_json::to_string(&DeviceEvent::UsbMounted { drive: drive.clone() })?);
        }
        for drive in known_drives.difference(&drives) {
            println!("{}", serde_json::to_string(&DeviceEvent::UsbRemoved { drive: drive.clone() })?);
        }
        known_pids = current.processes.iter().map(|process| process.pid).collect();
        known_drives = drives;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_is_metadata_only_and_has_expected_shape() {
        let result = snapshot();
        assert!(!result.note.is_empty());
        assert!(result.processes.iter().all(|process| process.pid > 0));
    }
}
