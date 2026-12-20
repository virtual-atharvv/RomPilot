# Next steps: start here (Archived)

> [!NOTE]
> **Archived:** This `docs/next/` step folder has been archived under `docs/archive/next/` and superseded by [`docs/BUILD_README.md`](../../BUILD_README.md) (synced post-PR #66 on `main`, with `4` unsigned `experimental: true` draft recipes including `cupid.json`, `5` brand policies, and Phases A–G software/CI build-complete; parked hardware/validation ledger `V1`–`V17` and owner gates `O1`–`O10` remain open).

Audit date: 2026-12-18 (archived & synced post-PR #66 on `main`, `8da3e2e`).

## Where the project really is
**Working & merged on `main` (software + local/CI checks)**
- Green `PR gate`, CodeQL (`Analyze (actions|rust|java-kotlin|javascript-typescript)` / `CodeQL`), and `Build & Notify` + `Nightly Release` for Linux, Windows, and macOS (`default = []`; `real_flash_enabled` is `false` on default & `Nightly` builds).
- **Step 1 software (`01_STABILIZE`):** Audited `ed25519-dalek` (`verify_strict` + `is_weak()`) and `sha2` crypto (`crates/registry`, `crates/vault`), isolated offline `crates/signer` CLI, empty fail-closed production key arrays (`crates/registry/src/pinned_keys.rs`), first-run licensed Google `platform-tools` downloader (`r37.0.3`, `SHA-256` verified), strict non-CWD subprocess spawning (`crates/transport`), modular React screens (`apps/desktop/src/screens/`), and Developer Mode gating for simulator panels.
- **Step 2 / 2A software & partial hardware (`02A_WIRED_DEBUGGING`, `02_FIRST_REAL_PHONE`):** USB + Wi-Fi ADB discovery with 2s polling, USB-preferred serial deduplication, `NoPermissions`/`Authorizing` diagnostics, pass-through `transport_mode`, strict `-s` targeting, read-only USB `fastboot` probe, shareable redacted `ScoutReport`, `CanIFlash` (`apps/android-scout`) JSON/Markdown import, offline `getprop` redactor, and **`2/10` physical read-only scans** on Linux (`SM-T225`/`gta7lite` Android 14, `RMX5030` Android 16). `4` unsigned `experimental: true` draft recipes (`bluejay`, `dubai`, `kebab`, `cupid`) plus `5` brand policies and ADR `0012` live in `registry/` and `docs/adr/`, still producing `UnknownDevice` on default builds until signed offline.
- **Step 3 (`03_DROP_AND_CHECK`):** `crates/inspect` + ADR `0011` (`S3` amendment: `L3`/`L2`/`L1`/`L0`), `0700` single-pass TOCTOU staging (`crates/vault`), 25+ corpus & byte-mutation tests, and bilingual `DropCheckScreen` + Whole-Set coherency check.
- **Step 4 (`04_ROM_SOURCES`):** `crates/sources` (LineageOS API v2, crDroid, `/e/OS`, Pixel official links), allowlisted HTTPS redirect downloads, `PRODUCTION_PUBLISHER_PINNED_KEYS`, revocable Telegram Path B verifier, [`docs/publishers/README.md`](../../publishers/README.md), and onboarding issue template.
- **Step 5 & 6 software (`05_REAL_FLASH`, `06_STARTUP_PLAN`):** Opt-in `--features test-flash` preflight/dry-run/journal/Expert-Lane engine (`crates/transport/src/host_preflight.rs`, `crates/executor/src/step5.rs`), bilingual Second-Person Stock Recovery Guide, redacted public device page export, offline `LocalCheckMetrics`, and [`docs/validation/`](../../validation/interview-script.md) prep kit. **0 physical phones flashed.**

**Open & unverified (by owner/hardware/external/validation tag)**
- `[OWNER]` Empty compiled-in production pinned keys (`F1`/`F2`), GitHub `Protect main` ruleset `29472145` activation (`F6`), acquiring a spare reference phone, signing the first recipe offline, committing the first publisher key, and configuring release signing secrets (`APPLE_*`, `WINDOWS_*`, `REQUIRE_SIGNED_RELEASE=true`).
- `[HARDWARE]` Clean Windows `platform-tools` + scan (`F4`), `< Android 11` USB & dual USB+Wi-Fi hardware tests (`Step 2A`), `8/10` remaining physical scans across `>= 4` brands (`Step 2`), live HTTPS reference build download check (`Step 4`), and `5/5` stock restores + `20/20` guided installs (`Step 5`).
- `[EXTERNAL]` One consenting ROM maintainer publishing a signed Telegram Path B `rompilot.json` (`Step 4`), a second person recovering the reference phone using only the guide (`Step 5`), and an independent third-party human review before enabling device writes by default.
- `[VALIDATION]` All `06_STARTUP_PLAN.md` field checks (`15` interviews, `30` hand-checked files, `3` maintainer asks, admin-approved posts) and real-file field testing via Drop & Check.

## Findings tracker (2026-12-15 audit -> `main` status)
| ID | Severity | Finding | Status on `main` & Remaining Gate |
|---|---|---|---|
| F1 | P0 | Unpinned registry keys | **Code fixed (`main`):** `PRODUCTION_REGISTRY_PINNED_KEYS = &[]` fails closed; release builds fail via `scripts/verify-pinned-keys.sh`. Remaining: `[OWNER]` run offline ceremony and commit keys (`01_STABILIZE.md`). |
| F2 | P0 | Unpinned update-manifest keys | **Code fixed (`main`):** `PRODUCTION_UPDATE_PINNED_KEYS = &[]` fails closed. Remaining: `[OWNER]` generate separate update keypair offline (`01_STABILIZE.md`). |
| F3 | P0 | Hand-written crypto | **Closed on `main`:** Replaced with audited `ed25519-dalek` (`verify_strict` + `is_weak()`) and `sha2`; signing gated behind `test-signing` and isolated CLI [`crates/signer`](../../../crates/signer/Cargo.toml). |
| F4 | P1 | Missing `adb`/`fastboot` provisioning | **Code fixed (`main`):** First-run licensed Google `platform-tools` downloader (`r37.0.3`, SHA-256 verified) + strict non-CWD invocation. Remaining: `[HARDWARE]` verify on clean Windows (`01_STABILIZE.md`). |
| F5 | P1 | `v0.2`–`v1.0` shipped before hardware gates | **Frozen on `main`:** New roadmap versions frozen; Step 5 write IPC stays compiled out of `Nightly`/default builds (`default = []`) behind `--features test-flash`. Remaining: `[HARDWARE]` Step 2 + Step 5 trials. |
| F6 | P1 | `Protect main` ruleset requires no checks | **Template ready (`main`):** Ruleset `29472145` still has `required_approving_review_count: 0`, `required_status_checks: []`. Remaining: `[OWNER]` import `.github/rulesets/protect-main.json` (`01_STABILIZE.md`). |
| F7 | P2 | README/title mismatch | **Closed on `main`:** `README.md`, `tauri.conf.json`, and `mind.md` align on `v0.0.1` read-only / Nightly-safe status. |
| F8 | P2 | Monolithic `5,218`-line `App.tsx` | **Closed on `main`:** Split into `apps/desktop/src/screens/*` with simulator screens behind opt-in Developer Mode. |

## Order of work
| Step | File | Outcome | Status |
|---|---|---|---|
| 1 | [`01_STABILIZE.md`](./01_STABILIZE.md) | Trust the trust chain; tell the truth | Code merged on `main`; `[OWNER]` (`Task 3`, `Task 6`) + `[HARDWARE]` (`Task 4` Windows) open |
| 2A | [`02A_WIRED_DEBUGGING.md`](./02A_WIRED_DEBUGGING.md) | Reliable wired USB + Wi-Fi discovery | Software merged on `main`; `[HARDWARE]` (`< Android 11`, dual USB+Wi-Fi, Windows/Linux) open |
| 2 | [`02_FIRST_REAL_PHONE.md`](./02_FIRST_REAL_PHONE.md) | Real scans and the first real recipe | `2/10` scans & `4` unsigned draft recipes on `main`; `[HARDWARE]` (`8/10` scans, reference verdict) + `[OWNER]` (phone, offline signing) open |
| 3 | [`03_DROP_AND_CHECK.md`](./03_DROP_AND_CHECK.md) | Users drop files and learn whether they fit | Core `crates/inspect` & UI merged on `main`; `[VALIDATION]` 30 real-file field checks open |
| 4 | [`04_ROM_SOURCES.md`](./04_ROM_SOURCES.md) | Fetch from official sources; safe Telegram support | Software & onboarding docs on `main`; `[EXTERNAL]` maintainer Path B + `[OWNER]` key pin + `[HARDWARE]` live download match open |
| 5 | [`05_REAL_FLASH.md`](./05_REAL_FLASH.md) | First real write to a spare phone | Opt-in `--features test-flash` software on `main` (`Nightly` writes disabled); `[HARDWARE]` (`0/5`, `0/20`) + `[EXTERNAL]` (2nd person, audit) + `[OWNER]` (release secrets) open |
| alongside | [`06_STARTUP_PLAN.md`](./06_STARTUP_PLAN.md) | Prove someone wants this | Local metrics & validation kit on `main`; `[VALIDATION]` interviews/files/outreach open |

Steps 3 and 4 ran after Step 1 software finished. Step 5 physical writes remain gated behind 1, 2, and 3. **Freeze new roadmap versions until Step 2 passes.**

## Agent prompt (use for each step, change the file name)
```text
Use the gravitas skill; add gravitas-highstakes for keys, trust, releases, repo settings or any device write.
Read mind.md, roadmap.md and docs/archive/next/<STEP_FILE>. Do only that step.
Write the task contract from its acceptance criteria. Simulator results are never hardware evidence.
If a criterion needs me (hardware, keys, settings), stop and ask. Do not mark it done.
Report What changed, Evidence, Not verified, then VERDICT. Update mind.md.
```
