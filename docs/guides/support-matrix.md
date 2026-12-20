# RomPilot Support Matrix — DRAFT (Prompt 2 M6 preparation)

> **Status: draft. Tier A is empty.** Per the roadmap GA rule (§7), RomPilot may claim support
> only for Tier A rows. Today **no device qualifies for Tier A**, so the supported list is
> empty and nothing below Tier A may be marketed as "supported". This draft exists so the
> published matrix at M6/M7 is a promotion of proven rows, never a relabelling of drafts.

## Tier definitions (roadmap §7)

| Tier | Meaning | Install |
|---|---|---|
| A Attested | Signed recipe, official ROM at L2/L3, hardware attestation | Guided |
| B Experimental | Recipe exists, not attested | Verdict only; Expert lane in a test build |
| C Known blocked | Maker or carrier blocks unlocking | None; reason and source shown |
| D Unknown | Cannot be identified with certainty | Refuse |

**Entry to Tier A (all required):** signed recipe; ≥3 consecutive clean installs and 1 restore
on the exact model; verified by someone other than the recipe author where possible; stock
image and anti-rollback data recorded.

## Tier A — Attested

| Codename | Model | ROM | Attested units | Verified by |
|---|---|---|---|---|
| _(none)_ | — | — | — | — |

## Tier B — Experimental (unsigned drafts, `hardware_attested: false`, `tested_units: 0`)

| Codename | Model(s) | ROM project (draft records) | Family |
|---|---|---|---|
| `bluejay` | Pixel 6a | LineageOS 24.0 | Pixel |
| `panther` | Pixel 7 | crDroid 13.1 | Pixel |
| `shiba` | Pixel 8 | /e/OS 4.5.2 | Pixel |
| `lynx` | Pixel 7a | LineageOS 24.0 | Pixel |
| `dubai` | Motorola (XT2203-1) | LineageOS 24.0 | Motorola |
| `kebab` | OnePlus 8T family | LineageOS 24.0 | OnePlus (global) |
| `lemonade` | OnePlus 9 family (LE2110/11/13/15; LE2117 excluded) | LineageOS 24.0 | OnePlus (global) |
| `cupid` | Xiaomi 12 (2201123C/G) | LineageOS 24.0 | Xiaomi (approval-gated) |

Drafts live in [`registry/recipes/`](../../registry/recipes/README.md) with per-fact
primary-source provenance. Tier B never enables a guided install (rule R4).

## Tier C — Known blocked / approval-gated (from `registry/brands/`)

| Brand | Status | Unlock route |
|---|---|---|
| Samsung | `never_supported` | None recorded (One UI 8+ reports; see brand record provenance) |
| Huawei | `discontinued` | Vendor tool discontinued |
| vivo | `never_supported` | None |
| ASUS | `discontinued` | Vendor tool discontinued |
| Xiaomi | `restricted_approval` | Community approval wait + Mi Unlock (guided prerequisite, never bypassed); `cupid` draft is Tier B |

Carrier-locked variants of Tier B devices are refused per-recipe `variant_constraints`
(blocked carriers/projects) in the verdict engine (S2/S10).

## Tier D — Unknown

Any device not matching a signed recipe exactly (codename + model + SKU, in Android **and**
fastboot) is refused (`UnknownDevice`). Unknown means refuse (S1) — there is no partial credit.

## Device lab needed to populate Tier A

Reference Pixel (carrier-free, unlockable, official LineageOS — `bluejay` draft), one phone
per extra family (`kebab`, `dubai`, `cupid`), a phone older than Android 11, Windows/Linux/macOS
hosts. Never a daily phone. Hardware gates `V9`–`V13` in `docs/BUILD_README.md` §6 track this.
