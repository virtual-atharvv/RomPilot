<div align="center">
  <img src="assets/logo.svg" width="96" alt="RomPilot logo">
  <h1>Contributing to RomPilot</h1>
  <p>A mistake here can brick someone's phone. Careful work is the most valuable kind.</p>
</div>

**Contents:** [Ground rules](#ground-rules) | [Ways to help](#ways-to-help) | [Setup](#setup) | [Workflow](#workflow) | [Testing](#testing) | [Safety-critical changes](#safety-critical-changes) | [Device recipes](#device-recipes) | [Review](#review) | [AI-assisted work](#ai-assisted-work) | [Reporting problems](#reporting-problems)

> [!NOTE]
> The project is pre-alpha (`v0.0.1`). Default and `Nightly` desktop builds keep device writes **disabled (`real_flash_enabled: false`)**; software Phases A–H are built and merged on `main`, while physical hardware testing (`V1`–`V18`, `2/10` real scans, `0` real phones flashed) and owner key/settings gates (`O1`–`O9`; `O10` complete 2026-12-21) remain parked. Check [`mind.md`](mind.md) and [`docs/BUILD_README.md`](docs/BUILD_README.md) for the current state.

## Ground rules

Read the safety invariants in [`roadmap.md`](roadmap.md#2-safety-invariants-never-negotiable) first. We will not merge:

- FRP, screen-lock or carrier-lock bypasses, or unlock exploits.
- Automatic bootloader relocking.
- Code that guesses when a device or response is unknown.
- ROM images, binaries, keys, tokens or anyone's personal identifiers.
- Device facts, hashes or links that were not verified.

Be respectful and specific. Critique the work, not the person. Questions from beginners are welcome.

## Ways to help

| Contribution | Good first step | Needs a spare phone |
|---|---|---|
| Rust core | Pick a crate task in the current milestone | No |
| Desktop UI | Accessibility, clear wording, error states | No |
| Simulator | Add a failure case such as a pulled cable | No |
| Device recipe | Open a *Device support request* | **Yes** |
| Testing | Run a scan and report wrong results (from v0.1) | Any phone for scanning |
| Documentation, Hindi, and Spanish translations | Fix anything that confused you | No |

For anything larger than a small fix, open an issue first and say you are working on it.

## Setup

Commands are for Kali Linux and other Debian-based systems.

```bash
sudo apt update && sudo apt install -y git nodejs npm adb fastboot build-essential curl wget file \
  libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Fork the repository on GitHub, then:

```bash
git clone https://github.com/<your-username>/RomPilot.git
cd RomPilot
git remote add upstream https://github.com/virtual-atharvv/RomPilot.git
git fetch upstream
git switch -c feat/sim-unplug-case upstream/dev
```

## Workflow

```mermaid
flowchart LR
  A[Issue] --> B[Branch from dev] --> C[Change and test] --> D[Pull request] --> E[Automated checks] --> F[Human review] --> G[Merge to dev]
```

### Branch names

`feat/<area>-<topic>`, `fix/<area>-<topic>`, `docs/<topic>`, `recipe/<brand>-<codename>`

### Commit messages

[Conventional Commits](https://www.conventionalcommits.org/): `type(scope): summary`

- **Types:** `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`
- **Scopes:** `transport`, `probe`, `registry`, `verdict`, `planner`, `executor`, `sim`, `ui`, `ci`

```text
feat(verdict): refuse when fastboot and Android codenames differ
fix(executor): resume after an interrupted boot image write
docs: explain wireless pairing
```

The pull request title follows the same format.

### Before you push

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked

cd apps/desktop
npm ci && npm run lint && npm run typecheck && npm test && npm run build
```

## Testing

Automated tests **never** touch a real phone. Use `crates/sim`.

| You changed | Include |
|---|---|
| `transport` | Parsing tests for good, malformed and timed-out responses |
| `verdict` | A golden file per new case, including a refusal |
| `planner`, `executor` | Fault injection at every new step, showing resume or recovery |
| `registry` | Rejection of bad signature, bad hash and unknown fields |
| `apps/desktop` | Component tests; a screenshot in the pull request |

Regenerate golden files only when the behaviour change is intended, then read every line of the diff:

```bash
UPDATE_GOLDEN=1 cargo test -p verdict --test golden
```

**Manual hardware testing** is optional and at your own risk. Use a spare phone, never your daily one, and record model, codename, firmware and result.

## Safety-critical changes

Changes under `crates/transport`, `crates/planner`, `crates/executor`, `crates/registry` or `registry/` are safety-critical. In the pull request, fill in **Safety evidence**:

- Which invariants (S1 to S12) the change touches.
- Test or simulator output.
- What happens if the cable, power or app fails halfway.
- Hardware tested, or "none".

The automated review fails a safety-critical pull request whose evidence section is empty or only a few words.

## Device recipes

> [!WARNING]
> A wrong recipe can hard-brick many phones. Draft recipes are unsigned JSON files under [`registry/recipes/`](registry/recipes/README.md) (`<codename>.json`) matching [`registry/recipe.schema.json`](registry/recipe.schema.json) (`1.0.0`, `"additionalProperties": false`) and [`registry/recipes/REVIEW_CHECKLIST.md`](registry/recipes/REVIEW_CHECKLIST.md); brand-wide unlock rules live under `registry/brands/<brand>.json` matching [`registry/brand-policy.schema.json`](registry/brand-policy.schema.json).

A recipe pull request will need:

- [ ] Exact `codename`, `models`, and `skus`, plus carrier/region limits in `variant_constraints`
- [ ] Primary `https://` source URLs and `YYYY-MM-DD` UTC retrieval dates on every fact in `hardware_attestation.notes` (no forum scraping or bulk wiki vendoring)
- [ ] Verified SHA-256 digests and exact byte sizes for `roms[]`, `boot_partitions[]`, and (when available) `stock_restore` — never invent missing hashes
- [ ] S8 critical partitions omitted unless `allow_critical_partition: true` is justified in a reviewed recipe
- [ ] `"experimental": true`, `"hardware_attested": false`, `"tested_units": 0`, and `"unsigned: owner signs offline"` until physical unit attestation & offline owner signing

Draft JSON shape (placeholders only — matches [`registry/recipe.schema.json`](registry/recipe.schema.json)):

```json
{
  "format_version": "1.0.0",
  "codename": "<codename>",
  "models": ["<model-number>"],
  "skus": ["<hardware-sku>"],
  "family": "pixel",
  "unlock_method": "fastboot_flashing_unlock",
  "unlock_policy": {
    "kind": "allowed"
  },
  "variant_constraints": {
    "blocked_carriers": ["<carrier>"],
    "allowed_regions": ["<region>"],
    "blocked_project_ids": ["<carrier-sku>"]
  },
  "roms": [
    {
      "project": "LineageOS",
      "version": "<version>",
      "sha256": "<64-char-lowercase-sha256>",
      "archive_filename": "<rom-archive.zip>",
      "archive_bytes": 1,
      "boot_partitions": [
        {
          "partition": "boot",
          "image_filename": "boot.img",
          "sha256": "<64-char-lowercase-sha256>",
          "bytes": 1,
          "allow_critical_partition": false
        }
      ]
    }
  ],
  "actions": [
    "UnlockGuidance",
    "RebootBootloader",
    "FlashPartition",
    "VerifyBoot"
  ],
  "hardware_attestation": {
    "experimental": true,
    "hardware_attested": false,
    "tested_units": 0,
    "notes": "unsigned: owner signs offline | Retrieved YYYY-MM-DD UTC | Primary sources: https://..."
  }
}
```

Validate any registry or brand change before pushing:

```bash
python3 -B scripts/validate_registry.py --self-test
python3 -B scripts/validate_registry.py
```

Recipes are data. They select typed actions (`RecipeActionKind`) and never contain shell commands.

## Review

1. **`PR gate`** must be green.
2. The **automated review** adds labels and warnings. It is a set of heuristics, not an approval.
3. A **maintainer** reviews using [the code review guide](.github/instructions/code-review.instructions.md), in this order: device safety, security, privacy, reliability, honest wording.

Address comments with new commits so reviewers can see what changed. A safety concern blocks the merge until it is resolved with evidence.

## AI-assisted work

Allowed, with the same bar as any other work. You are responsible for every line: understand it, run it, and check any device fact or dependency it introduced. Never let an agent run write or erase commands against a real phone unattended. The project prompt is in [`prompt.md`](prompt.md).

## Reporting problems

| Situation | Use |
|---|---|
| Phone does not boot or lost data | **Flash failure** issue (urgent). Do not relock or keep flashing |
| Wrong behaviour, phone fine | **Bug report** |
| New phone | **Device support request** |
| Idea | **Feature request** |
| Vulnerability | Private report, see [`SECURITY.md`](SECURITY.md) |

Remove serial numbers and IMEI from every log and screenshot.

## Licensing

Licensed under the **GNU GPL-3.0** (see [`LICENSE`](LICENSE)). By contributing, you agree your work is released under that licence. Do not copy code or data whose licence you have not checked.
