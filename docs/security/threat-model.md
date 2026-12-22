# RomPilot Threat Model & Trust Architecture (`v0.8 Armor`)

> **Status:** Active (`v0.8 Armor` software, fuzzing & CI supply-chain hardening merged on `main`; **0 physical devices tested**; independent external third-party human review **pending**; compiled-in production pinned keys in `crates/registry/src/pinned_keys.rs` remain empty pending owner key ceremony `O1`/`O9`).

## 1. Security Objectives & Non-Goals

RomPilot flashes partitions and alters bootloaders on Android devices—actions that can permanently brick hardware or erase user data if corrupted, misidentified, or hijacked. Its core security promise is **fail-closed execution**: whenever identity, signatures, digests, battery, anti-rollback counters, update state, or user consent cannot be positively verified, RomPilot stops rather than guessing.

### Primary Assets to Protect
1. **Target Android hardware integrity** (preventing wrong-device flashes, anti-rollback bricks, live-flash updater interruption, or critical partition corruption).
2. **Signed registry, publisher & update authenticity** (preventing forged recipes, unpinned keys, curve-malleability attacks, cross-protocol signature replay, or bundle/app rollback downgrades).
3. **ROM, stock recovery & updater installer integrity** (preventing malicious/corrupted payloads or TOCTOU file swaps between SHA-256 verification and `fastboot`/`adb`/OS installer execution).
4. **Device & host privacy / secrets** (hardware serials, IMEIs, MAC addresses, accounts, Wi-Fi pairing codes, Motorola OEM unlock tokens/keys, offline Ed25519 keys, CI signing secrets, and local OS usernames/paths).
5. **Release artifact supply chain** (isolated build vs signing steps, dependency/advisory/license policy, fuzzing, CycloneDX & SPDX SBOMs, installer code signing, macOS notarisation, Windows Authenticode, Android APK signing, `SHA256SUMS` + `.sig`, GitHub SLSA Build Provenance, and Draft + 1-approver release gates).

### Explicit Non-Goals (Never Implemented)
Per [`roadmap.md`](../../roadmap.md) and Safety Invariant **S10**, RomPilot explicitly refuses to implement FRP/screen-lock/carrier-lock bypasses, bootloader unlock exploits, automatic bootloader relocking (**S7**), Telegram MTProto user clients (Path C) or `t.me/s/` HTML scraping, or unverified multi-phone batch flashing.

---

## 2. Architecture & Trust Boundaries (`T1`–`T10`)

```text
[ Untrusted / External Input ]            [ Trust Boundary ]                          [ Trusted Execution ]
  Phone props / getvar        ──T1──▶ crates/probe (strict allowlist + scrub)
  Registry bundle JSON        ──T2──▶ crates/registry (Ed25519 + Policy FIRST) ───▶ crates/verdict
  HTTPS ROM mirrors           ──T3──▶ crates/vault (HTTPS allowlist + SHA-256)
  User local stock/ROM        ──T4──▶ crates/vault (no symlink + 0700 stage)  ───▶ crates/executor
  React WebView UI            ──T5──▶ apps/desktop/src-tauri IPC + strict CSP
  All external CLI I/O        ──T6──▶ crates/transport (argument arrays only)  ───▶ adb / fastboot
  On-device phone APK         ──T7──▶ apps/android-scout (0 perms, CC BY-SA 3.0)───▶ rompilot.scout.v1
  Maintainer key + JSON       ──T8──▶ crates/signer (isolated offline CLI)     ───▶ signed artifacts
  Source feeds / TG Path B/CI ──T9──▶ crates/sources + notify_telegram.py      ───▶ inspect (L1/L2)
  Signed app update + lock    ──T10─▶ crates/vault::updater + active-flash lock───▶ OS installer
```

| Boundary | Transition | Security Controls |
|---|---|---|
| **T1 (Device -> `probe`)** | Raw `adb`/`fastboot` stdout & stderr | Reject NUL/control/`\u{FFFD}` chars; require exact field grammar; scrub serial/IMEI/MAC/account/unlock-data before UI or export; `Scout` mode hard-blocks write commands statically and dynamically. |
| **T2 (Bundle -> `registry`)** | Unverified JSON bytes | Verify Ed25519 signature (`verify_strict`, rejecting small-order torsion points) + pinned key/revocation/monotonic version policy **before** `serde_json` deserialization of recipes; disallow runtime `Registry` deserialization without verification. |
| **T3 (Network -> `vault`)** | Remote ROM & stock downloads | Strictly `https://` allowlisted hosts; no credentials in URL; `.part` download verification via streaming FIPS 180-4 SHA-256 + byte-length check before promotion. |
| **T4 (Host FS -> `executor`)** | Local disk files & journals | Reject symlinks and non-regular files (FIFOs/device nodes); verify SHA-256 over the open file descriptor; copy bytes directly from verified FD into a private `0700` staging directory (`VerifiedFlashStage`) before passing path args to `fastboot`/`adb`; bind `ExecutionJournal` context and forbid dry-run phase replay. |
| **T5 (WebView -> `src-tauri`)** | Tauri IPC boundary | Tightened minimal Tauri capability surface (`core:app:default`, `core:event:default`, `core:window:default`, `core:webview:default` — explicitly excluding tray, menu, filesystem, and shell plugins), hardened CSP (`default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; base-uri 'none'; form-action 'none'; object-src 'none'; frame-ancestors 'none'`), `freezePrototype: true`, bounded JSON payload limits, async non-blocking hashing (`spawn_blocking`), explicit consent flags defaulting `false`, and disabled live destructive actions in default builds (`real_flash_enabled: false`). |
| **T6 (Core -> OS subprocess)** | Spawning external binaries | Only `crates/transport` invokes `std::process::Command::new("adb" \| "fastboot")` (and allowlisted OS installer openers) with explicit argument arrays (`Stdio::null()` stdin, bounded timeout), enforced across the workspace by `no_process_spawn_outside_transport`. |
| **T7 (`apps/android-scout` -> Desktop)** | Zero-permission Android APK (`dev.rompilot.scout`) | Offline read-only Android 5–16 APK declaring zero `<uses-permission>` entries and `android:allowBackup="false"`, reading only `Build.*`, 18 allowlisted non-identifying `Scan.PROPS` keys, and a throwaway `AndroidKeyStore` EC key attestation deleted immediately after read (chain unverified on rooted phones); packages `assets/devices.tsv` strictly as separately licensed & attributed **`CC BY-SA 3.0`** (`LineageOS/lineage_wiki`, ADR [`0014`](../adr/0014-lineage-wiki-licence-and-scout-distribution.md)) alongside `GPL-3.0-only` Java source; never unlocks/flashes, never grants `Supported` verdict on desktop, and exports redacted `rompilot.scout.v1` JSON (`hardware_verified: false`, `transport_mode: "Unknown"`) requiring desktop re-scrubbing & live hardware probe. |
| **T8 (Offline Key -> `crates/signer`)** | Maintainer/owner signing CLI | Strictly isolated `rompilot-signer` crate (excluded from `rompilot-desktop` dependencies); loads OpenSSL PKCS#8 PEM/DER Ed25519 keys via non-symlink bounded regular-file reads (`MAX_PRIVATE_KEY_FILE_BYTES = 64 KiB`) into zeroize-on-drop `LoadedSigningKey` (`ed25519-dalek`) with weak/torsion key rejection; enforces mandatory post-sign round-trip verification (`sign_registry_bundle`, `sign_update_manifest`, `sign_publisher_manifest`); validates recipes/brand policies in `lint-registry` (`16 MiB` cap) and verifies bundle signatures in `export-pages` before emitting static JSON. |
| **T9 (`crates/sources` + Telegram Path A/B + CI)** | Remote source feeds, Path B `rompilot.json`, & `notify_telegram.py` | `ReqwestSourceHttpClient` enforces `https_only(true)` and `Policy::none()` manual redirects capped at `MAX_SOURCE_REDIRECT_HOPS = 5` against `DEFAULT_SOURCE_API_HOSTS` (`download.lineageos.org`, `raw.githubusercontent.com`, `images.ecloud.global`) and `DEFAULT_SOURCE_DOWNLOAD_HOSTS` + `.dl.sourceforge.net` suffixes (`MAX_FEED_RESPONSE_BYTES = 4 MiB`); `validate_no_telegram_scraping_url` blocks `t.me/s/` & `telegram.me/s/` scraping and Path C MTProto is excluded; Telegram Path B (`rompilot.publisher.v1`) checks `ROMPILOT_PUBLISHER_MANIFEST_V1` domain-separated signatures against `PRODUCTION_PUBLISHER_PINNED_KEYS` before parsing `payload_json` and labels `maintainer_claim` explicitly as an unverified claim; CI notifier [`.github/workflows/notify_telegram.py`](../../.github/workflows/notify_telegram.py) reads `BOT_TOKEN` & `CHAT_ID` strictly from env vars and sends HTTPS requests in-process via `urllib.request` without exposing tokens in CLI argv or error logs. Phase H adds `PRODUCTION_PUBLISHER_BINDINGS` identity bindings (key→publisher/channel/hosts; empty until a maintainer is pinned, production rejects identity/host mismatches) and the maintainer-run [`scripts/telegram_channel_bot.py`](../../scripts/telegram_channel_bot.py), which posts signed-manifest metadata only (dry-run default, structural expiry/host/size gates, signer verification delegated to `rompilot-signer verify` — never hand-rolled crypto). Community attestation records (ADR 0015) are unsigned review-queue data with no verdict effect. |
| **T10 (`crates/vault::updater` + Active-Flash Lock)** | Signed desktop auto-updater (`rompilot.update.v1`, ADR [`0013`](../adr/0013-custom-updater-flow-and-flash-lock.md)) | Custom verified updater using `ROMPILOT_UPDATE_MANIFEST_V1` domain separation (preventing registry/publisher signature replay); verifies Ed25519 signature (`verify_strict` + `is_weak()`) prior to parsing `payload_json`; enforces `UpdateTrustPolicy::production_pinned` against `PRODUCTION_UPDATE_PINNED_KEYS` & revocations, SemVer anti-rollback (`candidate > current`), stable-channel prerelease blocking, RFC 3339 `expires_at` validity, and `:443` `DEFAULT_ALLOWED_UPDATE_HOSTS`; requires explicit user consent (`needs_user_confirmation: true`) and `0700` `VerifiedFlashStage` download staging (`stage_verified_update_download`); and enforces an active-flash mutual-exclusion lock (`never during a flash`) so update checks, downloads, restarts, or OS installer launches fail closed / defer while any flash, unlock, restore, or open `ExecutionJournal` session is active. |

---

## 3. STRIDE Threat Analysis & Mitigations

| Category | Threat Scenario | Invariant / Boundary | Code & Process Mitigation |
|---|---|---|---|
| **Spoofing** | Rogue or misidentified USB phone in fastboot/recovery mode receives wrong ROM or unlock command; spoofed on-device `CanIFlash` JSON tries to authorize flashing | S1, S2, T1, T7 | Exact codename/model/SKU match across Android & fastboot (`hw-revision`), multi-device target pinning across reboots, recovery/sideload device identity check on resume, `is-userspace == false` bootloader gating; `rompilot.scout.v1` fixes `hardware_verified: false` and `transport_mode: "Unknown"`, never granting `Supported` verdict. |
| **Tampering** | TOCTOU file swap after SHA-256 check (`P0-1`); forged registry/publisher/update bundle or cross-protocol signature replay (`P0-2`, `T8`, `T10`); off-list HTTP mirror redirect (`T9`); journal replay (`P0-3`) | S3, S4, S9, T2–T4, T8–T10 | Streaming FD copy into `0700` `VerifiedFlashStage`; distinct domain tags (`ROMPILOT_REGISTRY_BUNDLE_V1`, `ROMPILOT_PUBLISHER_MANIFEST_V1`, `ROMPILOT_UPDATE_MANIFEST_V1`) + Ed25519 `verify_strict` + torsion checks BEFORE JSON deserialization; manual redirect hop validation (`MAX_SOURCE_REDIRECT_HOPS = 5`); `StepPhase::DryRunValidated` distinct from `PostVerified` + `JournalContext` validation. |
| **Repudiation** | Silent destructive flashing, silent auto-update install, or unconsented maintainer ROM claim | S9, S12, T9, T10 | Mandatory explicit S12 consent prior to non-dry-run unlock/flash/erase; atomic journal checkpoints (`PreLogged` -> `Applied` -> `PostVerified`) + Lifeline recovery; explicit `needs_user_confirmation: true` before update download/launch; unverified `maintainer_claim` banner on Telegram Path B builds. |
| **Info Disclosure** | Secret/PII leakage in logs, errors, `CanIFlash` reports, diagnostics, offline keys, or CI logs | S7, T1, T7–T9 | Custom redacted `Debug` on `CommandSpec`, `FirstFlightConfig`, `PairingQrPayload`, `LoadedSigningKey`; zeroize-on-drop keys (`ed25519-dalek`); zero-permission `CanIFlash` excluding serial/IMEI/MAC/accounts + `allowBackup="false"`; OS path/IP/serial/IMEI/MAC scrubbing in `ScoutReport` & diagnostics; `notify_telegram.py` passes `BOT_TOKEN` in-process from env vars, never argv or error URLs. |
| **Denial of Service** | Infinite hashing hang on `/dev/zero` or FIFO (`P1-4`); zip bombs/path traversal (`inspect`, `vault`); oversized feeds/bundles/keys; mid-flash updater interruption | S1, T4, T8–T10 | Symlink & `file_type().is_file()` checks prior to reading; async `spawn_blocking` IPC hashing with caps; bounded zip entry/ratio checks + `fuzz/` continuous fuzzing; `8 MiB` journal / `4 MiB` feed & bundle / `64 KiB` key caps; active-flash mutual-exclusion guard blocking updater operations during live device writes. |
| **Elevation of Privilege** | Signing secrets exposed to `npm ci` / `build.rs` (`P0-4`); WebView XSS/navigation/IPC abuse (`T5`); compromised GitHub Action tag or untrusted crate dependency | S11, T5, T6, Supply Chain | Typed `CommandSpec` builders only; tightened minimal WebView capabilities & hardened CSP (`base-uri 'none'`, `form-action 'none'`, `object-src 'none'`, `frame-ancestors 'none'`); release CI isolates `npm ci --ignore-scripts`, tests, and Android/desktop signing steps (`RUNNER_TEMP` cleanup traps); all third-party GitHub Actions pinned to 40-char commit SHAs; `deny.toml`, `dependency-review`, `rustsec/audit-check`, CycloneDX/SPDX SBOMs, SLSA provenance, and Draft + 1-approver release gate. |

---

## 4. Safety Invariants S1–S12 Verification Matrix

- **S1 (Fail closed):** `crates/verdict`, `crates/probe`, `crates/registry`, `crates/executor`, `crates/vault::updater` (refuses absent fastboot `hwc`/`region`, absent ARB when required, unpinned/unverified registry/publisher/update manifests, or downgraded SemVer).
- **S2 (Codename/Model/SKU across Android + Fastboot):** `crates/registry`, `crates/verdict`, `crates/executor::{lifeline, first_flight}`.
- **S3 (SHA-256 match to signed registry):** `crates/vault` (`open_verified_for_flash` + `VerifiedFlashStage`), `crates/inspect`, `crates/registry`, `crates/executor`.
- **S4 (Verified stock restore on disk before unlock/flash):** `crates/vault::verify_stock_restore_on_disk`, `crates/executor::first_flight`.
- **S5 (Battery >= 60%, stable USB):** `crates/verdict`, `crates/planner`, `crates/executor`.
- **S6 (Anti-rollback floor):** `crates/verdict`, `crates/planner`, `crates/executor::{lifeline, first_flight}` (including pre-unlock stock ARB verification and `None` failure).
- **S7 (Never relock bootloader automatically):** Forbidden in `crates/transport` constructors and checked statically across tests/CI.
- **S8 (Block bootloader/modem/critical partitions unless reviewed):** `CRITICAL_PARTITIONS_S8` in `crates/transport` (`bootloader`, `modem`, `radio`, `xbl`, `abl`, `tz`, `hyp`, `keymaster`, `frp`, `persist`, `devinfo`, `efs`, `nvram`, `pvmfw`, `super`, etc.).
- **S9 (Journal pre/post every destructive step):** `crates/executor::ExecutionJournal` with unique atomic temp files, `0o600` POSIX mode, `sync_all()` + parent dir sync, context binding, and clean recovery.
- **S10 (No bypasses / carrier & region blocks):** Carrier/CID/project/region refusal in `crates/verdict` & `crates/executor`; Motorola `oem unlock <KEY>` only with vendor-issued portal key.
- **S11 (Registry selects typed actions only):** `CommandSpec` private fields, `TransportAction` enum, `no_process_spawn_outside_transport`, `no_write_commands_in_scout`.
- **S12 (Explicit plain-language data erasure consent):** Executor returns `ConsentRequired` / `Refused` unless granted; UI checkboxes default unchecked (`false`).

---

## 5. Opt-In Diagnostics & Android Scout Privacy Contract

RomPilot collects **zero telemetry by default** (`opt_in_consented: false` fails closed). Users may explicitly generate a **local offline** diagnostic bundle (`crates/probe/src/diagnostics.rs`) or inspect their device offline via **CanIFlash** (`apps/android-scout`, [`PRIVACY.md`](../../apps/android-scout/PRIVACY.md)):
- **Never transmits over the network** (`auto_upload: false`, `offline_only: true`; Android Scout holds zero permissions).
- **Strictly scrubs before serialization:** serials, IMEIs, MEIDs, ICCIDs, accounts, MAC addresses, IPv4/IPv6 addresses, Wi-Fi pairing passcodes, Motorola OEM unlock data/keys, and host OS user paths (`/home/<user>`, `/Users/<user>`, `C:\Users\<user>`).
- **Never includes personal files, app data, raw ROMs, private signing keys, or full command argument lists.**

---

## 6. Adversarial Security Audit Findings Ledger (`v0.8 Armor`)

An internal adversarial security review identified the following findings across executor, registry trust, vault, transport, Tauri IPC, and CI release pipelines. Tracking status reflects remediation in `v0.8 Armor` merged on `main`:

| ID | Severity | Area | Summary & Remediation | Status |
|---|---|---|---|---|
| **P0-1** | P0 | `vault` / `executor` | Eliminated TOCTOU gap where raw paths were passed to `fastboot`/`adb` after hashing by copying bytes from the verified `File` descriptor into private `0700` `VerifiedFlashStage`. | Fixed & tested |
| **P0-2** | P0 | `registry` / `crypto` | Removed `Registry: Deserialize`; gated `from_verified_recipes` to `#[cfg(test)]`; rejected Ed25519 small-order torsion points; added `RegistryTrustPolicy` with pinned keys & revocation. | Fixed & tested |
| **P0-3** | P0 | `executor` | Replaced `PostVerified` in `dry_run_validate` with `StepPhase::DryRunValidated`; added `JournalContext` binding checked on resume; enforced recovery device identity check before `adb sideload`. | Fixed & tested |
| **P0-4** | P0 | `release.yml` / CI | Isolated `npm ci --ignore-scripts` & tests from signing secrets; added fail-closed partial-config/strict signing checks, macOS `codesign`/`stapler` & Windows `signtool` verification steps, Android keystore `RUNNER_TEMP` isolation, `SHA256SUMS` collision check, SBOMs, and 40-char action SHA pinning. | Hardened in workflow; live signed run pending secrets & tag |
| **P1-1** | P1 | `probe` / `verdict` / `executor` | Probed fastboot `hwc`/`region`/`variant`; failed closed when `allowed_regions` is non-empty and region metadata is absent (ADB & fastboot); verified `fb_probe.sku` against `recipe.skus`. | Fixed & tested |
| **P1-2** | P1 | `executor` / `planner` | Failed closed when `min_anti_rollback` is `Some` and device index is `None`; checked stock ARB pre-unlock in `first_flight` and selected ROM ARB in `planner`. | Fixed & tested |
| **P1-3** | P1 | `registry` | Added strict RFC 3339 UTC timestamp validation (`issued_at`, optional `expires_at`), `bundle_version`, and monotonic anti-rollback floors in `RegistryTrustPolicy`. | Fixed & tested |
| **P1-4** | P1 | `vault` / `executor` / `src-tauri` | Replaced `.exists()` with `symlink_metadata` (catching dangling symlinks), added `dev/ino` & `is_file()` checks, unique `create_new` temp files (`0o600`), size caps, and async IPC hashing. | Fixed & tested |
| **P1-5** | P1 | `executor` (`first_flight`) | Enforced `config.target` matching or `devices.len() == 1` after `adb reboot bootloader` to prevent multi-device hijack. | Fixed & tested |
| **P1-6** | P1 | `transport` / `probe` / `executor` | Scrubbed raw args from `WriteCommandBlocked`, raw Motorola chunks from parse errors, raw serials from `find_usb_adb_target` errors/journals, and redacted secrets in `Debug`. | Fixed & tested |
| **P2-1..7** | P2 | Workspace & CI | Private `CommandSpec` fields; expanded `CRITICAL_PARTITIONS_S8`; `is_userspace == false` bootloader check; `FlashPartition` in Lifeline; `key_id` & schema regex tightening; `ffUnlockConfirmed` default `false`; safe Telegram upload without token on curl argv + provenance on nightly. | Addressed |

---

## 7. Phase E Fuzzing, Supply-Chain Armor & Release Gates

1. **Continuous & Offline Fuzzing (`fuzz/` & `crates/inspect/tests/corpus.rs`):**
   - Standalone excluded package `rompilot-fuzz` (`exclude = ["fuzz"]` in [`Cargo.toml`](../../Cargo.toml)) defines 8 `libfuzzer-sys` targets (`inspect_zip`, `inspect_ota`, `inspect_payload_props`, `inspect_android_info`, `vault_archive`, `sources_json`, `registry_bundle`, `vault_updater`) with seeded valid/hostile corpora under `fuzz/corpus/<target>/`, scheduled weekly in [`.github/workflows/fuzz.yml`](../../.github/workflows/fuzz.yml).
   - Offline non-nightly regression tests in [`crates/inspect/tests/corpus.rs`](../../crates/inspect/tests/corpus.rs) exercise the `inspect` seed domains directly under `cargo test`.
2. **Dependency, License & Advisory Policy ([`deny.toml`](../../deny.toml)):**
   - Enforces `GPL-3.0-only` + permissive SPDX allowlist, bans wildcard dependencies (`wildcards = "deny"`) and unknown Git/registry sources (`unknown-registry = "deny"`, `unknown-git = "deny"`), checks RustSec vulnerabilities/unsoundness/workspace unmaintained crates, and pairs with `actions/dependency-review-action` + `rustsec/audit-check` in PR CI.
3. **Commit-SHA Pinning, SBOMs, Provenance & Draft-Plus-Approval Publishing:**
   - Every third-party GitHub Action across `.github/workflows/*.yml` is pinned to a verified 40-character lowercase hex commit SHA with minimal per-job `GITHUB_TOKEN` permissions.
   - Tagged `v*.*.*` releases generate CycloneDX (`*.cdx.json`) and SPDX (`*.spdx.json`) SBOMs (`anchore/sbom-action`), package manifests (`scripts/generate_package_manifests.py`), `SHA256SUMS` (+ detached `SHA256SUMS.sig`), and SLSA provenance (`actions/attest-build-provenance`) into a **draft** release promoted only after 1 maintainer approval (`environment: release-approval`).
   - Standard builds (`build.yml`, `nightly.yml`, `release.yml`) never enable `--features test-flash`; hardware test builds are isolated to manual `test-flash-build.yml` prereleases.

> **Honest verification boundary:** Internal adversarial audit & automated regression suites verify `0` open P0/P1 findings in code. Independent **external third-party human review** and **physical hardware attestation (`0` physical units tested)** remain open prerequisites before `v0.8 Armor` / `v0.9 Public beta` public shipping.
