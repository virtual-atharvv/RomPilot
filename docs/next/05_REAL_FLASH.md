# Step 5: first real flash

Needs steps 1, 2 and 3. One reference phone, one ROM, USB.

"Fully automatic" means no commands and no technical choices. The user still enables OEM unlocking, confirms on the phone and consents to erasure.

## Status on `main` (`Nightly` writes strictly disabled)
- **Software & opt-in `--features test-flash` path implemented (`main`):** Typed `transport` + `host_preflight` (512 MiB disk headroom, OS wake inhibit RAII `HostWakeGuard`, `DryRunRecordingTransport`), `crates/executor/src/step5.rs` (`evaluate_step5_preflight` 8 checks, `Step5ProgressLedger` requiring `5/5` stock restores + `1` guided run before Expert lane unlock, L1 plain full-access warning & S8 critical-partition exclusion with Lifeline rollback), bilingual `Step5FlashScreen` & Second-Person Stock Recovery Guide, and `default = []` keeping `real_flash_enabled: false` on `Nightly`/default builds (`PR #52`, `PR #55`).
- **Physical flashes executed:** `0` (`5/5` restores and `20/20` guided installs are frozen until `Step 1` `[OWNER]`/`[HARDWARE]` and `Step 2` gates close).

## Open items & Acceptance criteria
- `[HARDWARE]` Run Step 5 dry-run preflight (`--features test-flash`) against the attached spare reference phone over USB and confirm zero write commands execute.
- `[HARDWARE]` Execute and log `5/5` consecutive physical stock restores on the reference phone, including deliberate safe-step cable-drop resumes.
- `[HARDWARE]` Execute and log `20/20` consecutive clean physical guided ROM installs on the reference phone before unlocking the Expert lane.
- `[EXTERNAL]` Have a second person restore the reference phone to stock using only the written recovery guide (`docs/guides/v0.5-lifeline-recovery.md` / in-app Emergency Recovery Guide).
- `[EXTERNAL]` Complete an independent third-party human security audit of `crates/executor`, `crates/registry`, and release trust before enabling any device writes in default builds.
- `[OWNER]` Configure Apple/Windows release signing secrets and `REQUIRE_SIGNED_RELEASE=true` when cutting signed production releases (`docs/security/signing-and-notarisation.md`).
- *(Enforced on `main`)* `Nightly` & default builds keep `real_flash_enabled: false` (`default = []` in `apps/desktop/src-tauri/Cargo.toml`) until all Step 5 gates pass.
