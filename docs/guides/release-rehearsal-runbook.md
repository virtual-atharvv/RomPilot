# Release Rehearsal Runbook (Prompt 2 — M1 preparation)

Owner-executable steps for the M1 owner unlock and the throwaway-repository release rehearsal.
Agents must never generate production keys, create tags/releases, change repository settings,
or publish (Prompt 2 §3 rules) — this file prepares the exact steps for the owner instead.

## A. Local dry-runs (agent-performed 2026-12-20, reproducible)

```bash
bash scripts/verify-pinned-keys.sh
# EXPECTED TODAY: FAIL exit 1 — registry/update tables empty (O1 not yet performed).
# This failure is the correct fail-closed behaviour, not a bug.

python3 -B scripts/generate_package_manifests.py --self-test
python3 -B scripts/generate_package_manifests.py --version 0.1.0 \
  --checksums <SHA256SUMS> --out-dir <out> --release-date <YYYY-MM-DD>
# Rehearsal 2026-12-20 generated 8 files (winget ×3, Homebrew Cask, Flatpak ×2, AUR ×2)
# from a synthetic rehearsal SHA256SUMS with dummy hashes (never commit dummy hashes).

python3 .github/workflows/generate_release_notes.py --dry-run --output <notes.md>
python3 -c "import yaml,glob; [yaml.safe_load(open(f)) for f in sorted(glob.glob('.github/workflows/*.yml'))]"
cargo test -p registry --test pinned_production_fail_closed --locked   # R1 proof
cargo test --workspace --locked   # full suite (168 passed at time of writing)
```

## B. Owner unlock checklist (M1 exit inputs)

### O1 — Offline key ceremony

1. Follow [`docs/security/key-ceremony.md`](../security/key-ceremony.md) end-to-end on the
   offline workstation (registry + update keypairs, encrypted backups, commit **public keys only**).
2. Verify in the repo:
   ```bash
   bash scripts/verify-pinned-keys.sh            # must PASS after keys are committed
   cargo test -p registry --test pinned_production_fail_closed --locked
   ```
   The second command must show a stranger-signed bundle still rejected under the production
   policy (R1). Flip-day effects are described in the key-ceremony runbook's final section.

### O2 — Ruleset import (+ V17 proof)

1. Import `.github/rulesets/protect-main.json` ("Protect main": 1 approval, `PR gate` + CodeQL)
   following [`docs/security/repo-settings.md`](../security/repo-settings.md) §"Owner import steps".
2. Verify with the CLI command in that guide:
   ```bash
   gh api repos/virtual-atharvv/RomPilot/rulesets/29472145
   ```
   (or list rulesets and read the imported one) — `required_approving_review_count: 1` and
   both required status checks present. Today both are empty (audit finding F2).
3. `V17`: open a throwaway PR with a deliberately failing test, confirm the required checks
   block merge, then close it (procedure in `repo-settings.md` §"Deliberate-failure verification").

### O3 — Dependency graph + Dependabot alerts

Settings → Code security (per `repo-settings.md` §"Code security & Dependency Graph (`O3`)"):
enable Dependency graph and Dependabot alerts; verify
`gh api repos/virtual-atharvv/RomPilot/dependabot/alerts` no longer returns 403/404.
Until then the `dependency-review` CI job self-skips with a warning by design.

### O4 — Release automation permission, environment, secrets

1. **PR creation permission** (root cause of the 2026-12-19 Release Please failure, run
   `50430184687`): Settings → Actions → General → Workflow permissions → enable
   "Allow GitHub Actions to create and approve pull requests" — **or** install a GitHub App
   with contents/pull-requests write and switch the workflow token (owner decision; the
   workflow currently uses `GITHUB_TOKEN` and a comment marks this spot).
2. **Environment**: Settings → Environments → New environment `release-approval` → required
   reviewers: repository owner → deployment branches: `main` only. Verify:
   ```bash
   gh api repos/virtual-atharvv/RomPilot/environments
   ```
   must list `release-approval` (today: `total_count: 0` — audit finding F1).
3. **Secrets** (names only; values never in the repo): `WINDOWS_CERTIFICATE_BASE64`,
   `WINDOWS_CERTIFICATE_PASSWORD`, `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`,
   `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID`,
   `ROMPILOT_RELEASE_SIGNING_KEY`, and variable `REQUIRE_SIGNED_RELEASE=true` once signing is
   provisioned — details in [`docs/security/signing-and-notarisation.md`](../security/signing-and-notarisation.md) §3.
   Telegram build notices use `TELEGRAM_BOT_TOKEN` / `TELEGRAM_CHAT_ID` / `TELEGRAM_TOPIC_ID` (`O8`).

### Long-lead items (start now)

- `O6` Windows signing: check free open-source signing programmes first (BUILD_README §7),
  then Azure Trusted Signing / EV certificate; document SmartScreen behaviour per
  `signing-and-notarisation.md` §5 until reputation builds.
- `O7` Apple Developer account enrolment (needed for notarisation secrets above).
- `V16` reviewer: commission an external reviewer for executor + registry trust review
  (deliverable: written report against Prompt 2 §6; schedule it before M6).

## C. Throwaway-repository rehearsal (owner, ~15 minutes)

Rehearses only the mechanics — draft → environment approval → publish — not the Tauri build.

```bash
# 1. Create and clone a private throwaway repo
gh repo create "$USER/rompilot-release-rehearsal" --private --clone
cd rompilot-release-rehearsal && git init -b main   # if clone brought no content

# 2. Add a minimal rehearsal workflow mirroring release.yml's gate shape:
#    - workflow_dispatch trigger
#    - job "draft" (no environment): gh release create v0.0.0-rehearsal --draft --prerelease
#    - job "publish" (environment: release-approval, needs: draft):
#        gh release edit v0.0.0-rehearsal --draft=false
# 3. Create the release-approval environment in the throwaway repo
#    (Settings -> Environments, required reviewer = you) BEFORE dispatching.

gh workflow run rehearsal.yml --ref main
# Expect: draft job completes, publish job waits on environment approval.
# Negative test: leave it unapproved for a few minutes — nothing publishes.
# Approve in the Actions UI -> publish job runs -> draft becomes published prerelease.

# 4. Clean up (owner confirms the exact repo name first)
gh release delete v0.0.0-rehearsal --repo "$USER/rompilot-release-rehearsal" --yes --cleanup-tag
gh repo delete "$USER/rompilot-release-rehearsal" --yes
```

Pass criteria: unapproved publish stays blocked; approved publish flips draft → published;
no secrets were used beyond the throwaway repo's own environment.

## D. Real release flow (M3, owner-run)

```bash
gh workflow run release-please.yml --ref main   # manual dispatch (main only, by design)
```

`.github/workflows/release-please.yml` automatically refreshes `Cargo.lock` (`cargo update --workspace --offline`) and `apps/desktop/package-lock.json` root version entries on the Release PR branch and verifies `python3 -B scripts/check_version_alignment.py` so `--locked` CI checks pass.

Then follow [`release-checklist-and-rollback.md`](./release-checklist-and-rollback.md):
review/merge the Release PR, tag through the draft + `release-approval` environment in
`release.yml` (which verifies `scripts/check_version_alignment.py --tag "$TAG_NAME"`), verify `SHA256SUMS`/provenance from a clean machine, never move/delete a
published tag (fix forward).

## M1 exit mapping

| M1 exit criterion | Status |
|---|---|
| Pinned tables verified | **Blocked on O1** (`verify-pinned-keys.sh` FAIL by design today) |
| Stranger-signed bundle rejected in production profile | **Proved by test** (`pinned_production_fail_closed`, PASS 2026-12-20) |
| Deliberately failing PR blocked (`V17`) | **Blocked on O2** (ruleset import) |
| Release rehearsal passes | Local dry-runs **done** (§A); throwaway mechanics **owner step** (§C) |
