# RomPilot: Roadmap

> *RomPilot* is a working codename. Facts about vendors and projects were checked on **2026-12-18**; re-verify them before relying on them. Day-to-day execution lives in [`BUILD_README.md`](docs/BUILD_README.md); this file holds the vision, the rules and the release plan.

**Contents:** [Vision](#vision) | [0 Product truth](#0-product-truth-read-before-writing-any-code) | [1 Architecture](#1-architecture) | [2 Safety invariants](#2-safety-invariants-never-negotiable) | [3 Versions](#3-versions) | [4 Non-goals](#4-non-goals) | [5 Metrics](#5-success-metrics) | [6 Release plan](#6-release-plan) | [7 Support matrix](#7-support-matrix-policy) | [8 Risks](#8-risks-and-open-decisions) | [9 Changing this file](#9-changing-this-file)

## Vision

**Know before you flash.** RomPilot helps a person decide whether a custom ROM fits their exact phone, shows the evidence, and, where it is safe, installs it with a tested way back.

### Who it is for
| Person | Need |
|---|---|
| Hobbyist with a spare phone | A guided, reversible LineageOS-style install |
| Someone holding a ROM file from a community channel | "Is this file right for my phone, and is it what its publisher says?" |
| ROM maintainer | A way to publish signed, verifiable builds |
| Refurbisher or repair shop (hypothesis, unvalidated) | Reviving old phones repeatably |
| Contributor | Clear, safe tasks that need no phone |

### Three horizons
| Horizon | Versions | Promise | Writes to phones? |
|---|---|---|---|
| 1. Know | v0.1 to v0.4 | Scan, verdict, inspect your own files, find official ROMs, rehearse a plan | **No** |
| 2. Install safely | v0.5 to v0.9 | Restore to stock first, then guided installs on attested devices | Only in test builds, then attested devices |
| 3. Ecosystem | v1.0 and later | Signed recipes, publishers and community attestations | Attested devices only |

Horizon 1 is useful by itself and cannot brick anything. It is the first public product.

### Positioning
Prior art exists: **OpenAndroidInstaller** (guided desktop installer) and **LineageOS 24's** browser-based flash tools (October 2026). RomPilot does not compete on "one more flasher". Its wedge is (1) an honest, evidence-backed verdict for **any** phone, including "not possible" with the reason, (2) checking files the user already has, and (3) a journaled, resumable, safety-gated installer.

## 0. Product truth (read before writing any code)

| The wish | The reality | The design response |
|---|---|---|
| Flash over wireless debugging | Wireless ADB is served by Android itself. Flashing happens in bootloader, fastbootd or recovery, and consumer bootloaders give no dependable Wi-Fi path | **Scan over USB or Wi-Fi (ADR 0010); flash over USB only** |
| Wireless for every phone | Built-in wireless debugging needs Android 11 or later | A cable path is first-class, not a fallback |
| No user effort | OEM unlocking is toggled by hand, confirmed with physical keys, and erases the phone | No typing and no technical choices; only the taps the vendor forces, each guided on screen |
| Never fails | Cables, batteries, faults and vendor changes cannot be eliminated | **Fail closed**, verify every step, keep a tested way back, publish the real success rate |
| Every phone | Samsung removed unlocking from One UI 8 (widely reported, not officially announced); Huawei, vivo and ASUS offer no public path; Xiaomi needs approval; carrier variants are often locked | An honest **verdict** with the reason, including "not possible" |
| All custom ROMs | A ROM is safe only with a maintained build for the exact device | Official feeds first: LineageOS, crDroid, /e/OS, plus Pixel installer links |
| Drop in any ROM file | A file can show that it **says** it fits and matches a published hash. It cannot prove it is free of malware | **Trust levels L0 to L3** (section 2); unknown files only in a warned expert lane |
| Fetch from Telegram | A bot cannot read channels it does not administer, its file downloads stop at 20 MB, and scraping breaches Telegram's terms | User drops the file in, or a publisher opts in with a signed manifest. No scraping |

## 1. Architecture

```mermaid
flowchart LR
  A[Connect: USB or Wi-Fi] --> B[Read-only scan] --> C{Verdict}
  C -- blocked / unknown --> X[Explain and stop]
  C -- possible --> D[Choose a ROM]
  U[Drop your own files] --> I[Inspect: trust level]
  S[Official sources] --> V[Vault: stage and verify]
  D --> S
  I --> V
  V --> F[Back up user files] --> G[Preflight over USB]
  G --> H[Unlock: confirm on phone] --> J[Flash, journaled] --> K{Boots?}
  K -- yes --> L[Done]
  K -- no --> M[Recover to stock]
```

**Stack:** Tauri 2 shell, React/TypeScript UI (English, Hindi and Spanish), Rust core. Small installers, strong typing where mistakes brick phones.

```
apps/desktop/        Tauri shell (src-tauri/) + React UI
apps/android-scout/  on-device read-only scanner ("CanIFlash"), emits rompilot.scout.v1
crates/transport/    typed adb/fastboot specs; the ONLY place processes are spawned
crates/probe/        DeviceProfile, pairing, discovery, redacted reports
crates/registry/     signed bundles, pinned keys, trust tiers
crates/verdict/      pure function: (DeviceProfile, Registry) -> Verdict
crates/inspect/      Drop and Check: reads files, never executes them
crates/sources/      ROM source connectors, Telegram publisher manifests
crates/vault/        verified downloads, archive safety, backups, platform-tools
crates/planner/      Verdict + choice -> FlashPlan
crates/executor/     journaled state machine, restore, install
crates/sim/          fake phone with fault injection
crates/signer/       offline signing tool (never used in the app)
registry/            recipes + JSON Schema
docs/adr/            decisions (0009 stabilize, 0010 wired USB, 0011 Drop and Check, 0012–0015 brand/updater/licence/attestation)
```

- `Verdict`: `Supported | NeedsPrerequisite | UnlockBlocked | NoVerifiedRom | UnknownDevice | Unverified` (dev-key override only, never production), each carrying evidence.
- `PlanStep`: `id, action (typed enum), preconditions, postcondition, on_failure, needs_user, destructive, interrupt_safe`.
- **Write path:** compiled only with `--features test-flash`. Default and nightly builds cannot write.
- **platform-tools:** fetched from Google on first run after the user accepts the licence; the app runs only that absolute path, never one from the working directory.
- **Device data:** LineageOS `lineage_wiki/_data/devices/*.yml` is a strong seed. Licence checked (ADR 0014): wiki-derived Scout data stays separately attributed under CC BY-SA 3.0, app code remains GPL-3.0-only, and desktop recipes avoid bulk wiki extraction.

## 2. Safety invariants (never negotiable)

| ID | Rule |
|---|---|
| S1 | Unknown device, state or response means refuse |
| S2 | Codename and model/SKU must match the recipe in Android **and** fastboot |
| S3 | Guided installs need trust level L2 or L3; L1 only in the expert lane; L0 never (ADR 0011) |
| S4 | A verified stock restore image is on disk before the first destructive step |
| S5 | Battery at least 60 %, enough host disk, stable USB connection |
| S6 | Check anti-rollback data; never downgrade past it |
| S7 | Never relock the bootloader automatically |
| S8 | Never write bootloader, modem, EFS, persist or partition-table data unless a reviewed recipe requires it |
| S9 | Journal every destructive step before and after; resume or recover |
| S10 | No FRP, carrier-lock or screen-lock bypass; no unlock exploits |
| S11 | Registry data can select typed actions only, never supply shell commands; never run vendor scripts |
| S12 | Data erasure needs one explicit, plain-language consent |

### Trust levels for files (ADR 0011)
| Level | Meaning | May install? |
|---|---|---|
| L3 Verified | Matches the signed registry, or a project signature checked against a pinned key | Guided |
| L2 Source-matched | Matches the hash an official source publishes over HTTPS | Guided, source shown |
| L1 Fits, unknown origin | Device metadata matches; nothing vouches for the file | Expert lane only |
| L0 Refused | Wrong device, unreadable, ambiguous or dangerous | Never, no override |

**Expert lane:** bootloader already unlocked by the user, verified stock image on disk, a plain warning that the ROM can read everything on the phone, typed confirmation, no S8 writes, never automatic.

### Release and trust rules
| ID | Rule |
|---|---|
| R1 | Production builds verify only against compiled-in pinned keys; a supplied key can never produce `Supported` |
| R2 | Default and nightly builds cannot write to a phone |
| R3 | A signature means "from this publisher", never "safe" |
| R4 | Experimental recipes never enable a guided install |
| R5 | A published tag is never moved or deleted; fix forward |
| R6 | Simulator results are never hardware evidence |

## 3. Versions

Ship in order. A version is done only when its **exit gate** passes with recorded evidence. Gate IDs `V1` to `V18` are listed in `BUILD_README.md`. **Do not add new versions; add tracks inside existing ones.**

| Version | Name | Tracks | Release | Status (2026-12-20) |
|---|---|---|---|---|
| v0.0 | Bedrock | Workspace, CI, ADRs, simulator | none | **Passed** |
| v0.1 | Scout | USB and Wi-Fi connect, read-only scan, redacted reports, Android Scout | Preview | Built; gates parked (2 of 10 scans) |
| v0.2 | Oracle | Signed registry, verdict engine, brand policies, recipes, device pages | Preview | Built; 8 unsigned experimental drafts, 0 signed (keys not provisioned) |
| v0.3 | Vault | Verified downloads, backup, Drop and Check, ROM sources | Preview | Built; real-input gates parked |
| v0.4 | Rehearsal | Planner, executor, journal, dry run, fault injection | Preview (dry run only) | **Passed** (simulator gate) |
| v0.5 | Lifeline | USB transport, restore to stock | Test build | Built behind `test-flash`; parked |
| v0.6 | First Flight | Unlock guidance, ROM install, expert lane | Test build | Built behind `test-flash`; parked |
| v0.7 | Fleet | Second and third families | Beta (invite) | Simulator only |
| v0.8 | Armor | Threat model, fuzzing, signing, external review | Release candidates | Partly built; review pending |
| v0.9 | Public beta | English, Hindi and Spanish UI, guides, incident playbook, opt-in ledger | Public beta | Simulator ledger only |
| v1.0 | GA | Frozen registry format, signed updates, packaging, support matrix | Stable | Not releasable yet |
| v1.x | Expansion | More ROM projects, publishers, community attestations | Stable | Software tracks built (2026-12-20); first-maintainer enrolment, hosted bot, GSI flash path open |

### v0.1 Scout
- **Goal:** a person connects any Android phone by cable or Wi-Fi and gets a redacted, shareable report.
- **Scope:** pairing by QR or code; USB debugging with state guidance (`unauthorized`, `no permissions`, `offline`); USB and Wi-Fi deduplicated by serial, never displayed; read-only allow-list enforced by test; never `adb tcpip`; Android Scout app for phones without a computer at hand.
- **Exit gate:** 10 real devices across at least 4 brands, including one older than Android 11 (V2, V5); wireless pairing verified on a real phone (V18); one phone on both transports shows one entry (V3); Linux and Windows hosts (V4); clean Windows platform-tools run (V1); zero write commands.

### v0.2 Oracle
- **Goal:** a useful verdict for **every** phone, not just supported ones.
- **Scope:** signed registry with pinned keys; five verdicts with evidence; **brand and model unlock-policy records** so Samsung One UI 8 or Huawei gets a reasoned `UnlockBlocked`; experimental recipes; device pages generated from the signed bundle.
- **Exit gate:** golden tests for every verdict; wrong-codename and SKU fixtures refused; production keys provisioned (O1) and a stranger-signed bundle rejected in a production build; first signed bundle; ruleset blocks a failing pull request (V17).

### v0.3 Vault
Three tracks.
- **Vault:** resumable downloads, SHA-256 and signature checks, file backup (the UI states app data is **not** fully backed up), platform-tools manager.
- **Inspect (Drop and Check):** classify OTA, fastboot and legacy zips, bare images and add-ons; require a coherent set; no traversal, bombs or symlinks; never execute bundled scripts.
- **Sources:** LineageOS, crDroid, /e/OS and Pixel installer links; HTTPS, host allow-list, redirect checks, cache and rate-limit handling; Telegram paths A (drop a file) and B (publisher manifest).
- **Exit gate:** corrupted, truncated and tampered files rejected; real ROM zips including wrong-device and edited ones (V6); live source results match the official site (V7); live HTTPS download and backup restore (V8).

### v0.4 Rehearsal
Planner, executor, persistent journal, dry run, fault injection. **Gate (passed):** interrupting every step in the simulator resumes or lands in recovery. Dry-run output a non-expert can read is built (`Step5DryRunCommandPreview.reason`, Phase C).

### v0.5 Lifeline
Restore to stock on **one** reference device before any install. **Gate:** 5 consecutive restores (V9) and a second person completing recovery from the guide alone (V12). *Build the undo before the do.*

### v0.6 First Flight
Unlock guidance and ROM install on the reference device, then the expert lane. **Gate:** 20 consecutive clean installs, 0 unrecovered failures (V10), and cable-drop trials at interrupt-safe steps (V11).

### v0.7 Fleet
Second and third families (Motorola, global OnePlus) with vendor prerequisites as guided steps (Motorola unlock code, OnePlus unlock, Xiaomi approval wait). The app never bypasses a vendor's process. **Gate:** each recipe attested on physical hardware, with the same gates per family (V13).

### v0.8 Armor
Threat model refresh (Android Scout, signer, sources, Telegram, updater); fuzz targets for every parser; `cargo deny`, audit and SBOM; signed installers and notarisation; minimal Tauri capabilities. **Gate:** external review of executor and registry trust (V16); no open P0 or P1.

### v0.9 Public beta
First-run wizard, English/Hindi/Spanish parity (279 keys), user guides in all three languages, incident playbook, opt-in ledger, "report a problem" bundle, landing page claims matching the README. **Gate:** 100 opt-in installs and a published success rate (V15).

### v1.0 GA
Frozen `1.0.0` registry format; signed update flow with anti-rollback; package manifests; a **published support matrix** (section 7). **Gate:** zero unrecovered bricks in the final beta window.

### v1.x Expansion
More ROM projects; publisher programme with the first maintainers; a Telegram bot for opted-in channels (metadata only); community recipe attestation; experimental GSI behind a warning; more languages.

## 4. Non-goals
FRP, screen-lock or carrier-lock bypasses; unlock exploits; unlocking Samsung One UI 8 and later; iOS; rooting as a feature; flashing several phones at once; harvesting Telegram channels; any promise of zero failures.

## 5. Success metrics
| Metric | Target |
|---|---|
| Unrecovered bricks | 0 |
| False "Supported" or "fits" results | 0 |
| Scans ending in a reasoned verdict, not `UnknownDevice` | rising each release |
| Install success per recipe | published |
| Files checked per week by returning users | north star |
| Median time to install | falling |
| Publishers and outside contributors | growing |

## 6. Release plan

### Channels
| Channel | Source | Signed | Can write to a phone | Audience |
|---|---|---|---|---|
| `nightly` | every push to `main`, rolling pre-release | no | **No** (R2) | developers |
| Preview (`v0.1` to `v0.4`) | tagged pre-release, **read-only build** | when keys exist | No | early users |
| Test build | tagged, clearly labelled, separate artifact | yes | Reference devices only, opt-in | maintainers, testers |
| Beta (`v0.7` to `v0.9`) | tagged, release candidates | yes | Attested devices only | invited, then public |
| Stable (`v1.0` and later) | tagged, one human approval | yes | Attested devices only | everyone |

### Versioning
- `0.N.P`: `N` is the milestone above, `P` a patch. A milestone release uses the `Release-As: 0.N.0` commit footer. Release candidates use `-rc.1`.
- Tags are `vX.Y.Z`. Version numbers must match in `Cargo.toml`, `tauri.conf.json` and `package.json`.
- Each release carries installers for Windows, Linux and macOS, `SHA256SUMS`, build provenance, categorised notes, and (from v0.8) an SBOM. The Android Scout APK joins from v0.9 (already built in Nightly and Release CI per M2, debug-signed until O9).
- **Phase to version:** BUILD_README phases A to H map to close-out, v0.2, v0.5 and v0.6, v0.7, v0.8, v0.9, v1.0 and v1.x.

### Recipe and registry releases
The registry has its own signed, monotonic bundle version, separate from the app. A bad recipe is **recalled** by publishing a newer signed bundle that withdraws it; the pinned-key policy (minimum bundle version, revoked key IDs) stops rollback. This lets a bad recipe be disabled without shipping a new app. Implemented in the signed-bundle trust policy (monotonic `bundle_version`, compiled minimum floor, revoked key IDs); operating procedure: [`docs/guides/registry-recall-runbook.md`](docs/guides/registry-recall-runbook.md). Note a universal client-side recall still needs the raised floor or revocation shipped in an app update (see runbook).

### Flow
```mermaid
flowchart LR
  P[pvt] --> D[dev] -->|merge commit| M[main] --> N[nightly]
  M -->|release PR| T[tag vX.Y.Z] --> B[3-OS build] --> DR[draft release] -->|one approval| PUB[publish]
```
Promote with a merge commit, never squash or cherry-pick, so histories stay aligned.

### First public release
Cut `v0.1.0` as a **read-only Preview** as soon as its gate and the owner items (keys, ruleset) are done. It cannot write to a phone, so it is the safest way to start learning from real users.

## 7. Support matrix policy

| Tier | Meaning | Install |
|---|---|---|
| A Attested | Signed recipe, official ROM at L2 or L3, hardware attestation | Guided |
| B Experimental | Recipe exists, not attested | Verdict only; expert lane in a test build |
| C Known blocked | Maker or carrier blocks unlocking | None; reason and source shown |
| D Unknown | Cannot be identified with certainty | Refuse |

**Entry to Tier A (proposed):** a signed recipe; at least 3 consecutive clean installs and 1 restore on the exact model; verified by someone other than the recipe author where possible; stock image and anti-rollback data recorded.

**Device lab:** a reference Pixel (carrier-free, unlockable, official LineageOS); a phone older than Android 11; one phone per extra family; Windows, Linux and macOS hosts. Never a daily phone.

**GA rule:** `v1.0` claims only the rows that reach Tier A. Until then the supported list is empty and nothing may say otherwise.

## 8. Risks and open decisions

| Risk | Impact | Mitigation |
|---|---|---|
| Wrong recipe flashed | brick | S2, S3, R4, attestation, recall by bundle |
| Registry or update key compromised | mass harm | offline keys, revocation list, R1 |
| Agent-written code is wrong in ways tests miss | brick or leak | independent audit at each phase end, external review |
| Vendors tighten unlocking | smaller audience | verdict engine stays useful for blocked phones |
| Anti-rollback trap | hard brick | S6, per-recipe minimum firmware |
| Telegram or source terms change | feature loss | official feeds first; opt-in publishers |
| Windows SmartScreen and macOS Gatekeeper friction | few installs | signing, notarisation, honest install notes |
| Single maintainer | stall | contributor tasks, clear docs, small PRs |
| Name or trademark conflict | rename cost | check before 1.0 |

**Open decisions:** Windows signing route (owner `O6`); the GA support matrix (draft at `docs/guides/support-matrix.md`, Tier A empty until attested); name/trademark check (owner, before `v1.0.0`). **Decided:** updater mechanism — custom audited flow (ADR 0013); brand-policy schema separation (ADR 0012); wiki licence + Scout distribution via GitHub Releases with F-Droid metadata ready (ADR 0014; F-Droid submission itself remains owner/external); community attestations as unsigned records (ADR 0015).

## 9. Changing this file
- Changing S1 to S12 or R1 to R6 needs an ADR and an explicit maintainer decision.
- New capabilities become **tracks inside an existing version**, not new versions.
- When status changes, update `mind.md` and `BUILD_README.md`; update this file only when scope, gates or rules change.
