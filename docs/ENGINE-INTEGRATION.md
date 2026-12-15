# Detection engine and telemetry integration plan

## YARA-X adapter

Run YARA-X as a pinned, locally installed engine or embed a reviewed library build. The adapter must:
- Check engine availability and version at startup.
- Load only a signed/versioned ruleset from a trusted update channel.
- Compile rules before replacing the active ruleset.
- Enforce scan timeouts and file-size limits.
- Return structured states: `match`, `no_match`, `error`, `unavailable`.
- Include rule identifier, ruleset version and file hash in local audit records.

Do not download arbitrary community rules at runtime. Review provenance, license and false-positive behavior.

## ClamAV adapter

Prefer the maintained ClamAV daemon/CLI interface over bundling unsigned binaries. Detect `clamdscan` / `clamscan` availability, query engine and signature versions, and use bounded scan requests. Signature updates must be authenticated and observable. Missing or stale signatures must be shown as a degraded state.

YARA-X and ClamAV findings are evidence, not an instruction to delete a file. The user must choose a reversible quarantine action.

## Ransomware behavior heuristics

Initial candidate signals:
- Sudden high-rate file rename/write activity across many directories.
- Repeated writes followed by extension changes.
- Rapid modification of many user documents in a short rolling window.
- Attempts to modify common backup locations (telemetry only; do not interfere with backups).

Use per-process rolling windows and a confidence score. Suppress known benign bulk operations only through transparent allowlists. Alert and optionally pause BOROSEC's own scan queue; do not kill processes, block writes, or modify files automatically.

## USB monitoring

Observe Windows device arrival/removal notifications and removable-volume metadata. On insertion, offer an on-demand read-only scan. Do not auto-run files or alter autorun settings. Avoid collecting device serial numbers unless essential and disclosed.

## Process monitoring

Collect process start/exit metadata (image path, PID, parent PID, signer status where available). Do not inject into processes or collect keystrokes, command-line secrets, browser data or memory dumps. Keep records local with bounded retention.

## Resource budget

- Event-driven monitoring; avoid tight polling loops.
- Bounded channels and back-pressure.
- Skip oversized files by policy and report the reason.
- No AI model loaded at startup.
- AI inference only on explicit request, with a configurable memory ceiling.
