# Landing Page (`rompilot.vercel.app`) Truth & Claims Audit (`O10`)

> [!IMPORTANT]
> **Repository scope note:** The source code for [`rompilot.vercel.app`](https://rompilot.vercel.app) is hosted outside this repository ([`docs/BUILD_README.md`](../BUILD_README.md) Section 2). Because CI here cannot modify external Vercel deployments directly, this document serves as the authoritative **Phase F truth specification** for owner gate **O10** (*"Confirm the landing page says nothing the README does not"*).

---

## 1. Non-Negotiable Factual Boundaries (Audited Against `README.md`)

Every headline, stat badge, FAQ card, and feature list on `rompilot.vercel.app` MUST match the verified state in [`README.md`](../../README.md) and [`mind.md`](../../mind.md).

| Topic | Verified Truth (Allowed Copy) | Forbidden / Inaccurate Overclaim | Source of Truth |
|---|---|---|---|
| **Release Stage** | Early `v0.0.1` pre-alpha tool; **no production GA release yet** | "v1.0 ready", "production-grade flasher", or "generally available" | `README.md`, `apps/desktop/src-tauri/tauri.conf.json` |
| **Default & Nightly Write Status** | Default and `Nightly` builds compile with `default = []` (`real_flash_enabled: false` — **Writes Disabled (Nightly Safe)**). Only read-only USB/Wi-Fi Scout, `platform-tools` provisioning, official ROM source lookup, and offline **Drop & Check** run in default builds | "One-click flashing works today", "Install any custom ROM now", or hiding the write-disabled status | `README.md`, `apps/desktop/src-tauri/Cargo.toml` |
| **Physical Hardware Scans** | **`2/10`** real Android devices scanned read-only over USB on Linux (`RMX5030` Android 16 and `SM-T225`/`gta7lite` Android 14). **`8/10`** more scans, `< Android 11` USB test, dual USB+Wi-Fi merge hardware check, and clean Windows check remain open | "Tested across 10+ phones", "Verified on Windows", or citing simulator tests as phone tests | `README.md`, `mind.md` |
| **Physical Flashes Executed** | **`0` real phones have been flashed yet** (`0/5` physical stock restores, `0/20` physical guided installs, `0/100` physical beta units). Step 5 execution exists only behind opt-in `--features test-flash` test builds and simulator tests | "Zero bricks across real devices", "Proven on real phones", or presenting `crates/sim` 100/100 runs as physical phones | `README.md`, `docs/guides/v0.9-public-beta.md`, `docs/guides/v1.0-ga-readiness.md` |
| **Signed Recipes vs. Unsigned Drafts** | Compiled-in production pinned key tables are **empty** (`&[]`, fail-closed `UnknownDevice`) pending Owner `O1` offline key ceremony. [`registry/recipes/`](../../registry/recipes/README.md) currently holds **`6` unsigned `experimental: true` drafts** (`bluejay`, `dubai`, `kebab`, `cupid`, `panther`, `shiba`) plus `5` brand unlock-policy records in `registry/brands/` with `hardware_attested: false`, `tested_units: 0` | "Signed recipes available", listing `Pixel 6a` / `Motorola edge 30` / `OnePlus 8T` / `Xiaomi 12` as hardware-attested, or equating LineageOS wiki compatibility (`808` rows in `CanIFlash`) with signed RomPilot support | `README.md`, `crates/registry/src/pinned_keys.rs`, `registry/recipes/` |
| **Drop & Check Trust Tiers** | Inspects local files into `0700` staging using **`L3 Verified`**, **`L2 Source-matched`**, **`L1 Fits, unknown origin`** (Expert lane only), and **`L0 Refused`**. States plainly that file checks cannot prove an unknown ROM is malware-free | "Guarantees ROM is safe/malware-free" or allowing `L0` overrides | `README.md`, `crates/inspect/src/lib.rs`, `docs/adr/0011-drop-and-check-trust-levels-and-expert-lane.md` |
| **Backup Scope & Data Erasure** | Bootloader unlock / factory reset / stock restore **erases all user data**. Planned Vault backup covers **media and shared files only** (`/sdcard/DCIM`, `Pictures`, `Documents`, `Download`) — **not** apps, settings, accounts, or keystore secrets/2FA | "Full phone backup" or "Keep all your apps and chats when unlocking" | `README.md`, `crates/vault/src/lib.rs`, `docs/guides/user-guide-en.md` |
| **Installer Signing & Provenance** | Nightly & pre-secret builds are **unsigned** (`WINDOWS_SIGNED=false`, `MACOS_SIGNED=false`), verified via `SHA256SUMS` + GitHub SLSA Build Provenance (`gh attestation verify`). Production signing secrets (`APPLE_*`, `WINDOWS_*`) await owner setup | "Signed & notarised installers ready now" | `docs/security/signing-and-notarisation.md` |
| **Telemetry & Privacy** | Strictly offline, zero silent telemetry, zero Telegram scraping (`t.me/s/` forbidden); opt-in diagnostic exports scrub serials, IMEIs, MACs, LAN IPs, and home paths | Silent analytics claims or unredacted upload flows | `README.md`, `apps/android-scout/PRIVACY.md` |

---

## 2. Required Download & Documentation Links

Confirm `rompilot.vercel.app` points users to exact, working GitHub URLs:

| Target | Exact URL | Notes |
|---|---|---|
| **All Releases** | `https://github.com/virtual-atharvv/RomPilot/releases` | Primary release index (tagged releases + checksums) |
| **Latest Nightly Build** | `https://github.com/virtual-atharvv/RomPilot/releases/tag/nightly` | Must be clearly labelled **Nightly · Pre-release · Writes Disabled (`real_flash_enabled: false`)** |
| **Repository Home** | `https://github.com/virtual-atharvv/RomPilot` | Source code (`GPL-3.0-only`) |
| **English, Hindi & Spanish User Guides** | [`docs/guides/user-guide-en.md`](user-guide-en.md) / [`docs/guides/user-guide-hi.md`](user-guide-hi.md) / [`docs/guides/user-guide-es.md`](user-guide-es.md) | Download verification, `platform-tools`, USB/Wi-Fi, Drop & Check, troubleshooting |
| **Security & Vulnerability Reporting** | `https://github.com/virtual-atharvv/RomPilot/blob/main/SECURITY.md` | Direct security reporters to GitHub Security Advisories |
| **Licence & Legal Disclaimer** | `https://github.com/virtual-atharvv/RomPilot/blob/main/LICENSE` | GNU GPL-3.0; not affiliated with Google or phone makers; modifying software may void warranty |

---

## 3. Phase B Static `devices.json` Device-Page Integration Contract

Per [`docs/BUILD_README.md`](../BUILD_README.md) Phase B (*"Device pages generated from the signed bundle, as JSON the landing page can read"*):

1. **Single source of truth:** `rompilot.vercel.app` device pages must consume the Phase B static `devices.json` export produced from a verified bundle (never hand-edited marketing copy or raw `apps/android-scout/assets/devices.tsv` entries presented as RomPilot-verified recipes).
2. **Honest status rendering per device entry:**
   - Render `experimental` (`hardware_attestation.experimental`), `hardware_attested` (`false` vs `true`), and `tested_units` (`0` vs `N`) verbatim.
   - Display `unlock_policy.kind` (`allowed`, `requires_vendor_approval`, `blocked`) and any `variant_constraints` (`blocked_carriers`, `blocked_project_ids`, `allowed_regions`) so carrier-locked variants (e.g., Verizon Pixel `GB62Z` or T-Mobile OnePlus 8T `KB2007`) are visibly excluded.
   - Surface primary-source citation URLs and `retrieved` dates for every claim.
3. **Pre-ceremony state (today):**
   - Until Owner **O1** executes [`docs/security/key-ceremony.md`](../security/key-ceremony.md) and signs a production `rompilot.registry.v1` bundle, **no production-trusted `devices.json` exists**.
   - If the landing page previews the `6` draft recipes (`bluejay`, `dubai`, `kebab`, `cupid`, `panther`, `shiba`), it MUST show an unambiguous **`Unsigned Draft — Experimental (0 units tested)`** banner matching [`registry/recipes/README.md`](../../registry/recipes/README.md).

---

## 4. Pre-Deploy `O10` Sign-Off Checklist

Before announcing `rompilot.vercel.app` publicly or updating its copy after any release:

- [ ] Every numeric metric matches `README.md` (`2/10` Linux USB scans, `0` real flashes, `6` unsigned drafts, `0` signed production recipes).
- [ ] Download buttons link directly to `/releases` and `/releases/tag/nightly`, paired with instructions to verify `SHA256SUMS`.
- [ ] Nightly and default builds are explicitly labelled **Read-Only Scout & Drop-and-Check (`Writes Disabled`)**.
- [ ] Bootloader-unlock data erasure and media-only backup limits (`/sdcard/DCIM`, `Pictures`, `Documents`, `Download`) are shown before any install CTA.
- [ ] Any device page rendered from Phase B `devices.json` accurately displays `experimental: true` / `hardware_attested: false` / `tested_units: 0` until real hardware attestation passes.
- [ ] Brand unlock summary cites primary/survey sources and dates accurately (e.g. Samsung One UI 8+, Xiaomi approval wait, carrier exclusions) without promising unlock bypasses (**S10**).

---

## 5. Live-site check — 2026-12-20 (static fetch + JS bundle inspection)

Method: fetched `https://rompilot.vercel.app` HTML (SPA shell; claims live in the JS bundle
`/assets/index-*.js`) and string-inspected the bundle. Live copy **not** in this repo; fixes are owner `O10` actions.

**Accurate today (no change needed):**

- Footer/docs modal state `v0.0.1 PRE-ALPHA · READ-ONLY NIGHTLY`, `real_flash_enabled: false`, `2/10` scans (`RMX5030`, `SM-T225`), `0` phones flashed, `808` CanIFlash devices (CC BY-SA 3.0), EN/हिन्दी/ES with `279` keys, `6` unsigned drafts / `0` signed, gates `V1`–`V18` + `O1`–`O10` open, Tier A empty GA rule — all match `README.md`/`mind.md`.
- Nightly CTA links to `https://github.com/virtual-atharvv/RomPilot/releases/tag/nightly`.
- `bluejay` appears only as an explicitly **illustrative** device preview (`bluejay (Illustrative)`), not as supported/attested. No one-click-flash claims found.

**Nits for owner `O10` (P2, copy only):**

1. HTML meta/OG taglines ("Flash with confidence", "safer installation") imply flashing capability that does not exist in default builds — soften to verdict/scan language until Prompt 2 M5 exits.
2. No `SHA256SUMS` verification guidance found in the bundle strings — add a one-line checksum-verify instruction next to the Nightly CTA (matches §2 above).
3. Device previews must keep the §3 illustrative labelling until a signed bundle + `devices.json` exist (today: correct).
