# BOROSEC AI NANO — implementation status

This document distinguishes implemented code, CI-validated code and unverified device behavior. Nothing in this repository should be marketed as a production antivirus until all release gates pass.

## Workstream status

| Workstream | Current state | Remaining production dependency |
|---|---|---|
| Rust Windows Service | Development service runs an alert-only filesystem watcher on the BOROSEC-managed `%ProgramData%\BOROSEC\Watch` folder and handles Stop/Shutdown. | Clean Windows 10/11 install/start/stop tests, service recovery policy, log rotation and privilege review |
| YARA-X | External CLI adapter for explicit single-file scans; rules must be supplied locally. Not connected to service or dashboard. | Pinned engine build, reviewed ruleset, license review, timeout/size limits and Windows integration tests |
| ClamAV | External `clamscan` adapter for explicit single-file scans; engine/database must be installed locally. Not connected to service or dashboard. | Supported distribution, signature update policy, file-size/timeout limits, Windows integration and EICAR validation |
| Ransomware behavior | Alert-only recursive directory watcher is available as CLI and connected to service lifecycle; service watches only its dedicated ProgramData folder. | Validate event delivery, false-positive rate, resource use and recovery behavior on Windows |
| USB / process monitoring | Metadata-only process snapshot and polling for new process/USB removable-drive mount changes; Tauri can request a local snapshot. | Real USB device compatibility, polling overhead, process PID reuse handling and privacy review |
| Tauri 2 | Native shell exposes runtime status and local telemetry snapshot. Dashboard scan button remains a clearly labeled UI demo. | Connect UI to real scan workflow and service using authenticated local IPC; clean-machine WebView2 test |
| Qwen3-0.6B | Not integrated | Model artifact/runtime, license review, memory/CPU benchmark and advisory-only safety design |
| QPay | API scaffold only; checkout deliberately returns 501 | Merchant credentials, approved invoice flow, callback verification and sandbox tests |
| Automatic licensing | Not implemented | PostgreSQL persistence, Ed25519 key custody, device binding, offline grace and clock-tamper tests |
| Windows installer | Branded per-user NSIS configuration and CI build/artifact workflow implemented. Artifact is available only after a successful workflow run. | Clean Windows 10/11 install/upgrade/repair/uninstall tests, code signing, WebView2 strategy and service integration |

## Target architecture
- **borosec-agent**: small Rust Windows service. Starts under Windows Service Control Manager and runs bounded monitoring tasks.
- **Detection adapters**: YARA-X and ClamAV are optional external engines. Missing engine/rules is unavailable, never silently clean.
- **Telemetry**: process, removable-volume and file-change metadata. Keep metadata local; do not upload file contents by default.
- **Behavior scoring**: explainable, rate-limited heuristics. Alert first; no automatic destructive response.
- **Desktop**: Tauri 2 shell around React UI. UI currently reads a telemetry snapshot directly; authenticated IPC to the service is not implemented.
- **AI**: optional local Qwen3-0.6B assistant, disabled by default, invoked only on demand. It cannot override deterministic engine verdicts.
- **License API**: PostgreSQL-backed order and entitlement state. QPay callback is only a signal; verify invoice status server-to-server before committing payment and issuing a signed entitlement.
- **Installer**: branded per-user NSIS bundle for the desktop app. Windows service installation remains a separate administrator action; production signing and lifecycle integration are not implemented.

## Safety requirements
1. Never disable Microsoft Defender.
2. Never delete or quarantine a file without an explicit, reversible user action.
3. Treat engine timeouts, missing signatures and unavailable telemetry as **unknown**, not clean.
4. Apply resource limits to file size, scan duration, queue depth and model memory before production.
5. Keep QPay secrets and Ed25519 private keys on the server, never in the desktop binary.
6. Do not activate a paid license from a browser redirect or unverified callback.
7. Do not present the UI demo as a real scan or report an active protection state without a verified agent connection.

## Release gates
- Windows 10/11 clean-machine install, upgrade, repair and uninstall tests.
- Rust unit/integration tests, Clippy and dependency/license audit.
- EICAR test-file validation for supported signature engines (never use live malware samples).
- Ransomware heuristic tests with synthetic benign workloads and controlled test fixtures.
- USB/process telemetry compatibility, resource overhead and privacy review.
- Payment sandbox tests: success, failure, duplicate callback, timeout, amount mismatch and refund.
- License signature, expiry, device limit, offline grace and clock-tampering tests.
- Signed installer, reproducible dependency resolution and release artifact checks.
- Independent security review before production antivirus claims.
