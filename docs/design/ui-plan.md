# RomPilot Desktop UI Plan — Phase U0 (`docs/design/ui-plan.md`)

**Status:** Drafted for Owner Review (Phase U0 gate of [`PROMPT_3_UI_IMPROVEMENT.md`](../archive/next/PROMPT_3_UI_IMPROVEMENT.md)). No UI or Rust application code was modified in U0.
**Baseline inspected:** `pvt` / `main` @ `f42e1b2` (2026-12-23), reconciled against [`roadmap.md`](../../roadmap.md), [`docs/BUILD_README.md`](../BUILD_README.md), [`mind.md`](../../mind.md), [`assets/logo.svg`](../../assets/logo.svg), and `apps/desktop/src/`.

**Contents:** [1. Goals & Invariants](#1-goals--non-negotiable-limits) | [2. Measured Current Baseline](#2-measured-current-baseline) | [3. Tokens, Contrast & Typography](#3-tokens-contrast-audit--typography) | [4. Information Architecture & Zero-Deletion Map](#4-information-architecture--zero-deletion-reachability-map) | [5. Screen Wireframes & States](#5-screen-wireframes--four-state-requirements) | [6. Copy & Localization Rules](#6-copy-vocabulary--localization-rules) | [7. Critique Against Generic Dashboard Defaults](#7-critique-against-generic-dashboard-defaults-what-changed) | [8. Verification Plan (U1–U5)](#8-verification--tooling-plan-u1u5) | [9. Owner Decisions Required Before U1](#9-owner-decisions-required-before-u1)

---

## 1. Goals & Non-Negotiable Limits

**User goal:** A person who has never heard of `adb` can install the required Android tools after reading the licence, connect a phone (USB cable default, Wi-Fi, or on-device Scout import), run a read-only scan, read a plain verdict with its evidence, inspect any ROM or recovery zip they already downloaded, and understand what RomPilot will and will not do.

**Hard guardrails (from [`roadmap.md`](../../roadmap.md) & [`docs/BUILD_README.md`](../BUILD_README.md)):**
1. Zero changes to `crates/**`, key verification, verdict logic, transport allowlists, or executor/planner state machines.
2. `real_flash_enabled` stays `false` in default and `nightly` builds (`default = []`). Zero write commands become reachable outside `--features test-flash`.
3. **Move, never delete:** Every existing feature, Tauri `invoke` command, recovery guide, `v0.4` dry-run rehearsal, `v0.3` Vault backup/verify/`test-flash` restore, updater, and developer simulator harness remains reachable.
4. Keep the `"Preview, read-only"` honesty badge permanently visible in default builds.
5. Keep CSP (`default-src 'self'; img-src 'self' data:; ...`) unchanged — zero external network font requests.

---

## 2. Measured Current Baseline

Measured directly on `apps/desktop/src/` (`2026-12-23`):

| Metric | Current Codebase Measurement | Target After U1–U5 |
|---|---|---|
| Bundled fonts (`@font-face` in `index.css`) | `0` (depends on host `Inter` / system fonts) | Local OFL WOFF2 `@fontsource` bundles (`Fraunces`, `Inter`, `IBM Plex Mono`) |
| Color identity | Slate/navy `#060a12` + sky-blue `#38bdf8` radial wash | Ink `#100E14`, Panel `#19151D`, Parchment `#EDE3CC`, Brass `#C49B52`, Verdigris `#5FA790`, Oxblood `#B0414F` |
| Distinct `border-radius` values (`index.css`) | `10` (`4px`, `5px`, `8px`, `9px`, `10px`, `11px`, `12px`, `14px`, `50%`, `999px`) | `<= 3` (`4px`, `8px`, `999px`) |
| Distinct `font-size` values (`index.css`) | `19` (`0.73rem`..`1.45rem`; 13 values below `0.88rem`) | `<= 6` (`13px`, `14px`, `15px`, `17px`, `22px`, `28px`) |
| `@media (prefers-reduced-motion)` rules | `1` | Explicit rule disabling verdict needle transition & scroll motion |
| Persistent top chrome repetition | `.app-topbar` (5 status badges/pills + tabs) + `FirstRunWizard` + `PlatformToolsBanner` (5 more pills) repeated above all 7 tabs | 1 lean TopBar (logo, phone chip, tools chip, locale, Settings popover, 6 outcome tabs) |
| Wizard contradiction (`FirstRunWizard.tsx:36-41`) | `step2Done = phoneConnected \|\| scanCompleted` independent of `step1Done` -> `"1 of 4 completed"` while Step 1 says Pending & Step 2 says Done | Strictly sequential single-step guide inside `Phone` |
| Screen bloat / stacked workflows | `VerdictScreen.tsx` (`1,653L`, `20` buttons, `17` inputs, 6 stacked workflows); `ConnectScanScreen.tsx` (`1,445L`, `21` buttons); `Step5FlashScreen.tsx` (`858L`) sits in main nav while disabled | Focused single-purpose default screens (`~150` words `Phone`, `~120` words others); primary CTA above `1040x760` fold |
| Default-view jargon (`i18n.ts` English audit) | `38+` internal terms in UI copy (`ADR`, `D-010`, `D-013`, `S2`–`S12`, `R2`, `R4`, `mDNS`, `Ed25519`, `fail-closed`, `dev-sim`, `-s`) | `0` forbidden jargon tokens in default views (`Phone`, `Verdict`, `Files`, `ROMs`, `Help`, TopBar) |

---

## 3. Tokens, Contrast Audit & Typography

All tokens derive from [`assets/logo.svg`](../../assets/logo.svg) and [`assets/banner-dark.svg`](../../assets/banner-dark.svg). Middle dots (`·`) are **not** used to join labels; spacing and `1px` rules separate metadata cleanly.

### 3.1 Dark Workbench Tokens (Default)

| Token | Hex / Value | Role |
|---|---|---|
| `--bg-canvas` | `#100E14` | Primary window ink background (solid; no sky-blue radial washes) |
| `--bg-panel` | `#19151D` | Section panels and cards (`1px solid var(--border-subtle)`) |
| `--bg-raised` | `#231E29` | Inputs, code blocks, active table rows, popovers |
| `--border-subtle` | `#2D2735` | Standard hairline separator and card outline |
| `--border-strong` | `#473E52` | Input borders, hovered controls, structural dividers |
| `--text-primary` | `#EDE3CC` | Warm parchment body & heading text |
| `--text-muted` | `#B5AC99` | Secondary descriptions, timestamps, table metadata |
| `--accent-brass` | `#C49B52` | Compass bezel, active tab indicator, primary CTA fill (`#100E14` text) |
| `--semantic-verdigris` | `#5FA790` | Supported / verified / ready status icon & text |
| `--semantic-oxblood` | `#B0414F` | Structural borders & compass blocked needle (**never normal text**) |
| `--semantic-oxblood-fill` | `#8A2E3A` | Rare destructive action button fill under `#EDE3CC` text |
| `--semantic-warning` | `#D4707C` | Prerequisite / blocked / warning text on `#100E14` and `#19151D` |
| `--semantic-oxblood-text` | `#E48D96` | Accessible blocked / refused text & small captions |
| `--surface-verdigris-tint` | `rgba(95, 167, 144, 0.12)` | Quiet supported verdict / verified banner tint |
| `--surface-brass-tint` | `rgba(196, 155, 82, 0.12)` | Quiet warning / prerequisite / fit-unknown banner tint |
| `--surface-oxblood-tint` | `rgba(176, 65, 79, 0.14)` | Quiet blocked / refused banner tint |

### 3.2 Measured WCAG 2.1 Contrast Ratios (Verified Exact)

Checking contrast per [`PROMPT_3_UI_IMPROVEMENT.md`](../archive/next/PROMPT_3_UI_IMPROVEMENT.md) §3 caught a genuine accessibility hazard on `#B0414F` (Oxblood):

| Foreground | Background | Ratio | WCAG AA (`4.5:1` text / `3:1` UI) | Permitted Usage |
|---|---|---|---|---|
| `#EDE3CC` (Parchment) | `#100E14` (Ink) / `#19151D` (Panel) / `#231E29` (Raised) | `15.03:1` / `14.11:1` / `12.77:1` | AAA | All body text & headings |
| `#B5AC99` (Muted) | `#100E14` / `#19151D` / `#231E29` | `8.52:1` / `8.00:1` / `7.23:1` | AAA | Helper text, subtitles, labels |
| `#C49B52` (Brass) | `#100E14` / `#19151D` | `7.45:1` / `6.99:1` | AAA | Accent text, icon fills, active borders |
| `#100E14` (Ink) | `#C49B52` (Brass fill) | `7.45:1` | AAA | Primary action buttons |
| `#5FA790` (Verdigris) | `#100E14` / `#19151D` | `6.77:1` / `6.36:1` | AA+ | Safe status text & icons (`6.77:1` Ink on Verdigris fill) |
| `#D4707C` (Warning) | `#100E14` / `#19151D` / `#231E29` | `5.85:1` / `5.49:1` / `4.97:1` | AA | Warning & blocked message text |
| `#E48D96` (Oxblood text) | `#100E14` / `#19151D` / `#231E29` | `7.81:1` / `7.33:1` / `6.63:1` | AAA / AA+ | Refused / blocked body text & error messages |
| `#B0414F` (Oxblood) | `#100E14` / `#19151D` / `#231E29` | `3.39:1` / `3.19:1` / `2.88:1` | **FAILS `4.5:1` text** (`#EDE3CC` on `#B0414F` = `4.43:1`) | **Non-text `>=3:1` borders, dividers, needle geometry only** |

### 3.3 Optional Light Parchment Theme (Owner Decision #2)

If approved for U1, follow `@media (prefers-color-scheme: light)` with an override in TopBar Settings:
- Canvas `#F5EFE0`, Panel `#EDE3CC`, Raised `#E2D6BC`
- Ink text `#100E14` (`16.72:1` / `15.03:1`), Muted text `#4A4338` (`8.51:1` / `7.65:1`)
- Accessible accent text tokens: Brass text `#6B4E1B` (`6.70:1` on canvas), Verdigris text `#1D614D` (`6.38:1` on canvas), Oxblood text `#8B2635` (`7.54:1` on canvas).

### 3.4 Scale System (Typography, Spacing, Radii & Targets)

- **Fonts (OFL local WOFF2 via `@fontsource`, zero external requests):**
  - **Display (2 uses only):** `Fraunces` (`600` semi-bold) strictly on the `"RomPilot"` app title (`22px`) and the **Verdict Hero headline** (`28px`).
  - **Interface (all screens, buttons, inputs, guides):** `Inter` (`400`, `500`, `600`).
  - **Monospace (hashes, codenames, model strings, shell commands):** `IBM Plex Mono` (`400`, `500`).
  - **Script coverage note:** Hindi Devanagari (`Noto Sans Devanagari` / host fallback) renders cleanly via fallback stack `'Inter', 'Noto Sans Devanagari', sans-serif` (we can bundle Devanagari fontsubset only if needed without inflating installer size).
- **Fixed 6-step Type Scale:** `28px` (`1.75rem`, Verdict Hero), `22px` (`1.375rem`, Brand/Page Title), `17px` (`1.0625rem`, Section Heading), `15px` (`0.9375rem`, Subheading/Card Title), `14px` (`0.875rem`, Body/Control), `13px` (`0.8125rem`, Mono hash/Caption — nothing smaller than `13px`).
- **Fixed Spacing Scale:** `4px`, `8px`, `12px`, `16px`, `24px`, `32px`, `48px`.
- **Fixed 3 Radii:** `4px` (inputs, inline `<code>`), `8px` (cards, primary/secondary buttons, segmented tabs, notices), `999px` (pills, status indicators).
- **Hit Targets & Focus:** Minimum `36px` height on all interactive targets (`40px` primary/tabs, `44px` hero actions); crisp `2px solid #C49B52` with `2px` offset on `:focus-visible`.

### 3.5 Signature Animation (Compass Needle Verdict Settling)

- Embedded inline compass logo SVG (`viewBox="0 0 256 256"` matching [`assets/logo.svg`](../../assets/logo.svg)) sits cleanly in the TopBar (static) and inside the **Verdict Hero**.
- When a verdict arrives or updates (`Supported` -> Verdigris end up `0deg`; `NeedsPrerequisite` / `NoVerifiedRom` -> Brass settle `45deg`; `UnlockBlocked` / `UnknownDevice` / `Unverified` -> Oxblood end up `180deg`), the needle sweeps once over `750ms` (`cubic-bezier(0.22, 1.24, 0.36, 1)`) and comes to rest completely still.
- Under `@media (prefers-reduced-motion: reduce)`, rotation snaps immediately (`transition: none`) with zero sweep.

---

## 4. Information Architecture & Zero-Deletion Reachability Map

### 4.1 Top-Level Chrome & 6 Outcome-Named Tabs

```text
+------------------------------------------------------------------------------+
| [Compass] RomPilot   [Preview, read-only]     [Pixel 6a, ready] [Tools ready] |
|                                               [EN | HI | ES]   [Settings v]   |
+------------------------------------------------------------------------------+
|  Phone  |  Verdict  |  Files  |  ROMs  |  Help  |  Advanced                  |
+------------------------------------------------------------------------------+
```

- **TopBar items:** Logo + `"RomPilot"` (Fraunces) + `"Preview, read-only"` honesty chip (`Test build active` in `--features test-flash`), Phone status pill (`No phone` / `<Model>, ready`), Tools status chip (clicking opens the Android SDK Platform-Tools status & Google licence modal/dialog), Language switcher (`EN` / `हिन्दी` / `Español` — or EN/HI pending Decision #3), and **Settings popover button** (`Developer mode` checkbox, Theme choice if enabled, `About & technical status` dialog showing key state & read-only guarantee).
- **Keyboard navigation:** Preserves WAI-ARIA `tablist` + `ArrowLeft`/`ArrowRight`/`Home`/`End` across all 6 tabs. No numbers on tabs; subtle non-pulsing `6px` completion dot when a phone is scanned or a file checked.

### 4.2 Complete Zero-Deletion Reachability Matrix (`41` Existing Tauri `invoke` Commands)

Every existing capability stays 100% reachable:

| Legacy Location | Control / Tauri `invoke` Commands Preserved | New Home in U1–U5 IA |
|---|---|---|
| `PlatformToolsBanner.tsx` | `get_platform_tools_status`, `install_platform_tools`, SHA-256 copy, licence checkbox | First-Run Step 1 inside `Phone` when unready; afterwards TopBar `"Tools"` dialog chip |
| `FirstRunWizard.tsx` | Sequential 4-step first-run progression | Single compact step banner inside `Phone` (dismissible; sequential lock) |
| `ConnectScanScreen.tsx` (USB / Fastboot / Scan) | `discover_scout_devices`, `run_scout_scan`, `inspect_usb_fastboot_devices`, `udev` copy, JSON/MD exports & `"Share redacted report"` | `Phone` tab -> `USB cable` mode (default) & scan summary card |
| `ConnectScanScreen.tsx` (Wi-Fi Pairing) | `generate_pairing_qr`, `pair_wireless_from_qr`, `pair_wireless_with_code` | `Phone` tab -> `Wi-Fi` mode |
| `ConnectScanScreen.tsx` (Import / `getprop`) | `import_scout_report`, `import_raw_getprop_dump` | `Phone` tab -> `Import` mode (JSON/CanIFlash drop + collapsed `getprop` textarea) |
| `VerdictScreen.tsx` (Oracle Result) | `evaluate_oracle_verdict` (auto-run on scan / button), `export_public_device_page` | `Verdict` tab Hero + `"Share redacted report"` + collapsed `"Export device readiness summary"` |
| `DropCheckScreen.tsx` | `inspect_local_artifact` (primary + companion + whole-set coherency), drag-drop, target mode switcher | `Files` tab (whole-window drop target; URL/SHA collapsed under `"Expected hash (optional)"`) |
| `SourcesScreen.tsx` | `search_official_rom_sources`, `download_verified_rom_artifact`, `verify_telegram_publisher_manifest`, Path A CTA, aux handoffs | `ROMs` tab (official feeds grouped by project; Telegram manifest card collapsed at bottom) |
| `DiagnosticsIncidentScreen.tsx` | `export_opt_in_diagnostics`, `get_latest_step5_incident_context`, `generate_incident_triage_report`, `get_local_check_metrics`, `reset_local_check_metrics` | `Help` tab (`Report a problem`, `Local check history`, links to EN/HI/ES guides) |
| `VerdictScreen.tsx` (Registry JSON / Compat) | Custom `bundleJsonInput` / `verifyingKeyInput` `evaluate_oracle_verdict`, `check_registry_format_compatibility` | `Advanced` tab -> **Registry Bundle Check** section |
| `VerdictScreen.tsx` (Plan Rehearsal) | `preview_read_only_flash_plan` | `Advanced` tab -> **Flash-Plan Rehearsal (Dry Run)** section |
| `VerdictScreen.tsx` (Hash & Vault Media) | `verify_local_artifact_sha256`, `backup_device_media_to_vault`, `verify_local_backup_manifest`, `restore_device_media_from_vault` | `Advanced` tab -> **File Hash & Media Backup** section |
| `VerdictScreen.tsx` (Updater) | `fetch_signed_update_manifest`, `verify_signed_update_manifest`, `stage_verified_app_update`, `launch_staged_app_update` | `Advanced` tab -> **App Updates** section |
| `Step5FlashScreen.tsx` | `get_runtime_mode`, `get_step5_progress`, `inspect_usb_fastboot_devices`, `run_step5_dry_run_preflight`, `run_step5_stock_recovery`, `run_step5_guided_execution`, `run_step5_expert_execution`, recovery guide export | `Advanced` tab -> **Device Flash** section (`"Installing is not available in this preview."` notice in default builds) |
| `DeveloperSimScreen.tsx` | All `14` `run_sim_*` & `build_sim_rehearsal_plan` commands + Live/Sim mode toggle | `Advanced` tab -> **Developer Simulator** panel (rendered **only** when Developer Mode is enabled in Settings) |

---

## 5. Screen Wireframes & Four-State Requirements

Every screen keeps its default viewport concise so primary actions appear cleanly at `1040x760` with zero horizontal scroll (`800x600` to `1920x1080`). Each screen explicitly defines **Empty**, **Loading**, **Success**, and **Error** states.

### 5.1 Screen 1 — `Phone` (Default Landing View, Target ~150 Words)

```text
+------------------------------------------------------------------------------+
| STEP 1 OF 4: Set up Android tools (first-run banner only when not installed) |
| Google Android platform-tools are required to talk to your phone cleanly.    |
| [x] Accept Google Android SDK licence        [ Install Android tools ]       |
+------------------------------------------------------------------------------+

Connect your phone
Choose how to inspect your phone. Nothing will be written to it.

  ( * ) USB cable     ( ) Wi-Fi     ( ) Import report

  [ USB cable selected — Empty / Waiting state ]
  +--------------------------------------------------------------------------+
  | Plug in your phone with USB debugging enabled.                           |
  | Checking automatically every 2 seconds.          [ Check bootloader mode ]|
  +--------------------------------------------------------------------------+

  [ Detected Device Card — Ready state ]
  +--------------------------------------------------------------------------+
  | Pixel 6a (bluejay)   [Connected over USB]                                |
  | Ready to inspect cleanly.                                                |
  |                                                                          |
  | [  Scan this phone  ]                                                    |
  +--------------------------------------------------------------------------+

  > Troubleshooting & cable help (collapsed)  [Copy Linux permission rule]
```

- **Four states:**
  - *Empty / Waiting:* Clear calm instruction for chosen mode (`USB cable`: enable USB debugging; `Wi-Fi`: show QR & 6-digit pairing fields; `Import`: paste/load report or collapsed raw properties box).
  - *Loading:* Quiet inline status (`"Scanning read-only phone properties..."` with disabled button preventing double invoke).
  - *Success:* Compact scanned summary card (`Pixel 6a`, Android version, bootloader state, battery, storage slots) + 1 primary CTA **`[ View verdict ]`** + secondary **`[ Share redacted report ]`** + collapsed technical evidence rows.
  - *Error / Action Needed:* Contextual troubleshooting card for `unauthorized` (tap Allow on phone screen), `no permissions` (with 1-click copy Linux udev command), `offline` (unplug/replug cable), `recovery`/`bootloader` (switch to `"Check bootloader mode"` read-only button).

### 5.2 Screen 2 — `Verdict` (Result Hero, Target ~120 Words)

```text
+------------------------------------------------------------------------------+
|     [Compass]   You cannot unlock this bootloader                            |
|      (needle    Manufacturer software on Samsung One UI 8 blocks unlocking.  |
|       settled)                                                               |
|                                                                              |
|  Nothing will be written to your phone.                                      |
|                                                                              |
|  [ Check a file you have ]    [ Share redacted report ]                      |
+------------------------------------------------------------------------------+

Evidence checked
+------------------------------------------------------------------------------+
| Phone        Galaxy S25 (example)        Android    16 (2026-11-01)          |
| Bootloader   Locked                      Policy     Samsung global policy    |
| Source       vendor documentation (checked 2026-12-20)                       |
+------------------------------------------------------------------------------+

> Export device readiness summary (collapsed)
```

- **Five Verdict Icon + Word + Accessible Colour Mappings (Never colour alone):**
  1. `Supported`: Check-circle icon + Verdigris accent + `"Ready for verified ROM"` (plus `"Official check passed — preview build stays read-only"` note until `O1` keys & `V` gates close).
  2. `NeedsPrerequisite`: Wrench/checklist icon + Brass accent + `"Complete steps on your phone first"` (plain prerequisite checklist below).
  3. `UnlockBlocked`: Stop/shield-x icon + Oxblood structural border + `#E48D96` heading/reason text + `"Bootloader unlocking is blocked"`.
  4. `NoVerifiedRom`: Search/info icon + Brass accent + `"Device recognized, no verified builds yet"`.
  5. `UnknownDevice` / `Unverified`: Question/alert icon + Brass/Warning accent + `"Device not yet in verified list"` (distinct unverified-override warning text if non-production key used).
- **Four states:**
  - *Empty (no phone scanned yet):* Quiet invitation card with compass emblem at rest + **`[ Scan a phone ]`** CTA + secondary link **`[ Open Advanced registry check ]`**.
  - *Loading:* Inline `"Checking phone against verified policies..."` state.
  - *Success:* Result Hero (animated needle settles once) + 5-item Evidence grid + 1 clear next-step CTA (`Browse official ROMs` when eligible, `Check a file you have` when Unknown, `Read why & stop` when UnlockBlocked) + `Share redacted report`.
  - *Error:* Plain actionable card if verification fails (`"Could not verify registry data. Re-check bundle file or run Advanced registry check."`).

### 5.3 Screen 3 — `Files` (`Drop and Check`, Target ~120 Words)

```text
Check a ROM or recovery file
Drop a file anywhere on this window to verify device fit and origin.

Target: Pixel 6a (bluejay)   [ Switch target device ]

+------------------------------------------------------------------------------+
|                         [ Drop Arrow Icon ]                                  |
|                 Drop a ROM .zip or .img file here                            |
|                  Checks device match, security patch & hash                  |
|                                                                              |
|  [ Select file path... ]                        [ Check this file ]          |
+------------------------------------------------------------------------------+

> Expected hash & official source URL (optional)
> Companion add-on or recovery file (optional)
```

- **Four states:**
  - *Empty:* Prominent drop target immediately visible above the fold at `1040x760`; optional source/SHA and companion panels collapsed unless pre-filled from `ROMs`.
  - *Loading:* `"Inspecting archive safely (nothing executed)..."`.
  - *Success (immediately above dropzone or replacing fold cleanly with `"Check another file"` reset):* Plain trust banner with icon + plain label + color (`L3 Verified` = Verdigris, `L2 Matches official source` = Verdigris, `L1 Fits your phone, origin unknown` = Brass, `L0 Refused — do not use` = Oxblood border + `#E48D96` text), paired set coherency badge when companion provided, plain 4-item breakdown (`Fits device`, `Security patch`, `Not checked for malware`, `File SHA-256` monospace + copy), and **`[ Copy shareable result ]`**.
  - *Error:* Explicit refusal reason (corrupted zip, wrong device codename, ambiguous archive, symlink/traversal block) with `"Choose another file"` action.

### 5.4 Screen 4 — `ROMs` (`Official sources`, Target ~120 Words)

```text
Find official ROM builds
Searches official feeds first. Unofficial builds are never automatic.

Codename: [ bluejay ]   ( Use scanned: Pixel 6a )     [ Search official ROMs ]

+------------------------------------------------------------------------------+
| LineageOS                           [ Official feed ]   [ Builds available ] |
|   LineageOS 24.0, released 2026-12-18 (1.24 GB)                              |
|   SHA-256: 8f3a1c...902b  [Copy]     [ Download & check ]  [ Verify hash ]  |
|   Companion image: recovery.img      [ Download & check companion ]         |
+------------------------------------------------------------------------------+
| crDroid                             [ Official feed ]   [ Feed unavailable ] |
|   Could not reach crDroid feed right now. No builds were claimed missing.    |
+------------------------------------------------------------------------------+

> Check a community publisher manifest link (collapsed)
```

- **Four states:**
  - *Empty:* Codename box + auto-fill button for scanned phone + single `[ Search official ROMs ]` button.
  - *Loading:* Per-project skeleton / status rows (`"Checking LineageOS, crDroid, /e/OS..."`).
  - *Success:* Grouped project cards with `"Official feed"` mark; explicitly distinguishes `"Feed temporarily unavailable — retry"` from `"0 builds published for this model"`; download progress indicator + 1-click `[ Check in Files ]` handoff.
  - *Error:* Network / verification failure states what happened cleanly (invalid host, hash mismatch, rate limit retry notice) without apologies.

### 5.5 Screen 5 — `Help` (`Diagnostics, Guides & Counters`, Target ~120 Words)

```text
Help and problem reports
Everything stays on this computer unless you copy and share it yourself.

[ Report a problem ]
  Summary of issue: [                                                      ]
  [x] Attach redacted device & last step context (personal data scrubbed)
  [ Build redacted report ]          [ Prefill from latest flash log ]

+------------------------------------------------------------------------------+
| Troubleshooting guides                                                       |
|   [ User guide (English) ]  [ User guide (Hindi) ]  [ User guide (Spanish) ]  |
+------------------------------------------------------------------------------+

> Local checks summary on this PC (collapsed, resettable)
```

- **Four states:** Empty (clean form + guides), Loading (`"Scrubbing sensitive identifiers..."`), Success (`JSON` / `Markdown` preview tabs + `[ Copy ]` + `[ Save report ]`), Error (missing consent checkbox or missing input notice).

### 5.6 Screen 6 — `Advanced` (Expert Toolbox + Preview Flash Gate)

Vertical section list or compact sub-navigation keeping all expert tools organized without cluttering the 5 primary screens:
1. **Device Flash (Unavailable in Preview):** Shows `"Installing is not available in this preview."` (or `Test Build Active` when `real_flash_enabled` is `true`) + Step 5 identity/stock directory preflight, dry-run preview, stock recovery / guided / expert actions, redacted journal export, and the Second-Person Emergency Stock Recovery Guide.
2. **Flash-Plan Rehearsal (Dry Run):** `preview_read_only_flash_plan` (`stock_sha256`, `rom_sha256`, data-erasure consent, step timeline, hardware attestation note, zero writes).
3. **Signed Registry & Compatibility Check:** Paste signed registry JSON, inspect `1.0.0` schema compatibility, inspect `BrandUnlockPolicy` / `matched_recipe.roms`.
4. **File Hash & Media Backup:** Verify local file SHA-256 (`verify_local_artifact_sha256`), read-only `/sdcard/` media backup + SHA-256 manifest verify (`backup_device_media_to_vault`, `verify_local_backup_manifest`), and `test-flash`-gated media restore with media-only limitation notice.
5. **App Updates:** Fetch/verify signed update manifest URL, stage update, launch with consent (blocked during active flash).
6. **Developer Simulator** *(visible **only** when Developer Mode is enabled inside TopBar Settings)*: All 14 `crates/sim` scenarios + Live/Simulator toggle.

---

## 6. Copy, Vocabulary & Localization Rules

1. **Sentence case, consistent verbs:** Always `"Scan this phone"`, `"Check this file"`, `"Share redacted report"`, `"Verify hash"`.
2. **Forbidden jargon outside `Advanced` & Docs:** Automated test asserts rendered DOM in `Phone`, `Verdict`, `Files`, `ROMs`, `Help`, and TopBar contains **none** of: `ADR`, `S12`, `R2`, `mDNS`, `TlsPairing`, `Ed25519`, `fail-closed` (and remove `-s targeted probes`, `dev-sim`, `S1`–`S11`, `R1`–`R6` from default screens).
3. **Plain-English replacements (all EN / HI / ES keys kept in sync via `scripts/check_i18n_parity.py`):**
   - `Ed25519 signed registry` -> `"Signed compatibility list"` (in Verdict/Phone; exact algorithm kept in Advanced)
   - `mDNS services` -> `"Wireless phones on this network"`
   - `Fail-Closed` -> `"Refused safely"` / `"Requires verified match"`
   - `S12 consent` -> `"Confirm phone erasure"`
   - `S4 stock restore` -> `"Verified factory software on disk"`
   - `L1FitsUnknownOrigin` -> `"Fits your phone, origin unknown"`
   - `dev-sim` -> `"Simulator"`
4. **Errors:** State what happened and what to do next (`"Phone did not grant debugging access. Unlock your phone screen and tap Allow USB debugging."`). Zero filler apologies (`"Sorry..."`).
5. **No middle-dot (`·`) concatenation** in UI labels (`Preview, read-only` instead of `Preview · Read-only`).

---

## 7. Critique Against Generic Dashboard Defaults (What Changed)

| If Written as a Generic Dashboard Default | Why It Fails RomPilot | Concrete U0 Revision |
|---|---|---|
| Dark slate `#0f172a` with sky-blue `#38bdf8` gradients and glowing buttons | Looks like an anonymous template; clashes with `assets/` ink/parchment/brass identity | Flat warm ink `#100E14` / `#19151D` canvas with crisp `1px` borders, solid brass `#C49B52` primary actions, and zero radial blur gradients |
| All status telemetry in a multi-row pill bar + repeated banner above every screen | Wastes ~250 px vertical space, creates visual panic, hides primary action below fold | 1-line lean TopBar with Phone + Tools + Settings popover; `FirstRunWizard` lives strictly inside `Phone` |
| Sticky SaaS stepper cards showing all 4 steps independently even when contradictory | Led directly to `"Step 1 Next, Step 2 Done"` contradictions | Strict sequential 1-step-at-a-time inline flow inside `Phone` |
| Solid `#B0414F` Oxblood pills/text directly on dark cards | `3.19:1` contrast ratio fails WCAG AA | Structural `#B0414F` borders & needle only; `#E48D96` / `#D4707C` accessible danger text |
| Using `" · "` middle dots & ALL-CAPS eyebrows everywhere | Visually noisy across Latin, Devanagari Hindi, and Spanish | Sentence case headings, natural commas/spacing, clean typography hierarchy (`Fraunces` wordmark + verdict only) |
| Exposing a disabled `"Device Flash"` main navigation tab and cramming 6 tools onto `"Verdict"` | Trains users on dead navigation and hides the product's core Verdict promise | `"Verdict"` is purely the result hero; `"Device Flash"` and expert tools move intact into `"Advanced"` |

---

## 8. Verification & Tooling Plan (U1–U5)

1. **Dependencies (`apps/desktop/package.json`, justified per §2 & §9):**
   - Runtime font assets (OFL local WOFF2, zero network): `@fontsource/fraunces`, `@fontsource/inter`, `@fontsource/ibm-plex-mono` (record exact Vite bundle size change in U1 PR).
   - Dev-only test/screenshot tooling (using pre-installed local Chromium binary under `~/.cache/ms-playwright/`): `@axe-core/playwright` and `playwright` (`devDependencies` only — zero runtime bytes shipped in desktop bundle).
2. **Automated checks gated every phase U1–U5:**
   - `npm --prefix apps/desktop run lint && typecheck && test && build`
   - `python3 -B scripts/check_i18n_parity.py --self-test && python3 -B scripts/check_i18n_parity.py`
   - Default-view DOM forbidden-jargon test (`ADR`, `S12`, `R2`, `mDNS`, `TlsPairing`, `Ed25519`, `fail-closed`) + sequential wizard non-contradiction test in `App.test.tsx`.
   - Dev-only Playwright script capturing `1040x760` and `1440x900` screenshots + `axe-core` `0 violations` assertions across empty/loading/success/error states in configured locales, verifying `0` horizontal scroll from `800x600` to `1920x1080`, `>= 36px` hit targets, `125%` text zoom non-clipping, zero external font requests, and inspecting CSS tokens (`<= 3` radii, `<= 6` font sizes).
   - `git diff --stat` confirming zero edits under `crates/**`.

---

## 9. Owner Decisions Required Before U1

1. **Approve this U0 plan (`docs/design/ui-plan.md`)?** Confirm IA, Contrast/Token rules, Zero-Deletion matrix, and ASCII layouts before U1 code begins.
2. **Light parchment theme (`yes` or `no`)?** Follow system `@media (prefers-color-scheme: light)` + Settings toggle, or keep dark ink theme only.
3. **Localization scope (`EN + HI + ES` vs `EN + HI` until stable)?** Confirm whether to maintain Spanish alongside English and Hindi or pause Spanish in UI until copy settles.
4. **Landing page token sync (`yes` or `no`)?** Confirm whether `rompilot.vercel.app` (`O10` web repo) should adopt these same `#100E14` / `#EDE3CC` / `#C49B52` tokens after desktop U1–U5.
