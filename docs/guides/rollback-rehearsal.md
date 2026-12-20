# Rollback & Fix-Forward Rehearsal Runbook

**Status:** procedure ready; **never rehearsed against a real RomPilot release** (there are no
`v*.*.*` tags yet). Rehearse on a **throwaway GitHub repository** only — never create, edit,
or delete a tag or release in `virtual-atharvv/RomPilot` for practice.

Policy: [`release-checklist-and-rollback.md`](./release-checklist-and-rollback.md) §4 —
immutable tags, fix-forward only. Registry-bundle recall is separate:
[`registry-recall-runbook.md`](./registry-recall-runbook.md). Brick/incident response:
[`incident-drill.md`](./incident-drill.md) and [`v0.9-incident-playbook.md`](./v0.9-incident-playbook.md).

## Why rehearse

The policy only works if the operator can execute it under pressure: demoting a release,
editing notes without moving the tag, cutting a fix-forward patch with strict SemVer
monotonicity, and holding downstream package submissions. This runbook proves the mechanics
against a disposable repository so no step is improvised during a real incident.

## What is rehearsed vs. owner-gated

| Step | Rehearsable now (agent/operator) | Blocked on |
|---|---|---|
| Demote release to pre-release (`--prerelease --latest=false`) | Yes, throwaway repo | — |
| Prepend `> [!WARNING]` notice to release notes (tag untouched) | Yes, throwaway repo | — |
| Verify tag/asset immutability (tag SHA unchanged, checksums unchanged) | Yes, throwaway repo | — |
| Fix-forward patch version round-trip (strict SemVer bump) | Yes, local/throwaway | — |
| Anti-rollback refusal in the updater | Yes, unit tests in `crates/vault` | — |
| Signed release approval gate refuses publish without approval | **No** | `O4` (`release-approval` environment/secrets) |
| `SHA256SUMS.sig` verification after demotion | **No** | `O1` (release signing key) |
| Withholding package registry submissions (winget/Homebrew/Flatpak/AUR) | Process only | Owner accounts |

Do not claim the owner-gated rows as rehearsed until they run for real.

## 1. Mechanics rehearsal on a throwaway repository

Create a disposable public repo (`<owner>/rompilot-rollback-rehearsal`) and a dummy
release. Every `gh release` command below targets **only** that repo:

```bash
REPO="<owner>/rompilot-rollback-rehearsal"

# Seed a fake "bad release" v0.9.9 and an untouched older v0.9.8.
gh release create v0.9.8 --repo "$REPO" --title "v0.9.8" --notes "prior good release"
gh release create v0.9.9 --repo "$REPO" --title "v0.9.9" --notes "simulated flawed release"
gh release view v0.9.9 --repo "$REPO" --json tagName,isPrerelease,isLatest,targetCommitish

# 1. Demote (exactly the command from policy §4.2).
gh release edit v0.9.9 --repo "$REPO" --prerelease --latest=false

# 2. Prepend a prominent warning to the notes without touching the tag or assets.
gh release edit v0.9.9 --repo "$REPO" --notes \
  $'> [!WARNING]\n> Simulated drill: do not install v0.9.9. Superseded by v0.9.10.\n\n<original notes>'

# 3. Prove immutability: tag target commit and release assets are unchanged.
gh release view v0.9.9 --repo "$REPO" --json tagName,isPrerelease,isLatest,assets
```

Confirm: `isPrerelease: true`, `isLatest: false`, the tag still points at the same commit,
and the warning appears at the top of the notes.

## 2. Fix-forward patch round-trip

On a scratch branch of the throwaway repo (or locally without pushing a real tag):

1. Apply a trivial fix, update the version in `Cargo.toml` and
   `apps/desktop/src-tauri/tauri.conf.json` from `Y.Z` to `Y.(Z+1)` — never reuse or
   re-number `Y.Z`.
2. Regenerate package manifests with
   `python3 -B scripts/generate_package_manifests.py --help` (dry-run inputs in `/tmp` only)
   and confirm the printed version is `Y.(Z+1)`.
3. Create a fresh draft release for `vY.(Z+1)` and confirm the old tag's assets no longer
   appear in the "latest" position.
4. Anti-rollback check (real code, no keys needed):
   ```bash
   cargo test -p vault --locked updater
   ```
   Expected: the updater refuses a manifest with a lower version than the running build.

## 3. Downstream submission checklist (process drill)

Write down — do not submit anywhere — the exact pending items for winget, Homebrew, Flatpak,
and AUR for the flawed version, and mark each "hold" or "withdraw". For real incidents this
list goes in the incident record before the fix-forward release is cut.

## 4. Record the rehearsal

Append to the session log in [`mind.md`](../../mind.md):

```md
- **YYYY-MM-DD (rollback/fix-forward mechanics rehearsal, throwaway repo `<owner>/repo`):**
  demoted vX.Y.Z to pre-release, prepended warning, verified tag/asset immutability; cut
  fix-forward vX.Y.(Z+1) round-trip; `cargo test -p vault --locked updater` PASS.
  Owner-gated rows (approval environment, signed checksums) **not rehearsed**.
```

## Re-run triggers

- Before the first tagged `v0.1.0` release (mechanics step 1 and 2 at minimum).
- After any change to `release.yml`, `release-please.yml`, or the rollback policy.
- After `O1`/`O4` complete, when the signed/approved path becomes available.
