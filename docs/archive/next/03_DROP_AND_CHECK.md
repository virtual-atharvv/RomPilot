# Step 3: drop and check

The user drags ROM files into the app. RomPilot says whether they fit this phone, why, and what it could **not** confirm. This works without flashing and is the product's wedge.

A file check can show that a file **says** it is for your phone and matches a published hash. It cannot prove an unknown ROM is free of malware.

## Trust levels (Implemented on `main` — ADR [`0011`](../../adr/0011-drop-and-check-trust-levels-and-expert-lane.md), S3 amended)
| Level | Meaning | May flash? |
|---|---|---|
| L3 Verified | Matches the signed registry, or a project signature checked against a pinned key | Guided |
| L2 Source-matched | Matches the hash the official source publishes over HTTPS | Guided, with source shown |
| L1 Fits, unknown origin | Device metadata matches; nothing vouches for the file | Expert lane only |
| L0 Refused | Wrong device, unreadable, ambiguous or dangerous | Never, no override |

**Expert lane guardrails (`crates/executor/src/step5.rs`, `Step5FlashScreen`):** Requires unlocked bootloader, verified stock restore image on disk, plain full-access warning, `'I ACCEPT UNVERIFIED ROM RISK'` typed confirmation, S8 exclusion of bootloader/modem/EFS/persist/partition-table writes, and no automatic execution.

## Implementation status on `main`
- `crates/inspect`: Pure parser for OTA zip (`metadata` + `payload_properties.txt` + whole-file structure), Fastboot zip (`android-info.txt`), legacy `updater-script` AST (never executed, detects `flash_all` scripts), bare `.img` header/AVB0 inspection, and Whole-Set ROM + companion add-on coherency (`DropCheckScreen`).
- Private `0700` read-only single-pass `VerifiedFlashStage` hashing & inspection (`crates/vault`), plus bilingual 5-row scorecard and `<FILE>`-redacted shareable report.

## Acceptance criteria
- *(Pass on `main`)* `25` corpus cases (`crates/inspect/tests/corpus.rs`) covering real and hostile files pass with zero wrong-device files passing.
- *(Pass on `main`)* Zip bomb, path traversal, symlink, truncated archive, and edited-metadata cases are refused (`L0`).
- *(Pass on `main`)* Deterministic byte-mutation fuzzing confirms an edited ROM with valid metadata resolves to `L1`, never `L2` or `L3`.
- `[VALIDATION]` Validate `Drop & Check` against `30` real user-supplied files during the hand-check validation sprint (`docs/validation/file-check-tracker.csv`) and record any misclassified metadata edge cases.
