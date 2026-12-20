# RomPilot User Guide (English)

> [!IMPORTANT]
> **Pre-alpha notice (`0` physical flashes executed):** Default and `Nightly` desktop builds keep all device-write, unlock, and flashing commands **strictly disabled (`real_flash_enabled: false` — "Writes Disabled (Nightly Safe)")**. You can safely connect your phone for a read-only Scout scan, install Google `platform-tools`, browse official ROM sources, and inspect local ROM files with **Drop & Check** without modifying your phone. Production registry signing keys are also unprovisioned right now, so registry bundle checks fail closed as `UnknownDevice` until the owner completes the offline key ceremony.

This guide takes you from downloading RomPilot to reading your device scan, Drop & Check trust tier, and compatibility verdict — and explains how to troubleshoot USB/Wi-Fi issues and protect your data.

---

## 1. Download RomPilot & Verify `SHA256SUMS`

1. Download the installer for your computer from the official GitHub repository:
   - Tagged releases: <https://github.com/virtual-atharvv/RomPilot/releases>
   - Automated `Nightly` pre-releases (write-disabled): <https://github.com/virtual-atharvv/RomPilot/releases/tag/nightly>
   - Also download the `SHA256SUMS` file from the same release page.
2. **Verify the `SHA-256` checksum before opening the installer:**
   - **Linux:**
     ```bash
     sha256sum -c SHA256SUMS --ignore-missing
     ```
   - **macOS:**
     ```bash
     shasum -a 256 -c SHA256SUMS --ignore-missing
     ```
   - **Windows (PowerShell):**
     ```powershell
     Get-FileHash .\RomPilot-nightly-windows-setup.exe -Algorithm SHA256
     ```
     Compare the printed 64-character hash character-for-character against the matching filename inside `SHA256SUMS` (if the hashes do not match, delete the file and re-download).
3. **Optional stronger verification (GitHub Build Provenance & release signatures):**
   ```bash
   gh attestation verify <downloaded-installer-filename> --owner virtual-atharvv
   ```
   If `SHA256SUMS.sig` and `ROMPILOT-RELEASE-PUBKEY.pem` are published on a tagged release:
   ```bash
   openssl pkeyutl -verify -pubin -inkey ROMPILOT-RELEASE-PUBKEY.pem \
     -rawin -in SHA256SUMS -sigfile SHA256SUMS.sig
   ```
4. **Windows SmartScreen / macOS Gatekeeper notice:**
   - Unsigned `Nightly` and pre-release builds trigger Windows SmartScreen (*"Windows protected your PC"*, *Unknown publisher*) or macOS Gatekeeper warnings. Even newly signed Windows certificates show SmartScreen prompts while reputation builds. **Only** continue past a SmartScreen warning after confirming your `SHA256SUMS` hash and GitHub attestation match.
   - Step-by-step, per-OS instructions (and what *not* to disable) are in [`install-notes-unsigned.md`](install-notes-unsigned.md).

---

## 2. First Run: Accept `platform-tools` Licence & Download

Google's Android SDK Terms (§3.4) prohibit third-party apps from bundling `adb` and `fastboot` binaries inside their own installers. Instead, RomPilot fetches the official Google package for you safely on first run:

1. Open RomPilot and go to **1. Connect & Scan**.
2. In the **Google Android SDK Platform-Tools (r37.0.3)** banner at the top:
   - Review Google's Android SDK Terms (<https://developer.android.com/studio/terms>).
   - Tick the checkbox confirming you accept Google's Android SDK License terms.
   - Click **Download & Verify Google Platform-Tools (r37.0.3)**.
3. RomPilot downloads the pinned `r37.0.3` zip over HTTPS directly from `dl.google.com`, verifies the exact byte size and `SHA-256` before extracting, blocks symlinks and path traversal, and stores `adb` and `fastboot` inside its private app data directory. It never runs ambient `adb` binaries from your current working folder.
4. Once complete, the status pill changes to **Platform-Tools (37.0.3): Installed & Verified**, and automatic 2-second device polling begins.

---

## 3. Connect Your Phone (USB Cable or Wi-Fi)

Choose the connection method that fits your phone. **You do not need Wi-Fi if you have a USB data cable, and you will always need a USB cable later for bootloader (`fastboot`) actions.**

### Option A: Connect with a USB Cable (Works on `< Android 11` and Android 11+)

1. On your phone, open **Settings -> About phone** and tap **Build number** 7 times until Developer options are enabled.
2. Open **Settings -> System -> Developer options** (or **Additional settings -> Developer options** depending on brand) and turn on **USB debugging**.
3. Plug the phone directly into a USB port on your computer using a **USB data cable** (avoid unpowered USB hubs and charge-only cables).
4. Unlock your phone screen. When the **"Allow USB debugging?"** prompt appears, tap **Allow**.
5. If your phone is connected over both USB and Wi-Fi at the same time, RomPilot deduplicates the two entries automatically and prefers the **USB** connection.

### Option B: Connect over Wi-Fi (`Android 11+` Only)

> Wireless debugging runs only inside booted Android and is strictly for read-only scanning. Bootloader unlocking and flashing always happen outside Android over a **USB cable**.

1. Put your phone and computer on the same Wi-Fi network (home/hotspot network without AP/client isolation).
2. On your phone (`Android 11+`), open **Developer options -> Wireless debugging** and turn it on.
3. Choose one of the two pairing methods in RomPilot under **Option 2: Connect over Wi-Fi (Android 11+ QR & Pairing Code)**:
   - **Pair by QR Code:** Click **Generate Pairing QR**, tap **Pair device with QR code** on your phone to scan it, then click **Find & Pair QR Phone**.
   - **Pair with 6-Digit Code:** Tap **Pair device with pairing code** on your phone, enter the shown `IP:port` and 6-digit code in RomPilot (optionally add the main Wireless debugging `Connect IP:port` if mDNS auto-connect fails), and click **Pair with Code**.

### Option C: Zero-Cable / Offline Alternatives

- **On-device Android Scout (`CanIFlash`):** Install `CanIFlash` (`apps/android-scout`), tap **Copy report** or **Share redacted report**, and paste or load the output under **Option 3: Import On-Device Android Scout Report (CanIFlash / JSON)** in RomPilot.
- **Raw `getprop` dump:** Paste output from `adb shell getprop` under **Option 4: Paste Raw adb shell getprop Dump**. RomPilot extracts allowlisted device fields locally and strips serials, IMEIs, MACs, and build IDs.

> [!TIP]
> **Session hygiene:** When you finish scanning, turn **USB debugging** and **Wireless debugging** off in your phone's Developer options.

---

## 4. Run a Read-Only Scout Scan

1. Watch **Live Device Polling (Every 2s)** in **1. Connect & Scan**. Select your connected device when its badge shows **Device** (ready).
2. Click **Scan Selected Device**.
   - RomPilot targets only your chosen device using `-s` and runs strictly read-only `getprop` / battery queries. It never enables `adb tcpip`, never installs hidden drivers, and executes **zero** write commands.
3. Optional bootloader probe: If you booted your phone into bootloader (`fastboot`) mode over USB, click **Inspect USB Bootloader (Read-Only)** to read `product` codename, `unlocked` state, active slot, and anti-rollback index (`S2`, `S6`).
4. Review the **Redacted Scout Report** card:
   - Check `Read-Only Verified: Yes`, **Codename**, **Model**, **SKU**, **Android / Security Patch**, **Bootloader Unlocked**, and **Battery / A/B Slots**.
   - Need help in a forum or issue tracker? Click **Share Redacted Report** to copy or download a Markdown summary with hardware serials, IMEIs, MACs, LAN IP addresses, and OS home paths automatically scrubbed.

---

## 5. Find Official Builds & Inspect Files with Drop & Check (`L3` / `L2` / `L1` / `L0`)

### Browse Official ROM Sources (**2. ROM Sources**)

1. Open **2. ROM Sources**. Your scanned codename fills in automatically.
2. Click **Search Official ROM Sources** to query allowlisted official HTTPS feeds (LineageOS, crDroid, `/e/OS`, and Pixel GrapheneOS/CalyxOS links). Failing feeds always show cleanly as `Unavailable` (never falsely claiming "no ROM exists").
3. **Telegram builds:**
   - **Path A:** If you downloaded a ROM in your own Telegram app, drop that local file directly into **3. Drop & Check**. RomPilot never scrapes Telegram channels (`t.me/s/`).
   - **Path B:** If a maintainer provides a signed `rompilot.json` manifest, verify it against pinned publisher keys. Even when valid, RomPilot renders the badge **`Signed by <publisher> — NOT vouched safe`** (a publisher signature proves origin only, not device safety).

### Inspect a Local ROM, Fastboot Zip, Recovery, or Image (**3. Drop & Check**)

1. Open **3. Drop & Check**. Choose **Scanned Phone Target** (recommended after scanning) or **Offline Target (No Phone Attached)** to check metadata against a manually typed codename.
2. Drag and drop your local `.zip` or `.img` onto the dropzone, or enter its file path.
   - Optional (needed to reach `L2`): paste the **Official HTTPS Source URL** and **Official Expected SHA-256** (64 hex chars).
   - Optional **Companion Add-On / Recovery Set Check**: expand this section if you also plan to flash GApps, firmware, kernel, or recovery `.img`/`.zip` alongside the ROM. Both files must pass together (`Whole Set Coherent`).
3. Click **Stage & Inspect Local File (Read-Only)**. RomPilot copies the file into a private `0700` read-only staging location, computes a single-pass `SHA-256`, enforces zip-bomb / path-traversal / symlink limits, and assigns one of four trust tiers:

| Trust Tier | Meaning | Flashing Eligibility |
|---|---|---|
| **`L3 Verified`** | Matches a signed RomPilot registry entry or pinned project signature | **Guided lane allowed** (once production keys & hardware gates are enabled) |
| **`L2 Source-matched`** | Exact staged `SHA-256` matches an official HTTPS-published source hash | **Guided lane allowed** (with official source shown) |
| **`L1 Fits, unknown origin`** | Device metadata matches your phone, but no verified signature or official HTTPS hash vouches for the bytes (includes community/Telegram builds or edited zips) | **Expert lane only** — blocked in guided installs; carries a full-access privacy warning |
| **`L0 Refused`** | Wrong codename/model, incoherent companion add-on/recovery, bare `.img` without L2/L3 hash, zip bomb, path traversal, symlink, or unreadable archive | **Never allowed — no override** |

> [!WARNING]
> **Honest limit of file inspection:** A file check can show that a file *says* it is for your phone and matches a published hash. It cannot prove an unknown ROM is free of malware.

---

## 6. Read Your Compatibility Verdict (**4. Trust & Verify**)

Open **4. Trust & Verify** to inspect your overall device verdict and local verification tools:

| Verdict | What It Means | What To Do Next |
|---|---|---|
| **`Supported`** | A maintained, signed registry recipe exists and the phone meets prerequisites | Review recipe details (available once production keys & hardware attestation are complete) |
| **`NeedsPrerequisite`** | Unlocking/flashing is possible only after a required step (OEM unlock, vendor approval wait, firmware update, or charging >= 60%) | Complete the listed prerequisite steps first |
| **`UnlockBlocked`** | The phone maker or carrier variant blocks bootloader unlocking (e.g., Samsung One UI 8+, Huawei/Honor/vivo/ASUS, or locked carrier SKUs) | **Stop.** Do not attempt exploits or forced flashes |
| **`NoVerifiedRom`** | Bootloader may be unlockable, but no verified ROM in the registry meets RomPilot's safety bar | **Stop** (or inspect official sources offline via Drop & Check without flashing in default builds) |
| **`UnknownDevice`** | RomPilot cannot identify the phone with certainty, or production pinned keys are not provisioned yet | **Stop.** Nothing is written |

You can also run **Verify Local ROM / Stock Restore SHA-256** or export a redacted **Public Codename Readiness Page (`.md`)** from this tab.

---

## 7. Troubleshooting USB, Wi-Fi & Drivers

### Charging-only vs. Data USB Cables
- **Symptom:** The phone charges when plugged in, the lock screen does not show a USB debugging prompt, and `adb devices` lists nothing.
- **Fix:** Many bundled charging cables only connect power wires (`5V` / `GND`) and omit data wires (`D+` / `D-`). Switch to a verified **USB data cable** (or OEM data cable), avoid USB-C hubs/front-panel extension ports, and plug directly into a rear/main PC USB port. Check the phone notification shade and ensure USB mode is not blocked by a USB-restricted mode.

### Linux USB Permissions (`no permissions` / `udev` & `plugdev`)
- **Symptom:** RomPilot shows **Linux USB permission required (`no permissions`)**.
- **Fix:** Install the Android `udev` rules for your distribution, grant your normal user access to the device, and restart the ADB server. Run `adb` as your normal user — never with `sudo` or as root.
- **Debian / Ubuntu** (`android-sdk-platform-tools-common`, group `plugdev`):
  ```bash
  sudo apt install -y android-sdk-platform-tools-common
  sudo usermod -aG plugdev "$USER"
  # Log out and log back in for the new group membership to apply, then run:
  adb kill-server && adb devices
  ```
- **Fedora 42+** (`android-tools`; `systemd-udev` provides the Android `udev` rules using `uaccess` ACLs, so no `plugdev` or `adbusers` group is needed — stay logged in to a local desktop session):
  ```bash
  sudo dnf install -y android-tools systemd-udev
  sudo udevadm control --reload-rules && sudo udevadm trigger
  adb kill-server && adb devices
  ```
- **Arch Linux** (`android-tools` + `android-udev`, group `adbusers`):
  ```bash
  sudo pacman -S --needed android-tools android-udev
  sudo usermod -aG adbusers "$USER"
  # Log out and log back in for the new group membership to apply, then run:
  sudo udevadm control --reload-rules && sudo udevadm trigger
  adb kill-server && adb devices
  ```
- **openSUSE (Tumbleweed / Leap 16+)** (`android-tools` + `android-udev-rules`, group `adbusers`):
  ```bash
  sudo zypper install -y android-tools android-udev-rules
  sudo usermod -aG adbusers "$USER"
  # Log out and log back in for the new group membership to apply, then run:
  sudo udevadm control --reload-rules && sudo udevadm trigger
  adb kill-server && adb devices
  ```
- **Still seeing `no permissions`?** Reconnect the phone after reloading the rules and accept the **Allow USB debugging** prompt. Confirm your group membership with `id` (`plugdev` on Debian/Ubuntu, `adbusers` on Arch/openSUSE; Fedora uses `uaccess` without an extra group).

### Windows OEM USB & Fastboot Drivers
- **Symptom:** Nothing appears in `ADB Devices` or **Inspect USB Bootloader (Read-Only)** on Windows.
- **Why:** RomPilot **never** bundles, downloads, or silently installs kernel or USB drivers, and never asks you to disable Windows driver signature enforcement. Install only the **official driver** from your phone manufacturer; do not use third-party repackaged driver packs or "all-in-one" driver sites.
- **Fix — check both USB modes in Device Manager:**
  1. Connect the phone with a verified USB data cable. Open **Device Manager** (right-click the **Start** button → **Device Manager**, or press `Win+X` → **Device Manager**) and expand **Android Device**, **Portable Devices**, and **Other devices**.
  2. **ADB state (phone booted into Android, Developer options → USB debugging on and authorised):** A healthy connection has no yellow warning triangle and usually appears as **Android Composite ADB Interface** or **Android ADB Interface**. Right-click it → **Properties** and confirm the device status says it is working properly. If it instead appears as a generic **Android** device under **Other devices** with a yellow triangle — or `ADB Devices` is still empty — install the official driver below. If `adb devices` says `unauthorized`, see the next section instead.
  3. **Bootloader / Fastboot state (phone booted into Fastboot/bootloader mode and connected over USB):** A healthy connection usually appears as **Android Bootloader Interface** with no warning triangle. If **Inspect USB Bootloader (Read-Only)** still does not detect the phone, check **Other devices** for an unknown/Android device with a yellow triangle and install the official driver. Check both states because Windows can use different drivers for ADB and Fastboot.
  4. To install a downloaded driver, right-click the flagged device → **Update driver** → **Browse my computer for drivers** and select the extracted official driver folder (or run the manufacturer's installer as directed). Also check **Windows Update → View optional updates → Driver updates** after plugging in the phone. Reconnect the phone and confirm the yellow triangle is gone.

**Official vendor driver sources:**

| Brand | Official source | Notes |
|---|---|---|
| Google Pixel | [Google USB Driver](https://developer.android.com/studio/run/win-usb) | Download and unzip the ZIP for manual **Browse my computer for drivers**, or install **Google USB Driver** from Android Studio's SDK Manager. In Device Manager, ADB normally shows **Android Composite ADB Interface** and Fastboot shows **Android Bootloader Interface**. |
| Motorola | [Motorola USB Drivers / Device Manager](https://en-us.support.motorola.com/app/usb-drivers) | Download Motorola's official Windows driver. Device Manager names vary by driver version, but ADB and Fastboot should each appear without a yellow triangle (often **Android Composite ADB Interface** or **Android Bootloader Interface**). |
| OnePlus | [OnePlus USB connection & driver support](https://www.oneplus.com/support/answer/detail/op630) | With the phone set to **File Transfer**, the official OnePlus driver installer may appear as a virtual CD drive in File Explorer. The support page also links OnePlus's manual driver instructions when available. |
| Xiaomi | [Xiaomi Boot Loader Lock FAQ](https://www.mi.com/global/support/faq/details/KA-07238) and [Mi Unlock tool](https://en.miui.com/unlock/) | Xiaomi's FAQ says to open the official Mi Unlock tool's driver module (top-right menu → **Drivers**) if Windows cannot see the phone. Installing the driver does not require unlocking the bootloader; do not unlock just for a read-only scan. |
| Samsung | [Samsung Android USB Driver for Windows](https://developer.samsung.com/android-usb-driver) | Install Samsung's official driver. ADB normally shows **Samsung Android ADB Interface** or **Android ADB Interface**. Galaxy phones use Download mode/Odin rather than Fastboot, and RomPilot does not flash through Odin or Download mode. |

**If the phone is still missing:** Recheck **Developer options → USB debugging**, set the USB notification to **File Transfer**, try a rear/main USB port with a verified data cable, and avoid hubs. Reconnect after installing the driver and restart `adb` if needed; do not disable driver signature enforcement or install unknown driver packs.

### `unauthorized` or `authorizing`
- **Symptom:** Device appears with pill `unauthorized` or `authorizing`.
- **Fix:** Unlock the phone screen and tap **Allow** on *"Allow USB debugging?"*. If no prompt appears, open **Developer options**, toggle **USB debugging** off and on, tap **Revoke USB debugging authorisations**, replug the cable, and accept the new prompt.

### `offline`
- **Symptom:** Device appears as `offline`.
- **Fix:**
  - **USB:** Unplug and replug the cable, try a different port, or toggle **USB debugging** off and back on.
  - **Wi-Fi:** Confirm your phone and PC are on the same Wi-Fi SSID (without AP isolation), toggle **Wireless debugging** off and on, and pair again if the dynamic port changed.

### `< Android 11` (USB Only) vs. `Android 11+` (USB & Wireless)
- **Phones running Android 10 or older (`< Android 11`)** do **not** include Android's built-in Wireless debugging QR / 6-digit pairing menu. Use **Option A (USB cable)** on `< Android 11` phones.
- **Phones running Android 11 or newer (`Android 11+`)** support both **USB cable (`UsbAdb`)** and **Wi-Fi (`WirelessAdb`)** for read-only Scout scans, and still require a **USB cable** for any bootloader/fastboot operation.

### `recovery` or `sideload`
- If your phone is already booted into Recovery or ADB Sideload, RomPilot shows `recovery` / `sideload` as a status indicator only and does not attempt a booted-Android property scan.

---

## 8. Critical Data-Erasure & Backup Warnings

> [!CAUTION]
> **What erases ALL data on your phone:**
> - **Unlocking the bootloader** (`fastboot flashing unlock` / `fastboot oem unlock`) **wipes every byte of user data** on the device as a hardware security requirement.
> - **Restoring factory stock firmware** or **performing a factory reset** also **erases all user data**.
> - **Unlocked bootloader side effects:** Some banking, payment (UPI / Google Wallet), government ID, and DRM streaming apps refuse to work when the bootloader is unlocked. Check critical apps before unlocking.
> - **Never relock the bootloader** while custom or damaged software is installed (`S7`), as relocking can permanently brick the phone.

### What RomPilot Backs Up vs. Does NOT Back Up

| Scope | Included? | Exact Details |
|---|---|---|
| **Media & shared storage files** | **Yes** (planned Vault backup: `crates/vault`) | `/sdcard/DCIM`, `/sdcard/Pictures`, `/sdcard/Documents`, and `/sdcard/Download` only |
| **Installed Android apps & app data** | **NO** | Apps, local game saves, offline chats, and app databases are **NOT** backed up |
| **System settings & Wi-Fi / Bluetooth pairings** | **NO** | Device preferences, lock screen settings, and saved networks are **NOT** backed up |
| **Signed-in accounts** | **NO** | Google, work profiles, and third-party logins are **NOT** backed up |
| **Hardware keystore secrets & 2FA** | **NO** | Authenticator seeds, passkeys, banking bindings, and hardware-backed keys are **NOT** backed up — export/transfer your 2FA codes before unlocking! |

### Default & `Nightly` Write-Disabled Status

- Every default release build and automated `Nightly` build compiles with `default = []` (`real_flash_enabled: false`), displaying **Device Writes: Writes Disabled (Nightly Safe)**.
- **Zero (`0`) writes** can be sent to your phone from default or `Nightly` builds, and **`0` physical phones have been flashed** with RomPilot so far. Flashing workflows (`Step 5`) are isolated strictly behind opt-in `--features test-flash` test builds pending hardware trials and owner/external sign-off gates.
