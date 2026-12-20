# M0 Self-Audit — 2026-12-20 (Prompt 2, Phase M0)

> **NOT INDEPENDENT.** This is an agent self-audit of Phases B–G claims plus a fresh-context,
> read-only subagent pass over the Prompt 2 §6 checklist (a session that did not write the
> Phase H code, but the same toolchain/model family). It does **not** satisfy the M0 owner
> item "independent audit from a fresh session or another reviewer" in the human sense, and
> it is not `V16` (external security review). A genuinely independent audit remains open.

- **Baseline:** `pvt` @ `86e3964` (Phase H + Phase A promotion, PR #67 to `dev`), 2026-12-20.
- **Method:** §6 checklist evidence gathered read-only (file:line + live GitHub API), then the
  R1/R2 proof tests and full suites run by the agent on this tree (outputs quoted below).
  Roadmap wins over Prompt 2 where they conflict (Prompt 2 §3).

## Drift reconciliation (Prompt 2 §2)

| # | Drift item | Disposition (2026-12-20 evidence) |
|---|---|---|
| 1 | `roadmap.md` still previous version | **Prepared, merge pending.** New roadmap (Vision `roadmap.md:7`, Release plan `:199`, Support matrix `:230`) is committed on `pvt` in PR #67; owner merges `pvt -> dev -> main`. |
| 2 | `BUILD_README.md` in `docs/next/`; roadmap links root | **Decided: keep `docs/BUILD_README.md`.** Prompt 2 M0 says move to root, but the roadmap links `(docs/BUILD_README.md)` at `roadmap.md:3` and Prompt 2 §3 states the roadmap wins. Phase A promotion (this loop's predecessor commit) already placed it at `docs/BUILD_README.md`; moving to root would break 539 verified Markdown links and every canonical reference in README/mind. |
| 3 | Ledger stops at V17; roadmap adds V18 | **Fixed in M0.** V18 row (wireless pairing on a real Android 11+ phone) added to `docs/BUILD_README.md` §6; all current-state ranges reconciled to `V1`–`V18` in BUILD_README/mind/README. Historical session-log mentions of `V1`–`V17` intentionally retained (append-only history). |
| 4 | Release Please failed first run, now manual-only; needs O4 | **Root cause found.** Run `50430184687` (Release Please, push to `main`, 2026-12-19) concluded `failure` after creating `release-please--branches--main`: GitHub Actions was not permitted to create pull requests (repo setting / owner `O4`). Mitigation already in tree: `.github/workflows/release-please.yml` is `workflow_dispatch`-only, `main`-only, with the O4 comment. Full fix = owner enables Actions PR creation or installs the GitHub App (`O4`). |
| 5 | `Protect main` ruleset has empty required checks | **Still true, owner-blocked.** Live API 2026-12-20: ruleset `29472145`, `required_approving_review_count: 0`, `required_status_checks: []`. Template `.github/rulesets/protect-main.json` (1 approval + `PR gate` + CodeQL) is ready; import is owner `O2`. Tracked as finding F2 (P1, settings). |
| 6 | Good-first-issues exist; no evidence issues were created | **Confirmed, sequenced.** Live open issues = `[]` (2026-12-20). The 15 specs in `docs/contributors/good-first-issues.md` + `scripts/create_good_first_issues.py` (dry-run verified) are ready to file at **M3** (Prompt 2 §4 M3 agent item), which requires M1+M2 exits first. Filing now would contradict the Phase F anti-spam sequencing. |

## §6 Independent-audit checklist — evidence map

| # | Check | Verdict | Evidence |
|---|---|---|---|
| 1 | No non-compiled-in key yields `Supported` (production) | **PROVED** | Tables empty `&[]` (`crates/registry/src/pinned_keys.rs:8,16,25`); `production_pinned` sets `allow_unpinned_custom_key: false` (`crates/registry/src/lib.rs:389`); custom key only under `cfg(any(test, feature="dev-key-override"))` (`:947`); verdict custom-key → `Unverified`, unverified registry → `UnknownDevice` (`crates/verdict/src/lib.rs:298-322`); release `compile_error!` for override features (`apps/desktop/src-tauri/src/lib.rs:3-10`). Tests **run 2026-12-20**: `non_override_build_rejects_unknown_keys_even_when_policy_sets_allow_unpinned`, `production_pinned_policy_rejects_unknown_key_bundle`, `custom_key_override_trust_policy_behavior` — all PASS. |
| 2 | Default/nightly builds contain no write commands; test builds separate | **PROVED** | `default = []`, executor optional / `test-flash`-only (`apps/desktop/src-tauri/Cargo.toml:15,17,32`); `real_flash_enabled: cfg!(feature="test-flash")`; default invoke handler omits Step 5 IPC. Tests **run 2026-12-20**: `desktop_default_build_disables_all_write_features_and_step5_handlers`, `default_build_disables_all_writes_and_omits_step5_commands` — PASS. Nightly workflow builds featureless and only repackages; `test-flash-build.yml` is dispatch-only behind a literal `YES`. |
| 3 | Release workflows cannot publish without approval | **OWNER-BLOCKED (P1)** | YAML proved: `release.yml` drafts first, `publish_release` gated on `environment: release-approval` + needs chain; pinned-key `verify` gate blocks earlier while tables empty. **Live gap:** `gh api .../environments` → `total_count: 0` — the `release-approval` environment does not exist, so no required-reviewer protection is configured. Owner `O4`. → Finding F1. |
| 4 | No secrets/key material in repo or history (pattern-scoped) | **PROVED** | Tracked-file greps for private-key headers and token patterns: no hits, no `.pem/.p12/.keystore/.env` files. PEM *parser constants* in `crates/signer/src/key_loader.rs:11-13` and synthetic test seeds (uniform-byte fixtures) are not key material; `scripts/verify-pinned-keys.sh` forbids all uniform/test seeds from production tables. Signing APIs are `#[cfg(any(test, feature="test-signing"))]`-gated. |
| 5 | Registry lint rejects shell strings, S8 partitions, missing sources | **PROVED** | `lint_recipe_value` + S8/shell/provenance codes (`crates/registry/src/lib.rs`, `S8_CRITICAL_PARTITION`, `SHELL_SYNTAX`, `MISSING_PROVENANCE_URL/DATE`); Python mirror in `scripts/validate_registry.py`. Tests: `recipe_lint_enforces_s8_shell_experimental_and_provenance_and_accepts_repo_drafts`, signer lint test, Python self-test negative cases — PASS 2026-12-20. |
| 6 | Drop & Check refuses traversal, bombs, symlinks, bundled scripts | **PARTIAL (P2, by design)** | Traversal/bomb/symlink refusals proved in `crates/inspect/src/archive_guard.rs` + corpus cases C23/C24 and staging-symlink test (PASS 2026-12-20 run via workspace suite). Bundled scripts are **warned, not refused** at inspect time: RomPilot never executes archive scripts (S11), official fastboot zips legitimately contain `flash-all` scripts, and execution uses typed actions only (planner rejects script-driven plans). Accepted design; wording in UI/report must stay explicit. → Finding F3. |
| 7 | Updater enforces anti-rollback, refuses unsigned manifests | **PROVED** | `crates/vault/src/updater.rs` `verify_signed_update_manifest`: pinned/revoked gate, `manifest_version` + SemVer anti-downgrade, Stable prerelease gate, signature-before-parse. Tests `signed_update_refuses_tampering_downgrade_prerelease_revoked_and_bad_hosts`, `signed_update_verifies_pinned_key_resumes_and_stages_cleanly` — PASS in workspace run 2026-12-20. |
| 8 | Status claims backed by code/evidence | **PARTIAL (P2, fixed in M0)** | Spot-checks true: 11 crates, 5 brand records, empty key tables, 13 SHA-pinned workflows (65 `uses:`), 7 fuzz targets, 279 i18n keys, 808 Scout devices. Stale current-state counts found and **fixed in M0**: "4 drafts" → 6 in README (×2) and mind snapshot; ADR range `0001`–`0014` → `0015`; link count 525 → 539. Historical dated log text intentionally unchanged. → Finding F4 (closed). |
| 9 | Required checks block a failing PR | **OWNER-BLOCKED (P1)** | Live ruleset `29472145`: 0 approvals, `required_status_checks: []` (same evidence as drift #5). A red `PR gate` today does not block merge to `main`. Owner `O2` import + `V17` deliberately-failing-PR proof. → Finding F2. |
| 10 | Tests actually run; results quoted | **PROVED** | CI wiring verified in `build_pull_request.yml`/`build.yml`/`release.yml`/`test-flash-build.yml`/`fuzz.yml`. Agent-run 2026-12-20: workspace `cargo test` **168 passed / 0 failed (2 ignored)**, clippy `-D warnings` clean, fmt clean, Vitest **17/17**, Scout test PASS, all Python/Bash self-tests PASS. PR #67 CI (run `50600720927`): `check`, `windows-check`, `cargo-deny/RustSec`, `dependency-review`, `PR gate` all **pass**. |

## Findings

- **P0:** none found in code or docs.
- **P1 (owner settings, pre-existing tracked items — not code defects):**
  - F1: `release-approval` environment absent → publish approval gate inert live. Owner `O4`.
  - F2: `Protect main` ruleset requires 0 approvals / 0 checks → failing PR not blocked. Owner `O2` (+ `V17` proof after import).
- **P2:**
  - F3: bundled-script archives warn rather than refuse at inspect (accepted design; never executed). No code change in M0; keep UI wording explicit.
  - F4: stale snapshot counts — **fixed in M0** (see checklist #8).

## M0 exit assessment

- Docs agree with code after the V18 reconciliation and stale-count fixes above: **yes** (539-link check clean).
- Audit report filed: **this file** (labelled not independent).
- No open **code** P0/P1: **yes**. The two P1s are owner repository-settings items (`O2`, `O4`) already tracked in `docs/BUILD_README.md` §7; they block M1/M3 exits, not M0's "align and audit" scope. They are **not** claimed closed.
- Owner M0 items remaining: merge PR #67 (pushes the new `roadmap.md` to `main`/`dev`), and commission a truly independent audit (fresh human/reviewer session re-running §6) — see `docs/BUILD_README.md` owner ledger.
