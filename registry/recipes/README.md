# Unsigned Draft Device Recipes (`experimental: true`)

> [!IMPORTANT]
> **Status on every draft in this folder: `unsigned: owner signs offline`**
> None of these JSON files is signed or accepted by production RomPilot builds (`default = []`). They exist strictly as primary-source draft inputs (`experimental: true`, `hardware_attested: false`, `tested_units: 0`) for schema CI verification and offline review/signing after the owner's [`key-ceremony.md`](../../docs/security/key-ceremony.md) runbook and physical device attestation. See [`REVIEW_CHECKLIST.md`](REVIEW_CHECKLIST.md) for all per-recipe review and lint requirements.

Notice [`../recipe.schema.json`](../recipe.schema.json) (`1.0.0`) enforces `"additionalProperties": false`, so structured provenance URLs and retrieval timestamps cannot be added as custom JSON fields on `DeviceRecipe` without bumping/extending the schema (`docs/adr/0012-brand-unlock-policy-and-provenance-schema.md`). Every fact below is cited with its verified primary source URL and retrieval date (`2026-12-18` or `2026-12-20` UTC), and summarized inside each JSON file's `hardware_attestation.notes` (plus `unlock_policy.reason` where non-unit variants apply). Note: when ready to sign offline after Step 1 Task 3, wrap single-object recipe file(s) in a JSON array (`jq -s '.' registry/recipes/bluejay.json`) before passing `--recipes` to `rompilot-signer sign-registry`.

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

---

## 5. Google Pixel 7a (`lynx.json`) — **unsigned: owner signs offline**

| Fact | Value | Primary Source | Retrieved |
|---|---|---|---|
| Codename & SoC | `lynx` / Google Pixel 7a (`arm64`, A/B, Google Tensor GS201) | [`lynx.yml`](https://raw.githubusercontent.com/LineageOS/lineage_wiki/main/_data/devices/lynx.yml) | `2026-12-20` |
| Regional SKUs & carrier exclusion | `GHL1X` (AU, DE, DK, ES, FR, GB, IE, IN, IT, NL, NO, SE, SG, TW), `G82U8` (JP), `GWKK3` (CA/US: AT&T, Google Store/Fi, T-Mobile; carrier-locked units not unlockable); Verizon-only `G0DZQ` excluded (`blocked_carriers: ["verizon"]`, `blocked_project_ids: ["G0DZQ"]`; Google support renders the Verizon variant as `GODZQ` with letter O while the Pixel 7a regulatory guide lists `G0DZQ` and `GWKK3`) | [`support.google.com/pixelphone/answer/10082009`](https://support.google.com/pixelphone/answer/10082009?hl=en) & [`answer/13014099`](https://support.google.com/pixelphone/answer/13014099?hl=en) | `2026-12-20` |
| Stock firmware prerequisite & unlock | Stock **Android 17** required (`ships_fw: true`); `fastboot flashing unlock` after OEM Unlock toggle; boot stack `boot.img`, `dtbo.img`, `vendor_kernel_boot.img`; recovery partition `vendor_boot` (`vendor_boot.img`); `allowed_regions` left empty because Google sales-region labels are not verified `ro.boot.hwc` tokens | [`wiki.lineageos.org/devices/lynx/install`](https://wiki.lineageos.org/devices/lynx/install) | `2026-12-20` |
| Official LineageOS `24.0` build & SHA-256 hashes | `lineage-24.0-20261218-nightly-lynx-signed.zip` (`1560485006` bytes, `0df832d8...`), `boot.img` (`67108864`), `dtbo.img` (`16777216`), `vendor_boot.img` (`67108864`), `vendor_kernel_boot.img` (`67108864`) | [`download.lineageos.org/api/v2/devices/lynx/builds`](https://download.lineageos.org/api/v2/devices/lynx/builds) | `2026-12-20` |

---

## 6. OnePlus 9 Global (`lemonade.json`) — **unsigned: owner signs offline**

| Fact | Value | Primary Source | Retrieved |
|---|---|---|---|
| Codename & global vs carrier models | `lemonade` variant 1 global `LE2110`, `LE2111`, `LE2113`, `LE2115` (`arm64`, A/B); T-Mobile US variant 2 `LE2117` excluded (`blocked_carriers: ["t-mobile"]`, `blocked_project_ids: ["LE2117"]`) | [`lemonade_variant1.yml`](https://raw.githubusercontent.com/LineageOS/lineage_wiki/main/_data/devices/lemonade_variant1.yml) & [`lemonade_variant2.yml`](https://raw.githubusercontent.com/LineageOS/lineage_wiki/main/_data/devices/lemonade_variant2.yml) | `2026-12-20` |
| Stock firmware prerequisite & unlock | Stock **Android 13/14** required (`ships_fw: true`); OEM unlocking then `fastboot oem unlock`; no copy-partitions step; additional partitions `dtbo.img`, `vbmeta.img`, `vendor_boot.img`; recovery partition `boot` (`boot.img`) | [`wiki.lineageos.org/devices/lemonade/install/variant1`](https://wiki.lineageos.org/devices/lemonade/install/variant1/) | `2026-12-20` |
| T-Mobile variant note | T-Mobile Edition requires SIM unlock and a OnePlus OEM unlock-token application (token emailed within 7 days; page says 1–2 weeks); excluded from this global draft | [`oneplus.com/support/answer/detail/op588`](https://www.oneplus.com/support/answer/detail/op588) & [`oneplus.com/us/unlock_token?type=2`](https://www.oneplus.com/us/unlock_token?type=2) (JavaScript shells to direct HTTP; verified via official OnePlus search index per ADR 0012) | `2026-12-20` |
| Official LineageOS `24.0` build & SHA-256 hashes | `lineage-24.0-20261214-nightly-lemonade-signed.zip` (`1773629082` bytes, `d541b65d...`), `boot.img` (`201326592`), `dtbo.img` (`25165824`), `vbmeta.img` (`8192`), `vendor_boot.img` (`201326592`) | [`download.lineageos.org/api/v2/devices/lemonade/builds`](https://download.lineageos.org/api/v2/devices/lemonade/builds) | `2026-12-20` |

---

## 7. Google Pixel 7 (`panther.json`) — **unsigned: owner signs offline**

| Fact | Value | Primary Source | Retrieved |
|---|---|---|---|
| Codename & SoC | `panther` / Google Pixel 7 (`arm64`, A/B, Google Tensor GS201) | [`panther.yml`](https://raw.githubusercontent.com/LineageOS/lineage_wiki/main/_data/devices/panther.yml) | `2026-12-20` |
| Stock firmware prerequisite, unlock & partitions | Stock **Android 17** required (`ships_fw: true`); `fastboot flashing unlock` after OEM Unlock toggle; boot stack `boot`, `dtbo`, `vendor_kernel_boot`; recovery partition `vendor_boot`; carrier/SKU constraints not primary-sourced so `variant_constraints` stay empty until verified | [`wiki.lineageos.org/devices/panther/install`](https://wiki.lineageos.org/devices/panther/install) | `2026-12-20` |
| Official crDroid `13.1` build & SHA-256 | `crDroidAndroid-17.0-20261108-panther-v13.1.zip` (`1696398324` bytes, `65ba7145...`) from the crDroid 17.0-branch OTA feed; per-image boot hashes and `stock_restore` omitted (no primary-source table fetched) | [`crdroidandroid/.../panther.json`](https://raw.githubusercontent.com/crdroidandroid/android_vendor_crDroidOTA/17.0/panther.json) | `2026-12-20` |

---

## 8. Google Pixel 8 (`shiba.json`) — **unsigned: owner signs offline**

| Fact | Value | Primary Source | Retrieved |
|---|---|---|---|
| Codename & SoC | `shiba` / Google Pixel 8 (`arm64`, A/B, Google Tensor G3) | [`shiba.yml`](https://raw.githubusercontent.com/LineageOS/lineage_wiki/main/_data/devices/shiba.yml) | `2026-12-20` |
| Stock firmware prerequisite, unlock & partitions | Stock **Android 17** required for current branch (`ships_fw: true`); `fastboot flashing unlock` after OEM Unlock toggle; recovery partition `vendor_boot`; carrier/SKU constraints not primary-sourced so `variant_constraints` stay empty until verified | [`wiki.lineageos.org/devices/shiba/install`](https://wiki.lineageos.org/devices/shiba/install) | `2026-12-20` |
| Official /e/OS `4.5.2` build & SHA-256 | `e-4.5.2-a15-20261216737137-official-shiba.zip` (`1726351394` bytes, `67c9310f...`) from the official `/e/OS` API and SHA-256 sidecar; `/e/OS` lists Pixel 8 (`shiba`) as official and bootloader lockable; the IMG fastboot package's vendor flashing script is never run (S11), so this draft tracks the OTA zip only | [`images.ecloud.global/api/v1/shiba/official`](https://images.ecloud.global/api/v1/shiba/official), [`SHA-256 sidecar`](https://images.ecloud.global/official/shiba/e-4.5.2-a15-20261216737137-official-shiba.zip.sha256sum), & [`doc.e.foundation/devices/shiba`](https://doc.e.foundation/devices/shiba) | `2026-12-20` |
