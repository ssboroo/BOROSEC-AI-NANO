# Security boundaries and release gates

## Safe behavior
- The initial Rust scanner is read-only: it inventories files and calculates SHA-256.
- A hash or filename heuristic is not a malware verdict.
- Do not disable Microsoft Defender or Windows security controls.
- Do not automatically delete, encrypt, or modify user files.
- Quarantine/restore must be explicit, reversible, access-controlled and audited.

## Detection roadmap
1. Integrate a maintained signature engine and YARA-X with pinned, reviewed rules.
2. Add PE metadata and behavior telemetry with explicit privacy controls.
3. Add a small, validated classifier only after dataset evaluation.
4. Keep LLM analysis optional and advisory; it must not make autonomous destructive decisions.

## Subscription security
- QPay callback is a notification, not proof of payment.
- Verify invoice/payment status server-to-server and compare amount, currency, invoice and order.
- Make payment processing idempotent.
- Bank transfers require verified statement/API reconciliation or documented manual approval.
- Sign licenses server-side with Ed25519; ship only the public key in the desktop client.
- FREE protection must continue after paid entitlement expiry.
- Never embed QPay secrets or signing private keys in the Windows application.

## Production release gates
- Unit and integration tests pass.
- EICAR test in an isolated test environment.
- False-positive and false-negative evaluation on a documented dataset.
- Windows 10/11 compatibility tests.
- Offline and clock-tampering tests for licensing.
- Threat model and privacy notice reviewed.
- Independent security review before marketing as endpoint protection.
