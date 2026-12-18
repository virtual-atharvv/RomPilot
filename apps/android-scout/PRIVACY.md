# CanIFlash (RomPilot Android Scout) — Privacy Statement

**Package ID:** `dev.rompilot.scout`  
**Source:** [`apps/android-scout`](README.md)  
**App Licence:** `GPL-3.0-only` | **Device List (`assets/devices.tsv`) Licence:** `CC BY-SA 3.0` (derived from [LineageOS/lineage_wiki](https://github.com/LineageOS/lineage_wiki))

---

## 1. Zero Permissions & Strictly Offline Operation

- **Zero Android permissions:** [`AndroidManifest.xml`](AndroidManifest.xml) declares **no** `<uses-permission>` entries (no `INTERNET`, no `READ_PHONE_STATE`, no `ACCESS_FINE_LOCATION`, no `BLUETOOTH`, and no storage permissions).
- **Backup disabled:** `android:allowBackup="false"` prevents Android cloud/ADB backup of app state.
- **No network traffic:** The app contains no HTTP client, no analytics or crash-reporting SDKs, no telemetry, and no advertising libraries.
- **Explicit user-triggered browser link only:** Tapping **Open official guide** issues an Android `ACTION_VIEW` intent to open the matching public LineageOS wiki page (`https://wiki.lineageos.org/devices/<slug>/`) in your browser. Nothing is opened or fetched in the background.
- **Strictly read-only:** `CanIFlash` cannot unlock, flash, wipe, or modify partitions on your phone.

---

## 2. What the App Reads Locally

All inspection happens locally on the phone (`MainActivity.java` + `Scan.java`):

1. **Public Android APIs:** `Build.DEVICE`, `Build.MODEL`, `Build.MANUFACTURER`, `Build.BRAND`, `Build.VERSION.RELEASE`, `Build.VERSION.SECURITY_PATCH`, `Build.SUPPORTED_ABIS[0]`, and battery percentage from `Intent.ACTION_BATTERY_CHANGED`.
2. **Allowlisted read-only system properties (`/system/bin/getprop`):** Filtered strictly to the 18 non-identifying keys in `Scan.PROPS`:
   - `ro.product.device`, `ro.product.vendor.device`, `ro.build.product`, `ro.product.model`
   - `ro.boot.hardware.sku`, `ro.build.version.release`, `ro.build.version.security_patch`, `ro.build.version.oneui`
   - `ro.boot.flash.locked`, `ro.build.ab_update`, `ro.product.manufacturer`, `ro.product.brand`, `ro.product.cpu.abi`
   - `ro.boot.verifiedbootstate`, `ro.boot.dynamic_partitions`, `ro.treble.enabled`
   - `ro.oem_unlock_supported`, `sys.oem_unlock_allowed`
3. **Throwaway hardware key-attestation check:** Creates an ephemeral `AndroidKeyStore` EC keypair (`alias = "scout-attest"`), reads the key-attestation extension (`OID 1.3.6.1.4.1.11129.2.1.17`) to check bootloader lock status, and **immediately deletes** the key entry (`store.deleteEntry(alias)`). *(Note: the attestation certificate chain is not verified, so a rooted device could spoof this value.)*

---

## 3. What Is Never Collected or Exported

`CanIFlash` **never** reads, stores, or exports:

- Hardware serial numbers (`ro.serialno`, `ro.boot.serialno`)
- IMEI, MEID, IMSI, ICCID, or phone numbers
- Wi-Fi / Bluetooth MAC addresses or local IP addresses
- Signed-in Google/user accounts, contacts, messages, or installed app lists

---

## 4. Report Sharing & `rompilot.scout.v1` Schema

Nothing leaves the app unless you explicitly tap **Copy report** or **Share redacted report**:

- Exported JSON conforms to `rompilot.scout.v1` (`redacted: true`, `hardware_verified: false`, `read_only_verified: true`, `transport_mode: "Unknown"`).
- On-device reports can be imported offline into the RomPilot desktop app (**1. Connect & Scan -> Option 3**), which re-scrubs inputs and evaluates compatibility fail-closed.
