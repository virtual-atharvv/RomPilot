# Step 4: ROM sources

## Status on `main`
- **`crates/sources` merged (`main`):** Official source search (`LineageOS` `/api/v2/devices/{codename}/builds`, `crDroid` OTA JSON + SourceForge allowlisted redirects, `/e/OS` `images.ecloud.global` + `.sha256sum`, Pixel official GrapheneOS/CalyxOS links), TTL metadata cache, `Retry-After` handling, explicit `Unavailable` error separation, `sources_contracts.rs` live-shape tests, and `SourcesScreen` 1-click primary & companion image hash prefill.
- **Telegram Path B verifier & docs merged (`main`):** `crates/sources/src/telegram_path_b.rs` (`ROMPILOT_PUBLISHER_MANIFEST_V1`), `crates/registry/src/pinned_keys.rs` (`PRODUCTION_PUBLISHER_PINNED_KEYS`), isolated `crates/signer` (`sign-publisher`), [`docs/publishers/README.md`](../../publishers/README.md), and `.github/ISSUE_TEMPLATE/publisher_onboarding.yml` (zero `t.me/s/` scraping; maintainer claims explicitly marked unverified; signature means *"from this publisher"*, never *"safe"*).

Rules enforced: HTTPS and allowlisted hosts only; resumable downloads; metadata caching; rate-limit & project-terms compliance; `Unavailable` shown explicitly instead of `"no ROM"`.

## Open items & Acceptance criteria
- `[HARDWARE]` Confirm live HTTPS discovery, hash match, and verified download in-app against the official LineageOS page for the physical reference phone once acquired (`crates/sources` tested offline + pre-flight; live reference-phone e2e run open).
- *(Pass on `main` offline tests)* A tampered download and an off-list redirect host are rejected fail-closed (`crates/vault`, `crates/sources`). `[HARDWARE]` Re-confirm once live-network download testing is enabled.
- `[EXTERNAL]` Onboard at least 1 consenting ROM maintainer using [`docs/publishers/README.md`](../../publishers/README.md) and the Publisher Onboarding issue template to publish a signed `rompilot.json` and valid public key (`Telegram Path B`).
- `[OWNER]` Verify the external maintainer's onboarding PR and commit their public key into `PRODUCTION_PUBLISHER_PINNED_KEYS` in `crates/registry/src/pinned_keys.rs` before verifying Path B in a production build.
