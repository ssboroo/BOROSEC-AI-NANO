# BOROSEC AI NANO

Lightweight, local-first Windows endpoint security for Mongolia.

> Status: early development scaffold. This repository is not yet a production antivirus and must not be marketed as one.

## Product principles
- Local-first detection; cloud is only for subscriptions, payments and signed license refresh.
- FREE protection remains available when a paid subscription expires or the PC is offline.
- Small Rust agent; AI is optional and on-demand, never required for core detection.
- Never disable Microsoft Defender or silently delete files.
- Quarantine and restore are explicit, auditable operations.

## Planned architecture
- `agent/`: Rust Windows endpoint agent and local scanner.
- `desktop/`: Tauri + React desktop UI (planned).
- `server/`: FastAPI subscription/licensing API (planned).
- `docs/`: threat model, privacy, payment and release notes.

## Development status
The initial commit establishes the project structure and safe development contracts. Detection coverage, Windows service integration, QPay production integration, signed licensing and installer packaging require implementation and testing before release.

## License
TBD. Third-party model, ruleset and dependency licenses must be reviewed individually before redistribution.
