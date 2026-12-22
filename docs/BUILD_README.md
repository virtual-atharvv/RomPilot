# RomPilot: complete build plan

Single source of truth, synced to `main` post-PR `#133` (`3cf8b6a`; Phases A–H software & CI merged on `main`). Historical step plans and Prompt 1 are archived in [`docs/archive/next/`](./archive/next/00_START_HERE.md).

**Contents:** [How to use](#1-how-to-use-this-file) | [Where we are](#2-where-the-project-stands) | [Rules](#3-rules-that-never-change) | [Phases](#5-phases) | [Parked testing](#6-parked-testing-ledger) | [Owner actions](#7-owner-actions) | [Workflow](#8-repository-and-release-workflow) | [Contributor tasks](#9-tasks-for-outside-contributors) | [Decisions](#10-decisions-to-record) | [Done](#11-definition-of-done)

## 1. How to use this file
- One phase per agent run. Use `gravitas`; add `gravitas-highstakes` for keys, trust data, releases and the write path.
- The agent reads [`mind.md`](../mind.md), this file, [`README.md`](../README.md), and [`docs/adr/`](./adr/README.md), writes a task contract from the phase's **Build tasks**, and stops at the phase's **Build exit**.
- Testing is **parked** (section 6). Never mark a `V` item done without real evidence.
- **Owner** items need a human. The agent lists them and never fakes them.
- Update [`mind.md`](../mind.md) after every phase.

## 2. Where the project stands
| Area | State (checked against `main` post-PR `#133`, `3cf8b6a`) |
|---|---|
| Branches | `pvt` is the active development branch, integrated via `dev` and merged into `main` with merge commits (Phases A–H software & CI merged onto `main` via PR `#133`; Section 6 hardware testing parked) |
| Code | 11 Rust crates (`45,719` / `~45.7k` `.rs` lines across `crates/*`, plus standalone `fuzz/` package with `8` `libfuzzer-sys` targets / `428` `.rs` lines), desktop app (`24,854` / `~24.9k` lines: `17,344` across `apps/desktop/src` + `7,510` `.rs` lines across `apps/desktop/src-tauri`), Android Scout app (`CanIFlash`, Java, no Gradle, `809` devices; early APK CI builds run in [`.github/workflows/nightly.yml`](../.github/workflows/nightly.yml) & [`.github/workflows/release.yml`](../.github/workflows/release.yml), debug-signed until `O9`; F-Droid guide at [`docs/guides/f-droid-submission.md`](./guides/f-droid-submission.md)) |
| Real devices | `2` of `10` scanned, read-only over USB on Linux: Realme `RMX5030`, Samsung `SM-T225` (per [`mind.md`](../mind.md)); `V1`–`V18` open; `0` real phones flashed |
| Write path | Built behind `--features test-flash`. Default and nightly builds keep writes off (`real_flash_enabled: false`) |
| Keys | Compiled-in production pinned-key tables (`PRODUCTION_REGISTRY_PINNED_KEYS`, `PRODUCTION_UPDATE_PINNED_KEYS`, `PRODUCTION_PUBLISHER_PINNED_KEYS`) remain empty `&[]`, so production builds fail closed until `O1`/`O9` (`O1`–`O9` open; `O10` complete 2026-12-21) |
| Registry | `8` unsigned `experimental: true` recipe drafts ([`registry/recipes/`](../registry/recipes/README.md): `bluejay`, `dubai`, `kebab`, `cupid`, `panther` (crDroid), `shiba` (/e/OS), `lynx`, `lemonade`) + `6` primary-source brand unlock policies (`asus`, `huawei`, [`realme`](../registry/brands/realme.json) for `RMX5030`, `samsung`, `vivo`, [`xiaomi`](../registry/brands/xiaomi.json)) + `0` community attestation records (schema/validators shipped, ADR [`0015`](./adr/0015-community-attestation-records.md)) + publisher identity bindings table (`PRODUCTION_PUBLISHER_BINDINGS`, empty until a maintainer is pinned) + [`crates/signer`](../crates/signer/Cargo.toml) (`lint` incl. `--attestations-dir`, `bundle`, `sign`, `verify`, `export-pages`); `0` signed or hardware-attested recipes |
| Updates | Custom audited [`crates/vault::updater`](../crates/vault/src/updater.rs) + `ActiveFlashLockGuard` + HTTPS manifest check + `VerifiedFlashStage` download/staging + consented `transport::launch_verified_update_installer` per [ADR `0013`](./adr/0013-custom-updater-flow-and-flash-lock.md) (fail-closed while `PRODUCTION_UPDATE_PINNED_KEYS` is empty `&[]`) |
| Packaging | [`scripts/generate_package_manifests.py`](../scripts/generate_package_manifests.py) generating winget, Homebrew Cask, Flatpak, and AUR manifests wired into [`.github/workflows/release.yml`](../.github/workflows/release.yml) (with CycloneDX/SPDX SBOMs, `SHA256SUMS`, SLSA provenance, and early Android Scout APK builds — debug-signed `RomPilot-*-android-scout-debug.apk` until `O9`), awaiting first tagged `v*.*.*` release |
| Landing page | `rompilot.vercel.app`; its source is not in this repository (Phase F truth spec at [`docs/guides/landing-page-audit.md`](./guides/landing-page-audit.md); `O10` signed off 2026-12-21, live production verified) |
| Community | First outside pull request (#45) merged; all 15 Section 9 Good First Issues ([#78](https://github.com/virtual-atharvv/RomPilot/issues/78)–[#92](https://github.com/virtual-atharvv/RomPilot/issues/92)) filed on 2026-12-20 and completed/closed (`0` open issues) |

Verified locally on `pvt` (2026-12-23): `191` Rust workspace tests (`0` failed, `2` `#[ignore]`: 1 physical-USB desktop test + 1 live-network sources test), `30` `rompilot-desktop` tests (`1` `#[ignore]`) in both default and `--features test-flash` builds, `5` `no_write_commands_in_scout` tests, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo clippy -p rompilot-desktop --all-targets --features test-flash --locked -- -D warnings`, `cargo check -p rompilot-desktop --release --locked`, `23` Vitest desktop UI tests (`src/App.test.tsx`, `vitest 5.1.2`), `0` `npm audit` vulnerabilities (verified online with host network; offline sandboxes fail DNS with `EAI_AGAIN`), `./apps/android-scout/test.sh` (`809` devices) & deterministic `./apps/android-scout/build.sh --unsigned`, `531` EN/HI/ES i18n keys (`scripts/check_i18n_parity.py`), `8` recipe drafts + `6` brand unlock policies + `0` community attestations (`scripts/validate_registry.py --self-test` & `signer lint-registry`), `16` release-script tests (`.github/workflows/test_release_scripts.py`), `10` Telegram channel-bot tests (`scripts/test_telegram_channel_bot.py`), `652` local Markdown links across `78` files & `68` pinned workflow `uses:` actions across `13` workflows (`scripts/check_markdown_links.py`), plus `generate_package_manifests.py --self-test`, `check_version_alignment.py` (`0.0.1` + title/HTML sync), and `verify-pinned-keys.sh --self-test` (`13` cases + empty check); includes zero-write `v0.4` read-only plan rehearsal (`preview_read_only_flash_plan`), live read-only `v0.3` Vault media backup/verification (device restore strictly gated behind `--features test-flash`), signed-bundle `brand_policies` + `signer --brands-dir`, strict R4 `build_production_attested_plan_for_trust`, macOS `hdiutil` DMG retry guards, `test-flash-build.yml` signing/`release-approval` parity, HI/ES Scout localization, and [`f-droid-submission.md`](./guides/f-droid-submission.md); `0` hardware writes executed (`O1`–`O9` open, `O10` complete; `V1`–`V18` open, `2/10` real scans).

**Where old steps went** *(archived in [`docs/archive/next/`](./archive/next/00_START_HERE.md))*
| Old step | Now |
|---|---|
| [`01 Stabilize`](./archive/next/01_STABILIZE.md) | Prompt 1 complete, then `O1` and `O2`; `V1`, `V17` and `V18` remain open |
| [`02A Wired debugging`](./archive/next/02A_WIRED_DEBUGGING.md) | `V2` to `V4` |
| [`02 First real phone`](./archive/next/02_FIRST_REAL_PHONE.md) | `V5`; Phase B (`8` unsigned drafts & `6` brand policies built; attestation & signing open) |
| [`03 Drop and Check`](./archive/next/03_DROP_AND_CHECK.md) | `V6` |
| [`04 ROM sources`](./archive/next/04_ROM_SOURCES.md) | `V7`; Phase H |
| [`05 Real flash`](./archive/next/05_REAL_FLASH.md) | Phase C; `V9` to `V11` |
| [`06 Startup plan`](./archive/next/06_STARTUP_PLAN.md) | `V14` |

## 3. Rules that never change
| ID | Rule |
|---|---|
| S1 | Unknown device, state or response means refuse |
| S2 | Codename and model match in Android **and** fastboot |
| S3 | Guided installs need trust level L2 or L3; L1 only in the expert lane; L0 never (ADR 0011) |
| S4 | A verified stock restore image is on disk before the first destructive step |
| S5 | Battery at least 60 %, disk space, stable USB |
| S6 | Never downgrade past anti-rollback |
| S7 | Never relock the bootloader automatically |
| S8 | No bootloader, modem, EFS, persist or partition-table writes unless a reviewed recipe requires it |
| S9 | Journal every destructive step; resume or recover |
| S10 | No FRP, screen-lock or carrier-lock bypass; no exploits |
| S11 | Data selects typed actions, never shell commands; never run vendor scripts |
| S12 | Erasing data needs one explicit, plain consent |

## 4. Vocabulary
**Built** software merged. **Verified** proven on real hardware. **Parked** testing postponed. **Owner** only you can do it. **External** needs another party.

## 5. Phases
```mermaid
flowchart LR
  A[A Close-out] --> B[B Registry data] --> C[C Write engine] --> D[D Fleet] --> E[E Armor] --> F[F Public beta] --> G[G GA build] --> H[H Expansion]
```

### Phase A: close-out (complete)
- [x] Run [`PROMPT_1_FINISH_DOCS_NEXT.md`](./archive/next/PROMPT_1_FINISH_DOCS_NEXT.md), archive `docs/next/` -> [`docs/archive/next/`](./archive/next/00_START_HERE.md), and promote this file to `docs/BUILD_README.md`.
**Build exit:** every open item in `docs/archive/next/` is tagged (`[OWNER]`, `[HARDWARE]`, `[EXTERNAL]`, `[VALIDATION]`) with a closing instruction.

### Phase B: real data and the registry pipeline (v0.2)
Without recipes every phone is `UnknownDevice`. This phase makes the verdict useful.
**Build tasks**
- [x] Brand and model unlock-policy records, so a known-blocked family gets a reasoned `UnlockBlocked` (ADR first if the schema needs a field) — **Built:** [ADR `0012`](./adr/0012-brand-unlock-policy-and-provenance-schema.md), [`registry/brand-policy.schema.json`](../registry/brand-policy.schema.json), `6` policies in [`registry/brands/`](../registry/brands/xiaomi.json) (`asus`, `huawei`, [`realme`](../registry/brands/realme.json) for `RMX5030`, `samsung`, `vivo`, `xiaomi`), `crates/registry::BrandUnlockPolicy`, and `crates/verdict::assess_with_brands`
- [x] `registry/recipes/` layout, naming and review checklist — **Built:** [`registry/recipes/README.md`](../registry/recipes/README.md) & [`registry/recipes/REVIEW_CHECKLIST.md`](../registry/recipes/REVIEW_CHECKLIST.md)
- [x] Registry CLI (extend `crates/signer` or add a tool): lint, bundle, sign offline, verify — **Built:** `crates/signer` (`lint-registry`, `bundle-registry`, `sign-registry`, `verify`, `export-pages`)
- [x] Lint rules: no shell strings, no S8 partitions unless flagged, a source URL on every fact, `experimental` by default — **Built:** `crates/registry::lint_recipe_value` & [`scripts/validate_registry.py`](../scripts/validate_registry.py)
- [x] CI validates `registry/**` on every pull request — **Built:** `check` & `registry-bundle` jobs in [`.github/workflows/build_pull_request.yml`](../.github/workflows/build_pull_request.yml)
- [x] Device pages generated from the signed bundle, as JSON the landing page can read — **Built:** `rompilot-signer export-pages` (`devices.json` + `<codename>.json`, fail-closed on unpinned/tampered bundles)

**Owner:** sign the first bundle (needs O1).
**Build exit:** built and verified in CI with the ephemeral test key (`registry-bundle`), while production pinned keys remain empty fail-closed (`pinned_production_fail_closed`).

### Phase C: write engine completeness (v0.5, v0.6)
`test-flash` exists; its typed action coverage, planner guards, interrupt semantics, and release isolation are documented and implemented in software/simulator.
**Build tasks**
- [x] Coverage report listing each method against typed actions: fastboot factory-image flow, recovery plus `adb sideload` flow, A/B slots, vbmeta and AVB policy, fastbootd partitions, boot confirmation, restore to stock per family — **Built:** [`docs/guides/write-engine-coverage.md`](./guides/write-engine-coverage.md)
- [x] Implement missing typed actions behind `test-flash`, with simulator parity and journal and resume behaviour — **Built:** `fastboot_reboot_fastboot`, `fastboot_flash_vbmeta`, `fastboot_logical_partition_op`, `fastboot_oem_unlock_flagless`, `sys.boot_completed == "1"` boot verify, `lifeline` slot order
- [x] Per-step `interrupt_safe` flags documented and enforced — **Built:** `crates/planner::validate_plan_invariants`, `crates/executor::{is_first_flight_step_interrupt_safe, safe_interrupt_steps_for}`, and [`docs/guides/write-engine-coverage.md`](./guides/write-engine-coverage.md)
- [x] Planner rejects vendor scripts, relocking and S8 partitions — **Built:** `crates/planner::{validate_no_vendor_scripts_or_shell, validate_no_bootloader_relock, validate_recipe_partition_s8}`
- [x] Dry-run output a non-expert can read: each command with a plain reason — **Built:** `Step5DryRunCommandPreview.reason` (`crates/executor/src/step5.rs`)
- [x] A test proving default and nightly builds cannot write — **Built:** `desktop_default_build_disables_all_write_features_and_step5_handlers` (`crates/transport/tests/no_write_commands_in_scout.rs`) & `default_build_disables_all_writes_and_omits_step5_commands` (`apps/desktop/src-tauri/src/lib.rs`)

**Build exit:** built and verified in Rust crates + simulator parity; physical hardware verification remains parked (`V9`–`V11`).

### Phase D: Fleet (v0.7)
**Build tasks**
- [x] Vendor prerequisites as guided steps linking to official pages: Motorola unlock code, global OnePlus unlock, Xiaomi approval wait (the app never bypasses them) — **Built:** `FamilyInstallAdapter` (`crates/executor/src/first_flight.rs`) & `crates/verdict::assess`
- [x] An install-method adapter per family — **Built:** `Pixel`, `Motorola`, `OnePlusGlobal` (`FastbootOemUnlock`), and `Xiaomi` (`XiaomiCommunityApproval`) in `crates/executor/src/first_flight.rs` & `crates/sim/src/fleet.rs`
- [x] Experimental draft recipe per family, one family per pull request — **Built (unsigned drafts in-repo on `main`):** [`bluejay.json`](../registry/recipes/bluejay.json), [`dubai.json`](../registry/recipes/dubai.json), [`kebab.json`](../registry/recipes/kebab.json), [`cupid.json`](../registry/recipes/cupid.json) (`experimental: true`, `0` hardware attested)

**Build exit:** four families (`pixel`, `motorola`, `one_plus_global`, `xiaomi`) have primary-source drafts and 4-family simulator parity (`V13` hardware attestation parked).

### Phase E: Armor (v0.8)
**Build tasks**
- [x] Fuzz targets with seed corpora from the Drop and Check cases: inspect (zip, OTA metadata, payload properties, `android-info`), vault archive, sources JSON, registry bundle, and vault updater; run on a schedule — **Built:** `fuzz/` (`8` `libfuzzer-sys` targets: `inspect_zip`, `inspect_ota`, `inspect_payload_props`, `inspect_android_info`, `vault_archive`, `sources_json`, `registry_bundle`, and `vault_updater` + `fuzz/corpus/` seeds excluded cleanly from root workspace in `Cargo.toml`), deterministic offline regression in `crates/inspect/tests/corpus.rs`, & weekly [`.github/workflows/fuzz.yml`](../.github/workflows/fuzz.yml)
- [x] `cargo deny`, `cargo audit`, dependency review on pull requests, an SBOM attached to releases — **Built:** [`deny.toml`](../deny.toml), `dependency-review` + `security-audit` (`cargo-deny-action`, `rustsec/audit-check`) in [`.github/workflows/build_pull_request.yml`](../.github/workflows/build_pull_request.yml), CycloneDX & SPDX SBOM generation (`anchore/sbom-action`) in [`.github/workflows/release.yml`](../.github/workflows/release.yml), and 40-char commit SHA pinning (`68` `uses:` references across all `13` workflows)
- [x] Threat model refresh: Android Scout, signer CLI, sources, Telegram path, updater — **Built:** [`docs/security/threat-model.md`](./security/threat-model.md) (`T1`–`T10`, STRIDE, opt-in privacy)
- [x] Review Tauri capabilities and CSP for minimum permission — **Built:** [`apps/desktop/src-tauri/capabilities/default.json`](../apps/desktop/src-tauri/capabilities/default.json) (`core:event:allow-listen` & `core:event:allow-unlisten` only) and hardened CSP + `freezePrototype: true` in [`tauri.conf.json`](../apps/desktop/src-tauri/tauri.conf.json)

**Owner:** Dependency graph and Dependabot alerts (O3; `secret_scanning` & `secret_scanning_push_protection` verified enabled via API). **External:** security review (V16).
**Build exit:** built and locally verified via offline corpus tests (`3/3`) & CI YAML/TOML/JSON/SHA checks; live scheduled CI fuzzer & `cargo-deny`/`audit` runs verify on GitHub PR (`O3` & `V16` remain open).

### Phase F: public beta build (v0.9)
**Build tasks**
- [x] First-run wizard: platform-tools licence, connect, scan, verdict in one flow — **Built:** [`FirstRunWizard.tsx`](../apps/desktop/src/components/FirstRunWizard.tsx) wired into [`App.tsx`](../apps/desktop/src/App.tsx) (tested in `App.test.tsx`)
- [x] English and Hindi key parity check in CI — **Built:** [`scripts/check_i18n_parity.py`](../scripts/check_i18n_parity.py) (`278` EN/HI keys verified) wired into `build_pull_request.yml`
- [x] User guide in both languages: cable and driver troubleshooting, what erases data, what to back up — **Built:** [`docs/guides/user-guide-en.md`](./guides/user-guide-en.md) & [`docs/guides/user-guide-hi.md`](./guides/user-guide-hi.md)
- [x] Android Scout release: scripted build in CI, APK attached to releases, privacy statement — **Built:** [`apps/android-scout/PRIVACY.md`](../apps/android-scout/PRIVACY.md), HI/ES localized summary output & `ic_launcher.png`, keystore-isolated [`apps/android-scout/build.sh`](../apps/android-scout/build.sh), `fastlane/metadata/android/en-US/` (with `featureGraphic.png`, leaving `phoneScreenshots/` absent until `V18`), [`f-droid-submission.md`](./guides/f-droid-submission.md), & early CI APK builds in `nightly.yml` and `release.yml` (debug-signed until `O9` keystore provisioning; `test.sh` 809 devices passes)
- [x] Landing page claims audited against the README; links to nightly and releases; device pages from Phase B — **Built:** [`docs/guides/landing-page-audit.md`](./guides/landing-page-audit.md) & `rompilot-signer export-pages` JSON (owner `O10` signed off 2026-12-21 after live production verification)
- [x] "Report a problem" flow that produces a redacted bundle for the Flash failure template — **Built:** `crates/probe::beta_ledger`, `get_latest_step5_incident_context` in `src-tauri`, & Flash Failure prefill in [`DiagnosticsIncidentScreen.tsx`](../apps/desktop/src/screens/DiagnosticsIncidentScreen.tsx)
- [x] At least 15 labelled contributor issues from section 9 — **Built, Filed & Closed ([#78](https://github.com/virtual-atharvv/RomPilot/issues/78)–[#92](https://github.com/virtual-atharvv/RomPilot/issues/92)):** [`docs/contributors/good-first-issues.md`](./contributors/good-first-issues.md) (15 issues across all 8 Section 9 categories filed 2026-12-20 and all completed/closed)

**Owner:** Android signing key (O9); landing page deploys (`O10` signed off 2026-12-21).
**Build exit:** built and verified across desktop UI (`23/23` Vitest), i18n parity (`531` EN/HI/ES keys; `278` EN/HI at Phase F), Android Scout (`809` devices + HI/ES summary + F-Droid guide), and end-user guides (`O9` remains open; `O10` signed off 2026-12-21).

### Phase G: GA build (v1.0)
**Build tasks**
- [x] ADR, then update flow: check, download, verify with the pinned updater key, anti-rollback, consent, never during a flash — **Built:** [ADR `0013`](./adr/0013-custom-updater-flow-and-flash-lock.md), `ActiveFlashLockGuard` + HTTPS manifest check + download/stage (`VerifiedFlashStage`) + consented launcher (`transport::launch_verified_update_installer`) in `src-tauri` & [`VerdictScreen.tsx`](../apps/desktop/src/screens/VerdictScreen.tsx)
- [x] Release automation per `automation-prompt.md` (release-please, App token, draft, one approval) — **Built (manual `workflow_dispatch` on `main` until Owner `O4` enables PR creation / App token, avoiding unprompted bot branches; plus `--draft` -> `environment: release-approval` flow in `release.yml` because `automation-prompt.md` does not exist in repo):** [`release-please.yml`](../.github/workflows/release-please.yml), [`release-please-config.json`](../release-please-config.json), [`.release-please-manifest.json`](../.release-please-manifest.json), & [`release.yml`](../.github/workflows/release.yml)
- [x] Package manifests generated by CI with checksums: winget, Homebrew cask, Flatpak, AUR — **Built:** [`scripts/generate_package_manifests.py`](../scripts/generate_package_manifests.py) wired into `release.yml` (`build_pull_request.yml` runs `--self-test`)
- [x] Windows signing and macOS notarisation wired to secrets; document SmartScreen behaviour until reputation builds — **Built:** [`docs/security/signing-and-notarisation.md`](./security/signing-and-notarisation.md) (Section 5 SmartScreen reputation notes) & `.github/workflows/release.yml`
- [x] `test-flash` builds published only as clearly labelled test builds — **Built:** `workflow_dispatch`-only [`.github/workflows/test-flash-build.yml`](../.github/workflows/test-flash-build.yml) publishing clearly labelled prereleases behind `environment: release-approval`, `Validate signing configuration`, macOS Spotlight+`hdiutil` retry, and Windows/macOS/`SHA256SUMS` signing parity (`default`/`Nightly` keep `real_flash_enabled: false`)
- [x] Release checklist and rollback policy: never move or delete a published tag; mark a bad release pre-release and fix forward — **Built:** [`docs/guides/release-checklist-and-rollback.md`](./guides/release-checklist-and-rollback.md)

**Owner:** certificates (O6), Apple developer account (O7), Flathub submission (`O4` Environment setup).
**Build exit:** software, package generator, and release workflows built and dry-run/self-test verified; live tagged release secrets, physical `V1`–`V18`, and `O1`–`O9` remain open (`O10` signed off 2026-12-21) before `v1.0.0`.

### Phase H: expansion (v1.x) — software tracks built; enrolment/hosting/flash remain open
- [x] More ROM projects — **Built:** `panther.json` (crDroid 13.1, Android 17, official OTA JSON SHA-256/size), `shiba.json` (/e/OS 4.5.2 official, SHA-256 sidecar), `lynx.json` (Pixel 7a, LineageOS 24.0), and `lemonade.json` (OnePlus 9 global, LineageOS 24.0) bring the unsigned experimental drafts to `8`; every fact carries a primary-source URL + retrieval date (`2026-12-20`)
- [x] Community recipe attestation — **Built:** ADR [`0015`](./adr/0015-community-attestation-records.md), `registry/attestation.schema.json`, `crates/registry::CommunityAttestation` (+lint/parse/collect), signer `lint-registry --attestations-dir`, `validate_registry.py` coverage, submission template in [`registry/attestations/README.md`](../registry/attestations/README.md); `0` records until a real tester submits one; attestations never affect verdicts or `hardware_attested`
- [x] Publisher programme hardening (Path B) — **Built:** `PRODUCTION_PUBLISHER_BINDINGS` identity bindings (key→publisher/channel/hosts) enforced in `crates/sources::telegram_path_b` production policy and validated by `scripts/verify-pinned-keys.sh`; table empty until the first maintainer is pinned (`O1`-adjacent owner step)
- [x] Telegram bot for opted-in channels (metadata only) — **Built:** maintainer-run [`scripts/telegram_channel_bot.py`](../scripts/telegram_channel_bot.py) (dry-run default, structural gates, signer-verification gate for `--send`, `10` unit tests in CI); a hosted inbound bot service remains future owner-infra work
- [x] Experimental GSI behind a warning (detection only) — **Built:** `crates/inspect` `ArtifactKind::GsiZip` classification with trust hard-capped at `L1` Expert-only even on hash match (R4), `GSI_WARNING`, Treble evidence in `crates/verdict` (verdict unchanged), desktop `GsiZip` type, plus interim fail-closed planner/executor guards (`validate_gsi_expert_plan`, executor GSI refusals) per Proposed [ADR `0016`](./adr/0016-gsi-experimental-flash-design.md); no GSI flash spec (write-path design remains future work)
- [x] More languages — **Built:** Spanish (`es`) locale, expanded EN/HI/ES UI coverage (`531` current keys across `i18n.ts`; `279` at Phase H) with generalized parity gate (`scripts/check_i18n_parity.py`), Español UI switch, [`user-guide-es.md`](./guides/user-guide-es.md); safety-string translations flagged for native-speaker review
- [ ] First maintainer enrolment, hosted inbound Telegram bot, signed attestations, GSI flash path, further languages — **Open:** enrolment waits on owner pinning (`O1` family), hosting/secrets on `O4`/`O8`, and each needs its own reviewed change

## 6. Parked testing ledger
| ID | Item | Needs |
|---|---|---|
| V1 | Platform-tools install, pair and scan on a clean Windows PC | Windows machine |
| V2 | USB scan of a phone older than Android 11 | that phone |
| V3 | One phone on USB and Wi-Fi shows one entry | Android 11+ phone |
| V4 | USB check on Linux and Windows hosts | both hosts |
| V5 | 8 more scans across at least 4 brands (2 of 10 done) | phones |
| V6 | Drop and Check on real ROM zips, including wrong-device and edited ones | ROM files |
| V7 | Live LineageOS match for the reference codename | reference phone |
| V8 | Live HTTPS download and backup restore | network, phone |
| V9 | 5 of 5 stock restores | reference phone |
| V10 | 20 of 20 clean installs | reference phone |
| V11 | Cable-drop trials at interrupt-safe steps | reference phone |
| V12 | A second person completes recovery from the guide | helper |
| V13 | Per-family attestations | devices |
| V14 | 15 interviews, 30 hand-checked files, 1 maintainer yes | people |
| V15 | 100 opt-in beta installs | testers |
| V16 | External security review | reviewer |
| V17 | A deliberately failing pull request is blocked | owner, after O2 |
| V18 | Wireless pairing (QR / 6-digit code) verified on a real Android 11+ phone (roadmap v0.1 exit gate) | Android 11+ phone |

When you un-park: V17, V1 to V5 and V18, buy the reference phone, then V7, V9, V10, V11 and V12.

## 7. Owner actions
| ID | Action |
|---|---|
| O1 | Offline key ceremony; commit the registry and updater public keys |
| O2 | Import `.github/rulesets/protect-main.json` |
| O3 | Enable Dependency graph and Dependabot alerts (`secret_scanning` & `secret_scanning_push_protection` already enabled) |
| O4 | GitHub App and secrets for release automation |
| O5 | Buy a spare, carrier-free, unlockable reference phone |
| O6 | Windows code-signing route (check free open-source programmes first) |
| O7 | Apple developer account for notarisation |
| O8 | Telegram secrets for build notices |
| O9 | Android Scout signing key |
| O10 | Confirm the landing page says nothing the README does not — **complete:** owner signed off 2026-12-21 ([evidence](./guides/landing-page-audit.md)) |

## 8. Repository and release workflow
- Branches: `pvt` for work, `dev` for integration, `main` for releases.
- Every pull request needs **Safety evidence** when it touches transport, planner, executor, registry or `registry/`.
- Promote `dev` to `main` with a **merge commit**, never squash or cherry-pick, so histories stay aligned and the changelog stays correct.
- `main` publishes the `nightly` pre-release (write-disabled). A `v*.*.*` tag publishes a release through a draft and one approval.
- No step may bypass the rules in section 3.

## 9. Tasks for outside contributors
None of these needs a phone.
| Task | Skill | Phase |
|---|---|---|
| Review Hindi strings | Hindi | F |
| Draft recipe research for one family from primary sources | Android knowledge | B, D |
| Write a fuzz target for one parser | Rust | E |
| winget, Homebrew, Flatpak or AUR manifest | packaging | G |
| Troubleshooting guide (cables, udev, drivers) | writing | F |
| CI: registry schema check, i18n parity check | YAML | B, F |
| Landing page claims audit | web | F |
| Android Scout device list entries and tests | Java | F |

## 10. Decisions to record
1. **Update mechanism — Recorded ([ADR `0013`](./adr/0013-custom-updater-flow-and-flash-lock.md), `D-013`):** Keep RomPilot's audited custom `crates/vault::updater` (`ed25519-dalek` + `sha2` + `0700` `VerifiedFlashStage` + `ACTIVE_FLASH_IN_PROGRESS` mutual-exclusion lock) instead of `tauri-plugin-updater`.
2. **Brand unlock-policy schema — Recorded ([ADR `0012`](./adr/0012-brand-unlock-policy-and-provenance-schema.md), `D-012`):** Separate `registry/brand-policy.schema.json` + `registry/brands/*.json` (`6` policies: `asus`, `huawei`, `realme`, `samsung`, `vivo`, `xiaomi` — including `realme.json` for `RMX5030`) evaluated in `crates/registry::BrandUnlockPolicy` + `crates/verdict::assess_with_brands`, plus additive `1.0.0` `family` / `unlock_method` enums.
3. **LineageOS wiki licence check — Recorded ([ADR `0014`](./adr/0014-lineage-wiki-licence-and-scout-distribution.md), `D-014`):** `LineageOS/lineage_wiki` is licensed **CC BY-SA 3.0**, so `apps/android-scout/assets/devices.tsv` stays separately attributed under `CC BY-SA 3.0` while app code stays `GPL-3.0-only`, and desktop recipes avoid bulk wiki text extraction.
4. **Android Scout distribution — Recorded ([ADR `0014`](./adr/0014-lineage-wiki-licence-and-scout-distribution.md), `D-014`):** Distribute via GitHub Releases (`nightly.yml` + `release.yml` APK builds) with F-Droid Fastlane metadata (`fastlane/metadata/android/en-US/`, `featureGraphic.png`, `PRIVACY.md`, and [`docs/guides/f-droid-submission.md`](./guides/f-droid-submission.md) ready; `phoneScreenshots/` stays absent until physical `V18` capture).
5. **Windows signing provider (`[OWNER]` `O6`):** Open pre-`v1.0.0` gate (evaluate open-source signing programmes / Azure Trusted Signing / EV cert and configure `WINDOWS_CERTIFICATE_*`).
6. **Name and trademark check for "RomPilot" (`[OWNER]`):** Open pre-`v1.0.0` gate before tagging GA.

## 11. Definition of done
- **Build-complete (Phases A–G software & CI on `main`; Phase H software tracks merged onto `main`):** every Phase A to G build task is `[x]` built on `main`, and the Phase H software tracks (attestation records, publisher bindings, GSI detection, Telegram metadata publisher, new ROM drafts, ES locale) are merged onto `main` (with this file living at [`docs/BUILD_README.md`](./BUILD_README.md)), local checks + PR CI checks verify cleanly, default/Nightly builds keep writes disabled (`real_flash_enabled: false`), and the Section 6 parked ledger (`V1`–`V18`), Section 7 owner ledger (`O1`–`O9`; `O10` signed off 2026-12-21), and Section 10 Decisions 5 & 6 stay accurately open.
- **Release-ready:** build-complete merged through `dev` -> `main`, plus the `V` items (`V1`–`V18`) for the targeted version, the remaining owner items (`O1`–`O9`; `O10` signed off 2026-12-21), and an independent external review (`V16`).

Do not tag `v1.0.0` before release-ready.
