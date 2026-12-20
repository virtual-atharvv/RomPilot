# Prompt 2: from build-complete to market-ready

Based on `main` at `8da3e2e` (2026-12-19). This file tells the agent what to read, then gives the phases that take RomPilot from "software built" to "on the market". Roadmap rules always win over this file.

**Contents:** [What market-ready means](#1-what-market-ready-means) | [Where we are](#2-where-we-are-verified-2026-12-19) | [The prompt](#3-the-prompt-paste-this) | [Phases](#4-phases) | [Parallel tracks](#5-parallel-tracks) | [Independent audit](#6-independent-audit-checklist) | [Stop rules](#7-stop-rules-and-market-checkpoints)

## 1. What market-ready means

| Level | Product | Releases | Ready when |
|---|---|---|---|
| 1 Preview-ready | Scan, verdict, Drop and Check, sources, dry run. **Cannot write to a phone** | `v0.1.0` to `v0.4.0` | Scan gates V1 to V5 and V18, keys, ruleset, honest claims, a guide that works on a clean machine |
| 2 Install-ready | Restore and install on attested devices | Test builds, then Beta | V9 to V13 |
| 3 Market-ready | Published support matrix, signed installers, signed updates, packages, external review | `v1.0.0` | The roadmap's v1.0 gate |

Level 1 is the first public product. It is useful on its own and cannot brick anything.

## 2. Where we are (verified 2026-12-19)

| Area | State |
|---|---|
| Branches | `main` is ahead of `dev` and `pvt`; all three carry the same work |
| Software | `BUILD_README` phases A to G reported build-complete: registry pipeline, write engine behind `test-flash`, fleet simulator, fuzzing, first-run wizard, updater, package manifests |
| Registry data | 4 unsigned experimental drafts (`bluejay`, `cupid`, `dubai`, `kebab`) and 5 brand policy records |
| CI | 13 workflows; Build, CodeQL and Nightly runs on `main` are green |
| Real hardware | 2 of 10 devices scanned read-only over USB on Linux; **0 flashes** |
| Production keys | Empty tables, so production builds verify nothing |
| Releases | Only the `nightly` pre-release; no `v0.1.0` |

**Drift to fix in M0**
1. `roadmap.md` on `main` is still the previous version (no Vision, Release plan or Support matrix). Push the new one.
2. `BUILD_README.md` sits in `docs/next/`; the roadmap links to the repo root.
3. `mind.md` tracks `V1` to `V17`; the roadmap adds `V18` (wireless pairing on a real phone).
4. Release Please failed on its first run and is now manual only. It needs `O4`.
5. The `Protect main` ruleset still has empty required checks (`O2`).
6. `docs/contributors/good-first-issues.md` exists; no evidence the issues were created.

Not verified by me: the Phase B to G code itself and the test results.

## 3. The prompt (paste this)

Use the **gravitas** skill. Add **gravitas-highstakes** for keys, trust data, releases, repository settings and anything near the write path. If a skill does not load, stop and tell me.

### Read first, in this order
1. `roadmap.md` (vision, rules S1 to S12 and R1 to R6, versions, release plan, support matrix)
2. `BUILD_README.md` (phases, owner actions `O1` to `O10`, parked gates `V1` to `V18`)
3. `mind.md`
4. `docs/adr/`, `docs/security/key-ceremony.md`, this file

If any of these disagree, **the roadmap wins**. If it is silent, stop and ask.

### Run only the phase I name
Phase: **M__** (see section 4).

### Rules
- Never generate or handle production private keys, create tags or releases, change repository settings, or publish. Prepare the exact steps for me.
- Never claim a `V` gate or `O` item without real evidence. Simulator output is not hardware evidence (R6).
- Default and nightly builds must stay unable to write (R2). Test builds go only to named testers.
- No new roadmap versions; add tracks inside existing ones.
- Do not invent hashes, URLs, codenames, firmware numbers or unlock policies. Cite a primary source and date.
- Never weaken a CI check to get a green run.

### Contract
Write a task contract from the phase's **Agent** list and **Exit** criteria before editing. Anything under **Owner** or **Hardware** is a blocker you list, not a task you fake.

### Report
**What changed**, **Evidence** (real output, run URLs), **Owner and hardware blockers**, **Not verified**, then `VERDICT: PASS` or `VERDICT: FAIL -- reason`. Update `mind.md`.

## 4. Phases

```mermaid
flowchart LR
  M0[M0 Align and audit] --> M1[M1 Owner unlock] --> M2[M2 Preview readiness] --> M3[M3 Launch Preview]
  M3 --> M4[M4 Widen the Preview] --> M5[M5 Prove the write engine] --> M6[M6 Fleet and Beta] --> M7[M7 GA]
```

| Phase | Roadmap versions | Release produced | Main blocker |
|---|---|---|---|
| M0 Align and audit | n/a | none | none |
| M1 Owner unlock | n/a | none | owner |
| M2 Preview readiness | v0.1 | `v0.1.0-rc.1` | hardware (scans) |
| M3 Launch Preview | v0.1 | `v0.1.0` | M1, M2 |
| M4 Widen the Preview | v0.2, v0.3 | `v0.2.0`, `v0.3.0` | signed bundle, real files |
| M5 Prove the write engine | v0.5, v0.6 | test builds | reference phone |
| M6 Fleet and Beta | v0.7 to v0.9 | `v0.7.0` to `v0.9.0` | devices, signing, review |
| M7 GA | v1.0 | `v1.0.0` | final beta window |

### M0: align and audit
- **Agent:** move `BUILD_README.md` to the root and archive the rest of `docs/next/` into `docs/archive/next/`, fixing links; add `V18` and reconcile the ledger with the roadmap; write a **self-audit** of phases B to G (every claim in `mind.md` with file and line evidence, unverifiable ones flagged, labelled "not independent"); prove R1 and R2 with tests (stranger-signed bundle rejected in a production profile; default and nightly builds contain no write commands); find out why Release Please failed.
- **Owner:** push the new `roadmap.md`; get an **independent audit** from a fresh session or another reviewer using section 6.
- **Exit:** docs agree with code, audit report filed, no open P0 or P1.

### M1: owner unlock
- **Owner:** `O1` offline key ceremony and commit of both public keys; `O2` import the ruleset; `O3` Dependabot alerts and dependency graph; `O4` GitHub App, secrets and the `release-approval` environment. Start the long-lead items now: Windows signing route (`O6`), Apple developer account (`O7`), a reviewer for `V16`.
- **Agent:** run `scripts/verify-pinned-keys.sh`; keep docs and CI in step with the committed keys; rehearse the whole release flow on a throwaway repository (draft, approval, publish).
- **Exit:** pinned tables verified; a stranger-signed bundle is rejected in a production build; a deliberately failing pull request is blocked (`V17`); the rehearsal passes.

### M2: Preview readiness (v0.1)
- **Hardware (scan only, no flashing):** `V1` clean Windows PC, `V2` phone older than Android 11, `V3` one phone on USB and Wi-Fi, `V4` Linux and Windows hosts, `V5` 8 more devices across at least 4 brands, `V18` wireless pairing.
- **Agent:** turn each real report into a redacted fixture and a regression test that failed first; fix parser and UI problems; extend brand records for brands you scanned; adjust the first-run wizard and the EN and HI guides from real friction; label the build "Preview" in the app; write plain install notes for unsigned installers if signing is not ready; Android Scout APK build (`O9` key).
- **Owner:** audit the landing page against the README (`O10`).
- **Exit:** the roadmap's v0.1 gate; someone other than you installs and scans on a clean machine.

### M3: launch the Preview
- **Agent:** prepare release notes; after owner approval, verify checksums and provenance from a clean machine; update README badges and the landing page; draft the announcement; create at least 15 labelled issues from `docs/contributors/good-first-issues.md`.
- **Owner:** run Release Please (manual dispatch), approve the draft, publish `v0.1.0`; enable Discussions; post the announcement; start the 15 interviews (`V14`).
- **Exit:** `v0.1.0` published as a read-only Preview; install verified; first external reports triaged. **Market checkpoint** (section 7).

### M4: widen the Preview (v0.2, v0.3)
- **Needs:** the first **signed** registry bundle (`O1`), device pages exported from it for the landing page.
- **Hardware and people:** `V6` real ROM zips including wrong-device and edited ones (with permission), `V7` live source results against the official site, `V8` live HTTPS download and backup restore, one maintainer willing to publish a signed manifest.
- **Agent:** fixture and fix cycle; fuzzers clean in CI; publisher onboarding support.
- **Exit:** the v0.2 and v0.3 gates; `v0.2.0` and `v0.3.0` published, still read-only.

### M5: prove the write engine (test builds)
- **Owner:** `O5` a spare, carrier-free, unlockable reference phone (the `bluejay` draft; confirm firmware and anti-rollback notes first) and a second person.
- **Agent, in order:** dry run on the real phone showing every command with zero writes; `V9` 5 of 5 stock restores; `V12` second-person recovery from the guide; `V10` 20 of 20 clean installs; `V11` cable-drop trials at interrupt-safe steps; keep every journal.
- **Rules:** run nothing that was not shown in the dry run; stop at the first unexplained anomaly; any brick triggers the incident playbook and pauses testing; test builds are never public.
- **Exit:** the v0.5 and v0.6 gates; the reference recipe is a Tier A candidate.

### M6: Fleet and Beta (v0.7 to v0.9)
- **Owner:** a device per family (`kebab`, `dubai`, `cupid` drafts), the Xiaomi approval wait, signing in place (`O6`, `O7`, required from here), external review finished (`V16`), 30 hand-checked files and the maintainer commitment (`V14`).
- **Agent:** per-family adapters and attestations; invite-only Beta, then public; opt-in ledger and a published success rate; EN and HI parity; support matrix draft with Tier A rows only.
- **Exit:** `V13`, `V15`, `V16`; `v0.7.0`, an `rc` for v0.8, `v0.9.0` published.

### M7: GA (v1.0)
- **Agent:** verify the signed updater and anti-rollback; generate package manifests and prepare winget, Homebrew, Flatpak and AUR submissions; SBOM; the final beta window; publish the support matrix; rehearse rollback; final landing page and press kit.
- **Owner:** package submissions and accounts, notarisation, name and trademark check, who answers support.
- **Exit:** zero unrecovered bricks in the final window; every matrix row attested; `v1.0.0` published.

## 5. Parallel tracks

| Track | Always |
|---|---|
| Community | Reply to issues, review pull requests, keep good first issues stocked |
| Security | Fuzz in CI, dependency updates, key hygiene, incident drills |
| Validation | Interviews and hand-checked files (`V14`); revisit the startup plan |
| Docs and landing | Keep claims identical across README, landing page and app |
| Hardware lab | Reference Pixel, an older phone, one device per family, three host OSes |

Start long-lead work early: Windows signing, Apple account, the external reviewer, device purchases.

## 6. Independent audit checklist

Run it at the end of M0 and again at every phase end, by a session that did not write the code.
1. In a production profile, no key outside the compiled-in set ever yields `Supported`.
2. Default and nightly builds contain no write commands; test builds are separate artifacts.
3. Release workflows cannot publish without the approval step.
4. No secrets or key material in the repository or its history.
5. Registry lint rejects shell strings, S8 partitions and missing sources.
6. Drop and Check refuses traversal, bombs, symlinks and bundled scripts.
7. The updater enforces anti-rollback and refuses unsigned manifests.
8. Every status claim in README, `mind.md` and the landing page is backed by code or evidence.
9. Required checks block a failing pull request.
10. Tests were actually run; results quoted from real output.

## 7. Stop rules and market checkpoints

**Stop rules**
- Any open P0 or P1 blocks a release.
- Any unrecovered brick freezes all write testing and starts the incident playbook.
- A compromised key means publishing a revocation bundle first, explaining later.
- A hardware gate that fails twice pauses the phase for root-cause analysis.
- A claim without evidence is rejected, whoever made it.

**Market checkpoint after M3** (from the startup plan): at least 8 of 15 interviewees describe a real wrong-file problem, at least 5 people return for a second check, and at least 1 maintainer agrees to publish a signed manifest. If not, change the wedge or keep RomPilot a strong open-source project rather than spending more on Level 2 and 3.
