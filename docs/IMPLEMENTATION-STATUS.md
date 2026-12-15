# BOROSEC AI NANO — implementation status

This document separates working code from integration scaffolding. Nothing in this repository should be marketed as a production antivirus until the release gates below pass.

## Workstream status

| Workstream | Current state | Production dependency |
|---|---|---|
| Rust Windows Service | Development heartbeat service implemented; install/uninstall scripts added. No detection loop is connected yet. | Verify Windows build and lifecycle tests, then connect bounded agent tasks |
| YARA-X | External CLI adapter implemented for explicit single-file scans; rules must be supplied locally. Not connected to service. | Pinned engine build, reviewed ruleset, license review and Windows integration tests |
| ClamAV | External clamscan adapter implemented for explicit single-file scans; engine/database must be installed locally. Not connected to service. | Supported distribution, signature update policy, Windows integration tests and EICAR validation |
| Ransomware behavior | Alert-only directory watcher and burst heuristic added as explicit CLI command; not yet connected to Windows Service. | Windows event-source validation, baseline tuning, false-positive evaluation and controlled EICAR-free behavior tests |
| USB / process monitoring | Not implemented | Windows device/process event providers, least-privilege permissions |
| Tauri 2 | Desktop remains Vite/React preview | Tauri shell, Rust command bridge, Windows signing |
| Qwen3-0.6B | Not integrated | Model artifact, runtime, model license review and benchmark |
| QPay | API scaffold only; checkout deliberately returns 501 | Merchant credentials, approved invoice code, callback URL and sandbox verification |
| Automatic licensing | Not implemented; signed-license design documented | Persistent database, Ed25519 key custody, device binding and renewal policy |
| Windows installer | Not implemented | Release binaries, WebView2 strategy, code signing and clean-machine tests |

## Target architecture

- **borosec-agent**: small Rust Windows service. Starts at boot, reports health and runs bounded scheduled tasks.
- **Detection adapters**: YARA-X and ClamAV are optional engines. A missing engine must be reported as unavailable, never silently treated as a clean result.
- **Telemetry**: Windows process, removable-volume and file-change events. Keep metadata local; do not upload file contents by default.
- **Behavior scoring**: explainable, rate-limited heuristics. Alert first; no automatic destructive response.
- **Desktop**: Tauri 2 shell around the React UI. UI calls the agent through a narrow, authenticated local IPC contract.
- **AI**: optional local Qwen3-0.6B assistant, disabled by default, invoked only on demand. It cannot override deterministic engine verdicts.
- **License API**: PostgreSQL-backed order and entitlement state. QPay callback is only a signal; verify invoice status server-to-server before committing payment and issuing a signed entitlement.
- **Installer**: signed MSI/NSIS package with service install, upgrade, rollback and uninstall support.

## Safety requirements

1. Never disable Microsoft Defender.
2. Never delete or quarantine a file without an explicit, reversible user action.
3. Treat engine timeouts, missing signatures and unavailable telemetry as **unknown**, not clean.
4. Apply resource limits to file size, scan duration, queue depth and model memory.
5. Keep QPay secrets and Ed25519 private keys on the server, never in the desktop binary.
6. Do not activate a paid license from a browser redirect or unverified callback.
7. Preserve FREE functionality after a paid entitlement expires.

## Release gates

- Windows 10/11 clean-machine install, upgrade, repair and uninstall tests.
- Rust unit/integration tests and dependency/license audit.
- EICAR test-file validation for supported signature engines (never use live malware samples).
- Ransomware heuristic tests with synthetic benign workloads and controlled test fixtures.
- USB/process telemetry permission and privacy review.
- Payment sandbox tests: success, failure, duplicate callback, timeout, amount mismatch and refund.
- License signature, expiry, device limit, offline grace and clock-tampering tests.
- Signed installer and reproducible release artifact checks.
