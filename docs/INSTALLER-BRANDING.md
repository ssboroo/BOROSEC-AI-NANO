# BOROSEC AI NANO — Windows Installer Branding

The Tauri 2 NSIS installer is branded with a dark-navy and gold BOROSEC identity.

## Generated assets

The desktop Tauri build script generates these assets before bundling:

- `desktop/src-tauri/icons/icon.ico` — application, installer and uninstaller icon.
- `desktop/src-tauri/icons/installer-header.bmp` — 150 × 57 NSIS page header.
- `desktop/src-tauri/icons/installer-sidebar.bmp` — 164 × 314 welcome/finish artwork.

The assets are generated from source in `desktop/src-tauri/build.rs`; generated binaries do not need to be committed.

## Build the Windows installer

Run from the repository root in PowerShell on Windows:

```powershell
cd desktop
npm install
npm run tauri:build
```

The NSIS installer is emitted under `desktop/src-tauri/target/release/bundle/nsis/` (the exact filename includes the product version).

## Installer behavior

- Per-user install by default; it does not require elevation just to install the desktop shell.
- Creates Start Menu shortcuts under the BOROSEC folder.
- Uses LZMA compression.
- Uses the same brand icon for install and uninstall.
- Does not disable Microsoft Defender, install a kernel driver, or silently install/start the Windows service.

The current installer packages the Tauri desktop application only. The development Windows service still has to be installed separately with the documented elevated PowerShell script. Do not describe this installer as a complete endpoint-protection deployment until service lifecycle, permissions, upgrade/uninstall cleanup, and signed release packaging are implemented and tested.
