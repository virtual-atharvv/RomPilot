# Scout report fixtures (Prompt 2 M2 — real reports → redacted fixtures → regression tests)

Drop redacted device reports here as they arrive from hardware gates `V1`–`V5`/`V18`.
`crates/probe/tests/report_fixtures.rs` runs every `*.json` in this directory (plus the legacy
`../android-scout.json`) through the `ScoutReport` parser and redaction assertions in CI.

## Adding a real report

1. Produce the export from the device: desktop **Share Redacted Report** (JSON) or CanIFlash
   **Copy report**. Never hand-craft a "hardware_verified" claim — keep the exported flags as-is.
2. Confirm `"redacted": true` and inspect the file for serials, IMEI/MEID, MAC addresses,
   IPs, account names, and home paths. The test rejects MAC-shaped strings, 15-digit runs
   (IMEI-shaped), and unredacted sensitive property keys — fix by re-exporting redacted,
   not by editing values into believable-looking fakes.
3. Name it `<codename>-<host>-<YYYY-MM-DD>.json` (e.g. `bluejay-linux-2027-01-15.json`).
4. Run `cargo test -p probe --test report_fixtures` locally; it must pass before commit.
5. In the PR, state: device codename + model, Android version, host OS, how the report was
   produced, and that it is a verbatim redacted export (not synthetic). Synthetic seeds are
   named `synthetic-*.json` and must never be described as hardware evidence (R6).

`synthetic-example.json` in this directory is a **synthetic seed** (derived shape, fake device)
that exists so the harness is exercisable before the first real M2 report lands. The same
pattern applies to `../getprop/` dumps (`valid-*.txt` must parse and scrub secrets;
`invalid-*.txt` must fail closed).
