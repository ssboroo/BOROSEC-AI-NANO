# Tauri 2 and Windows installer plan

## Desktop integration

The current `desktop/` directory is a Vite/React preview. Tauri 2 has not yet been integrated. The target is a Tauri shell with a narrow command surface:
- `agent_status`
- `request_scan(path)`
- `list_recent_findings`
- `get_feature_state`

Validate all paths and arguments in Rust. Do not expose arbitrary shell execution, filesystem write, process termination or service-control commands to the webview. Use Tauri capabilities to restrict IPC to the first-party UI.

The desktop UI must show a clear distinction between an unavailable engine, a clean scan and a failed scan.

## Installer

Use Tauri's Windows NSIS or MSI bundling after the service binary and UI bridge are implemented. Installer requirements:
- Request elevation only for service installation.
- Install binaries under Program Files and mutable data under ProgramData.
- Create a dedicated service identity with minimum permissions.
- Configure service recovery and graceful shutdown.
- Preserve user settings during upgrades.
- Offer a clean uninstall and disclose retained logs.
- Never change Microsoft Defender settings.
- Sign release binaries and installer with the publisher certificate.

## Local developer build

Tauri 2 requires the Windows Rust toolchain, Node.js, and the Microsoft C++ build tools. Windows WebView2 Runtime is required at runtime (or use a supported installer bootstrapper strategy). This repo does not yet produce an installer.
