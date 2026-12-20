# Registry Recall Runbook (bad recipe / compromised key)

Implements roadmap §6 "Recipe and registry releases": a bad recipe is **recalled** by
publishing a newer signed bundle that withdraws it. The signed-bundle trust policy enforces
monotonic `bundle_version` (rejects bundles below the compiled `min_bundle_version`) and
revoked `key_id`s (`crates/registry::RegistryTrustPolicy`, `production_pinned`).

**Hard rules:** signing happens **only** on the owner's offline key workstation
([`key-ceremony.md`](../security/key-ceremony.md)) — never in CI, never by an agent. Never edit
or re-sign a published bundle in place; never move/delete a published tag (R5) — publish a
newer bundle and fix forward. A compromised key means publishing the revocation **first**,
explaining later (Prompt 2 §7 stop rules).

## A. Bad recipe, signing key still safe

1. **Freeze distribution.** Stop handing out the affected bundle file/checksum wherever it is
   posted. Record: codename, ROM SHA-256, affected `bundle_version` + `key_id`, discovery time (UTC).
2. **Prepare the corrected recipe set on a branch.** Remove or replace the bad
   `registry/recipes/<codename>.json` (PR + review; never hand-edit a published bundle).
   Validate:
   ```bash
   python3 scripts/validate_registry.py
   rompilot-signer lint-registry --recipes-dir registry/recipes --brands-dir registry/brands --attestations-dir registry/attestations
   ```
3. **Sign the recall bundle offline** (owner workstation, `<prev>` = last published version):
   ```bash
   rompilot-signer bundle-registry --dir registry/recipes \
     --key-file <offline-registry-key.pem> --key-id <prod-registry-key-id> \
     --issued-at <now-RFC3339-UTC> --bundle-version <prev+1> \
     --out recall.bundle.json
   rompilot-signer verify --kind registry --input recall.bundle.json \
     --pubkey-hex <prod-registry-public-hex>
   ```
4. **Distribute through the normal signed update flow** (signed `rompilot.update.v1` manifest
   referencing the new bundle; app release notes state the recall + codename).
5. **Raise the compiled floor so old bundles die everywhere.** PR: set
   `min_bundle_version` in `RegistryTrustPolicy::production_pinned`
   (`crates/registry/src/lib.rs`) to `<prev+1>`, run
   `cargo test -p registry trust_policy_enforces_pinned_keys_revocation_expiry_and_anti_rollback`,
   and ship it in the next app update. Without this step, older app builds still accept older
   bundles (floor defaults to 1) — the recall then protects only clients that load the new bundle.
6. **Verify on a clean machine:** new app + recall bundle → affected device verdict is
   `UnknownDevice`/`NoVerifiedRom`, never `Supported`; new app + pre-recall bundle → rejected
   below floor. Record both outcomes on the release issue.

## B. Compromised registry (or update) signing key

Follow key-ceremony "Flip Day" §5 verbatim, in this order:

1. Generate the replacement keypair **offline**; add its public key to
   `PRODUCTION_REGISTRY_PINNED_KEYS` (or `PRODUCTION_UPDATE_PINNED_KEYS` for the update key).
2. Ship an app update containing the new key; sign the recall bundle (Section A, step 3) with
   the **new** key at `bundle_version <prev+1>`.
3. After propagation, move the compromised `key_id` into `PRODUCTION_REGISTRY_REVOKED_KEY_IDS`
   (or `PRODUCTION_UPDATE_REVOKED_KEY_IDS`) and ship again. Revoked keys are rejected regardless
   of bundle version (`RegistryTrustPolicy` revocation check runs before signature trust).
4. Publish a GitHub Security Advisory + release notes once the revocation build is out.
   Never publish private-key material or forensic detail beyond what users need to act.

## C. Compromised publisher key (Telegram Path B)

1. Add the `key_id` to `PRODUCTION_PUBLISHER_REVOKED_KEY_IDS` in
   `crates/registry/src/pinned_keys.rs` **and** remove its `PRODUCTION_PUBLISHER_BINDINGS` row
   in the same change; run `bash scripts/verify-pinned-keys.sh --self-test` and
   `cargo test -p sources telegram_path_b`.
2. Ship an app update. Manifests from the revoked key are rejected by
   `crates/sources::telegram_path_b` (`PublisherKeyRevoked`) in every build containing the list.
3. Notify the maintainer via the Publisher onboarding issue (revoke action); they rotate to a
   new keypair + `key_id` (publishers README §6).

## D. What recall does not do

- It cannot un-flash a device or recover data (see incident playbook recovery path).
- It does not retroactively brick devices that already flashed a recalled ROM — users need the
  stock-restore (Lifeline) path; say so plainly in the advisory.
- Until the floor-raising app update ships (A5/B3), treat recall coverage as partial and keep
  the affected bundle out of every download channel you control.
