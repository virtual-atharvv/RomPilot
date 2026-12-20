# Community attestations — submission guide

Community hardware-test records live here, one `<attestation_id>.json` per record, strictly validated against [`../attestation.schema.json`](../attestation.schema.json) (ADR [`0015`](../../docs/adr/0015-community-attestation-records.md)).

**What an attestation is:** an unsigned, unverified report that a named tester ran a specific ROM build (identified by SHA-256) on a specific device and observed an outcome. It is a **review queue**, nothing more:

- Attestations are **not** inside the signed registry bundle,
- they never change a verdict, trust level, or `hardware_attested` flag,
- and a maintainer still applies the Tier A entry rules (roadmap §7: ≥3 clean installs + 1 restore, verifier other than the author where possible) before any recipe claims hardware attestation.

Never present an attestation (or a future signature on one) as "RomPilot says this is safe" — it only ever means "this tester reports this result".

## Submitting

1. Copy the template below into `<attestation_id>.json` (unique `[A-Za-z0-9._-]+` id; the filename must match).
2. Fill every required field truthfully from your own test. `tested_units >= 1` is required — a record with zero tested units is rejected.
3. `provenance` needs at least one `{fact, source_url, retrieved_at}` entry per claim: an `https://` link to primary evidence (official install guide, your public test log/report, …) plus the `YYYY-MM-DD` retrieval date. No shell syntax anywhere (S11) — records are data, never commands.
4. Validate locally before opening a PR:
   ```bash
   python3 scripts/validate_registry.py
   cargo run -q -p rompilot-signer -- lint-registry --attestations-dir registry/attestations
   ```
5. Open a PR titled `attestation(<codename>): <attestation_id>` describing the hardware, firmware, and outcome in your own words. A maintainer reviews; merging a record does **not** promote the recipe.

## Template (example values only — replace all of them)

```json
{
  "format_version": "1.0.0",
  "attestation_id": "your-handle-bluejay-install-2026-01-01",
  "attester": "your-handle",
  "codename": "bluejay",
  "model": "Pixel 6a",
  "sku": "GX7AS",
  "rom_project": "LineageOS",
  "rom_version": "24.0",
  "rom_sha256": "<64 lowercase hex chars of the exact zip you tested>",
  "outcome": "install_succeeded",
  "tested_units": 1,
  "android_version": "17",
  "attested_at": "2026-01-01",
  "notes": "Clean install following the official guide; stock image kept on disk first.",
  "provenance": [
    {
      "fact": "Official LineageOS install guide for bluejay followed step by step",
      "source_url": "https://wiki.lineageos.org/devices/bluejay/install",
      "retrieved_at": "2026-01-01"
    }
  ]
}
```

There are intentionally **zero** attestation records in this directory today: the schema and validators ship first; the first real record comes from a real test on real hardware.
