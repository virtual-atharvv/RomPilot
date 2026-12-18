# Publisher Onboarding & Manifest Signing Guide (Telegram Path B)

This guide explains how a custom ROM maintainer sets up an offline publisher keypair, creates a signed `rompilot.json` manifest (`rompilot.publisher.v1`), submits their **public** key to RomPilot, and revokes a key when needed.

> [!IMPORTANT]
> **What a publisher signature means (and never means):**
> A verified `rompilot.json` signature means **this manifest came from this publisher key** — rendered in RomPilot as **`Signed by <publisher> — NOT vouched safe`**.
> A signature **never** proves that a ROM is bug-free, unbrickable, or malware-free. Claims such as `"tested"` are displayed explicitly as unverified maintainer claims (`crates/sources/src/telegram_path_b.rs`).

> [!NOTE]
> RomPilot **never** scrapes Telegram `t.me/s/` HTML pages and rejects scraping URLs fail-closed (`docs/next/04_ROM_SOURCES.md`).

---

## 1. Build the isolated offline signer CLI (`crates/signer`)

The signer CLI lives in [`crates/signer`](../../crates/signer/Cargo.toml) and is never linked into `rompilot-desktop` release binaries:

```bash
cargo build --release --locked -p signer
./target/release/rompilot-signer --help
```

## 2. Generate a publisher Ed25519 keypair offline

Generate your Ed25519 key on a trusted private machine (offline preferred). Set strict owner-only file permissions and store an encrypted offline backup:

```bash
umask 077
openssl genpkey -algorithm ed25519 -out publisher-signing-key.pem
chmod 0400 publisher-signing-key.pem
```

**NEVER** paste, upload, email, or commit `publisher-signing-key.pem`, a raw 32-byte seed, or a 64-hex private seed anywhere.

## 3. Extract your public verifying key & Rust snippet

Export only the lowercase 64-char hex Ed25519 verifying key and ready-to-review tuple:

```bash
./target/release/rompilot-signer pubkey \
  --key-file publisher-signing-key.pem \
  --key-id maint-example-2026-01 \
  --rust-snippet
```

## 4. Submit your public key via "Publisher onboarding"

1. Open a new issue using the **Publisher onboarding** template ([`.github/ISSUE_TEMPLATE/publisher_onboarding.yml`](../../.github/ISSUE_TEMPLATE/publisher_onboarding.yml)).
2. Provide:
   - `publisher_id` (for example `pixelbuilds-maintainer`) and Telegram `channel_handle` (`@channel`)
   - Chosen unique `key_id` and **public** 64-char hex verifying key (`--rust-snippet` output)
   - Official HTTPS file hosting domains (must use strict `https://` allowlisted hosts; no HTTP or random shorteners)
3. After review, the repository owner adds your `(key_id, pubkey_hex)` tuple to `PRODUCTION_PUBLISHER_PINNED_KEYS` in [`crates/registry/src/pinned_keys.rs`](../../crates/registry/src/pinned_keys.rs). Only pinned, non-revoked keys are accepted by release builds.

## 5. Create and sign `rompilot.json`

Write `payload.json` describing one build matching `PublisherPayload`:

```json
{
  "codename": "bluejay",
  "project": "ExampleROM",
  "version": "1.0",
  "android": "17",
  "download_url": "https://downloads.example.org/bluejay/examplerom-1.0-bluejay.zip",
  "sha256": "<lowercase_64_char_sha256_of_zip>",
  "bytes": 1442246519,
  "published_at": "2026-12-18T12:00:00Z",
  "maintainer_claim": "Booted on maintainer unit; camera not verified"
}
```

Sign `payload.json` offline into `rompilot.json` (domain prefix `ROMPILOT_PUBLISHER_MANIFEST_V1`, schema `rompilot.publisher.v1`):

```bash
./target/release/rompilot-signer sign-publisher \
  --key-file publisher-signing-key.pem \
  --key-id maint-example-2026-01 \
  --publisher-id maint-example \
  --channel-handle @example_rom_channel \
  --issued-at 2026-12-18T12:00:00Z \
  --expires-at 2027-06-18T12:00:00Z \
  --manifest-version 1 \
  --payload payload.json \
  --out rompilot.json
```

Verify your output before posting it to users:

```bash
./target/release/rompilot-signer verify \
  --kind publisher \
  --input rompilot.json \
  --pubkey-hex "<64-char-public-key-hex>" \
  --current-utc 2026-12-18T12:01:00Z
```

Users can either:
- **Telegram Path B:** Load or paste the signed `rompilot.json` in `Sources -> Verify Maintainer Manifest` (`Signed by <publisher> — NOT vouched safe`), OR
- **Telegram Path A:** Download the `.zip`/`.img` directly in Telegram and inspect it offline in **Drop & Check**.

## 6. Key Rotation and Revocation

If a publisher key is retired, lost, or suspected compromised:
- **If compromised:** Report immediately via GitHub Security Advisories (`https://github.com/virtual-atharvv/RomPilot/security/advisories/new`) OR open a **Publisher onboarding** issue with action **Revoke existing key_id**. Do not issue new manifests with the old key.
- **What RomPilot does:** Add the compromised or retired `key_id` to `PRODUCTION_PUBLISHER_REVOKED_KEY_IDS` in [`crates/registry/src/pinned_keys.rs`](../../crates/registry/src/pinned_keys.rs). Any desktop build containing that revocation list immediately refuses manifests signed with that `key_id` (`KeyRevoked`).
- **Normal rotation:** Generate a new keypair with a new `key_id` (e.g. `maint-example-2027-01`), submit the new public key via **Publisher onboarding**, wait for pin release, then request revocation of the old `key_id`.
