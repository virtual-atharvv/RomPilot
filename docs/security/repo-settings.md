# Repository Settings & `main` Branch Ruleset Guide

RomPilot stores its intended `main` branch protection policy in version control at [`.github/rulesets/protect-main.json`](../../.github/rulesets/protect-main.json).

> [!IMPORTANT]
> Repository rulesets must be applied by a repository owner/admin in GitHub Settings. Automated coding agents must not mutate repository settings directly.

## What `.github/rulesets/protect-main.json` enforces
- **Target branch:** `refs/heads/main` (`enforcement: active`)
- **History integrity:** Blocks branch **deletion** (`deletion`) and **force pushes** (`non_fast_forward`)
- **Pull requests before merging:** Requires a pull request targeting `main`, **at least 1 approving review** (`required_approving_review_count: 1`), stale-review dismissal on push, and unresolved-thread resolution
- **Required status checks (strict up-to-date branch policy):**
  1. `PR gate` (`integration_id: 15368` — GitHub Actions job in [`.github/workflows/build_pull_request.yml`](../../.github/workflows/build_pull_request.yml))
  2. `CodeQL` (`integration_id: 57789` — GitHub Code Scanning summary check on PRs to `main`)

### Verified check-run names from recent `main` / PR `#59` runs (`eef3eb3`, `c2db62f`)
Checking `gh api repos/virtual-atharvv/RomPilot/commits/c2db62f/check-runs` on PR `#59` (`dev -> main`) reported:
- `PR gate` (`app.id: 15368`, `github-actions`, `conclusion: success`)
- `CodeQL` (`app.id: 57789`, `github-advanced-security`, `conclusion: neutral`)
- Dynamic CodeQL workflow jobs (`app.id: 15368`, `github-actions`):
  - `Analyze (actions)`
  - `Analyze (java-kotlin)`
  - `Analyze (rust)`
  - `Analyze (javascript-typescript)`

If GitHub Code Scanning shows `"CodeQL"` (`57789`) waiting on a target branch that only runs language jobs via CodeQL Default Setup, confirm in **Settings -> Code security -> Code scanning** that CodeQL analysis is active on pull requests and `main` (and verify whether your org expects `CodeQL` or individual `Analyze (<lang>)` checks in the UI status-check picker).

## Owner import steps (GitHub UI)
1. Open **`https://github.com/virtual-atharvv/RomPilot/settings/rules`**.
2. Review existing ruleset **`Protect main`** (`id: 29472145`, currently `required_approving_review_count: 0`, `required_status_checks: []`).
   - Either delete the old unconfigured `Protect main` ruleset and click **New ruleset -> Import a ruleset**, uploading [`.github/rulesets/protect-main.json`](../../.github/rulesets/protect-main.json),
   - Or manually edit ruleset `29472145` to match every setting in [`.github/rulesets/protect-main.json`](../../.github/rulesets/protect-main.json).
3. Save changes and confirm **Bypass list** remains empty (or tightly scoped to emergency admin recovery).

## CLI verification command (run after importing)
```bash
gh api repos/virtual-atharvv/RomPilot/rulesets
```

Inspect the full ruleset JSON with:
```bash
gh api repos/virtual-atharvv/RomPilot/rulesets --jq '.[] | {id, name, enforcement}'
gh api repos/virtual-atharvv/RomPilot/rulesets/<RULESET_ID>
```

## Deliberate-failure verification check ([`01_STABILIZE.md`](../archive/next/01_STABILIZE.md) Task 6)
After importing the ruleset, verify that a test PR with a failing check (for example, failing formatting or unit test) cannot be merged into `main`, then close that test PR without merging.

## Code security & Dependency Graph (`O3`)
Checking `gh api repos/virtual-atharvv/RomPilot --jq '.security_and_analysis'` and `/dependency-graph/sbom`:
- `secret_scanning`: **enabled**
- `secret_scanning_push_protection`: **enabled**
- `dependabot_security_updates`: **disabled**
- `dependency-graph/sbom`: **404 Not Found** (`Dependency graph` disabled)

Owner setup in **Settings -> Code security**:
1. Enable **Dependency graph** (activates GitHub `actions/dependency-review-action` enforcement on pull requests in [`.github/workflows/build_pull_request.yml`](../../.github/workflows/build_pull_request.yml); until then `cargo-deny` and `rustsec/audit-check` still run strictly).
2. Enable **Dependabot alerts** (and optionally **Dependabot security updates**).
