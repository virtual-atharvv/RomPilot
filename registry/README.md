# RomPilot Device Registry

This directory defines the curated, signed device recipe format consumed by [`crates/registry`](../crates/registry/src/lib.rs).

## Design & Safety Guarantees

- **No forum scraping (product truth):** Only reviewed, signed device recipes are accepted. An unsigned or empty registry fails closed (`SignatureStatus::Unverified` -> `UnknownDevice`).
- **Exact device identity (S1, S2):** Every recipe specifies exact `codename`, `models`, and optional `skus` constraints. Both Android and fastboot checks must agree before flashing.
- **Artifact integrity (S3):** Every `roms` entry carries a lowercase 64-character SHA-256 digest. No file may be flashed unless its SHA-256 matches the signed registry entry.
- **Anti-rollback protection (S6):** Optional `min_anti_rollback` guards against downgrading past the device anti-rollback floor.
- **Typed actions only (S11):** `actions` may only select variants of `RecipeActionKind` (`UnlockGuidance`, `FlashPartition`, `RebootBootloader`, `VerifyBoot`). `recipe.schema.json` sets `additionalProperties: false` so arbitrary shell commands or script fields are rejected by schema validation.

## Files

- [`recipe.schema.json`](recipe.schema.json) — JSON Schema (draft-07) describing the frozen `1.0.0` `DeviceRecipe` contract (`format_version` `1.x.y` or omitted for `v0.x` backwards compatibility; `2.x+` or breaking schema changes fail closed; `"additionalProperties": false`).
- [`brand-policy.schema.json`](brand-policy.schema.json) — JSON Schema (draft-07) describing `1.0.0` `BrandUnlockPolicy` records with per-fact `https://` + `YYYY-MM-DD` provenance (`"additionalProperties": false`, ADR [`0012`](../docs/adr/0012-brand-unlock-policy-and-provenance-schema.md)).
- [`recipes/`](recipes/README.md) — Unsigned `experimental: true` per-device draft recipes (`<codename>.json`) governed by [`recipes/REVIEW_CHECKLIST.md`](recipes/REVIEW_CHECKLIST.md).
- [`brands/`](brands/) — Primary-source brand unlock-policy records (`<brand>.json`, e.g., `samsung.json`, `xiaomi.json`, `huawei.json`, `vivo.json`, `asus.json`).
- [`attestation.schema.json`](attestation.schema.json) + [`attestations/`](attestations/README.md) — Unsigned community hardware-test attestation records (`<attestation_id>.json`, ADR [`0015`](../docs/adr/0015-community-attestation-records.md)). Review-queue data only: never in the signed bundle, never changes verdicts or `hardware_attested`.
- [`../scripts/validate_registry.py`](../scripts/validate_registry.py) — Zero-dependency CI validator for all `recipes/*.json`, `brands/*.json` and `attestations/*.json` files (schemas, S8 critical partitions, S11 shell-token rejection, `experimental: true` default, and provenance).

> **v1.0 GA Stable Registry Contract:**
> - **Wire envelope (`rompilot.registry.v1`):** Ed25519 signature over length-prefixed canonical metadata + `recipes_json` is verified *before* untrusted recipe JSON is parsed (`SignatureStatus::Verified` cannot be deserialized).
> - **Trust policy & anti-rollback:** Production evaluation enforces pinned Ed25519 keys, key revocation lists, monotonic `bundle_version`, RFC 3339 `issued_at`/`expires_at` checks, and `UnsupportedSchemaFormat` refusal if any recipe declares an incompatible `format_version` (`major != 1`).
> - **Zero fake recipes policy:** Unattested recipes must remain marked `"experimental": true, "hardware_attested": false, "tested_units": 0`. Production device recipes stay outside synthetic test fixtures until attested on real hardware.
