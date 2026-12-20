# ADR 0016: Experimental GSI Flash Path — Design Proposal (Not Yet Implemented)

- **Status:** Proposed (Decision ID `D-016`) — interim fail-closed code implemented (executor refusal + planner gate checks); no GSI flash path exists
- **Date:** 2026-12-20 (Prompt 2 loop, M5 preparation; planner gate checks added 2026-12-20)
- **Decision owner:** Project maintainer

## Context
ADR [`0004`](0004-lineageos-first.md) deferred generic system images to v1.x "behind an explicit warning". Detection shipped earlier (`crates/inspect::ArtifactKind::GsiZip`, trust hard-capped at `L1` Expert-only, `GSI_WARNING`), but **no flash path exists**: the planner executes only recipe-selected typed actions (`crates/executor::first_flight` requires a verified recipe with a `FlashPartition` action), and the frozen `1.0.0` recipe schema has no GSI fields (`additionalProperties: false`). A GSI zip dropped into Drop & Check today is classified and warned about — and cannot be installed by RomPilot at all. That fail-closed state is correct until the design below is implemented behind hardware gates.

Existing primitives this design builds on (all verified in tree):

- `CommandSpec::fastboot_flash_image(target, partition, path, allow_critical_partition)` — generic typed flash. Note: `system` is **not** in `CRITICAL_PARTITIONS_S8`, so the S8 name gate alone would permit a system flash; planner/recipe gating must be the control, not the partition name.
- `CommandSpec::fastboot_flash_vbmeta(..., disable_verity, disable_verification, ...)` — vbmeta-only, flags emitted only when requested.
- `CommandSpec::fastboot_reboot_fastboot` (fastbootd entry), the Lifeline stock-restore engine, `ExecutionJournal`, and the expert-lane typed-confirmation gate (L1 + unlocked + S4 stock on disk).

## Proposal (for M5, after hardware gates)

1. **No recipe-schema change.** GSIs stay recipe-less, inspect-classified artifacts. Guided installs remain impossible for GSIs by construction (guided requires L2/L3 + a signed recipe ROM entry).
2. **Planner gate `validate_gsi_expert_plan`** (new, planner crate): accepts only `ArtifactKind::GsiZip` + Treble-confirmed profile (`ro.treble.enabled=true`) + trust exactly `L1` + verified stock image on disk (S4) + battery/disk preflight + the existing expert typed-confirmation phrase. Rejects: any other partition than `system` (or `system_a`/`system_b` per slot), any relock action (S7), any S8 partition, missing stock.
3. **Typed execution sequence** (journaled, interrupt-safe flags per step): `fastboot reboot fastboot` → flash `system` via `fastboot_flash_image` → optional vbmeta step **only** via `fastboot_flash_vbmeta` with explicit `disable_verity`/`disable_verification` recorded in the journal (never implicit) → boot verification (`sys.boot_completed == "1"`, existing check) → on any failure, automatic Lifeline stock rollback (existing engine).
4. **Simulator parity first:** extend `crates/sim` with a Treble-profile GSI scenario (dry-run shows the exact typed commands + GSI warning; cable-drop fault at the flash step resumes or recovers; zero unrecovered failures) — mirroring the v0.5/v0.6 simulator gates. Simulator success is never hardware evidence (R6).
5. **Hardware gates before any test-build enablement:** reference-device stock restores (`V9`), second-person recovery from the guide (`V12`), clean installs + cable-drop trials (`V10`/`V11`) on at least one Treble device, with journals kept. Until then, planner rejects `GsiZip` execution explicitly in every build profile.

## Alternatives considered

- **Recipe-driven GSI entries** (schema fields for arch/treble/generic): rejected for now — breaks the frozen `1.0.0` contract for a feature with no attested device; revisit only if a multi-device GSI support matrix is actually demanded.
- **Vendor-script execution** (GSI zips' bundled `flash_all`): rejected outright (S11, roadmap §0). Typed actions only.

## Open questions for implementation time

- vbmeta handling per device family: which Treble devices need `--disable-verity --disable-verification` vs an empty vbmeta flash, and how is that recorded without a recipe?
- A/B slot naming (`system_a` vs `system`) across fastbootd implementations; how does the planner confirm the active slot from the profile?
- Dynamic-partition (`super`) GSIs vs raw `system.img` GSIs: scope the first implementation to raw system-image GSIs only.

## Consequences

- Until M5 hardware gates pass, GSIs remain detect-and-warn only — no user-facing flash path, no schema change, default/nightly builds unchanged.
- When implemented, GSIs stay Expert-lane-only forever under this ADR; promoting any GSI to guided would require a new ADR plus Tier A attestation per roadmap §7.

## Interim defense-in-depth (implemented 2026-12-20, pre-M5)

Independent of inspection-time trust caps, both executor gates now refuse `ArtifactKind::GsiZip` explicitly: `validate_guided_inspection_gate` and `validate_expert_lane_prerequisites` in `crates/executor/src/first_flight.rs` (the single choke point used by both Step 5 expert paths). Unit-tested: a GSI `L1` report is refused by both lanes even with every other expert prerequisite satisfied.

The Proposal §2 planner check now also exists as `validate_gsi_expert_plan` in `crates/planner/src/lib.rs`. It is a **pure pre-flight validator**, not an execution path: it requires `GsiZip` + exactly `L1` + Treble (`ro.treble.enabled=true`) + unlocked bootloader + ≥60% battery + the expert typed phrase + a valid verified stock-restore spec (S4) + requested partitions limited to `system`/`vbmeta` (slot variants). It rejects everything else, and passing it does **not** authorize execution — the executor refusals above still stop every GSI. Unit-tested for the happy paths and each rejection (wrong artifact kind, L2 GSI, non-Treble, locked bootloader, low battery, wrong phrase, forbidden/empty partitions).

Flash execution itself remains unimplemented. Wiring the planner check into a plan builder and any simulator scenario stays M5 work behind the hardware gates. A `valid_gsi_system.zip` fuzz seed was also added to `fuzz/corpus/inspect_zip/` (offline seed regression must stay fail-closed).
