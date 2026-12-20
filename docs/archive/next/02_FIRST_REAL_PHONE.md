# Step 2: first real phones

Simulators only prove the code agrees with our own assumptions. This step tests the assumptions.

## Progress on `main`
- **Physical scans:** `2/10` devices read-only scanned on Linux (`SM-T225`/`gta7lite` Samsung Galaxy Tab A7 Lite on Android 14 via USB, PR `#29`; realme `RMX5030` on Android 16 via USB, PR `#39`).
- **Software deliverables merged on `main`:** Shareable redacted `ScoutReport` with preview (`PR #29`), `CanIFlash` Android Scout JSON/Markdown import (`PR #50`, `PR #59`), offline `getprop` redactor (`crates/probe`), and `4` unsigned `experimental: true` draft recipes in [`registry/recipes/`](../../../registry/recipes/README.md) (`bluejay`, `dubai`, `kebab`, `cupid`) from primary sources (`2026-12-18`).

## Open Actions & Capture Template
```bash
sudo apt install -y adb fastboot
adb shell getprop | sed -E 's/^(\[[^]]*(serial|imei|meid|mac)[^]]*\]: \[).*\]$/\1REDACTED]/I' > fixture.txt
```
Read any captured file yourself before committing; a filter can miss identifiers.

- `[HARDWARE]` Consent-scan 8 more physical phones across at least 4 distinct brands (`10/10` total) using read-only Scout or `CanIFlash` and commit redacted fixtures with regression tests confirming codename and model accuracy and zero write commands in logs.
- `[OWNER]` Acquire one spare, carrier-free, unlockable reference phone (never a daily phone) and verify its current firmware and anti-rollback state before unlocking.
- `[OWNER]` Once production keys are pinned (`01_STABILIZE.md` Task 3), sign the verified reference-phone recipe offline with `rompilot-signer sign-registry`.

## Acceptance criteria
- `[HARDWARE]` Complete all `10/10` physical read-only scans (`8` remaining across `>= 4` brands) with zero write commands observed in transport logs and accurate codename/model on every phone.
- *(Pass on `main` for SM-T225)* Parser fix (`parse_mdns_services` Debian `adb 34.0.5` header) backed by physical regression fixture (`crates/probe`).
- `[HARDWARE]` Scan the physical reference phone against the offline production-signed recipe bundle and verify it returns the exact expected verdict (`Supported` or `NeedsPrerequisite`).
