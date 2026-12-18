# ADR 0012: Brand-Level Unlock Policy & Per-Fact Provenance Schema Extension

- **Status:** Proposed (Decision ID `D-012`)
- **Date:** 2026-12-18
- **Decision owner:** Project maintainer

## Context
During Task T4 of [`docs/next`](../next/02_FIRST_REAL_PHONE.md), we inspected whether [`registry/recipe.schema.json`](../../registry/recipe.schema.json) (`1.0.0`, frozen under ADR [`0008`](0008-stable-registry-and-signed-updater.md)) can encode brand-level bootloader unlock policies (**Samsung One UI 8+**, **Xiaomi HyperOS approval**, **Huawei**, **vivo**, **ASUS**) as well as machine-readable per-fact source provenance (`url`, `retrieved_at`).

Four structural constraints in `registry/recipe.schema.json` prevent holding these records inside `1.0.0` `DeviceRecipe` files:
1. **`additionalProperties: false` across `DeviceRecipe`, `unlock_policy`, `roms`, and `hardware_attestation`:** No structured `sources[]` (`url`, `retrieved_at`, `fact`) fields can be added to a valid `1.0.0` recipe.
2. **Per-device required fields:** Every object requires `codename` (regex), `models` (`minItems: 1`), `skus`, `roms`, and `actions` (`minItems: 1` from `["UnlockGuidance", "FlashPartition", "RebootBootloader", "VerifyBoot"]`). A brand-level policy that covers all post-One UI 8 Samsung devices or permanently blocked brands (`Huawei`, `vivo`, `ASUS`) has no single `codename`, `roms[]`, or flashable action sequence.
3. **Closed `family` enum:** Limited to `["pixel", "motorola", "one_plus_global"]`. Cannot represent `samsung`, `xiaomi`, `huawei`, `vivo`, or `asus`.
4. **Closed `unlock_method` enum:** Limited to `["fastboot_flashing_unlock", "motorola_oem_unlock_key"]`. Cannot represent account/app-gated approval (`xiaomi_hyperos_community`), legacy OEM toggles (`fastboot_oem_unlock`), Odin/One UI lockdowns, or permanently discontinued/locked ecosystems.

## Primary-Source Brand Unlock Findings (Retrieved `2026-12-18` UTC)
Only facts verified from primary/vendor documentation are summarized below:

1. **Samsung (One UI 8+ / Android 16+):**
   - Policy shape: Vendor community reports confirm that Samsung removed/disabled the `OEM Unlocking` toggle in Developer Options starting on **One UI 8** (with Knox hardware security state enforcement) — breaking custom flashing on updated One UI 8+ models vs older prior OS states, without a public reinstatement roadmap.
   - Checked sources: [`community.samsung.com/.../bootloader-locked-on-one-ui-8/eu_14155559`](https://community.samsung.com/uk/conversations/other-smartphones/bootloader-locked-on-one-ui-8/eu_14155559), [`docs.samsungknox.com/admin/knox-platform-for-enterprise/`](https://docs.samsungknox.com/admin/knox-platform-for-enterprise/).
2. **Xiaomi (HyperOS approval program):**
   - Policy shape: Requires **Xiaomi Community app** (`Global` region) application subject to daily Beijing-time (`GMT+8`) quotas, Mi Account age requirement (`>= 30` days), mobile-data SIM account binding (`Developer options -> Device unlock status`), per-account annual unlock limits, and **Mi Unlock Tool** on PC (`Wipes data`; OTAs may stop once unlocked).
   - Checked sources: [`new.c.mi.com/global/post/710306`](https://new.c.mi.com/global/post/710306), [`trust.mi.com/`](https://trust.mi.com/) (note `c.mi.com` post returned HTTP `403` to direct scripted HTTP requests; rule outline verified via official `mi.com` search index & portal resolution).
3. **Huawei:**
   - Policy shape: **Permanently discontinued.** Huawei halted official bootloader unlock code generation for new launches on **May 24, 2018** and shut down the legacy code portal in July 2018. Under invariant **S10**, RomPilot refuses paid/exploit workarounds (`UnlockBlocked`).
   - Checked sources: [`consumer.huawei.com/en/community/details/Unlock-HUAWEI-bootloader/topicId-153194/`](https://consumer.huawei.com/en/community/details/Unlock-HUAWEI-bootloader/topicId-153194/), [`consumer.huawei.com/en/community/details/topicId-144381/`](https://consumer.huawei.com/en/community/details/topicId-144381/).
4. **vivo (including iQOO):**
   - Policy shape: **No public unlock program.** Vendor consumer support maintains a closed bootloader ecosystem with no official portal, unlock key request, or public fastboot unlock command (`UnlockBlocked` under **S10**).
   - Checked sources: [`vivo.com/en/support`](https://www.vivo.com/en/support), [`source.android.com/docs/core/architecture/bootloader/locking_unlocking`](https://source.android.com/docs/core/architecture/bootloader/locking_unlocking).
5. **ASUS (Zenfone & ROG Phone):**
   - Policy shape: **Officially discontinued.** Official ASUS Zentalk announcement confirms bootloader Unlock Device Tool discontinuation for EOL products and absence of unlock tools on 2024+ models (`UnlockBlocked` under **S10**).
   - Checked source: [`zentalk.asus.com/t5/zenfone-10/release-bootloader-unlock-tool-discontinuation-products-eol/td-p/500937`](https://zentalk.asus.com/t5/zenfone-10/release-bootloader-unlock-tool-discontinuation-products-eol/td-p/500937) (returned HTTP `403` to non-browser HTTP on `2026-12-18`; canonical Zentalk announcement URL resolved from search index).

## Decision (Proposed — Stop Here Until Approved)
Do **not** relax `"additionalProperties": false` or alter `DeviceRecipe` `1.0.0` validation rules in place (which would risk backwards compatibility under ADR `0008`). Instead, propose a separate additive schema artifact for future implementation when hardware testing justifies opening brand-policy support:

1. **`registry/brand-policy.schema.json` (`format_version: "1.0.0"`):**
   - Keyed by `vendor` / `brand` (`samsung`, `xiaomi`, `huawei`, `vivo`, `asus`, `google`, `motorola`, `oneplus`, etc.) rather than device `codename`.
   - Carries:
     - `policy_status`: `allowed | restricted_approval | discontinued | never_supported`
     - `scope_condition`: structured OS / launch-date predicate (e.g., `os_family: "One UI"`, `min_major: 8`, `cutoff_launch_date: "2018-05-24"`)
     - `requirements`: explicit boolean/integer constraints (`vendor_app_quota`, `min_account_age_days`, `wait_hours`, `annual_device_limit`, `carrier_variants_excluded`)
     - `provenance`: required array of `{ "fact": string, "source_url": string (https://), "retrieved_at": date (YYYY-MM-DD), "retrieval_note"?: string }`
2. **Optional `1.1.0` additive extension to `registry/recipe.schema.json` (future):**
   - Add optional `provenance` array (`{ fact, source_url, retrieved_at }`) and optional `unlock_command_hint` (`fastboot flashing unlock | fastboot oem unlock | motorola_key | vendor_tool | none`) while preserving strict `1.0.0` recipe parsing in `crates/registry`.

## Consequences
- No code, enum, or schema changes are applied now; existing `crates/registry` and `crates/verdict` fail-closed guarantees remain untouched.
- Unsigned drafts under [`registry/recipes/`](../../registry/recipes/README.md) cover only the three unlockable families currently modeled in `1.0.0` (`pixel`, `motorola`, `one_plus_global`), while brand-wide restrictions stay documented here until ADR `0012` is accepted and scheduled.
