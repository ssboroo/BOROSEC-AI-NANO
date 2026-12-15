# BOROSEC AI NANO

Lightweight, local-first Windows endpoint security prototype for Mongolia.

> **Development preview only.** This repository is not a production antivirus or a replacement for Microsoft Defender. Do not rely on it as the sole security control or market it as proven malware protection.

## Product principles
- Local-first detection; cloud services are reserved for future subscriptions, payments and signed license refresh.
- Core FREE functionality is intended to remain available after paid entitlement expiry or while offline; paid licensing is not implemented yet.
- Small Rust agent; AI is optional and on-demand, never required for core detection.
- Never disable Microsoft Defender or Windows security controls.
- Never automatically delete, encrypt, or modify user files.
- Quarantine and restore must be explicit, reversible and auditable before implementation.

## Repository layout
- `agent/`: Rust read-only file inventory, optional external signature-engine adapters, alert-only filesystem behavior watcher, and metadata-only process/USB telemetry.
- `desktop/`: React + Vite UI with a Tauri 2 Windows desktop shell.
- `server/`: FastAPI subscription/licensing API scaffold; payment and license issuance are deliberately disabled.
- `scripts/`: Windows prerequisite and device-validation scripts.
- `docs/`: implementation status, security boundaries and integration notes.

## Run locally

### Rust agent
Install Rust stable, then:
```powershell
cd agent
cargo run -- status
cargo run -- scan "$env:USERPROFILE\Downloads"
cargo test
```
The inventory scanner only reads files and calculates SHA-256. A hash is not a malware verdict. External YARA-X/ClamAV adapters require separately installed tools and reviewed local rules/signatures.

### Desktop UI preview
Install Node.js 20+:
```powershell
cd desktop
npm install
npm run dev
```
The browser UI is a preview. On Windows, run the native shell with `npm run tauri:dev`. Native telemetry currently exposes local process and removable-drive metadata only. The dashboard's scan control is explicitly a UI demo and does not scan files.

### Windows installer
The Tauri 2 project is configured to build a branded per-user NSIS installer:
```powershell
cd desktop
npm install
npm run tauri:build
```
The installer is produced under `desktop/src-tauri/target/release/bundle/nsis/`. A successful GitHub Actions run also publishes a temporary build artifact named `BOROSEC-AI-NANO-Windows-Installer` (14-day retention). The installer currently packages the desktop application only; it does not install or start the Windows service. Clean-machine install, upgrade, repair, uninstall and code-signing validation remain release gates.

### Windows service (development only)
Build the agent and run elevated PowerShell:
```powershell
cargo build --release --manifest-path agent/Cargo.toml
.\scripts\install-service.ps1
Start-Service BOROSEC-AI-NANO
Stop-Service BOROSEC-AI-NANO
.\scripts\uninstall-service.ps1
```
The service watches only its dedicated `%ProgramData%\BOROSEC\Watch` folder and writes alert-only behavior events. It is not a real-time antivirus or ransomware blocker.

### License API scaffold
Install Python 3.12+:
```powershell
cd server
python -m venv .venv
.venv\Scripts\activate
pip install -r requirements.txt
uvicorn app.main:app --reload
```
Open `http://127.0.0.1:8000/docs`. Checkout and license issuance intentionally return HTTP 501 until QPay credentials, verified payment reconciliation, database persistence and Ed25519 signing are implemented.

## Validation
- GitHub Actions runs Rust checks/tests on Windows, Python API tests on Linux, and a Windows Tauri NSIS build.
- On a real Windows 10/11 device, run `powershell -ExecutionPolicy Bypass -File .\scripts\test-windows-device.ps1` from an elevated PowerShell window to exercise service lifecycle and disposable test files. This is a development validation script, not a substitute for independent QA.
- Never test with live malware. Use EICAR only in an isolated, controlled validation environment after the signature engine integration is complete.

## Production release gates
See [implementation status](docs/IMPLEMENTATION-STATUS.md) and [security boundaries](docs/SECURITY-BOUNDARIES.md). Required gates include clean Windows 10/11 install/upgrade/uninstall tests, signed installer, service lifecycle tests, EICAR validation, false-positive evaluation, dependency/license review, payment sandbox tests and an independent security review.

## License
TBD. Third-party model, ruleset and dependency licenses must be reviewed individually before redistribution.
