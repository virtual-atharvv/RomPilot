# RomPilot Release Signing, Notarisation & Provenance (`v0.8 Armor`)

> **Status:** CI workflows ([`.github/workflows/release.yml`](../../.github/workflows/release.yml), [`.github/workflows/nightly.yml`](../../.github/workflows/nightly.yml)) and bundler metadata ([`tauri.conf.json`](../../apps/desktop/src-tauri/tauri.conf.json)) are configured and syntax-verified. Production signing certificates, Apple Developer credentials, and live tagged `v*.*.*` release runs are **not yet configured / not verified** on GitHub until maintainer secrets are added. See [`release-checklist-and-rollback.md`](../guides/release-checklist-and-rollback.md) for promotion and rollback rules.

---

## 1. Security Principles for Release Builds

1. **Secret isolation from build & dependency scripts:**
   - Unprivileged build/test steps (`npm ci --ignore-scripts`, `npm run lint`, `npm run typecheck`, `npm test`, `npm run build`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`) run **without** signing certificates or release private keys in the environment.
   - Code signing credentials are passed **strictly** to the dedicated bundler/signing step (`env:` scope, never `$GITHUB_ENV` exposed globally to `npm ci` or prior steps).
2. **Fail closed on partial or misconfigured secrets:**
   - If *some* Apple signing/notarisation secrets (`APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`) are set while required companion secrets are empty, the macOS release build fails immediately instead of quietly shipping an un-notarised `.dmg`.
   - Same rule for Windows Authenticode (`WINDOWS_CERTIFICATE_BASE64` + `WINDOWS_CERTIFICATE_PASSWORD`).
3. **Strict release enforcement toggle (`REQUIRE_SIGNED_RELEASE`) & Draft-Plus-Approval Tag Publishing:**
   - Setting GitHub Actions repository variable `REQUIRE_SIGNED_RELEASE=true` enforces mandatory signing & notarisation across macOS, Windows, and detached `SHA256SUMS.sig` verification on every `v*.*.*` release tag.
   - Pushing a valid version tag (`vX.Y.Z` for stable releases, or `vX.Y.Z-alpha.N`/`-beta.N`/`-rc.N` matching `tauri.conf.json` base version `X.Y.Z` for pre-releases) creates a **draft** GitHub release (`--draft`) containing platform installers, SBOM, `SHA256SUMS`, SLSA build provenance, and structured release notes (`generate_release_notes.py`: direct installer download matrix, `SHA256SUMS`, signing status, verification commands, safety notice, and deduplicated changelog).
   - Publishing from draft (`--draft=false`) requires **one approver** (independent maintainer verification of signing status, checksums, and release notes per [`release-checklist-and-rollback.md`](../guides/release-checklist-and-rollback.md)). Pre-release tags remain flagged `--prerelease` (`--latest=false`), and any opt-in `--features test-flash` test build is kept strictly separated and clearly labelled.
   - When `REQUIRE_SIGNED_RELEASE` is unset (`false` / pre-secret development), unsigned drafts remain test-buildable with explicit `unsigned build` status in notes & `WARNING` annotations and never claim signed status in release notes or checksums.
4. **No silent artifact overwrites & full SHA-256 + Build Provenance:**
   - Flattening bundles into `dist/` fails if two targets collide on filename.
   - `dist/SHA256SUMS` covers all distribution files, paired with [`actions/attest-build-provenance`](https://github.com/actions/attest-build-provenance) SLSA provenance attestations and optional detached Ed25519 signature (`dist/SHA256SUMS.sig` when `ROMPILOT_RELEASE_SIGNING_KEY` is configured).

---

## 2. Platform Matrix

| Platform | Artifacts | Signing & Notarisation Mechanism | Automated Post-Build Verification |
|---|---|---|---|
| **macOS** (`universal-apple-darwin`) | `.dmg` / `.app` | Developer ID Application certificate (`APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`), Hardened Runtime (`tauri.conf.json` `bundle.macOS.hardenedRuntime: true`), Apple Notary API (`APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`) | `codesign --verify --deep --strict --verbose=2`, `spctl -a -t exec -vv`, `xcrun stapler validate` |
| **Windows** (`x86_64`) | `.msi`, `-setup.exe` (NSIS) | SHA-256 Authenticode (`tauri.conf.json` `bundle.windows.digestAlgorithm: "sha256"`) via PFX (`WINDOWS_CERTIFICATE_BASE64`, `WINDOWS_CERTIFICATE_PASSWORD`) + DigiCert timestamp | `signtool verify /pa /all` on every `.msi` and `.exe` |
| **Linux** (`x86_64`) | `.AppImage`, `.deb`, `.rpm` | `SHA256SUMS` + detached signature `SHA256SUMS.sig` (when `ROMPILOT_RELEASE_SIGNING_KEY` configured) + GitHub SLSA Build Provenance (`attest-build-provenance`) | `sha256sum -c SHA256SUMS`, `gh attestation verify` |

---

## 3. Required Repository Secrets & Variables (for Tagged GA Releases)

### Repository Variable
- `REQUIRE_SIGNED_RELEASE` = `"true"` (enable once signing certificates are provisioned so unsigned tagged releases are blocked automatically).

### macOS Secrets (Apple Developer Program)
- `APPLE_CERTIFICATE` — Base64-encoded Developer ID Application `.p12`
- `APPLE_CERTIFICATE_PASSWORD` — Password for `.p12`
- `APPLE_SIGNING_IDENTITY` — e.g., `Developer ID Application: Your Org (TEAMID)`
- `APPLE_ID` — Apple ID email for `notarytool`
- `APPLE_PASSWORD` — App-specific password for notarisation
- `APPLE_TEAM_ID` — 10-character Apple Developer Team ID

### Windows Secrets (Authenticode)
- `WINDOWS_CERTIFICATE_BASE64` — Base64-encoded Authenticode `.pfx` code-signing certificate
- `WINDOWS_CERTIFICATE_PASSWORD` — Password protecting `.pfx`

### Checksum / Registry Release Signing Secret
- `ROMPILOT_RELEASE_SIGNING_KEY` — PEM-encoded private Ed25519/OpenSSL signing key written directly to `release-signing.pem` in `publish` and verified via `openssl pkeyutl -sign -rawin` to produce `dist/SHA256SUMS.sig` + `dist/ROMPILOT-RELEASE-PUBKEY.pem`.

---

## 4. End-User Verification Commands

Users downloading a release (or verifying nightly builds) should verify **both** file digests and GitHub Build Provenance before running installers:

```bash
# 1. Verify installer SHA-256 digest matches SHA256SUMS
sha256sum -c SHA256SUMS --ignore-missing

# 2. Verify GitHub Actions build provenance attestation (requires GitHub CLI)
gh attestation verify RomPilot-*.AppImage --owner virtual-atharvv
gh attestation verify RomPilot-*.dmg --owner virtual-atharvv
gh attestation verify RomPilot-*.msi --owner virtual-atharvv

# 3. Verify macOS signature & notarisation staple locally
codesign --verify --deep --strict --verbose=2 /Applications/RomPilot.app
xcrun stapler validate /Applications/RomPilot.app

# 4. Verify Windows Authenticode signature (PowerShell)
Get-AuthenticodeSignature .\RomPilot-setup.exe
```

If detached `SHA256SUMS.sig` and `ROMPILOT-RELEASE-PUBKEY.pem` are published on the release:

```bash
openssl pkeyutl -verify -pubin -inkey ROMPILOT-RELEASE-PUBKEY.pem \
  -rawin -in SHA256SUMS -sigfile SHA256SUMS.sig
```

---

## 5. Windows SmartScreen Behavior While Certificate Reputation Builds

Windows Defender SmartScreen evaluates installers independently of GitHub provenance and uses **two separate checks**: whether the `.msi`/`.exe` carries a valid Authenticode signature, and whether Microsoft's cloud reputation telemetry recognizes that specific file hash or signing certificate thumbprint.

| Build / Certificate State | Expected Windows SmartScreen Behavior | Required User & Maintainer Action |
|---|---|---|
| **Unsigned `Nightly` or pre-secret draft (`WINDOWS_SIGNED=false`)** | SmartScreen displays *"Windows protected your PC"* with **Publisher: Unknown publisher** | Users must verify `SHA256SUMS` (`Get-FileHash`) and `gh attestation verify` before choosing *More info -> Run anyway* |
| **Newly signed OV Authenticode certificate (`WINDOWS_SIGNED=true`, low initial reputation)** | SmartScreen **still warns** (*"Windows protected your PC"*) even though `Get-AuthenticodeSignature` reports `Status : Valid`, because a new non-EV certificate (or freshly rotated certificate) starts with zero SmartScreen reputation | Reputation builds organically over repeated clean downloads/installs on the same certificate thumbprint; maintainers can submit signed GA `.msi`/`.exe` installers to [Microsoft Security Intelligence](https://www.microsoft.com/en-us/wdsi/filesubmission) for SmartScreen review, and users should verify `Get-AuthenticodeSignature` + `SHA256SUMS` before running |
| **Established Authenticode / EV / Trusted Signing certificate with reputation** | SmartScreen allows installation cleanly without unknown-app interruption | Continue checking `signtool verify /pa /all` in CI and attaching `SHA256SUMS`, `SHA256SUMS.sig`, and SLSA provenance |

> [!WARNING]
> Never advise Windows users to disable Microsoft Defender SmartScreen globally or ignore warnings without first verifying the installer's SHA-256 digest against `SHA256SUMS` and (for signed builds) checking `Get-AuthenticodeSignature .\RomPilot-*.exe` returns `Status : Valid`.
