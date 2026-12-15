# Ransomware behavior monitor (development)

BOROSEC includes an opt-in, alert-only filesystem activity monitor. It watches one user-selected directory recursively and looks for a burst of file changes combined with repeated delete/rename activity.

## Run

\`\`\`powershell
cargo run --manifest-path agent/Cargo.toml -- monitor "$env:USERPROFILE\\Documents"
\`\`\`

Tune the initial heuristic threshold and time window:

\`\`\`powershell
cargo run --manifest-path agent/Cargo.toml -- monitor "$env:USERPROFILE\\Documents" --threshold 40 --window-seconds 10
\`\`\`

The default threshold is 30 relevant events in 10 seconds, across multiple paths, with at least one third of the events classified as remove/rename. The values are development defaults, not calibrated production thresholds.

## Safety and limitations

- This is an explicit foreground CLI command; it is not yet wired into the Windows service or desktop UI.
- It reports a heuristic alert only. It does not identify a malware process, stop a process, block writes, restore files, quarantine, or delete anything.
- File-system notification providers can coalesce, duplicate, or omit events. Alerts can be false positives; absence of an alert does not mean a device is safe.
- The monitor does not inspect file contents or calculate entropy.
- Start with a test directory containing disposable files. Do not point it at critical system folders during development.
- Next engineering work: Windows-specific telemetry tests, process attribution, configurable exclusions, alert deduplication, and threshold calibration against synthetic benign workloads.
