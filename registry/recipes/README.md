# Unsigned Draft Device Recipes (`experimental: true`)

> [!IMPORTANT]
> **Status on every draft in this folder: `unsigned: owner signs offline`**
> None of these JSON files is signed or accepted by production RomPilot builds (`default = []`). They exist strictly as primary-source draft inputs (`experimental: true`, `hardware_attested: false`, `tested_units: 0`) for schema CI verification and offline review/signing after the owner's [`key-ceremony.md`](../../docs/security/key-ceremony.md) runbook and physical device attestation. See [`REVIEW_CHECKLIST.md`](REVIEW_CHECKLIST.md) for all per-recipe review and lint requirements.

Notice [`../recipe.schema.json`](../recipe.schema.json) (`1.0.0`) enforces `"additionalProperties": false`, so structured provenance URLs and retrieval timestamps cannot be added as custom JSON fields on `DeviceRecipe` without bumping/extending the schema (`docs/adr/0012-brand-unlock-policy-and-provenance-schema.md`). Every fact below is cited with its verified primary source URL and retrieval date (`2026-12-18` UTC), and summarized inside each JSON file's `hardware_attestation.notes` (plus `unlock_policy.reason` where non-unit variants apply). Note: when ready to sign offline after Step 1 Task 3, wrap single-object recipe file(s) in a JSON array (`jq -s '.' registry/recipes/bluejay.json`) before passing `--recipes` to `rompilot-signer sign-registry`.

---

## 1. Google Pixel 6a (`bluejay.json`) — **unsigned: owner signs offline**

| Fact | Value | Primary Source | Retrieved |
|---|---|---|---|
| Codename & SoC | `bluejay` / Google Tensor GS101 (`arm64`, A/B) | [`bluejay.yml`](https://raw.githubusercontent.com/LineageOS/lineage_wiki/main/_data/devices/bluejay.yml) | `2026-12-18` |
| Carrier-free unlockable models / SKUs | `GX7AS` (ROW), `G1AZG` (EMEA+), `GB17L` (Japan); Verizon `GB62Z` excluded (`blocked_project_ids`, `blocked_carriers: ["verizon"]`) | [`support.google.com/pixelphone/answer/7158570`](https://support.google.com/pixelphone/answer/7158570?hl=en) | `2026-12-18` |
| Stock firmware prerequisite | Stock **Android 17** required before LineageOS 24.0 (`ships_fw: true`) | [`wiki.lineageos.org/devices/bluejay/install`](https://wiki.lineageos.org/devices/bluejay/install) | `2026-12-18` |
| Anti-rollback note | May 2025 factory bootloader update increments bootloader anti-rollback on Pixel 6 / 6 Pro / 6a; after first boot on updated build, inactive A/B slot must also receive updated bootloader (`min_anti_rollback` omitted in JSON because numeric index is not published in text) | [`developers.google.com/android/images`](https://developers.google.com/android/images) | `2026-12-18` |
| Unlock command & recovery partitions | `fastboot flashing unlock` (after OEM Unlock toggle); additional partitions `boot.img`, `dtbo.img`; recovery partition `vendor_boot` (`vendor_boot.img`) | [`wiki.lineageos.org/devices/bluejay/install`](https://wiki.lineageos.org/devices/bluejay/install) | `2026-12-18` |
| Official LineageOS `24.0` build & SHA-256 hashes | `lineage-24.0-20261212-nightly-bluejay-signed.zip` (`1442246519` bytes, `d28a6cd6...`), `boot.img` (`67108864`), `dtbo.img` (`16777216`), `vendor_boot.img` (`67108864`) | [`download.lineageos.org/api/v2/devices/bluejay/builds`](https://download.lineageos.org/api/v2/devices/bluejay/builds) | `2026-12-18` |

---

## 2. Motorola edge 30 (`dubai.json`) — **unsigned: owner signs offline**

| Fact | Value | Primary Source | Retrieved |
|---|---|---|---|
| Codename & exact model | `dubai` / `XT2203-1` (`arm64`, A/B) | [`dubai.yml`](https://raw.githubusercontent.com/LineageOS/lineage_wiki/main/_data/devices/dubai.yml) | `2026-12-18` |
| Unlock workflow & waiting note | OEM Unlock toggle (newer Motorola devices may require up to 7 days connected to the internet) + `fastboot oem get_unlock_data` key via Motorola Support; carrier-locked US units ineligible | [`wiki.lineageos.org/devices/dubai/install`](https://wiki.lineageos.org/devices/dubai/install) & [`recovery_install_fastboot_motorola.md`](https://raw.githubusercontent.com/LineageOS/lineage_wiki/main/_includes/templates/recovery_install_fastboot_motorola.md) (links to [`en-us.support.motorola.com/.../unlock-your-device-a`](https://en-us.support.motorola.com/app/standalone/bootloader/unlock-your-device-a), which returned HTTP 403 to non-browser requests) | `2026-12-18` |
| Partitions & pre-install step | Additional partitions `dtbo.img`, `vendor_boot.img`; recovery partition `boot` (`boot.img`); `ab_copy_partitions` requires `copy-partitions-20261011-signed.zip` before LineageOS sideload (not hashed in `.sha256` because mirror `.sha256` returned HTTP 404) | [`wiki.lineageos.org/devices/dubai/install`](https://wiki.lineageos.org/devices/dubai/install) | `2026-12-18` |
| Official LineageOS `24.0` build & SHA-256 hashes | `lineage-24.0-20261218-nightly-dubai-signed.zip` (`1445852464` bytes, `ccec0265...`), `dtbo.img` (`25165824`), `vendor_boot.img` (`100663296`), `boot.img` (`100663296`) | [`download.lineageos.org/api/v2/devices/dubai/builds`](https://download.lineageos.org/api/v2/devices/dubai/builds) | `2026-12-18` |

---

## 3. OnePlus 8T Global (`kebab.json`) — **unsigned: owner signs offline**

| Fact | Value | Primary Source | Retrieved |
|---|---|---|---|
| Codename & global vs carrier models | `kebab` variant 1 (`KB2000`, `KB2001`, `KB2003`, `KB2005`, `arm64`, A/B); excludes T-Mobile `KB2007` (`kebab_variant2.yml`, `install_method: fastboot_oneplus_tmo`) | [`kebab_variant1.yml`](https://raw.githubusercontent.com/LineageOS/lineage_wiki/main/_data/devices/kebab_variant1.yml) & [`kebab_variant2.yml`](https://raw.githubusercontent.com/LineageOS/lineage_wiki/main/_data/devices/kebab_variant2.yml) | `2026-12-18` |
| Stock firmware prerequisite & unlock note | Stock **Android 13/14** required before LineageOS 24.0; guide runs `fastboot oem unlock` (`unlock_method: "fastboot_oem_unlock"` in `1.0.0` schema) and requires `copy-partitions-20261011-signed.zip` | [`wiki.lineageos.org/devices/kebab/install/variant1/`](https://wiki.lineageos.org/devices/kebab/install/variant1/) | `2026-12-18` |
| Partitions | Additional partitions `dtbo.img`, `vbmeta.img`; recovery partition `recovery` (`recovery.img`) plus `boot.img` | [`wiki.lineageos.org/devices/kebab/install/variant1/`](https://wiki.lineageos.org/devices/kebab/install/variant1/) | `2026-12-18` |
| Official OnePlus specs URL status | Checked official `oneplus.com` global/India specs links (`www.oneplus.com/global/8t/specs`, `www.oneplus.in/8t/specs`) | [`oneplus.com/global/8t/specs`](https://www.oneplus.com/global/8t/specs) | `2026-12-18` |
| Official LineageOS `24.0` build & SHA-256 hashes | `lineage-24.0-20261211-nightly-kebab-signed.zip` (`1293281688` bytes, `1b45f9de...`), `dtbo.img` (`25165824`), `vbmeta.img` (`8192`), `recovery.img` (`100663296`), `boot.img` (`100663296`) | [`download.lineageos.org/api/v2/devices/kebab/builds`](https://download.lineageos.org/api/v2/devices/kebab/builds) | `2026-12-18` |

---

## 4. Xiaomi 12 (`cupid.json`) — **unsigned: owner signs offline**

| Fact | Value | Primary Source | Retrieved |
|---|---|---|---|
| Codename & models | `cupid` (`2201123C`, `2201123G`, `arm64`, A/B; `family: "xiaomi"`) | [`cupid.yml`](https://raw.githubusercontent.com/LineageOS/lineage_wiki/main/_data/devices/cupid.yml) | `2026-12-18` |
| Unlock workflow & approval policy | `xiaomi_community_approval` (`unlock_policy: "requires_vendor_approval"`): approved Mi Account (>=30 days old with SIM mobile-data binding), daily GMT+8 quota / annual device cap (max 4 unique devices/yr: 1 HyperOS + 3 MIUI, 1/30 days), and Mi Unlock Tool wait (up to 30 days) | [`wiki.lineageos.org/devices/cupid/install`](https://wiki.lineageos.org/devices/cupid/install), [`c.mi.com`](https://c.mi.com/) & [`en.miui.com/unlock/`](https://en.miui.com/unlock/) | `2026-12-18` |
| Stock firmware prerequisite & partitions | Stock **Android 15** firmware required before LineageOS `24.0` (`ships_fw: true` in `cupid.yml`); boot-stack & recovery partitions `boot` (`boot.img`), `dtbo` (`dtbo.img`), `vendor_boot` (`vendor_boot.img`), `recovery` (`recovery.img`) — all non-S8 (`allow_critical_partition: false`); `stock_restore` omitted until verified primary-source fastboot stock hash exists | [`cupid.yml`](https://raw.githubusercontent.com/LineageOS/lineage_wiki/main/_data/devices/cupid.yml) & [`wiki.lineageos.org/devices/cupid/install`](https://wiki.lineageos.org/devices/cupid/install) | `2026-12-18` |
| Official LineageOS `24.0` build & SHA-256 hashes | `lineage-24.0-20261217-nightly-cupid-signed.zip` (`1795346920` bytes, `028787b1...`), `boot.img` (`201326592`), `dtbo.img` (`25165824`), `vendor_boot.img` (`100663296`), `recovery.img` (`104857600`) | [`download.lineageos.org/api/v2/devices/cupid/builds`](https://download.lineageos.org/api/v2/devices/cupid/builds) | `2026-12-18` |
