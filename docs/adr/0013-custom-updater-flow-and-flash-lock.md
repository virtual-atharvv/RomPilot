# ADR 0013: Custom Signed Auto-Updater Flow & Active-Flash Mutual-Exclusion Lock

- **Status:** Accepted (Decision ID `D-013`)
- **Date:** 2026-12-18
- **Decision owner:** Project maintainer

## Context

Section 10 #1 and Phase G of [`docs/BUILD_README.md`](../BUILD_README.md) require recording the desktop application update architecture before wiring remote update fetching and OS installer launching: whether to adopt Tauri's official `tauri-plugin-updater` or build on RomPilot's own audited update verifier in [`crates/vault/src/updater.rs`](../../crates/vault/src/updater.rs) (`rompilot.update.v1`, introduced under ADR [`0008`](0008-stable-registry-and-signed-updater.md) and hardened under ADR [`0009`](0009-stabilize-audited-crypto-pinned-keys-and-platform-tools.md)).

Self-updating a bootloader/partition flashing tool carries high security and hardware-safety stakes:
1. A compromised update manifest or cross-protocol replay from a registry key must never pass verification.
2. Downloaded installers must never fall victim to check-then-swap TOCTOU races or bypass user consent.
3. Most critically, an auto-update check, download, app restart, or installer launch **must never run while a device flash, bootloader unlock, stock restore, or journaled recovery operation is active**, because interrupting a live USB fastboot/sideload write can brick the phone.

## Decision

Adopt **RomPilot's audited custom updater flow** built around `crates/vault::updater` rather than `tauri-plugin-updater`:

1. **Audited Cryptographic & Anti-Rollback Verifier (`crates/vault::updater`, `crates/registry::pinned_keys`):**
   - Keep `UPDATE_MANIFEST_SCHEMA_VERSION = "rompilot.update.v1"` with explicit domain separation (`ROMPILOT_UPDATE_MANIFEST_V1`) preventing replay of registry bundle signatures (`rompilot.registry.v1`).
   - Verify the Ed25519 signature (`ed25519-dalek` `verify_strict` + `is_weak()` rejection via `crates/registry`) over `SignedUpdateManifest::signing_payload()` **before** deserializing untrusted `payload_json`.
   - Enforce `UpdateTrustPolicy::production_pinned` against compiled-in `PRODUCTION_UPDATE_PINNED_KEYS` and `PRODUCTION_UPDATE_PINNED_KEYS` revocations (`production_update_pinned_keys()` / `production_update_revoked_key_ids()`), failing closed when empty (`allow_unpinned_custom_key: false`), rejecting downgrades (`candidate > current` against compiled `CARGO_PKG_VERSION`), rejecting `Beta`/prerelease updates on the Stable channel (`allow_prerelease: false`), validating RFC 3339 `expires_at` timestamps, and pinning artifact/release-note URLs to allowlisted HTTPS `:443` hosts (`DEFAULT_ALLOWED_UPDATE_HOSTS`: `github.com`, `objects.githubusercontent.com`, `releases.rompilot.invalid`).
   - Offline release manifest signing stays strictly inside the isolated [`crates/signer`](../../crates/signer/Cargo.toml) CLI (`rompilot-signer sign-update`), matching the single-sitting [`key-ceremony.md`](../security/key-ceremony.md) OpenSSL PKCS#8 Ed25519 workflow.
2. **Remote HTTPS Check, Explicit Consent, & Private Staging (Phase G completion):**
   - Fetch the signed manifest over HTTPS (`native-tls`, redirect `Policy::none()`, allowlisted origins) via the `DownloadFetcher` boundary.
   - Surface the verified update plan (`app_version`, `summary`, `release_notes_url`, `trust_tier`) and require **explicit user confirmation** (`needs_user_confirmation: true` enforced in `VerifiedUpdatePlan` and `StagedUpdateInstall`) before downloading or launching an installer.
   - Stream downloads via `stage_verified_update_download` (`resumable_download_and_verify` + `stage_verified_file_for_flash`) into an app-owned `0700` read-only `VerifiedFlashStage` directory, then hand off the verified OS installer (`.msi` / `-setup.exe`, `.dmg`, `.AppImage` / `.deb` / `.rpm`) to the OS installer launcher only after explicit user approval.
3. **Active-Flash Mutual-Exclusion Lock (`never during a flash`):**
   - Update checks, manifest/installer downloads, staging, and OS installer launches MUST acquire/check an active-flash mutual-exclusion guard and **fail closed / defer** whenever any device write, bootloader unlock, stock restore, or open `ExecutionJournal` flash session is in progress.
   - Desktop capabilities stay locked to [`apps/desktop/src-tauri/capabilities/default.json`](../../apps/desktop/src-tauri/capabilities/default.json) (`core:default` only, no broad plugin permission surface).

## Consequences

- **Positive:** Single audited crypto/trust boundary (`ed25519-dalek` + `sha2` in `crates/registry` + `crates/vault`), single OpenSSL PKCS#8 offline key ceremony (`rompilot-signer`), `0700` TOCTOU-resistant installer staging, explicit user consent, and direct Rust-enforced mutual exclusion against active device flashing.
- **Negative / Trade-offs:** RomPilot maintains its own remote HTTPS fetch wrapper, OS installer launch invocation, and active-flash lock wiring in Phase G instead of delegating to `tauri-plugin-updater`.
- **Current state:** `crates/vault::updater` verification/staging (`stage_verified_update_download`), `fetch_signed_update_manifest`, `stage_verified_app_update`, consented `transport::launch_verified_update_installer`, and `ActiveFlashLockGuard` (`ensure_no_active_flash_for_updater`) are implemented in `apps/desktop/src-tauri` and [`VerdictScreen.tsx`](../../apps/desktop/src/screens/VerdictScreen.tsx); `PRODUCTION_UPDATE_PINNED_KEYS` remains empty `&[]` fail-closed pending owner key ceremony `O1`.

## Alternatives considered

- **`tauri-plugin-updater`:** Rejected because it uses Minisign manifests/keys rather than RomPilot's OpenSSL PKCS#8 Ed25519 ceremony (`crates/signer`), duplicates cryptographic/HTTP trust boundaries outside `crates/vault`, expands Tauri plugin permissions, does not integrate natively with `VerifiedFlashStage` `0700` staging, and makes enforcing the active-flash lock (`never during a flash`) inside Rust core state less cohesive.
