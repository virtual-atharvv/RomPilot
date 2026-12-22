# ADR 0014: LineageOS Wiki Licensing Boundary, Android Scout Distribution, and Pre-1.0 Owner Gates

- **Status:** Accepted (Decision ID `D-014`)
- **Date:** 2026-12-18
- **Decision owner:** Project maintainer

## Context

Section 10 #3–#6 of [`docs/BUILD_README.md`](../BUILD_README.md) tracks four open licensing, mobile distribution, and pre-release legal/signing decisions that must be recorded honestly before Phase F (`CanIFlash` Android Scout release) and Phase G (`v1.0.0` GA):

1. **LineageOS Wiki license check (Section 10 #3):** [`apps/android-scout/assets/devices.tsv`](../../apps/android-scout/assets/devices.tsv) is derived from [`LineageOS/lineage_wiki`](https://github.com/LineageOS/lineage_wiki), while RomPilot code is licensed under `GPL-3.0-only` (ADR [`0005`](0005-license-gpl-3-0.md)). Because **LineageOS Wiki is licensed under CC BY-SA 3.0** (`https://creativecommons.org/licenses/by-sa/3.0/`) — *not* CC BY-SA 4.0 — we must verify and enforce the exact legal boundary rather than assuming one-way GPLv3 conversion applies.
2. **Android Scout (`CanIFlash`) distribution (Section 10 #4):** `apps/android-scout` builds a zero-permission, offline, read-only APK directly from Android SDK tools (`javac`, `d8`, `aapt2`, `zipalign`, `apksigner` in [`build.sh`](../../apps/android-scout/build.sh)) without Gradle or proprietary blobs.
3. **Windows signing provider & "RomPilot" trademark clearance (Section 10 #5 & #6):** Pre-`v1.0.0` legal/certificate decisions requiring owner action (`O6`, `mind.md` Open question #1).

## Decision

1. **LineageOS Wiki Licensing & Separation Boundary (Section 10 #3):**
   - **Exact license fact:** `LineageOS/lineage_wiki` content is licensed under **CC BY-SA 3.0** (`https://creativecommons.org/licenses/by-sa/3.0/`). Unlike CC BY-SA 4.0 (which Creative Commons and the FSF declared one-way compatible with GPLv3), **CC BY-SA 3.0 does not have one-way GPLv3 relicensing compatibility** and therefore cannot be relicensed as `GPL-3.0-only`.
   - **Android Scout data separation (`devices.tsv`):** `apps/android-scout/assets/devices.tsv` is preserved strictly as a **separately licensed, explicitly attributed `CC BY-SA 3.0` data asset** packaged alongside the `GPL-3.0-only` Java source (`// SPDX-License-Identifier: GPL-3.0-only`), as documented in [`apps/android-scout/README.md`](../../apps/android-scout/README.md) and displayed at runtime in [`MainActivity.java`](../../apps/android-scout/src/dev/rompilot/scout/MainActivity.java) (`"Source: LineageOS wiki, CC BY-SA 3.0"`). Any updates or modifications to `devices.tsv` remain under CC BY-SA 3.0 with upstream attribution.
   - **Desktop curated recipes (`registry/recipes/`):** Desktop recipes **avoid bulk vendoring** of `lineage_wiki` prose or YAML datasets. Instead, curated recipes record factual interoperability identifiers (`codename`, `models`, `skus`), official LineageOS build/hash API outputs (`download.lineageos.org/api/v2/devices/{codename}/builds`), and primary vendor specification/support URLs with per-fact UTC retrieval dates (`D-012`).
2. **Android Scout (`CanIFlash`) Distribution (Section 10 #4):**
   - Distribute Android Scout via **signed GitHub Releases** (Phase F scripted CI APK build, signed using owner key `O9`, published alongside `SHA256SUMS` and an offline/zero-permission privacy statement; release builds without `O9` emit `RomPilot-*-android-scout-debug.apk` clearly labelled as debug-signed) **and** prepare **Fastlane metadata** ([`fastlane/metadata/android/en-US/`](../../fastlane/metadata/android/en-US/full_description.txt): descriptions, changelog, and 512×512 [`icon.png`](../../fastlane/metadata/android/en-US/images/icon.png) generated from `assets/banner-dark.svg` logo geometry) for **F-Droid** submission.
   - Do **not** fabricate simulated `phoneScreenshots/` assets: real `phoneScreenshots/` await genuine Android Scout captures on physical hardware under `V18`.
   - Preserve the Gradle-free pure-SDK build (`apps/android-scout/build.sh` with deterministic `SOURCE_DATE_EPOCH` normalization and `--unsigned` reproducible output) and zero-permission manifest (`AndroidManifest.xml`, `allowBackup="false"`) so both GitHub APK verification and F-Droid reproducible-build review stay auditable.
   - Publishing signed release APKs remains gated on `[OWNER]` action `O9` (Android Scout signing key).
3. **Pre-`v1.0.0` `[OWNER]` Gates Retained Explicitly (Section 10 #5 & #6):**
   - **Section 10 #5 — Windows code-signing provider (`O6`):** Stays tracked as an open `[OWNER]` gate before `v1.0.0`. Evaluate open-source code-signing programs (such as SignPath Foundation) vs commercial Authenticode certificates (`WINDOWS_CERTIFICATE_BASE64`) and document Windows SmartScreen behavior until installer reputation builds (Phase G).
   - **Section 10 #6 — "RomPilot" name and trademark check:** Stays tracked as an open `[OWNER]` gate before tagging `v1.0.0` (`mind.md` Open question #1) to clear trademark, package identifier, and domain conflicts prior to GA.

## Consequences

- **Positive:** Prevents accidental license contamination between CC BY-SA 3.0 wiki data and `GPL-3.0-only` code while keeping `CanIFlash` attribution compliant and verifiable on-device.
- **Positive:** Prepares Android Scout for both direct signed GitHub Releases and F-Droid inclusion without adding proprietary SDKs or Gradle bloat.
- **Honest Limits / Open Gates:** Section 10 #5 (Windows signing provider `O6`), Section 10 #6 ("RomPilot" trademark clearance), and `O9` (Android signing key) remain explicit `[OWNER]` blockers prior to publishing signed Android Scout APKs or tagging `v1.0.0`.

## Alternatives considered

- **Relicensing or merging `devices.tsv` under `GPL-3.0-only`:** Rejected because `lineage_wiki` is CC BY-SA 3.0 (not CC BY-SA 4.0), so relicensing to GPL-3.0-only is legally invalid.
- **GitHub Releases only for Android Scout (skipping F-Droid prep):** Rejected because F-Droid provides trusted open-source mobile distribution and independent reproducible-build verification at minimal cost once Fastlane metadata is maintained alongside GitHub Releases.
