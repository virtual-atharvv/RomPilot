# Prompt 1: finish `docs/next` (no hardware, no testing) — Archived

> [!NOTE]
> **Archived:** Prompt 1 is complete (`T1`–`T7` merged) and `docs/next/` has been archived into `docs/archive/next/`. See [`docs/BUILD_README.md`](../../BUILD_README.md) for the live single source of truth.

Run this first. When it is merged, move on to `BUILD_README.md`.

## Before pasting
```bash
cd RomPilot && git switch pvt && git pull
```
After the agent finishes, you will have two short owner jobs (ruleset import, key ceremony). Both are listed at the end of its report.

---

## The prompt (paste everything below)

Use the **gravitas** skill. Add **gravitas-highstakes** for keys, trust data, rulesets, releases and anything near the write path. If a skill does not load, stop and tell me.

### Read first
`mind.md`, `roadmap.md`, every file in `docs/next/`, `docs/security/key-ceremony.md`, `registry/README.md`, `registry/recipe.schema.json`.

### Scope
Finish every `docs/next` item that needs **no phone, no private key and no other person**.

Testing is out of scope for now. Do not run, simulate-as-proof or claim any hardware scan, install, cable-drop, clean-Windows, live-network, interview or audit item. Simulator output is never hardware evidence.

### Never
- Generate, read or store production private keys.
- Enable device writes in default or nightly builds.
- Weaken or skip a CI check.
- Invent hashes, URLs, codenames, firmware numbers or unlock policies.
- Add runtime shell strings or run vendor scripts.

### Task contract
```json
{
  "mode": "implement",
  "objective": "Close all non-hardware, non-key, non-human items of docs/next and make every remaining item explicit",
  "acceptance_criteria": [
    "every open item in docs/next is tagged OWNER, HARDWARE, EXTERNAL or VALIDATION with one line on how to close it",
    "docs, mind.md and README agree with the code on main",
    ".github/rulesets/protect-main.json exists and names the real check names",
    "a script checks the pinned-key tables after the ceremony, and release builds fail while they are empty",
    "registry/recipes holds unsigned experimental drafts with a primary-source URL and retrieval date on every fact",
    "CI validates registry/** against the schema",
    "real_flash_enabled is still false in default builds",
    "no key material or secrets in the diff"
  ],
  "non_goals": ["hardware or live-network testing", "key generation", "enabling writes", "new roadmap versions"],
  "risk": "high",
  "budget": "balanced",
  "allowed_write_scope": ["docs/**", ".github/**", "registry/**", "scripts/**", "mind.md", "README.md"],
  "verification": "full"
}
```

### Tasks
**T1 Truth sync.** Compare each status claim in `docs/next`, `mind.md` and `README.md` with the code on `main`. Fix mismatches, including rows that still describe hand-written crypto or put a merged step on `pvt`. Show evidence (file and line) for each corrected claim.

**T2 Ruleset as code.** Add `.github/rulesets/protect-main.json` for GitHub's "Import a ruleset": require a pull request, one approval, and the status checks `PR gate` and CodeQL (confirm exact names from recent workflow runs). Block force pushes and deletion. Add `docs/security/repo-settings.md` with the import steps and this check:
```bash
gh api repos/virtual-atharvv/RomPilot/rulesets
```
Do not change repository settings yourself.

**T3 Key ceremony readiness.**
- `scripts/verify-pinned-keys.sh`: after the owner commits keys, check that both tables are non-empty and different from each other, keys are 32-byte hex with unique IDs, and none matches a test or dev key.
- A CI step that fails release builds while a production table is empty.
- Rewrite `key-ceremony.md` as a numbered single-sitting runbook (offline machine, `crates/signer`, backups, what to commit, what never to commit) plus a "flip day" section describing what changes once keys exist.

**T4 Registry drafts.** From primary sources only (vendor and ROM project documentation), draft **unsigned**, `experimental: true` recipes under `registry/recipes/` for: a carrier-free, unlockable Pixel with official LineageOS support (confirm model, firmware and anti-rollback notes on its wiki page), one Motorola model and one global OnePlus model. Put the source URL and retrieval date on every fact. Take ROM hashes only from official feeds. If the schema can hold brand unlock policies (Samsung One UI 8+, Xiaomi approval, Huawei, vivo, ASUS), draft them; if it cannot, write an ADR proposing the change and stop there. Add CI schema validation for `registry/**`. Label every draft "unsigned: owner signs offline".

**T5 Publisher onboarding (docs only).** `docs/publishers/README.md` and an issue template "Publisher onboarding": how a ROM maintainer creates a signed `rompilot.json`, makes a publisher key with the signer CLI, submits the public key and revokes it. State clearly that a signature means "from this publisher", never "safe".

**T6 Validation kit (prep only, optional).** `docs/validation/`: a 15-person interview script, a CSV tracker for 30 hand-checked files, and outreach text that respects each group's rules. Contact no one.

**T7 Close out.** Open a PR to `dev` with **Safety evidence** filled in. Update `docs/next/00_START_HERE.md` and `mind.md`. Then **stop** and print four lists: OWNER, HARDWARE, EXTERNAL, VALIDATION. Start no new roadmap version.

### Report format
**What changed**, **Evidence** (real command output), **Not verified**, then `VERDICT: PASS` or `VERDICT: FAIL -- reason`.
