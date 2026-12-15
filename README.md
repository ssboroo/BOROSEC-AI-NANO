# BOROSEC AI NANO

Lightweight, local-first Windows endpoint security for Mongolia.

> **Development preview only.** This repository is an early scaffold, not a production antivirus. Do not rely on it as your only security control or market it as proven malware protection.

## Product principles
- Local-first detection; cloud is only for subscriptions, payments and signed license refresh.
- FREE protection remains available when a paid subscription expires or the PC is offline.
- Small Rust agent; AI is optional and on-demand, never required for core detection.
- Never disable Microsoft Defender or silently delete files.
- Quarantine and restore must be explicit, reversible and auditable.

## Repository layout
- `agent/`: Rust read-only file inventory scanner (SHA-256).
- `desktop/`: React + Vite UI with a Tauri 2 native desktop shell.
- `server/`: FastAPI subscription/licensing API scaffold.
- `docs/`: security boundaries and payment/licensing design.

## Run locally

### Rust agent
Install Rust stable, then:
```powershell
cd agent
cargo run -- status
cargo run -- scan "$env:USERPROFILE\Downloads"
cargo test
```
The scanner only reads files and calculates SHA-256. A hash is not a malware verdict.

### Desktop UI preview
Install Node.js 20+:
```powershell
cd desktop
npm install
npm run dev
```
The browser UI remains a preview. On Windows, run the native shell with `npm run tauri:dev` from `desktop/`; native telemetry currently exposes local process and removable-drive metadata only.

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

## Planned next steps
1. Connect desktop UI to the Rust agent through a Tauri command bridge.
2. Add reviewed YARA-X rules and a maintained signature engine.
3. Add Windows event telemetry and explicit reversible quarantine.
4. Implement PostgreSQL-backed subscriptions and signed license issuance.
5. Integrate QPay Merchant V2 with server-to-server payment verification.
6. Add bank statement reconciliation and admin approval audit trail.
7. Evaluate false positives/negatives and perform a security review before production.

## License
TBD. Third-party model, ruleset and dependency licenses must be reviewed individually before redistribution.


## Engineering status

See [implementation status](docs/IMPLEMENTATION-STATUS.md), [engine integration design](docs/ENGINE-INTEGRATION.md), and [Tauri/installer plan](docs/TAURI-AND-INSTALLER.md). These documents explicitly distinguish implemented code from planned integrations.

On Windows, run the read-only prerequisite check:
```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\check-windows-prerequisites.ps1
```

The Rust CLI includes read-only inventory, external signature-engine adapters, alert-only ransomware behavior monitoring, and metadata-only USB/process telemetry. The Windows service runs the ransomware watcher only in its dedicated ProgramData folder. The Tauri 2 shell exposes local status and telemetry snapshot commands but does not yet control the service or perform full endpoint protection. Qwen3 inference, live QPay checkout, signed license activation and a production-signed installer remain unimplemented. Do not interpret the dashboard as active antivirus protection.
