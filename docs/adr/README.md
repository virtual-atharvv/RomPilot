# Architecture Decision Records (ADRs)

This directory records key architectural and licensing decisions for RomPilot. Statuses align with [`mind.md`](../../mind.md#decisions).

| ID | Title | Status | ADR |
|---|---|---|---|
| D-001 | Wi-Fi for discovery only; USB for flashing | Accepted (technical constraint) | [0001-wifi-discovery-usb-flashing.md](./0001-wifi-discovery-usb-flashing.md) |
| D-002 | Fail-closed verdicts with inspectable evidence | Proposed | [0002-fail-closed-verdicts-with-evidence.md](./0002-fail-closed-verdicts-with-evidence.md) |
| D-003 | Rust workspace core and Tauri 2 desktop shell | Proposed | [0003-rust-core-and-tauri-2.md](./0003-rust-core-and-tauri-2.md) |
| D-004 | LineageOS first | Proposed | [0004-lineageos-first.md](./0004-lineageos-first.md) |
| D-005 | Adopt GPL-3.0 license | Accepted | [0005-license-gpl-3-0.md](./0005-license-gpl-3-0.md) |
| D-006 | Trust anchoring, TOCTOU staging, and opt-in diagnostics | Accepted | [0006-armor-trust-and-opt-in-diagnostics.md](./0006-armor-trust-and-opt-in-diagnostics.md) |
| D-007 | Offline bilingual i18n (EN/HI), opt-in beta ledger, and incident playbook | Accepted | [0007-bilingual-ui-and-beta-ledger.md](./0007-bilingual-ui-and-beta-ledger.md) |
| D-008 | Stable registry 1.0.0 schema, signed auto-updater, and zero-brick GA gate | Accepted | [0008-stable-registry-and-signed-updater.md](./0008-stable-registry-and-signed-updater.md) |
| D-009 | Audited Ed25519/SHA-256, compiled-in pinned keys, licensed platform-tools, & release isolation | Accepted | [0009-stabilize-audited-crypto-pinned-keys-and-platform-tools.md](./0009-stabilize-audited-crypto-pinned-keys-and-platform-tools.md) |
| D-010 | Discovery over USB or Wi-Fi; flashing over USB only | Accepted (amends D-001) | [0010-wired-usb-and-wifi-discovery-usb-only-flashing.md](./0010-wired-usb-and-wifi-discovery-usb-only-flashing.md) |
| D-011 | Drop-and-check trust levels (L3/L2/L1/L0) and expert lane | Accepted (amends S3) | [0011-drop-and-check-trust-levels-and-expert-lane.md](./0011-drop-and-check-trust-levels-and-expert-lane.md) |
| D-012 | Brand-level unlock policy and per-fact provenance schema extension | Accepted | [0012-brand-unlock-policy-and-provenance-schema.md](./0012-brand-unlock-policy-and-provenance-schema.md) |
| D-013 | Custom signed auto-updater flow and active-flash mutual-exclusion lock | Accepted | [0013-custom-updater-flow-and-flash-lock.md](./0013-custom-updater-flow-and-flash-lock.md) |
| D-014 | LineageOS wiki licensing boundary, Android Scout distribution, and pre-1.0 owner gates | Accepted | [0014-lineage-wiki-licence-and-scout-distribution.md](./0014-lineage-wiki-licence-and-scout-distribution.md) |
| D-015 | Community attestation records as unsigned review queue (no trust effect) | Accepted | [0015-community-attestation-records.md](./0015-community-attestation-records.md) |
| D-016 | Experimental GSI flash path design (detection-only until M5 hardware gates) | Proposed | [0016-gsi-experimental-flash-design.md](./0016-gsi-experimental-flash-design.md) |
