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
| **Signed Recipes vs. Unsigned Drafts** | Compiled-in production pinned key tables are **empty** (`&[]`, fail-closed `UnknownDevice`) pending Owner `O1` offline key ceremony. [`registry/recipes/`](../../registry/recipes/README.md) currently holds **`8` unsigned `experimental: true` drafts** (`bluejay`, `dubai`, `kebab`, `cupid`, `panther`, `shiba`, `lynx`, `lemonade`) plus `6` brand unlock-policy records in `registry/brands/` (`asus`, `huawei`, `realme` added 2026-12-22, `samsung`, `vivo`, `xiaomi`) with `hardware_attested: false`, `tested_units: 0` | "Signed recipes available", listing `Pixel 6a` / `Motorola edge 30` / `OnePlus 8T` / `Xiaomi 12` as hardware-attested, or equating LineageOS wiki compatibility (`809` rows in `CanIFlash`) with signed RomPilot support | `README.md`, `crates/registry/src/pinned_keys.rs`, `registry/recipes/` |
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
   - If the landing page previews the `8` draft recipes (`bluejay`, `dubai`, `kebab`, `cupid`, `panther`, `shiba`, `lynx`, `lemonade`), it MUST show an unambiguous **`Unsigned Draft — Experimental (0 units tested)`** banner matching [`registry/recipes/README.md`](../../registry/recipes/README.md).

---

## 4. Pre-Deploy `O10` Sign-Off Checklist

> **Owner `O10` sign-off (2026-12-21):** Confirmed by the repository owner after live production verification (§7); all six items are checked below.

Before announcing `rompilot.vercel.app` publicly or updating its copy after any release:

- [x] Every numeric metric matches `README.md` (`2/10` Linux USB scans, `0` real flashes, `8` unsigned drafts, `0` signed production recipes).
- [x] Download buttons link directly to `/releases` and `/releases/tag/nightly`, paired with instructions to verify `SHA256SUMS`.
- [x] Nightly and default builds are explicitly labelled **Read-Only Scout & Drop-and-Check (`Writes Disabled`)**.
- [x] Bootloader-unlock data erasure and media-only backup limits (`/sdcard/DCIM`, `Pictures`, `Documents`, `Download`) are shown before any install CTA.
- [x] Any device page rendered from Phase B `devices.json` accurately displays `experimental: true` / `hardware_attested: false` / `tested_units: 0` until real hardware attestation passes.
- [x] Brand unlock summary cites primary/survey sources and dates accurately (e.g. Samsung One UI 8+, Xiaomi approval wait, carrier exclusions) without promising unlock bypasses (**S10**).

---

## 5. Live-site check — 2026-12-20 (static fetch + JS bundle inspection)

Method: fetched `https://rompilot.vercel.app` HTML (SPA shell; claims live in the JS bundle
`/assets/index-*.js`) and string-inspected the bundle. Live copy **not** in this repo; fixes are owner `O10` actions.

**Accurate at that 2026-12-20 fetch (no change needed then):**

- Footer/docs modal state `v0.0.1 PRE-ALPHA · READ-ONLY NIGHTLY`, `real_flash_enabled: false`, `2/10` scans (`RMX5030`, `SM-T225`), `0` phones flashed, `809` CanIFlash devices (CC BY-SA 3.0), EN/हिन्दी/ES with `279` keys, `6` unsigned drafts / `0` signed as of that 2026-12-20 fetch (registry now has `8` drafts after `#80`/`#81`; PR `#1` preview syncs the page to `8`), gates `V1`–`V18` + `O1`–`O10` open, Tier A empty GA rule — all match `README.md`/`mind.md` at that time.
- Nightly CTA links to `https://github.com/virtual-atharvv/RomPilot/releases/tag/nightly`.
- `bluejay` appears only as an explicitly **illustrative** device preview (`bluejay (Illustrative)`), not as supported/attested. No one-click-flash claims found.

**Nits for owner `O10` (P2, copy only):**

1. HTML meta/OG taglines ("Flash with confidence", "safer installation") imply flashing capability that does not exist in default builds — soften to verdict/scan language until Prompt 2 M5 exits.
2. No `SHA256SUMS` verification guidance found in the bundle strings — add a one-line checksum-verify instruction next to the Nightly CTA (matches §2 above). *Addressed in external PR `#1`, deployed via owner merge; live verified and signed off by Owner `O10` on 2026-12-21 (see §6–§7).*
3. Device previews must keep the §3 illustrative labelling until a signed bundle + `devices.json` exist (today: correct). *External PR `#1` keeps `devices.json` empty and renders `unsigned-drafts.json` with `Unsigned Draft — Experimental (0 units tested)` and `Experimental / Unsigned Draft` badges; live verified and signed off by Owner `O10` on 2026-12-21 (see §6–§7).*

---

## 6. Issue `#90` implementation evidence — external `RomPilot-web` PR `#1` (2026-12-21)

> [!NOTE]
> **Status: merged and deployed by the owner on 2026-12-21; live verification recorded in §7; Owner `O10` signed off 2026-12-21.** The web changes live in the separate [`virtual-atharvv/RomPilot-web`](https://github.com/virtual-atharvv/RomPilot-web) repository; merging PR `#1` into its `main` branch triggered the production Vercel deployment.

- **Pull request:** [`virtual-atharvv/RomPilot-web#1`](https://github.com/virtual-atharvv/RomPilot-web/pull/1) (`feat/devices-json-claims` → `main`, head commit `6b2f6ac3e1d32a46a34114aba59a4f9768fe997c`), observed `OPEN` / `MERGEABLE` / `mergeStateStatus: CLEAN`, `0` reviews pre-merge; Vercel preview checks reported `SUCCESS`. Owner merged it at `2026-12-21T03:27:31Z` as `4c740f3a318dd0f54fdcada1dca303c668f2571a` (live check in §7).
- **Device pages and generated data:** `DevicePages` is wired into `App.tsx` and renders generated static `src/data/devices.json` (`[]` — **no signed production recipes exist**) plus `src/data/unsigned-drafts.json` (**`8`** unsigned experimental drafts: `bluejay`, `dubai`, `kebab`, `cupid`, `panther`, `shiba`, `lynx`, `lemonade`) with verbatim `experimental: true`, `hardware_attested: false`, `tested_units: 0` labels and the **`Unsigned Draft — Experimental (0 units tested)`** / **`Experimental / Unsigned Draft`** badges. Nothing renders as `Supported`.
- **Copy and truth fixes:** Hero/Navbar/FinalCTA/DocumentationModal now link `/releases` and `/releases/tag/nightly` and include `SHA256SUMS`/provenance verification guidance; stale `6` drafts / `808` devices / `Writes Off` / `Experimental · Unsigned` copy was corrected to `8` drafts / `809` devices / **`Writes Disabled (Nightly Safe)`** / **`0 real phones flashed`**; data-erasure and media-only backup limits (`/sdcard/DCIM`, `Pictures`, `Documents`, `Download`) plus the brand-survey source/date are shown before install CTAs.
- **Fail-closed checks added:** `scripts/check-devices.mjs` rejects missing/mismatched device data and expects the `8` specific unsigned drafts; `scripts/check-claims.mjs` runs after `vite build` and enforces `18` required truth strings while blocking `23` stale/forbidden phrases; `scripts/sync-devices-export.mjs` refuses `custom_key_unpinned`; `scripts/sync-unsigned-drafts.mjs` is deterministic.
- **Checks observed after the last web edit:** `npm run lint` (`tsc --noEmit`) PASS; `npm run build` PASS (`check-devices`: `signed=0, unsignedDrafts=8`; renderer assertions PASS; Vite build succeeded — `557.49 kB` JS, chunk-size warning only; `check-claims` PASS).

### Map to §4 `O10` checklist (all six boxes checked after Owner `O10` sign-off, 2026-12-21)

| §4 item | Implementation evidence in PR `#1` | Owner `O10` verification |
|---|---|---|
| Numeric metrics match `README.md` (`2/10`, `0` flashes, `8` drafts, `0` signed) | Copy and `check-claims.mjs` assertions cover `2/10`, `0 real phones flashed`, `809` devices, `signed production recipes`, and `8` unsigned drafts | [x] Verified live (§7) |
| Download buttons → `/releases` + `/releases/tag/nightly` + `SHA256SUMS` guidance | Navbar/Hero/FinalCTA/Docs modal links and checksum/provenance instructions updated | [x] Verified rendered links (§7) |
| Nightly/default labelled **Read-Only Scout & Drop-and-Check (`Writes Disabled`)** | `Writes Disabled (Nightly Safe)` and `real_flash_enabled: false` required by `check-claims.mjs` | [x] Verified rendered labels (§7) |
| Erasure + media-only backup limits before any install CTA | Erasure and `/sdcard/DCIM` / `Pictures` / `Documents` / `Download` limits added to Hero/Docs/device pages | [x] Verified placement (§7) |
| Device page shows `experimental: true` / `hardware_attested: false` / `tested_units: 0` until attestation | `DevicePages` renders static `unsigned-drafts.json` verbatim with `Unsigned Draft — Experimental (0 units tested)`; `devices.json` is empty `[]` | [x] Verified with live DOM (§7) |
| Brand unlock summary cites primary/survey sources and dates (S10) | Brand-survey source/date added; no unlock-bypass claims (blocked by `check-claims.mjs`) | [x] Verified sources (§7) |

**Owner `O10` outcome (2026-12-21):** The owner confirmed `O10` sign-off on 2026-12-21 after the live production verification in §7; at the owner's explicit instruction the six §4 checkboxes and this mapping were checked by the agent, and issue `#90` was closed. Production deployment is verified on both `https://rompilot.vercel.app` and `https://rom-pilot-web.vercel.app` serving the merged bundle (`/assets/index-5rEoESFK.js`). The external repo still has no lockfile or CI; the local web checks above plus the live §7 verification are the observed validation. `O10` is complete; owner gates `O1`–`O9` remain open.

---

## 7. Live production verification — 2026-12-21 (after owner merge)

- **Owner merge:** [`virtual-atharvv/RomPilot-web#1`](https://github.com/virtual-atharvv/RomPilot-web/pull/1) was merged at `2026-12-21T03:27:31Z` as merge commit `4c740f3a318dd0f54fdcada1dca303c668f2571a` (`feat/devices-json-claims` → `main`).
- **Vercel deployments:** commit statuses for `Vercel – rom-pilot-web` and `Vercel – rom-pilot-web-z1np` on `4c740f3` both reported `success` (`Deployment has completed`).
- **Live origins:** `https://rompilot.vercel.app` and `https://rom-pilot-web.vercel.app` both serve `/assets/index-5rEoESFK.js` (the stale pre-merge bundle was `/assets/index-BDZXpyBI.js`).
- **Live claim checks (bundle string search + headless Chrome DOM dump, 2026-12-21):**
  - Required truth strings present: all `18/18` from `scripts/check-claims.mjs`, including `Writes Disabled (Nightly Safe)`, `0 real phones flashed`, `Unsigned Draft — Experimental (0 units tested)`, `Experimental / Unsigned Draft`, `signed production recipes`, `unsigned drafts`, `real_flash_enabled: false`, `SHA256SUMS`, `2/10`, `809`, both GitHub releases URLs, `Droid-Developers`, `bootloader-unlock-brands-2026`, `/sdcard/DCIM`, `Pictures`, `Documents`, `Download`.
  - Forbidden/stale phrases absent: `0/23` from `scripts/check-claims.mjs` (including old `Flash with confidence`/`safer installation` meta copy, `Writes Off`, `808 devices`, `6 unsigned`, `6 drafts`, `Experimental · Unsigned`).
  - Rendered DOM shows `v0.0.1 PRE-ALPHA · READ-ONLY · WRITES DISABLED`, `Writes Disabled (Nightly Safe)`, `0 real phones flashed`, `0 signed production recipes · 8 unsigned drafts`, and eight draft cards (`bluejay`, `dubai`, `kebab`, `cupid`, `panther`, `shiba`, `lynx`, `lemonade`) labelled `Experimental / Unsigned Draft` with `Unsigned Draft — Not Signed · experimental: true · hardware_attested: false · tested_units: 0`; no device card renders `Supported`.
  - Links: `https://github.com/virtual-atharvv/RomPilot/releases` and `https://github.com/virtual-atharvv/RomPilot/releases/tag/nightly` are present, paired with `SHA256SUMS` and `gh attestation verify` guidance; erasure and media-only backup limits (`/sdcard/DCIM`, `Pictures`, `Documents`, `Download`) appear before install CTAs; brand unlock summary cites `Droid-Developers' brand survey (November 2026)` with the `Primary survey` link (`https://droid-developers.com/bootloader-unlock-brands-2026/`); device cards show primary-source URLs and retrieved dates (`2026-12-18`/`2026-12-20`).
- **§4 `O10` status:** all six checklist items were verified live against the production site on 2026-12-21 (bundle string checks + headless-Chrome DOM), and the §4 checkboxes were checked after the owner confirmed `O10` sign-off on 2026-12-21; issue `#90` was closed. A fresh live re-check on closure confirmed the same bundle `/assets/index-5rEoESFK.js`, all `18/18` required truth strings present, `0/23` forbidden/stale phrases, erasure and media-only backup limits rendered before install-related CTAs, eight unsigned draft cards with `Experimental / Unsigned Draft` and `experimental: true · hardware_attested: false · tested_units: 0` (none rendered as `Supported`), brand survey source/date/link, and primary-source URLs/dates.
