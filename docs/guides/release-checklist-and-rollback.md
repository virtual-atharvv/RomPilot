# Release Preflight, Promotion Checklist & Rollback Policy

> **Scope:** Authoritative **Phase G** runbook for promoting changes across `pvt -> dev -> main`, verifying tagged `v*.*.*` draft releases with 1-approver review, validating SBOM/checksums/provenance and downstream package manifests, and handling flawed releases without ever rewriting published tag history.

---

## 1. Pre-Release Eligibility & Branch Promotion (`pvt -> dev -> main`)

### Step 1: Version & Build-Safety Preflight (on `pvt`)
- [ ] **Version alignment:** Confirm [`Cargo.toml`](../../Cargo.toml) (`[workspace.package].version`), [`apps/desktop/src-tauri/tauri.conf.json`](../../apps/desktop/src-tauri/tauri.conf.json), [`apps/desktop/package.json`](../../apps/desktop/package.json), [`.release-please-manifest.json`](../../.release-please-manifest.json), and lockfiles (`Cargo.lock`, `apps/desktop/package-lock.json`) all match `X.Y.Z` via `python3 -B scripts/check_version_alignment.py` (`cargo update --workspace --offline` syncs `Cargo.lock` locally; [`.github/workflows/release-please.yml`](../../.github/workflows/release-please.yml) automates this on the Release PR branch).
- [ ] **Write isolation check:** Verify `apps/desktop/src-tauri/Cargo.toml` keeps `default = []` so standard GA/beta/nightly releases expose **`real_flash_enabled: false`** (*Writes Disabled*). Any `--features test-flash` test build must stay isolated to clearly labelled test releases and never replace default/GA artifacts.
- [ ] **Local & CI validation gates pass on `pvt`:**
  - `cargo fmt --all --check`
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`
  - `cargo test --workspace --locked`
  - `npm --prefix apps/desktop run lint && npm --prefix apps/desktop run typecheck && npm --prefix apps/desktop test && npm --prefix apps/desktop run build`
  - `./apps/android-scout/test.sh`
  - `bash scripts/verify-pinned-keys.sh` (must pass for tagged production releases; `verify-pinned-keys.sh --self-test` for pre-ceremony validation)
  - `python3 -B scripts/validate_registry.py --self-test && python3 -B scripts/validate_registry.py`
  - `python3 -B scripts/generate_package_manifests.py --self-test`
- [ ] **Honest state check (`v1.0.0` gate):** Do **not** tag `v1.0.0` before the project is **Release-ready** ([`docs/BUILD_README.md`](../BUILD_README.md) Section 11: Phases A–G complete, parked testing ledger `V1`–`V17` verified for the target version, Owner actions `O1`–`O10` complete, `0` unrecovered bricks across `100` physical opt-in installs, and external security audit finished).

### Step 2: Promote `pvt -> dev -> main`
- [ ] Open PR `pvt -> dev` with **Safety evidence** completed if touching `crates/{transport,planner,executor,registry}` or `registry/`; confirm `PR gate` and `CodeQL` pass, then merge to `dev`.
- [ ] Open PR `dev -> main` and merge strictly with a **merge commit** (**never** squash or cherry-pick, per [`docs/BUILD_README.md`](../BUILD_README.md) Section 8, so commit ancestry stays aligned and `generate_release_notes.py` changelog attribution remains exact).
- [ ] Confirm `Protect main` ruleset requirements (`PR gate`, `CodeQL`, `1` approving review) pass before merging.
- [ ] Wait for `Build & Notify` and `Nightly Release` on `main` to finish cleanly.

### Step 3: Signing Secrets & Key Gate Preflight
- [ ] Confirm `crates/registry/src/pinned_keys.rs` holds non-empty, valid, distinct production Ed25519 public keys (`bash scripts/verify-pinned-keys.sh`).
- [ ] For signed production releases, confirm repository variable `REQUIRE_SIGNED_RELEASE=true` and all platform secrets (`APPLE_*`, `WINDOWS_*`, `ROMPILOT_RELEASE_SIGNING_KEY`) are provisioned in GitHub Actions per [`docs/security/signing-and-notarisation.md`](../security/signing-and-notarisation.md).

---

## 2. Tag Verification & Draft + 1-Approver Release Gate

1. **Tag an ancestor commit on `main`:**
   ```bash
   git fetch origin main
   git switch main && git pull --ff-only origin main
   git tag -a "vX.Y.Z" -m "RomPilot vX.Y.Z"
   git push origin "vX.Y.Z"
   ```
   *(Pre-releases use `vX.Y.Z-alpha.N`, `vX.Y.Z-beta.N`, or `vX.Y.Z-rc.N` with `X.Y.Z` matching `tauri.conf.json`.)*
2. **Automated `verify` job checks:**
   - Tag follows `^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$`.
   - `TAG_BASE == apps/desktop/src-tauri/tauri.conf.json` `.version`.
   - Tagged commit is an ancestor of `origin/main` (`git merge-base --is-ancestor`).
   - `scripts/verify-pinned-keys.sh` passes cleanly.
3. **Draft release creation (`--draft`):**
   - The release workflow builds cross-platform bundles (`.msi`, `-setup.exe`, `.dmg`, `.AppImage`, `.deb`, `.rpm`), Android Scout APK (when configured), SBOM, `SHA256SUMS`, `SHA256SUMS.sig` + `ROMPILOT-RELEASE-PUBKEY.pem`, SLSA build provenance (`actions/attest-build-provenance`), and package manifests, uploading everything to a **draft** GitHub release (`--draft`).
4. **1-Approver human review before publishing:**
   - At least **one reviewer / approver** (independent maintainer approval via GitHub environment protection or manual release audit) inspects the draft release before clicking **Publish release** (`--draft=false`):
     - Confirm no `test-flash` or `dev-sim` flags leaked into standard installers.
     - Confirm `MACOS_SIGNED=true` (`codesign`, `spctl`, `xcrun stapler validate`) and `WINDOWS_SIGNED=true` (`signtool verify /pa /all`) when `REQUIRE_SIGNED_RELEASE=true`.
     - Confirm `SHA256SUMS`, `SHA256SUMS.sig`, SBOM, and generated release notes match the intended artifacts.
     - Confirm pre-releases carry `--prerelease` (`--latest=false`) so users are not auto-directed to unstable betas as `Latest`.

---

## 3. Post-Publish Verification, SBOM, Provenance & Package Manifests

After the draft is approved and published:

1. **Verify checksums, signatures, SBOM & SLSA provenance locally:**
   ```bash
   mkdir -p /tmp/verify-vX.Y.Z && cd /tmp/verify-vX.Y.Z
   gh release download "vX.Y.Z" --repo virtual-atharvv/RomPilot
   sha256sum -c SHA256SUMS --ignore-missing
   openssl pkeyutl -verify -pubin -inkey ROMPILOT-RELEASE-PUBKEY.pem \
     -rawin -in SHA256SUMS -sigfile SHA256SUMS.sig
   gh attestation verify RomPilot-*.AppImage --owner virtual-atharvv
   gh attestation verify RomPilot-*.dmg --owner virtual-atharvv
   gh attestation verify RomPilot-*.msi --owner virtual-atharvv
   ```
   Confirm the SBOM archive/document (`*.spdx.json` or `*.cdx.json`) is attached and readable.
2. **Generate & verify downstream package manifests (`winget`, Homebrew Cask, Flatpak, AUR):**
   ```bash
   python3 -B scripts/generate_package_manifests.py \
     --version "X.Y.Z" \
     --checksums /tmp/verify-vX.Y.Z/SHA256SUMS \
     --out-dir /tmp/verify-vX.Y.Z/manifests
   ```
   Submit or update PRs to `winget-pkgs`, Homebrew tap/cask, Flathub (`io.rompilot.desktop`), and AUR (`rompilot-bin`) **only from the published release** and its verified `SHA256SUMS`.
3. **Offline update & registry manifest signing (never in CI):**
   - If shipping a signed `rompilot.update.v1` manifest or `rompilot.registry.v1` bundle, sign strictly offline on the air-gapped key workstation using `crates/signer` (`rompilot-signer sign-update` / `sign-registry`) per [`docs/security/key-ceremony.md`](../security/key-ceremony.md).
4. **Clean-machine install smoke (Prompt 2 M2/M3 evidence):** a person other than the releaser installs the published release on a clean machine (no pre-existing `adb`/`fastboot`, no RomPilot data), follows the user guide for their OS/language, and runs the first-run wizard + a read-only Scout scan. Record machine OS, app version, guide language, and outcome (pass/friction points) on the release issue. This is install evidence for the release — it does not by itself close any `V` gate, which still need their named hardware/people.

---

## 4. Rollback Policy (Immutable Tags & Fix-Forward Only)

Registry-bundle recall (bad recipe / compromised signing or publisher key) follows [`registry-recall-runbook.md`](./registry-recall-runbook.md) — newer signed bundle + compiled floor/revocation ship, never an edited published bundle. Incident tabletop drills: [`incident-drill.md`](./incident-drill.md). Rollback/fix-forward mechanics rehearsal: [`rollback-rehearsal.md`](./rollback-rehearsal.md).

> [!CAUTION]
> **Hard rule: NEVER move, force-push, or delete a published `v*.*.*` git tag, and NEVER silently swap binary assets on an already-published `v*.*.*` release.**
> *(Only the rolling automated `nightly` tag on `main` is replaced between builds.)*

Moving or deleting a published `v*.*.*` tag breaks cryptographic `SHA256SUMS.sig` verification, invalidates SLSA build provenance (`attest-build-provenance`), triggers checksum-mismatch failures in `winget` / Homebrew / Flatpak / AUR, and undermines trust in anti-rollback update manifests (`crates/vault::updater`).

### What To Do When a Published Release Is Flawed

1. **Triage severity first:**
   - If the defect involves a **P0** device safety failure, unexpected data loss, or signature bypass, execute [`docs/guides/v0.9-incident-playbook.md`](v0.9-incident-playbook.md) immediately (stop writes, instruct users **never** to relock bootloaders **S7**, freeze affected recipes).
2. **Demote the flawed release to Pre-release immediately:**
   ```bash
   gh release edit "vX.Y.Z" --repo virtual-atharvv/RomPilot \
     --prerelease --latest=false
   ```
   Prepend a prominent **`> [!WARNING]`** notice at the top of the `vX.Y.Z` release notes stating:
   - What is broken and who is affected.
   - That the release has been marked pre-release / superseded and users should **not** install or upgrade to it.
   - The target fix-forward patch tag (`vX.Y.(Z+1)`).
3. **Halt or supersede downstream distribution:**
   - Do **not** publish a `rompilot.update.v1` manifest pointing to `vX.Y.Z` (or, if already issued and critical, halt hosting that update manifest; if a signing key was compromised, revoke its `key_id` in `PRODUCTION_UPDATE_REVOKED_KEY_IDS` and cut a new patch release signed by a fresh key).
   - Hold or withdraw pending `winget` / Homebrew / Flatpak / AUR submissions for `vX.Y.Z`.
4. **Fix forward with a new patch version (`vX.Y.(Z+1)`):**
   - Land the fix on `pvt -> dev -> main` with regression tests proving the bug cannot recur.
   - Bump `Cargo.toml` and `apps/desktop/src-tauri/tauri.conf.json` to **`X.Y.(Z+1)`** (strict SemVer monotonic progression is required by `crates/vault::updater` anti-rollback).
   - Run the complete Section 1–3 checklist for **`vX.Y.(Z+1)`** through the draft + 1-approver gate and regenerate all package manifests for `X.Y.(Z+1)`.
