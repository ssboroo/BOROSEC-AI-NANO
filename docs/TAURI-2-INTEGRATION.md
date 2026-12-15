# Tauri 2 Desktop Integration

## Implemented

- Tauri 2 application shell under `desktop/src-tauri`.
- React/Vite frontend build and Tauri dev/build scripts.
- Native command `get_runtime_status` returns development status.
- Native command `get_telemetry_snapshot` calls the Rust agent library and returns local process and removable-drive metadata.
- The UI detects the Tauri runtime and displays live snapshot counts; browser preview remains supported.

## Run on Windows

Install Rust stable, Node.js 20+, and the Windows WebView2 Runtime.

```powershell
cd desktop
npm install
npm run tauri:dev
```

Build the NSIS package:

```powershell
npm run tauri:build
```

The bundle is a development artifact until signing and clean-machine validation are complete.

## Not yet connected

- Tauri does not yet start, stop or configure the Windows service.
- The service's dedicated ProgramData watch folder is not configurable from the UI.
- File scan and signature-engine commands are not exposed through Tauri.
- There is no authenticated local IPC protocol between the UI and an independently running service.
- There is no signed installer or automatic update mechanism.

## Release gates

Verify WebView2 bootstrap behavior, service installation permissions, app upgrade/uninstall, code signing, local IPC authorization, crash recovery and clean Windows 10/11 installs before production distribution.
