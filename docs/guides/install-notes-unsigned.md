# Install Notes for Unsigned Preview Builds

**Status:** applies to every current RomPilot build. There is **no signed production installer yet**:
Windows code signing (`O6`) and Apple notarisation (`O7`) are open owner items, and no
`v0.1.0` release has been published. `Nightly` pre-releases and future Preview installers are
unsigned. This page explains, in plain language, how to install them without weakening your
computer's security.

> **Safety first:** RomPilot's default and `Nightly` desktop builds compile out every device
> write command (`real_flash_enabled: false`, *Writes Disabled (Nightly Safe)*). Installing an
> unsigned Preview build cannot flash, unlock, or erase a phone. The unsigned-build risk is
> limited to your own computer (installer integrity), which is why the checksum step below is
> mandatory.

## 1. Only download from the official release page

- Tagged releases: <https://github.com/virtual-atharvv/RomPilot/releases>
- Rolling `Nightly` pre-release: <https://github.com/virtual-atharvv/RomPilot/releases/tag/nightly>

Download the installer **and** `SHA256SUMS` from the same release page. Never install a
RomPilot build from a mirror, file-sharing link, Telegram channel, or re-upload. If someone
sent you an installer directly, delete it.

## 2. Verify the checksum before opening anything

`SHA256SUMS` lists the SHA-256 of every asset in that release. Verify before the first launch:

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
  Compare the 64-character hash character-for-character with the matching line in
  `SHA256SUMS`.

If the hash does not match, **stop**: delete the file, re-download from the official page,
and verify again. A mismatch means the bytes are not the ones the project published.

Optional stronger proof (GitHub build provenance):

```bash
gh attestation verify <downloaded-installer-filename> --owner virtual-atharvv
```

## 3. Getting past the operating-system warning

Unsigned installers trigger standard warnings. These steps are normal for unsigned software;
they do **not** require disabling antivirus, SmartScreen, or Gatekeeper globally.

### Windows 10/11 (SmartScreen)

1. Run the `.exe` (NSIS setup) or `.msi` installer you verified.
2. If *"Windows protected your PC"* appears, click **More info**.
3. Confirm the app name is **RomPilot** and the publisher shows *Unknown publisher* (expected
   while unsigned), then click **Run anyway**.
4. If your organisation blocks unsigned installers by policy, do not override it — use a
   personal machine or wait for the signed build (`O6`).

### macOS (Gatekeeper)

1. Open the `.dmg`, drag **RomPilot** to *Applications*.
2. The first launch may say the app cannot be opened because Apple cannot check it. Open
   **System Settings → Privacy & Security**, scroll down, and click **Open Anyway** for
   RomPilot, then confirm.
3. Alternative for a verified build only:
   ```bash
   xattr -dr com.apple.quarantine /Applications/RomPilot.app
   ```
   Only do this after the checksum matched; it removes the quarantine flag macOS uses to
   gate first launch.

### Linux

- **AppImage:** `chmod +x RomPilot-*.AppImage` then run it. Some desktops need
  `libfuse2` installed; your distribution's package name may differ.
- **`.deb`:** install with your package manager (for example
  `sudo apt install ./RomPilot-*.deb`). The package is unsigned; your package manager may
  warn about that.

## 4. After installing

1. Confirm the top bar shows **`v0.0.1 Preview`** and the write state shows
   *Writes Disabled (Nightly Safe)* in default/`Nightly` builds.
2. Complete the first-run platform-tools download (official Google package, SHA-256
   verified by the app) and run a read-only Scout scan.
3. If anything looks wrong — hash mismatch, unexpected installer name, antivirus alert —
   stop and open an issue at
   <https://github.com/virtual-atharvv/RomPilot/issues> with the release tag and filename.
   Do not attach personal device identifiers.

## What changes when signing lands

Once `O6` (Windows) and `O7` (macOS) complete, tagged releases will be signed/notarised and
these bypass steps become unnecessary; this page will be replaced by the standard install
instructions in [`user-guide-en.md`](user-guide-en.md). The checksum and provenance steps
stay mandatory either way.
