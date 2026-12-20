# Publisher Onboarding & Manifest Signing Guide (Telegram Path B)

This guide explains how a custom ROM maintainer sets up an offline publisher keypair, creates a signed `rompilot.json` manifest (`rompilot.publisher.v1`), submits their **public** key to RomPilot, and revokes a key when needed.

> [!IMPORTANT]
> **What a publisher signature means (and never means):**
> A verified `rompilot.json` signature means **this manifest came from this publisher key** — rendered in RomPilot as **`Signed by <publisher> — NOT vouched safe`**.
> A signature **never** proves that a ROM is bug-free, unbrickable, or malware-free. Claims such as `"tested"` are displayed explicitly as unverified maintainer claims (`crates/sources/src/telegram_path_b.rs`).

> [!NOTE]
> RomPilot **never** scrapes Telegram `t.me/s/` HTML pages and rejects scraping URLs fail-closed ([`docs/archive/next/04_ROM_SOURCES.md`](../archive/next/04_ROM_SOURCES.md)).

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
3. After review, the repository owner adds your `(key_id, pubkey_hex)` tuple to `PRODUCTION_PUBLISHER_PINNED_KEYS` **and** a matching identity binding to `PRODUCTION_PUBLISHER_BINDINGS` in [`crates/registry/src/pinned_keys.rs`](../../crates/registry/src/pinned_keys.rs):

   ```rust
   ("maint-alice-01", "maintainer-alice", "@rompilot_maintainer", &["sourceforge.net"])
   ```

   Only pinned, non-revoked keys with a matching binding are accepted by release builds: manifests must claim exactly the bound `publisher_id` + `@channel_handle`, and downloads must come from hosts that are **both** on RomPilot's global source allowlist **and** in your binding's host list (so declare only hosts you actually publish from, e.g. your SourceForge project). `scripts/verify-pinned-keys.sh` validates every binding (pinned key exists, `@handle` shape, bare hostnames, every pinned publisher key bound once bindings exist).

## 5. Create and sign `rompilot.json`

Write `payload.json` describing one build matching `PublisherPayload`:

```json
{
  "codename": "bluejay",
  "project": "ExampleROM",
  "version": "1.0",
  "android": "17",
  "download_url": "https://sourceforge.net/projects/examplerom/files/bluejay/examplerom-1.0-bluejay.zip/download",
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

## 7. Post build metadata to your channel (optional, metadata-only)

[`scripts/telegram_channel_bot.py`](../../scripts/telegram_channel_bot.py) posts the *metadata* of a signed `rompilot.json` (project, version, codename, SHA-256, size, download link) to a Telegram channel where you added the bot as admin. Channels opt in by hosting the bot; RomPilot never reads channels it does not administer, never scrapes, and never transfers ROM files through the bot (Bot API ceiling 20 MB vs ~1.5 GB ROMs — users download from your official host and verify in Drop & Check).

```bash
# 1. Verify the manifest with the audited signer CLI and save its JSON report:
rompilot-signer verify --kind publisher --input rompilot.json \
  --pubkey-hex "<64-char-public-key-hex>" --current-utc 2026-12-18T12:01:00Z > verify-report.json

# 2. Dry-run first (default; prints the exact message, posts nothing):
BOT_TOKEN=... CHAT_ID=-1002345678901 python3 scripts/telegram_channel_bot.py \
  --manifest rompilot.json --verify-report verify-report.json

# 3. Post for real (requires the matching verify report or --signer-verified):
BOT_TOKEN=... CHAT_ID=-1002345678901 python3 scripts/telegram_channel_bot.py \
  --manifest rompilot.json --verify-report verify-report.json --send
```

Guardrails: the script structurally refuses expired manifests, `t.me/s/` scraping URLs, off-allowlist download hosts, non-SHA-256 digests, and manifests over the 20 MB ceiling; `--send` refuses to post without `--verify-report` (cross-checked `key_id`/`schema_version`) or your explicit `--signer-verified` assertion. It never verifies signatures itself — no hand-rolled crypto. The posted message always states that a signature means "from this publisher", never "safe", and maintainer claims are labelled NOT verified by RomPilot. Secrets come only from `BOT_TOKEN`/`CHAT_ID`/`TOPIC_ID` environment variables; a hosted inbound bot (reading channel posts) is **not** built — this tool only publishes manifests you already signed and verified.
