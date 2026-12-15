# USB and Process Monitoring

## Implemented development scope

The Rust agent exposes two commands:

```powershell
cargo run --manifest-path agent/Cargo.toml -- telemetry
cargo run --manifest-path agent/Cargo.toml -- monitor-devices
```

- Process telemetry uses the `sysinfo` crate and reports PID, process name and executable path when available.
- Windows USB telemetry polls logical drive letters and reports only drives whose Windows drive type is `DRIVE_REMOVABLE`.
- The monitor reports newly observed process IDs and removable-drive mount/unmount changes every five seconds.
- The Tauri command `get_telemetry_snapshot` returns a one-time local metadata snapshot.

## Safety and limitations

- No process is terminated, suspended or modified.
- No USB file contents are read, scanned, copied or deleted.
- No command lines, document contents or network payloads are collected.
- Process polling is a snapshot/diff mechanism, not kernel-level process creation telemetry; very short-lived processes may be missed.
- Drive-letter polling may not detect every USB storage device, especially devices exposed as fixed disks or through unusual storage drivers.
- The current snapshot is local and is not uploaded to the server.
- This is monitoring telemetry, not a malware verdict or a complete USB protection feature.

## Validation still required

Test on Windows 10 and 11 with removable USB flash drives, external HDD/SSD devices, safe eject, reconnect, multiple users, and high process churn. Measure idle CPU/RAM use and confirm that non-removable volumes are not mislabeled.
