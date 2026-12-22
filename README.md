<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg">
  <img src="assets/banner-dark.svg" width="100%" alt="RomPilot: know what your phone can safely run, before you flash it">
</picture>

![Status: preview](https://img.shields.io/badge/status-preview-8E2F3C?style=flat-square&labelColor=100E14)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS-C49B52?style=flat-square&labelColor=100E14)
![Stack](https://img.shields.io/badge/stack-Tauri%202%20%2B%20Rust-4A8C7B?style=flat-square&labelColor=100E14)
[![PRs welcome](https://img.shields.io/badge/PRs-welcome-4A8C7B?style=flat-square&labelColor=100E14)](CONTRIBUTING.md)

[![Stars](https://img.shields.io/github/stars/virtual-atharvv/RomPilot?style=flat-square&labelColor=100E14&color=C49B52)](https://github.com/virtual-atharvv/RomPilot/stargazers)
[![Issues](https://img.shields.io/github/issues/virtual-atharvv/RomPilot?style=flat-square&labelColor=100E14&color=8E2F3C)](https://github.com/virtual-atharvv/RomPilot/issues)
[![Pull requests](https://img.shields.io/github/issues-pr/virtual-atharvv/RomPilot?style=flat-square&labelColor=100E14&color=4A8C7B)](https://github.com/virtual-atharvv/RomPilot/pulls)
[![Last commit](https://img.shields.io/github/last-commit/virtual-atharvv/RomPilot?style=flat-square&labelColor=100E14&color=C49B52)](https://github.com/virtual-atharvv/RomPilot/commits)
[![Release](https://img.shields.io/github/v/release/virtual-atharvv/RomPilot?include_prereleases&style=flat-square&labelColor=100E14&color=4A8C7B)](https://github.com/virtual-atharvv/RomPilot/releases)

[How it works](#how-it-will-work) | [Will my phone work?](#will-my-phone-work) | [Safety](#safety-promises) | [Roadmap](#roadmap) | [Contribute](CONTRIBUTING.md)

</div>

> [!IMPORTANT]
> **RomPilot is an early `v0.0.1` Preview tool (pre-alpha, read-only). There is no production release yet.** Default and `Nightly` desktop builds (`default = []`) compile out all device write commands and keep flashing **strictly disabled (`Writes Disabled (Nightly Safe)`)**. What works in default builds is strictly **read-only / offline verification**: first-run Google Android SDK `platform-tools` (`r37.0.3`) provisioning over HTTPS after explicit license acceptance (`SHA-256` verified); wired **USB cable** (`UsbAdb`) and **Wi-Fi** (`WirelessAdb` QR / 6-digit pairing) discovery with 2-second polling, USB-preferred deduplication, redacted/shareable `Scout` reports, direct import of `rompilot.scout.v1` JSON or shared Markdown ```` ```json ```` output from [`apps/android-scout`](apps/android-scout/README.md) (`CanIFlash`), and offline raw `adb shell getprop` dump redaction (`2/10` real devices scanned on Linux: realme `RMX5030` & Samsung `SM-T225`/`gta7lite`; `8/10` more devices, `< Android 11` & dual USB+Wi-Fi hardware tests, and clean Windows check open); read-only USB `fastboot` probes; **Drop & Check** local inspection (`crates/inspect`, [D-011](docs/adr/0011-drop-and-check-trust-levels-and-expert-lane.md)) across OTA, fastboot, legacy `updater-script`, bare `.img`, and whole-set **ROM + Companion Add-On / Recovery** coherency checks blocking `L0Refused` sets, with honest `L3`/`L2`/`L1`/`L0` trust tiers and local `SHA-256` checks; **Official ROM Sources** (`crates/sources`) for LineageOS (including 1-click primary or companion `boot`/`recovery` `.img` handoffs), crDroid, `/e/OS`, GrapheneOS/CalyxOS links, resumable allowlisted HTTPS downloads, **Telegram Path A** direct Step 3 drop guidance, and fail-closed Telegram Path B `rompilot.json` manifests rendered with a `"Signed by <publisher> — NOT vouched safe"` badge (no scraping); and the desktop-isolated offline Ed25519 signing/verification CLI ([`crates/signer`](crates/signer/Cargo.toml), never compiled into release desktop binaries). Step 5 execution logic (8-item preflight, zero-write dry-run preview, 5-restore Lifeline prerequisite, guided/expert `L1` full-access warning & guards, trilingual Second-Person Stock Recovery Guide, and OS wake/disk checks) is implemented behind opt-in `--features test-flash` test builds only (`Nightly` builds keep device writes disabled). **0 real phones have been flashed yet**; production keys await the owner's offline key ceremony, and physical Step 5 hardware trials (`5/5` stock restores + `20/20` installs) await Step 2 (`10` physical phones) and owner exit gates.

## What is RomPilot?

Installing a custom ROM usually means matching device codenames by hand, reading old forum threads and hoping the downloaded file is the right one. RomPilot is a desktop app being built to replace that guesswork:

1. **Scan** your phone over USB cable or wireless debugging, without changing anything on it.
2. **Drop & check or browse sources** to verify whether an official or local ROM file fits your exact device (`L3`/`L2`/`L1`/`L0`), and what was not checked.
3. **Explain** what it can run, what it cannot, and why.
4. **Install** (disabled in default/`Nightly` builds; opt-in `--features test-flash` test builds exist cleanly, `0` physical phones flashed) a verified ROM over USB, asking you only for the taps your phone maker requires.

### What makes it different

| Principle | In practice |
|---|---|
| **Evidence with every verdict** | Each answer shows the device facts and sources behind it |
| **Refuses when unsure** | An unknown model or unreadable response stops the process |
| **Builds the undo first** | Restoring stock firmware ships before installing a custom ROM |
| **Resumable installs** | Every destructive step is journaled, so an interruption can be recovered |

## How it will work

```mermaid
flowchart TD
  subgraph scout ["USB cable or Wi-Fi, strictly read-only"]
    A[Connect via USB or Wi-Fi] --> B[Scan the phone]
  end
  B --> C{Verdict & Drop Check}
  C -->|Blocked or L0 Refused| X[Explain why and stop]
  C -->|Supported / L2 / L3| D[Browse sources or verify local ROM]
  D --> E[Download & SHA-256 verify]
  E --> F[Back up media/files - software only]
  subgraph usb [Over USB cable]
    G[Preflight checks - test-flash opt-in] --> H[Unlock, confirmed on the phone]
    H --> I[Flash with journal]
    I --> J{Boots?}
    J -->|No| K[Recover to stock]
  end
  F --> G
  J -->|Yes| L[Done]
```

| Step | Connection | What you do |
|---|---|---|
| Pair and scan | USB cable or Wi-Fi | Enable USB debugging (`< Android 11` or any phone) or wireless debugging (QR / pairing code) |
| Browse & Drop & Check | Offline / HTTPS | Search official sources (LineageOS, crDroid, `/e/OS`, Pixel links) or drop local `.zip`/`.img` files to check trust & compatibility |
| Verdict | None | Read the evidence and see supported vs blocked vs unverified status |
| Download and verify | HTTPS allowlist | Resumable `.part` download with exact byte-size and `SHA-256` verification |
| Back up | Read-only `/sdcard/` media backup + SHA-256 verification live (`backup_device_media_to_vault` / `verify_local_backup_manifest`); `adb_push` restore disabled in `Nightly` (`--features test-flash` only, hardware untested) | Choose media/shared files to keep (app data is not fully backed up) |
| Unlock and install | **USB** (disabled in `Nightly`; `--features test-flash` test builds only) | Enable OEM unlocking, confirm on the phone, consent to data erasure (`0` physical flashes yet) |

## The five verdicts

| Verdict | Meaning | Next step |
|---|---|---|
| `Supported` | A maintained, verified ROM exists and the phone is ready | Choose and install |
| `NeedsPrerequisite` | Possible after an action, such as a firmware update or vendor approval | Follow the guided steps |
| `UnlockBlocked` | The maker or carrier does not allow unlocking | Stop, with the reason |
| `NoVerifiedRom` | Unlockable, but no ROM meets the registry's bar | Stop; request device support |
| `UnknownDevice` | RomPilot cannot identify the phone with certainty | Stop; nothing is written |

## Will my phone work?

Unlockability is decided by the phone maker, model, region and carrier, and **every official unlock erases the phone**. Summary as of November 2026, from [Droid-Developers' brand survey](https://droid-developers.com/bootloader-unlock-brands-2026/):

| Brand | Official unlock | Watch out for |
|---|---|---|
| Google Pixel | Yes | Carrier-locked units |
| OnePlus (global) | Yes | T-Mobile and China variants; anti-rollback on some models |
| Nothing, Fairphone | Yes | Older Fairphone software needs a code |
| Motorola, Sony Xperia | Many models | Unlock code required; carrier or regional exclusions |
| Xiaomi, Redmi, POCO | Restricted | Approval required |
| OPPO, realme | Limited | Selected models and regions only |
| Samsung (One UI 8 and later) | No | Option removed, according to press reports |
| Huawei, Honor, ASUS, vivo, iQOO | No | No public unlock programme |

An unlockable phone still needs a maintained ROM. This table describes the market, **not** RomPilot's production-trusted devices: none are signed yet (`registry/recipes/` holds `8` unsigned `experimental: true` drafts — `bluejay`, `dubai`, `kebab`, `cupid`, `panther`, `shiba`, `lynx`, `lemonade` — plus `6` brand unlock-policy records in `registry/brands/` awaiting the owner's offline key ceremony and hardware attestation).

**Download & builds:** Check [GitHub Releases](https://github.com/virtual-atharvv/RomPilot/releases) and the unsigned [`nightly` pre-release](https://github.com/virtual-atharvv/RomPilot/releases/tag/nightly) (both default/`Nightly` desktop builds compile with `real_flash_enabled: false`; Nightly and Release workflows already build and attach the **CanIFlash** [`apps/android-scout`](apps/android-scout/README.md) APK per [`roadmap.md`](roadmap.md#6-release-plan) — published as debug-signed `RomPilot-*-android-scout-debug.apk` on Release drafts until owner keystore `O9` is provisioned; [`test-flash`](.github/workflows/test-flash-build.yml) test builds are strictly manual prereleases). See [`docs/guides/user-guide-en.md`](docs/guides/user-guide-en.md), [`docs/guides/user-guide-hi.md`](docs/guides/user-guide-hi.md) and [`docs/guides/user-guide-es.md`](docs/guides/user-guide-es.md).

## Safety promises

These are design rules, to be enforced by tests and review as the code arrives. They lower risk; they cannot remove it.

- Guided installs accept **L3** (signed registry / pinned key) or **L2** (official HTTPS source SHA-256); **L1** (`Fits, unknown origin`) is blocked in guided flows and restricted to an explicit Expert lane; **L0** is always refused ([`D-011`](docs/adr/0011-drop-and-check-trust-levels-and-expert-lane.md)).
- Files are staged into a private read-only directory and hashed cleanly before inspection or flashing.
- A verified stock restore image is on disk before the first destructive step.
- The bootloader is never relocked automatically.
- No bypassing of FRP, screen locks or carrier locks, and no unlock exploits.
- Registry data can select typed actions, never supply shell commands.
- Data is erased only after one explicit, plain-language consent.

The full set (S1 to S12) is in [`roadmap.md`](roadmap.md#2-safety-invariants-never-negotiable).

## Roadmap

**Current focus (Phases A–H Software & CI Build-Complete on `main`; Hardware Testing Parked):** All buildable software, trilingual (EN/HI/ES) end-user/developer flows, security hardening (`fuzz/`, `deny.toml`, SBOMs, SHA-pinned workflows, tightened Tauri capabilities/CSP), custom active-flash-locked updater, package manifest generators, `8` unsigned primary-source recipe drafts (`bluejay`, `dubai`, `kebab`, `cupid`, `panther` (crDroid), `shiba` (/e/OS), `lynx`, `lemonade`), community-attestation records (ADR 0015), publisher identity bindings, GSI detection capped at Expert-only, and the metadata-only Telegram publisher tool from [`docs/BUILD_README.md`](docs/BUILD_README.md) are merged on `main` (`default` and `Nightly` builds keep device writes disabled with `real_flash_enabled: false`). All physical hardware, live-network, Windows clean-PC, external audit (`V1`–`V18`), and remaining owner items (`O1`–`O9`) remain open and parked; landing-page truth sign-off (`O10`) completed 2026-12-21 after live production verification (`2/10` real devices scanned: `RMX5030` & `SM-T225`/`gta7lite` on Linux; `0` real phones flashed).

| Version / Step | Name | Delivers | Actual Verified State (`0` Real Phones Flashed) |
|---|---|---|---|
| v0.0 | Bedrock | Workspace, CI, simulator | Merged (`PR #1`..`PR #66`); `.github/rulesets/protect-main.json` ready for owner import (`Protect main` ruleset `29472145` pending `PR gate` + `CodeQL` + 1 review) |
| v0.1 + Step 2A/2 | Scout & Wired USB | Licensed collapsible `platform-tools`, USB cable (`UsbAdb`) & Wi-Fi ADB discovery, fastboot read-only probe, shareable redacted report, `CanIFlash` JSON/Markdown share import, offline `adb shell getprop` redactor, `8` unsigned draft recipes (`bluejay`, `dubai`, `kebab`, `cupid`, `panther` (crDroid), `shiba` (/e/OS), `lynx`, `lemonade`), & `6` brand unlock policies (`registry/brands/`) | Software + simulator verified (`main`); `2/10` physical read-only scans complete (`RMX5030` Android 16 & `SM-T225`/`gta7lite` Android 14 on Linux); `8/10` devices, `< Android 11` USB, dual USB+Wi-Fi, reference phone, offline signing, & Windows check open |
| Step 3 + Step 4 | Drop & Check + ROM Sources | `crates/inspect` (`L3`/`L2`/`L1`/`L0`, `D-011`), whole-set ROM + companion Add-on/Recovery coherency gate, LineageOS (with primary & companion `.img` prefill)/crDroid/`/e/OS`/Pixel links, Telegram Path A CTA & signed Path B `rompilot.json` verifier (`Signed by <publisher> — NOT vouched safe`), publisher onboarding docs, & isolated CLI [`crates/signer`](crates/signer/Cargo.toml) | Pure parser + corpus/fuzz + live LineageOS API v2 check + trilingual (EN/HI/ES) WAI-ARIA desktop UI + isolated signer CLI + [`docs/publishers/README.md`](docs/publishers/README.md) + GSI Treble detection (Expert-only cap) merged; consenting Path B maintainer key onboarding open |
| Step 5 (test-flash) | Guided First Flash & Lifeline Gate | 8-item preflight, host disk/wake guards (`systemd-inhibit`/`caffeinate`), `DryRunRecordingTransport` zero-write preview, `Step5ProgressLedger` (`5/5` stock streak), `execute_expert_lane_install` (`L1`, plain full-access warning, S8 exclusion, Lifeline fallback), trilingual Second-Person Recovery Guide, & opt-in `--features test-flash` UI/IPC | Software + mocked-transport / Vitest suites merged on `main` (`Nightly`/default builds compile out write IPC); **0/5 physical stock restores and 0/20 physical installs verified** pending Step 2 hardware & owner gates |
| Step 6 (Growth/Metrics) | Public Codename Pages & Local Counters | Redacted per-codename Public Device Readiness Page (`crates/probe::report`), strict offline non-uploading `LocalCheckMetrics` (`crates/probe::metrics`, resettable in UI), [`docs/validation/`](docs/validation/interview-script.md) interview/tracker/outreach kit, and cross-tab workflow handoffs | Software + redaction unit tests + Vitest UI + validation kit merged on `main`; **real-user interviews ([`06_STARTUP_PLAN.md`](docs/archive/next/06_STARTUP_PLAN.md)), 30-file hand-checks, weekly usage tracking, and Path B maintainer sign-ups open** |
| v0.2 | Oracle | Audited Ed25519 pinned-key verification, signed-bundle `brand_policies` (`signer --brands-dir`) & strict R4 `build_production_attested_plan_for_trust` | Software + golden tests ready (`ed25519-dalek` strict mode + bundle `brand_policies`); **owner offline public keys & signed attested recipes pending** |
| v0.3–v1.0 | Vault, Rehearsal, Lifeline, First Flight, Fleet, Armor, Beta, GA | Read-only `/sdcard/` Vault media backup & SHA-256 verify (`restore` behind `test-flash`), zero-write `v0.4` Rehearsal (`preview_read_only_flash_plan`), recovery/install workflows, updater, EN/HI/ES UI | **v0.4 zero-write plan rehearsal + local Vault backup/verify live in default builds; write/restore/flash IPC disabled in `Nightly` (`crates/sim` compiled out of release builds; physical hardware untested)** |

Exit gates for every version are in [`roadmap.md`](roadmap.md).

## Architecture

```text
apps/desktop/        Tauri shell + React UI
apps/android-scout/  on-device read-only Scout app (CanIFlash), no permissions, offline
crates/transport/    typed adb/fastboot calls (process spawn hub) + OS host preflight/dry-run wrapper
crates/probe/        builds the device profile and redacted scout/diagnostic reports
crates/registry/     signed device and ROM recipes + revocable pinned key tables
crates/vault/        verified artifact downloads, SHA-256 checks, private staging, and local backups
crates/inspect/      pure read-only local ROM/image/add-on parser (L3/L2/L1/L0 under S3 / D-011)
crates/sources/      official HTTPS ROM source connectors and signed Telegram Path B manifest verifier
crates/signer/       isolated offline Ed25519 signing/verification CLI (never linked into rompilot-desktop)
crates/verdict/      (profile, registry) -> verdict
crates/planner/      verdict + trust tier + choice -> flash plan
crates/executor/     journaled state machine + Step 5 preflight, streak ledger & L1 expert lane (gated in desktop)
crates/sim/          fake phone with fault injection (dev-sim only, excluded from release builds)
registry/            recipe data and schema
```

This is the current 11-crate workspace layout (`crates/sim` is gated out of release desktop builds, `crates/signer` is never linked into `rompilot-desktop`, and write execution IPC stays compiled out of `Nightly`/default builds unless `--features test-flash` is enabled for test builds).

## Getting involved

Code, device testing, documentation, and English / Hindi (`हिन्दी`) / Spanish (`ES`) translations all help. Start with [`CONTRIBUTING.md`](CONTRIBUTING.md).

| File | Purpose |
|---|---|
| [`docs/BUILD_README.md`](docs/BUILD_README.md) | Single source of truth: Phase status (`A`–`G`), parked testing (`V1`–`V18`), & owner gates (`O1`–`O9`; `O10` signed off 2026-12-21) |
| [`roadmap.md`](roadmap.md) | Scope, architecture, safety rules, exit gates |
| [`mind.md`](mind.md) | Current progress and decision log |
| [`prompt.md`](prompt.md) | Starting prompt for an AI coding agent |
| [`SECURITY.md`](SECURITY.md) | How to report a vulnerability |
| [`docs/security/key-ceremony.md`](docs/security/key-ceremony.md) | Offline registry & release public key ceremony runbook + Flip day |
| [`docs/security/repo-settings.md`](docs/security/repo-settings.md) | Import guide & verification command for `.github/rulesets/protect-main.json` |
| [`docs/publishers/README.md`](docs/publishers/README.md) | Maintainer onboarding, `rompilot.json` signing, & key revocation guide |
| [`docs/validation/interview-script.md`](docs/validation/interview-script.md) | Archived [`06_STARTUP_PLAN.md`](docs/archive/next/06_STARTUP_PLAN.md) validation sprint kit (15 interviews, 30-file tracker, outreach copy) |
| [`docs/security/threat-model.md`](docs/security/threat-model.md) | Trust boundaries (`T1`–`T10`) & STRIDE threat model (`v0.8 Armor`) |
| [`docs/security/signing-and-notarisation.md`](docs/security/signing-and-notarisation.md) | Installer signing, notarisation & build provenance guide |
| [`docs/guides/user-guide-en.md`](docs/guides/user-guide-en.md) / [`hi`](docs/guides/user-guide-hi.md) / [`es`](docs/guides/user-guide-es.md) | End-user setup, cables/drivers, erasure scope & backup guide (EN & हिन्दी & ES) |
| [`docs/guides/write-engine-coverage.md`](docs/guides/write-engine-coverage.md) | Typed write-engine action coverage, `interrupt_safe` matrix & isolation model |
| [`docs/guides/release-checklist-and-rollback.md`](docs/guides/release-checklist-and-rollback.md) | Release checklist, immutable-tag fix-forward rollback & packaging manifests guide |
| [`docs/guides/v0.9-public-beta.md`](docs/guides/v0.9-public-beta.md) | Public beta bilingual UI & opt-in success-rate guide (`v0.9`) |
| [`docs/guides/v0.9-incident-playbook.md`](docs/guides/v0.9-incident-playbook.md) | P0–P2 incident response & stock recovery playbook (`v0.9`) |
| [`docs/guides/v1.0-ga-readiness.md`](docs/guides/v1.0-ga-readiness.md) | Frozen `1.0.0` registry contract, signed auto-updater & GA readiness gate (`v1.0`) |

## FAQ

<details>
<summary><b>Why do I need a cable if the scan is wireless?</b></summary>

Wireless debugging runs inside Android. Unlocking and flashing happen after the phone leaves Android, where consumer phones offer no dependable Wi-Fi path.
</details>

<details>
<summary><b>Will installing a ROM erase my phone?</b></summary>

Yes. Unlocking the bootloader wipes user data. The planned backup covers media and files, <b>not</b> all app data.
</details>

<details>
<summary><b>Can it brick my phone?</b></summary>

Any flashing tool can. RomPilot aims to reduce that risk with strict matching, verification and a tested way back, and it will not claim a guarantee.
</details>

<details>
<summary><b>What stops working after unlocking?</b></summary>

Some banking, payment and streaming apps may refuse to run on an unlocked phone. Check the apps you depend on first.
</details>

<details>
<summary><b>Can it remove a Google account lock (FRP)?</b></summary>

No, and requests for it will be closed.
</details>

<details>
<summary><b>What platforms and languages are supported?</b></summary>

Desktop builds target <b>Windows, Linux, and macOS</b> (Tauri 2 + Rust), with the offline read-only <b>CanIFlash</b> companion APK on Android. The desktop UI, Android Scout summaries, and user guides are available in <b>English (EN)</b>, <b>Hindi (हिन्दी / HI)</b>, and <b>Spanish (Español / ES)</b>. No production release is signed or hardware-attested yet (Tier A in the support matrix remains empty until physical testing and owner key/signing gates complete).
</details>

<details>
<summary><b>Maintainer setup</b></summary>

1. Push `main` and `dev`, including the hidden `.github/` folder.
2. Optional secrets: `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID`, `TELEGRAM_TOPIC_ID`.
3. Optional macOS signing secrets (`APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`), Windows Authenticode secrets (`WINDOWS_CERTIFICATE_BASE64`, `WINDOWS_CERTIFICATE_PASSWORD`), release signing key (`ROMPILOT_RELEASE_SIGNING_KEY`), and variable `REQUIRE_SIGNED_RELEASE=true` (see [`docs/security/signing-and-notarisation.md`](docs/security/signing-and-notarisation.md)).
4. Protect `main`: import [`.github/rulesets/protect-main.json`](.github/rulesets/protect-main.json) and follow [`docs/security/repo-settings.md`](docs/security/repo-settings.md) to require `PR gate`, `CodeQL`, and `1` approving review.
5. Enable Discussions and private vulnerability reporting.
6. Review [`LICENSE`](LICENSE) (GNU GPL-3.0) before accepting outside code.

Workflows skip or fail with a clear message until the code they need exists.
</details>

## Community

<div align="center">

<a href="https://github.com/virtual-atharvv/RomPilot/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=virtual-atharvv/RomPilot" alt="Contributors">
</a>

<a href="https://star-history.com/#virtual-atharvv/RomPilot&Date">
  <img src="https://api.star-history.com/svg?repos=virtual-atharvv/RomPilot&type=Date" width="70%" alt="Star history">
</a>

</div>

## Acknowledgements

- [LineageOS](https://lineageos.org/) for open device documentation.
- [OpenAndroidInstaller](https://github.com/openandroidinstaller-dev/openandroidinstaller) for showing that guided installation is possible.
- [Gravitas](https://github.com/udaysharmadev/Gravitas), the engineering discipline used by the project's agent prompt.

## Licence and disclaimer

Licensed under **GNU GPL-3.0** (see [`LICENSE`](LICENSE)). RomPilot is not affiliated with Google or any phone maker. Android is a trademark of Google LLC. Modifying a phone's software may void its warranty and is done at your own risk.
