# Step 2A: wired USB debugging

Make ADB over USB work reliably alongside Wi-Fi debugging before the 10-phone scan.

This step builds on `01_STABILIZE.md`, especially task 4 (`platform-tools` path and process spawning).

## Why
Wi-Fi debugging needs Android 11+ and breaks on first boot or setup wizard. Most users already own a USB cable.

## Existing code (do not rewrite; extend it on `main`)
`parse_adb_devices` marks non-network targets as `UsbAdb`, and `apps/desktop` selects and scans USB targets alongside Wi-Fi.

| Gap | Status on `main` |
|---|---|
| Linux `no permissions` parses as `Unknown("no")` | **Merged (`main`):** Added `DeviceConnectionState::NoPermissions` + udev/plugdev fix banner |
| `authorizing` is unhandled | **Merged (`main`):** Added `DeviceConnectionState::Authorizing` waiting status |
| Screen copy speaks only of wireless | **Merged (`main`):** `ConnectScanScreen` offers USB cable and Wi-Fi cleanly |
| One phone on USB and Wi-Fi appears twice | **Merged (`main`):** In-memory serial deduplication preferring USB without exposing serials |
| Nothing detected gives little help | **Merged (`main`):** Troubleshooting checklist & copyable Linux `plugdev` commands |
| `detect_adb_transport_mode` re-guesses the type | **Merged (`main`):** Deleted heuristic; `transport_mode` passes straight from discovery |

## Rules (Enforced in `main` via `crates/transport` & `apps/desktop`)
- Always target one device with `-s`.
- Never switch a phone into `adb tcpip` mode (`no_write_commands_in_scout` test).
- USB scans use the same read-only allow-list.
- Never install drivers silently.
- When the session ends, remind the user to turn USB debugging off.

## Acceptance criteria
- *(Pass on `main`)* Parser fixtures cover every state including a real `no permissions` line (`crates/probe/src/pairing.rs`).
- *(Pass on `main`)* Unplugging mid-scan returns a clear error with no partial verdict (`crates/probe/src/lib.rs`).
- *(Pass on `main`)* `crates/transport/tests/no_write_commands_in_scout.rs` covers the `-s` USB path and blocks writes / `adb tcpip`.
- `[HARDWARE]` Verify read-only scan over USB on one real phone older than Android 11.
- `[HARDWARE]` Verify one newer real phone connected simultaneously over USB and Wi-Fi merges into a single USB entry in `Connect & Scan`.
- `[HARDWARE]` Verify wired USB discovery and read-only scan end-to-end on both a Linux host and a clean Windows host.
