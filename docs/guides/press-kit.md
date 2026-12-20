# DRAFT — RomPilot Press Kit (do not distribute until launch is approved)

> Prepared 2026-12-20 as Prompt 2 M7 preparation. **Do not send to press, post publicly, or
> treat as published until the owner approves the launch** (after M3 `v0.1.0` is published
> for the Preview kit, or at GA). Replace every `[BRACKET]` placeholder with verified facts
> at release time; delete this banner when approved. Claims below are limited to what the
> repository proves today — **never** add quotes, endorsements, user counts, or flash claims
> that do not exist.

## 1. Boilerplate

**One line:** RomPilot is an open-source, read-only Android companion that checks whether a
phone can be unlocked and whether a ROM exists for it — honestly, before anything is written.

**Short (≈50 words):** RomPilot scans an Android phone over USB or Wi-Fi, checks the exact
model against unlock policies and official ROM sources, and inspects ROM files offline with
clear trust tiers. Its default builds compile out every device-write command: this Preview
cannot flash or brick a phone. Source and docs: <https://github.com/virtual-atharvv/RomPilot>.

**Long (≈120 words):** RomPilot is a free, open-source (GPL-3.0) desktop app for Windows,
Linux and macOS that tells you honestly what is possible with your Android phone. It runs a
read-only Scout scan, reports the compatibility verdict with evidence, and lets you inspect
ROM or image files offline with four trust tiers (`L3` verified … `L0` refused). It does not
promise flashing: the current `v0.0.1` Preview is read-only, default and Nightly builds
compile out all device-write commands (`real_flash_enabled: false`), and no physical phone has
been flashed by the project. Registry recipes are unsigned experimental drafts (`8` exist)
awaiting the maintainer's offline key ceremony and hardware attestation. The UI is
available in English, Hindi and Spanish.

## 2. Verified fact sheet (as of 2026-12-20)

| Fact | Value | Source |
|---|---|---|
| Project name / repo | RomPilot — <https://github.com/virtual-atharvv/RomPilot> | README |
| Licence | GNU GPL-3.0 | `LICENSE` |
| App version | `0.0.1` app version, user-visible label `v0.0.1 Preview` | `Cargo.toml`, `tauri.conf.json`, `i18n.ts` |
| Production release | **None published yet**; no `v*.*.*` tag exists | Releases page |
| Write capability | **None** in default/Nightly builds (`real_flash_enabled: false`) | build config |
| Physical phones flashed | **0** | `docs/BUILD_README.md` |
| Physical devices scanned (read-only) | **2 of 10** (`RMX5030`, `SM-T225`/`gta7lite`) on Linux | `mind.md` |
| Registry recipes | `8` **unsigned** `experimental: true` drafts (`bluejay`, `dubai`, `kebab`, `cupid`, `panther`, `shiba`, `lynx`, `lemonade`) | `registry/recipes/` |
| Brand unlock-policy records | `5` | `registry/brands/` |
| Languages | English, हिन्दी (Hindi), Español | `apps/desktop/src/i18n.ts` (279 keys ×3) |
| Platforms | Windows, Linux, macOS desktop (Tauri 2); Android Scout app source (`CanIFlash`) | repo |
| Simulator verification | Workspace tests incl. fault-injection simulator; **not** hardware evidence | `crates/sim` |
| Upcoming | `v0.1.0` Preview pending owner key ceremony, ruleset/signing settings and hardware scans | `docs/archive/next/PROMPT_2_MARKET_READY.md` |

## 3. What RomPilot is / is not (use in every story)

**Is:**
- a read-only checker for Android phones over USB cable or Wi-Fi ADB;
- an offline ROM/image inspector with explicit trust tiers and evidence;
- honest about unknowns (`UnknownDevice`, `Unverified`, fail-closed verdicts);
- open source under GPL-3.0.

**Is not (yet):**
- a flashing tool — no shipped build can flash, unlock, or erase a phone;
- endorsed by any phone vendor, ROM project, or carrier;
- finished — it is a Preview/pre-alpha project with no production release and no attested
  devices yet;
- a bypass for carrier locks, FRP, or anti-rollback protections (it refuses those by design).

## 4. Assets

Available in the repository:

- Logo: [`assets/logo.svg`](../../assets/logo.svg)
- Banner: [`assets/banner-dark.svg`](../../assets/banner-dark.svg)
- App icon: `apps/desktop/src-tauri/icons/` (`32x32.png`, `128x128.png`, `128x128@2x.png`, SVG)
- Screenshots: **not yet captured** — capture from a real build at launch; do not mock up
  or fabricate UI screenshots.

Usage: do not alter the logo colours or imply endorsement. No trademark clearance has been
completed yet (owner item); flag any name concern in the launch checklist.

## 5. Quotes and interviews

**None.** There are no approved customer, contributor, or third-party quotes yet. Do not
invent them. Interview/interview-willing users are tracked separately (`V14`); only use a
quote with explicit written permission recorded by the maintainer.

Media contact: `[OWNER CONTACT EMAIL OR GITHUB HANDLE — fill at launch]`.

## 6. Links

- Repository: <https://github.com/virtual-atharvv/RomPilot>
- README: <https://github.com/virtual-atharvv/RomPilot/blob/main/README.md>
- User guide (EN): <https://github.com/virtual-atharvv/RomPilot/blob/main/docs/guides/user-guide-en.md>
- Releases: <https://github.com/virtual-atharvv/RomPilot/releases>
- Issues (including Good First Issues): <https://github.com/virtual-atharvv/RomPilot/issues>

At Preview launch, add the published `v0.1.0` release URL and replace the "upcoming" row.

## 7. Suggested story angles (draft only)

1. **"A flashing tool that refuses to flash."** Why a safety-first Android tool ships
   read-only first and proves hardware gates before enabling writes.
2. **Honest compatibility verdicts.** Four trust tiers for ROM files and fail-closed
   signing, explained in plain language.
3. **Trilingual by default.** English, Hindi and Spanish at launch — unusual for a
   hobbyist-grade Android tool.
4. **Open hardware validation.** Community-scanned read-only reports and a public support
   matrix where Tier A stays empty until proven.

Keep every angle tied to the fact sheet; if a fact changes before launch, re-verify it from
the repository rather than reusing this draft verbatim.
