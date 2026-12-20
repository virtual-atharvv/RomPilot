# Offline Production Key Ceremony Runbook

This runbook satisfies **Step 1 ([`01_STABILIZE.md`](../archive/next/01_STABILIZE.md) Tasks 2 & 3)** in **one offline sitting**. Production builds reject all signed registries and update manifests until both `PRODUCTION_REGISTRY_PINNED_KEYS` and `PRODUCTION_UPDATE_PINNED_KEYS` in [`crates/registry/src/pinned_keys.rs`](../../crates/registry/src/pinned_keys.rs) contain valid, distinct 32-byte Ed25519 public keys, and tagged release workflows fail automatically while either table is empty.

> [!CAUTION]
> **Hard boundary rules:**
> - Never generate production keys inside CI runners, coding agents, containers, or cloud shells.
> - Use two **separate** Ed25519 keypairs: one for signed device registries (`ROMPILOT_REGISTRY_BUNDLE_V1`), and one for signed desktop update manifests (`ROMPILOT_UPDATE_MANIFEST_V1`).
> - Do **not** skip backup verification before disconnecting your offline machine.

---

## Single-Sitting Runbook (Offline Workstation)

### 1. Prepare clean offline media & build the isolated signer CLI (on a clean workstation, before going offline)
1. Prepare two fresh encrypted USB drives (LUKS2, BitLocker, or FileVault) with strong passphrases stored in separate physical locations.
2. Verify your OpenSSL version (`openssl version`) and build the isolated offline signer CLI ([`crates/signer`](../../crates/signer/Cargo.toml)):
   ```bash
   cargo build --release --locked -p signer
   ./target/release/rompilot-signer --help
   ```
3. Copy `./target/release/rompilot-signer` to USB Drive #1 if moving to an air-gapped Linux live-USB machine (no swap, networking disabled / Airplane Mode).

### 2. Boot offline workstation and disable swap/network
1. Disconnect Ethernet, turn off Wi-Fi/Bluetooth, and confirm offline state:
   ```bash
   sudo swapoff -a
   umask 077
   mkdir -p ~/rompilot-keys-ceremony && chmod 0700 ~/rompilot-keys-ceremony
   cd ~/rompilot-keys-ceremony
   ```

### 3. Generate two separate Ed25519 private keys offline
Run OpenSSL to create two independent PKCS#8 Ed25519 private keys:
```bash
openssl genpkey -algorithm ed25519 -out rompilot-registry-prod-2026-01.pem
openssl genpkey -algorithm ed25519 -out rompilot-update-prod-2026-01.pem
chmod 0400 rompilot-registry-prod-2026-01.pem rompilot-update-prod-2026-01.pem
```

### 4. Derive lowercase hex public keys and copyable Rust snippets via `rompilot-signer`
1. Print both verifying-key snippets and double-check that the two hex public keys and key IDs are completely different:
   ```bash
   /path/to/rompilot-signer pubkey \
     --key-file rompilot-registry-prod-2026-01.pem \
     --key-id prod-registry-2026-01 \
     --rust-snippet

   /path/to/rompilot-signer pubkey \
     --key-file rompilot-update-prod-2026-01.pem \
     --key-id prod-update-2026-01 \
     --rust-snippet
   ```
2. Record only the **public** snippet file (`public-keys-snippet.txt`, containing `key_id` and 64-char hex public keys) to a clean transfer directory for your online Git checkout.

### 5. Create and verify two encrypted offline backups before ending the sitting
1. Package and passphrase-encrypt the two private `.pem` keys onto USB Drive #1 and USB Drive #2:
   ```bash
   tar cf - rompilot-registry-prod-2026-01.pem rompilot-update-prod-2026-01.pem \
     | gpg --symmetric --cipher-algo AES256 --output /mnt/usb1/rompilot-prod-keys-2026-01.tar.gpg
   cp /mnt/usb1/rompilot-prod-keys-2026-01.tar.gpg /mnt/usb2/rompilot-prod-keys-2026-01.tar.gpg
   ```
2. **Test decryption immediately before deleting temporary copies:**
   ```bash
   mkdir -p /tmp/verify-backup && chmod 0700 /tmp/verify-backup
   gpg --decrypt /mnt/usb2/rompilot-prod-keys-2026-01.tar.gpg | tar xf - -C /tmp/verify-backup
   diff -u rompilot-registry-prod-2026-01.pem /tmp/verify-backup/rompilot-registry-prod-2026-01.pem
   diff -u rompilot-update-prod-2026-01.pem /tmp/verify-backup/rompilot-update-prod-2026-01.pem
   rm -rf /tmp/verify-backup ~/rompilot-keys-ceremony
   ```
3. Store USB Drive #1 and USB Drive #2 in separate secure physical locations, unmount cleanly, and power off the offline session.

### 6. Commit ONLY public keys in the repository and verify with `scripts/verify-pinned-keys.sh`
1. Back on your online development machine, paste the two `(key_id, pubkey_hex)` tuples into [`crates/registry/src/pinned_keys.rs`](../../crates/registry/src/pinned_keys.rs):
   - `PRODUCTION_REGISTRY_PINNED_KEYS` gets `("prod-registry-2026-01", "<64-char-hex-1>")`
   - `PRODUCTION_UPDATE_PINNED_KEYS` gets `("prod-update-2026-01", "<64-char-hex-2>")`
2. Run the automated verification suite locally before committing:
   ```bash
   bash scripts/verify-pinned-keys.sh
   cargo test --workspace --locked
   ```
   `scripts/verify-pinned-keys.sh` verifies both tables are non-empty, distinct from each other in both keys and IDs, canonical non-weak 32-byte lowercase hex, and free of every dev/test key in the codebase.

---

## What to Commit vs What Never to Commit

| Artifact | Commit to Git? | Destination / Handling |
|---|---|---|
| Public key IDs & 64-char hex Ed25519 verifying keys | **YES** | [`crates/registry/src/pinned_keys.rs`](../../crates/registry/src/pinned_keys.rs) |
| Signed registry bundle JSON (`recipes.bundle.json`) | **YES** (after hardware attestation) | Reviewed registry release artifacts / PR |
| Signed update manifest JSON (`update-manifest.json`) | **YES** (release asset) | GitHub Release attachment / update endpoint |
| Private `.pem`, `.der`, raw 32-byte seeds, 64-hex seeds | **NEVER** | Encrypted offline USB backups only (`0400`) |
| Encrypted backup blobs (`*.tar.gpg`) or passphrases | **NEVER** | Physical safes / separate offline media |
| GitHub Actions signing secrets for registry/updater | **NEVER** | Signing stays strictly offline (`crates/signer`) |

---

## Flip Day: What Changes Once Production Keys Are Committed

Committing non-empty valid keys into `PRODUCTION_REGISTRY_PINNED_KEYS` and `PRODUCTION_UPDATE_PINNED_KEYS` changes behavior across builds and CI:

1. **Tagged release workflows unlock:** The `Verify pinned production keys are populated` gate in [`.github/workflows/release.yml`](../../.github/workflows/release.yml) flips from **fail-closed red** to **green**, allowing tagged releases (`vX.Y.Z`) to proceed through packaging (with OS signing additionally gated by `REQUIRE_SIGNED_RELEASE=true` when Apple/Windows secrets exist).
2. **Release builds accept your real signed registries & updates:** Compiled desktop binaries (`default = []`) stop rejecting every bundle as unpinned (`"no production keys pinned"`) and enforce strict `ed25519-dalek` verification against `PRODUCTION_REGISTRY_PINNED_KEYS` and `PRODUCTION_UPDATE_PINNED_KEYS`.
3. **Drafts in `registry/recipes/` stay untrusted until signed & attested:** Unsigned `experimental: true` drafts on disk never gain `Supported` / `L3 Verified` status until you inspect them, wrap the selected recipe(s) in a JSON array matching `Vec<DeviceRecipe>`, and sign a bundle offline:
   ```bash
   jq -s '.' registry/recipes/bluejay.json > /tmp/recipes-bundle-input.json
   rompilot-signer sign-registry \
     --key-file /mnt/usb1/rompilot-registry-prod-2026-01.pem \
     --key-id prod-registry-2026-01 \
     --issued-at 2026-12-20T00:00:00Z \
     --recipes /tmp/recipes-bundle-input.json \
     --bundle-version 1 \
     --out recipes.bundle.json

   rompilot-signer verify \
     --kind registry \
     --input recipes.bundle.json \
     --pubkey-hex "<64-char-hex-1>" \
     --expected-codename bluejay
   ```
   Sign update manifests separately with `rompilot-signer sign-update --key-file /mnt/usb1/rompilot-update-prod-2026-01.pem ...`.
4. **Device writes remain DISABLED in default & `Nightly` builds:** Flip Day enables **trust verification (`Step 1 Task 3`)** only; `real_flash_enabled` remains `false` (`default = []`) until Step 2 (`10` physical scans + reference device) and Step 5 (`5/5` stock restores, `20/20` installs, second-person guide test, independent external review) close.
5. **Key Rotation & Emergency Revocation:** Before retiring or revoking a compromised key, add the new key to `PRODUCTION_*_PINNED_KEYS`, ship an update, wait for upgrade propagation if rotating normally, then move the retired `key_id` into `PRODUCTION_*_REVOKED_KEY_IDS` (`crates/registry/src/pinned_keys.rs`) — immediately rejecting any bundle or manifest carrying that `key_id`.
