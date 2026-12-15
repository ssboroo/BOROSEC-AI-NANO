# Ransomware behavior monitor (development)

BOROSEC includes an alert-only filesystem activity monitor. The CLI watches one user-selected directory recursively. The Windows Service watches only its dedicated `%ProgramData%\\BOROSEC\\Watch` folder so it does not silently monitor user documents or system folders.

## CLI run

```powershell
cargo run --manifest-path agent/Cargo.toml -- monitor "$env:USERPROFILE\\Documents"
```

Tune the initial heuristic threshold and time window:

```powershell
cargo run --manifest-path agent/Cargo.toml -- monitor "$env:USERPROFILE\\Documents" --threshold 40 --window-seconds 10
```

The default threshold is 30 relevant events in 10 seconds, across multiple paths, with at least one third of the events classified as remove/rename. The values are development defaults, not calibrated production thresholds.

## Windows Service

The service creates and watches:

```text
%ProgramData%\\BOROSEC\\Watch
```

Alerts are appended as JSON Lines to:

```text
%ProgramData%\\BOROSEC\\Logs\\behavior-alerts.jsonl
```

The service accepts Stop/Shutdown and exits its watcher cleanly. It does not automatically watch Desktop, Documents, Downloads or all user profiles.

## Safety and limitations

- It reports a heuristic alert only. It does not identify a malware process, stop a process, block writes, restore files, quarantine, or delete anything.
- File-system notification providers can coalesce, duplicate, or omit events. Alerts can be false positives; absence of an alert does not mean a device is safe.
- The monitor does not inspect file contents or calculate entropy.
- Start with a test directory containing disposable files. Do not point it at critical system folders during development.
- Production gates: Windows event-source validation, service install/start/stop tests, alert deduplication, process attribution, configurable exclusions, and threshold calibration against synthetic benign workloads.
