# Signature engine adapter

The Rust agent now exposes a read-only, single-file signature scan command backed by external YARA-X and ClamAV command-line tools.

## Requirements

- YARA-X CLI: install the official YARA-X command-line binary, named `yr`.
- ClamAV: install ClamAV and ensure `clamscan` is on PATH. ClamAV requires a usable signature database; install/update official signatures using the supported ClamAV setup for the platform.
- YARA-X rules: provide a reviewed local .yar/.yara file or directory. BOROSEC does not download or execute unreviewed rules automatically.

## Usage

From the repository root:

```powershell
cargo run --manifest-path agent/Cargo.toml -- scan-engines .\sample.bin --yara-rules .\rules
```

If the executables are not on PATH, pass their absolute paths:

```powershell
cargo run --manifest-path agent/Cargo.toml -- scan-engines .\sample.bin --yara-rules .\rules --yara-bin C:\Tools\yr.exe --clamav-bin C:\Program Files\ClamAV\clamscan.exe
```

The command emits JSON with a per-engine verdict:

- `threat`: a configured engine reported a signature match.
- `no_match`: the engine completed and reported no signature match. This is not a guarantee that a file is safe.
- `unavailable`: an executable or reviewed YARA-X rules path is missing.
- `error`: the engine did not complete or its output could not be interpreted.

The aggregate verdict is `no_match` only when every configured engine completed successfully with no match. Missing engines, missing rules, and errors are never converted into a clean verdict.

## Current limits

- This is an explicit CLI scan, not yet a background service scan or real-time protection.
- Only one regular file is accepted; recursive directory scheduling and bounded worker queues are future work.
- No files are modified, quarantined, or deleted.
- The adapter does not bundle third-party engine binaries or signatures. Distribution, update integrity, licensing review, Windows clean-machine validation, and EICAR-only integration tests remain release gates.
- ClamAV's one-shot scanner loads its database for each invocation; a future daemon adapter may reduce repeated scan startup overhead, but must use a secured local socket and must never expose unauthenticated TCP access.
