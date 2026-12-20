# ADR 0015: Community Attestation Records (Unverified Review Queue)

- **Status:** Accepted (Decision ID `D-015`)
- **Date:** 2026-12-20 (Phase H)
- **Decision owner:** Project maintainer

## Context
Roadmap v1.x lists "community recipe attestation". The frozen `1.0.0` `DeviceRecipe` schema (ADR [`0008`](0008-stable-registry-and-signed-updater.md)) carries only owner-entered `hardware_attestation` booleans (`experimental`, `hardware_attested`, `tested_units`, `notes`) inside the owner-signed recipe. `additionalProperties: false` forbids per-attester identity, outcome, or evidence fields, and relaxing it would break the frozen contract — the same constraint ADR [`0012`](0012-brand-unlock-policy-and-provenance-schema.md) solved for brand policies with a separate strict schema. Roadmap §7 (Tier A entry) additionally requires maintainer/reviewer judgment (`>= 3` clean installs + `1` restore, verifier other than the recipe author where possible) before any recipe may claim hardware attestation.

## Decision
Community attestations are **separate unsigned records** in `registry/attestations/<attestation_id>.json`, strictly validated against `registry/attestation.schema.json` (`additionalProperties: false`, mirror of the brand-policy precedent):

1. **Record shape (`crates/registry::CommunityAttestation`):** `format_version` (`1.x.y`), unique `attestation_id`, `attester` (handle/display name, machine-checked, no shell syntax — S11), optional `attester_key_id` (reserved for a future signing binding; not yet verified), `codename` + `model` (+ optional `sku`), the ROM under test (`rom_project`, `rom_version`, lowercase 64-hex `rom_sha256`), `outcome` (`install_succeeded | restore_succeeded | boot_failed | install_failed_recovered`), `tested_units >= 1`, optional `android_version`, `attested_at` (`YYYY-MM-DD`), free-text `notes`, and a non-empty structured `provenance` array (`{fact, source_url https://, retrieved_at YYYY-MM-DD}` — same lint as brand policies).
2. **Validation mirrors, never relaxes, existing gates:** `lint_attestation_value` + `CommunityAttestation::validate` + `parse_community_attestation_json` + `validate_community_attestations` (duplicate `attestation_id` rejected) in `crates/registry`; `rompilot-signer lint-registry --attestations-dir` counts and lints them; `scripts/validate_registry.py` validates the tree on every PR. Filename must equal `<attestation_id>.json`.
3. **Zero trust effect (deliberate):** attestations are **not** part of the signed registry bundle, are **not** consumed by `crates/verdict`, desktop UI, or `export-pages`, and never set `hardware_attested` or raise a trust level. They are a review queue: a maintainer reads them, then decides (with the physical evidence rules of roadmap §7) whether to update a recipe's `hardware_attestation` in a signed bundle. A signature on an attestation, when signing is added later, will mean only "from this attester" — never "safe" (rule R3).
4. **No fabricated records:** this repository ships the schema, validator, and submission template ([`registry/attestations/README.md`](../../registry/attestations/README.md)) with **zero** attestation records until a real tester submits one. The in-code test fixtures are synthetic and clearly not in `registry/attestations/`.

## Consequences
- Existing `1.0.0` `DeviceRecipe` validation, bundle signing, and verdict behavior are unchanged; attestation lint failures fail CI for the new directory only.
- Contributors gain a machine-checked way to submit hardware test evidence without touching signed data or the write path.
- Future work (not in this ADR): signed attestations (`ArtifactKind` extension), `export-pages` surfacing counts, and a maintainer review checklist for Tier A promotion.
