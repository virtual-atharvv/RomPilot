# Step 1: stabilize

No new features. Close F1 to F4, F6 and F7.

## Tasks (Software Status on `main`)
1. **Audited crypto.** *(Done on `main`)* Replaced hand-written SHA-512/SHA-256/Ed25519 with `ed25519-dalek` (`verify_strict` + `is_weak()`) and `sha2` (`crates/registry/src/crypto.rs`, `crates/vault/src/sha256.rs`); test signing gated behind `test-signing`, offline signing isolated in `crates/signer`.
2. **Pinned keys only.** *(Code done on `main`; production arrays empty awaiting Task 3)* Compiled-in key tables in `crates/registry/src/pinned_keys.rs` fail closed empty (`&[]`); `release.yml` runs `scripts/verify-pinned-keys.sh` to block releases until populated.
3. **Offline signing key.** *(Runbook & verifier done on `main`; ceremony pending)* [`docs/security/key-ceremony.md`](../../security/key-ceremony.md) & `scripts/verify-pinned-keys.sh` ready.
   - `[OWNER]` Generate distinct offline registry and update keypairs on an air-gapped machine with `crates/signer`, back them up offline, and commit public keys into `crates/registry/src/pinned_keys.rs`.
4. **platform-tools.** *(Code done on `main`; Windows check open)* First-run Google license modal, `r37.0.3` HTTPS/SHA-256 download, and strict non-CWD canonical path checks (`crates/vault/src/platform_tools.rs`, `crates/transport`).
   - `[HARDWARE]` Test provisioning, pairing, and read-only scanning on a clean Windows host with no pre-installed `adb` or `fastboot`.
5. **Truth pass.** *(Done on `main`)* `README.md`, `mind.md`, and `tauri.conf.json` align on `v0.0.1` read-only / Nightly-safe status; simulator screens gated behind Developer Mode; `App.tsx` split into modular `apps/desktop/src/screens/*`.
6. **Repository.** *(Ruleset template ready on `main`; GitHub apply pending)* `.github/rulesets/protect-main.json` & [`docs/security/repo-settings.md`](../../security/repo-settings.md) committed.
   - `[OWNER]` Import `.github/rulesets/protect-main.json` in GitHub UI (`PR gate`, `CodeQL`, 1 approval) and verify `gh api repos/virtual-atharvv/RomPilot/rulesets`.

## Acceptance criteria
- *(Pass on `main`)* Unit tests prove bundles signed by unknown keys are **rejected** (`crates/registry/src/lib.rs`, `crates/registry/tests/pinned_production_fail_closed.rs`).
- *(Pass on `main`)* No hand-written SHA-2 or curve arithmetic remains in the repository (`ed25519-dalek` and `sha2` only).
- `[HARDWARE]` Run first-run `platform-tools` download, wireless/USB pairing, and read-only scan on a clean Windows machine with no Android tools pre-installed.
- `[OWNER]` Open or push a deliberately failing PR after importing `.github/rulesets/protect-main.json` and confirm GitHub blocks merging into `main`.
- *(Done on `main`)* `mind.md` no longer claims zero open P0/P1 while `Task 3` / `Task 4` / `Task 6` remain open.

## Out of scope
New devices, new roadmap versions, flashing.
