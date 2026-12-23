# Prompt 3: redesign the RomPilot desktop UI

Based on `main` at `f42e1b2` (2026-12-23). The findings below were **measured** by building the frontend and running it in a browser in its preview mode (mock data, no Tauri) at 1280×800 and 900×600. States that need a real phone may look different in the installed app.

**Contents:** [Findings](#1-findings) | [Goal and limits](#2-goal-and-limits) | [Design direction](#3-design-direction) | [Information architecture](#4-information-architecture) | [Screens](#5-screen-requirements) | [Copy](#6-copy) | [Acceptance](#7-acceptance-criteria) | [Work phases](#8-work-phases) | [The prompt](#9-the-prompt-paste-this) | [Owner decisions](#10-owner-decisions)

## 1. Findings

| # | Finding | Evidence |
|---|---|---|
| 1 | The look is a generic slate-and-sky-blue dashboard with gradient washes, and nothing ties it to RomPilot's identity | `index.css`: `--accent: #38bdf8`, navy surfaces; the logo, banner and README use ink, parchment, brass, oxblood and verdigris |
| 2 | Fonts are not bundled | 0 `@font-face` rules; the app relies on Inter being installed |
| 3 | Walls of text | Words per screen: Connect 530, Trust & Verify 363, Device Flash 283, Support 277. Pages are 1,700 to 3,200 px tall at an 800 px viewport |
| 4 | The primary action is below the fold | Header, five status pills, language row, six tabs, a wizard strip and a licence card come first. On Drop & Check the drop zone starts about 1,200 px down |
| 5 | Internal vocabulary in default views | "ADR D-010", "S12", "R2", "mDNS", "TlsPairing", "-s targeted probes", "fail-closed", "dev-sim", "Ed25519": 12 hits on Connect, 15 on Trust & Verify, 8 on Device Flash |
| 6 | The headline result has no design | "Trust & Verify" is a toolbox (paste registry JSON, hash fields, update manifest, backup path), not a verdict |
| 7 | Repeated chrome | The platform-tools card appears on several tabs; the status pills repeat across header and card |
| 8 | Contradictory wizard state | "Step 1 of 4 completed" while step 1 reads "Next", step 2 reads "Done" and the header says "No device scanned" |
| 9 | Inconsistent system | 10 different border radii, about 36 text nodes at 11.7 to 12.6 px, nav tabs 33 px tall, dark only, one reduced-motion rule |
| 10 | "Device Flash" is a tab, yet writes are disabled in default builds | A dead feature given first-class navigation |

**Keep:** axe-core reports 0 violations on the home screen; a 2 px focus outline is visible; no horizontal scroll at 900×600; English, Hindi and Spanish exist; the scope copy is honest.

## 2. Goal and limits

**Goal:** someone who has never heard of adb can connect a phone, read a plain verdict with its evidence, check a file they already have, and understand what RomPilot will not do. Expert controls stay available, but out of the way.

**Must not change:** trust, verdict, transport, executor or key policy; `real_flash_enabled` stays false in default and nightly builds; no new write capability; no feature removed (move it, do not delete it).

**Allowed new dependencies:** locally bundled fonts only (OFL). Anything else needs a written reason.

## 3. Design direction

Decide it, then test it against the generic defaults.

**Tokens (from `assets/`):** ink `#100E14`, panel `#19151D`, parchment `#EDE3CC`, muted `#B5AC99`, brass `#C49B52`, oxblood `#B0414F`, verdigris `#5FA790`, warning `#D4707C`. Check contrast before using brass or oxblood for text.

**Type:** Fraunces for the product name and the verdict headline only; Inter for the interface; IBM Plex Mono for codenames, hashes and commands. Bundle with `@fontsource` packages. The CSP is `default-src 'self'`, so fonts must be local files.

**One memorable moment:** the verdict. The logo's needle swings and settles once when a result arrives, then stays still. Everything else is quiet. Respect `prefers-reduced-motion`.

**Avoid:** a blue accent on slate; identical rounded cards everywhere; a pill for every fact; all-caps labels and eyebrow labels above headings; strings joined with middle dots; decorative gradients.

**Process:** write the plan (tokens, type, layout, ASCII wireframes), compare it with what you would produce for any dashboard, revise what reads as a default and say what changed. Only then build, take screenshots and critique them.

## 4. Information architecture

Proposed; refine it and justify any change.

| Tab | Holds |
|---|---|
| Phone | Connect (USB, Wi-Fi, import a report), platform-tools status, scan |
| Verdict | The result, its evidence and one next step |
| Files | Drop and Check |
| ROMs | Official sources |
| Help | Report a problem, logs, guides |
| Advanced | Registry bundle check, hash tools, update manifest, backup, flash-plan rehearsal; the simulator only in Developer mode |

- Name tabs by outcome. Use numbers only inside the first-run sequence.
- "Device Flash" moves into Advanced with a plain line: "Installing is not available in this preview."
- **Top bar:** logo, name, one phone chip ("Pixel 6a, ready" or "No phone"), language, a Settings menu (Developer mode, About and technical status). Keep one small, permanent "Preview, read-only" label. Honesty must stay visible.
- **First run:** replace the four-card strip, the licence card and the pill rows with a single one-step-at-a-time flow and a progress indicator. Afterwards, platform-tools is a status chip with a licence dialog.

## 5. Screen requirements

**Phone.** One primary action. A three-way chooser (USB cable, Wi-Fi, import) that defaults to USB. Live guidance for `unauthorized`, `no permissions` (with a copyable Linux fix) and `offline`. After detection, a device card with a single "Scan this phone" button. Polling is quiet.

**Verdict.** A result hero: the verdict in plain words, one sentence of reason, an evidence list (codename, model, bootloader, Android version, source and date), one next-step button and "Share redacted report". Each of the five verdicts has an icon, a word and a colour; never colour alone. A line that nothing will be written.

**Files.** The whole window is a drop target. A result appears at once with its trust level in plain words, for example "Fits your phone, origin unknown" for L1, with icon, word and colour. A multi-file set shows whether it is coherent. Source URL and expected hash sit in a collapsed "Advanced" area.

**ROMs.** Results grouped by project with an "Official" mark; "Source unavailable" is never shown as "no builds"; clear verification progress for downloads.

**Help.** Report a problem (redacted bundle), logs, user-guide links.

**Advanced.** The current toolbox, regrouped and labelled for experts.

Every screen needs designed **empty, loading, success and error** states.

## 6. Copy
- Sentence case, plain verbs, one job per line. The same action keeps the same name everywhere.
- No internal IDs (ADR numbers, S1 to S12, R1 to R6) outside Advanced and the docs. Hashes in monospace with a copy button.
- First use of a technical term gets a one-line gloss.
- Errors say what happened and what to do next; they do not apologise.
- English, Hindi and Spanish at parity (`scripts/check_i18n_parity.py`). Test the longest strings.

## 7. Acceptance criteria
- At the default window (1040×760) each screen's primary action is visible without scrolling. Default views stay near 150 words (Phone) and 120 (others).
- A test scans rendered default views and finds none of: `ADR`, `S12`, `R2`, `mDNS`, `TlsPairing`, `Ed25519`, `fail-closed`.
- All fonts bundled; the CSP is unchanged; no network font requests.
- axe-core: 0 violations on every screen and state. Keyboard-only path completes connect, scan, verdict and a file check. Focus is always visible. Targets at least 36 px tall.
- No horizontal scroll from 800×600 to 1920×1080; text at 125 % does not clip.
- Tokens: one spacing scale, at most 3 radii, at most 6 type sizes.
- Screenshots in English, Hindi and Spanish at 1040×760 and 1440×900 for each state, produced by a dev-only script (build, then Playwright in preview mode) and attached to each pull request.
- Existing checks stay green (typecheck, lint, tests, i18n parity); report the bundle size change.
- `git diff` shows no changes under `crates/**`.
- Optional: a light parchment theme that follows the system setting.

## 8. Work phases
| Phase | Work | Stop for |
|---|---|---|
| U0 Plan | `docs/design/ui-plan.md`: tokens, IA, wireframes, review against defaults | **Owner approval** |
| U1 Foundation | Tokens, fonts, shell, base components, i18n keys | |
| U2 Phone and Verdict | The two screens that carry the product | Owner review of screenshots |
| U3 Files and ROMs | Drop and Check, sources | |
| U4 Help and Advanced | Regroup the toolbox, Developer mode | |
| U5 Polish | States, motion, accessibility, Hindi and Spanish, tests, guide screenshots | |

One small pull request per phase into `dev`, with screenshots.

## 9. The prompt (paste this)

Use the **gravitas** skill. If it does not load, stop and tell me.

Read, in order: `roadmap.md`, `docs/BUILD_README.md`, `mind.md`, this file. The roadmap wins any conflict.

Run only phase **U__**. Start with U0 and stop for my approval.

Rules:
- Do not touch `crates/**`, key policy or any write path. Keep everything reachable, even if moved.
- Never claim an accessibility or visual result without a screenshot or tool output.
- Keep the honest "Preview, read-only" notice visible.
- No new dependency except bundled fonts, without a written reason.

Report **What changed**, **Evidence** (screenshots, axe output), **Not verified**, then `VERDICT: PASS` or `VERDICT: FAIL -- reason`. Update `mind.md`.

## 10. Owner decisions
1. Approve the U0 plan before any code.
2. Light parchment theme: yes or no.
3. Keep Spanish, or limit to English and Hindi until the product settles.
4. Use the same tokens on the landing page so app and site match.
