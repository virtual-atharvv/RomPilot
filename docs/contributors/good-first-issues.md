# Good First Issues for Outside Contributors (15 Ready-to-File Issues)

Every issue below maps directly to [`docs/BUILD_README.md` Section 9](../BUILD_README.md#9-tasks-for-outside-contributors). **None of these tasks requires owning or flashing a physical Android phone.**

> [!NOTE]
> **Live issue status & repository labels:** All 15 issues were **filed live on 2026-12-20** as GitHub issues [#78](https://github.com/virtual-atharvv/RomPilot/issues/78)–[#92](https://github.com/virtual-atharvv/RomPilot/issues/92) (`spec #1 → issue #78` … `spec #15 → issue #92`) with labels `good first issue` plus per-task area labels (`documentation`, `i18n`, `rust`, `packaging`, `ci`, `web`, `java`, `device-support`), and **all 15 issues (`#78`–`#92`) have been completed and closed** (including owner `O10` sign-off on `#90` on 2026-12-21). The specifications below remain the archival parser source of truth; `scripts/create_good_first_issues.py --apply` is idempotent (skips existing titles) and `--dry-run` still prints the plan. Existing issue templates under [`.github/ISSUE_TEMPLATE/`](../../.github/ISSUE_TEMPLATE/config.yml) use `bug`, `enhancement`, `device-support`, `publisher-onboarding`, and `priority:p0`.

---

## Summary Index

| # | Category (`BUILD_README` §9) | Phase | Skill | Issue Title |
|---|---|---|---|---|
| 1 | Review Hindi strings | F | Hindi | `[i18n] Audit desktop UI Hindi translations in apps/desktop/src/i18n.ts for natural phrasing and safety accuracy` |
| 2 | Review Hindi strings | F | Hindi | `[i18n] Review Hindi user guide and CanIFlash Hindi summaries for terminology parity` |
| 3 | Draft recipe research | B, D | Android knowledge | `[Device] Research primary-source unsigned experimental draft recipe for another unlockable Pixel or Nothing phone` |
| 4 | Draft recipe research | B, D | Android knowledge | `[Device] Document primary-source unlock policy & carrier exclusions for an additional Motorola or global OnePlus model` |
| 5 | Write a fuzz target | E | Rust | `[Fuzz] Expand OTA/fastboot/legacy archive fuzz corpus and edge-case tests in crates/inspect` |
| 6 | Write a fuzz target | E | Rust | `[Fuzz] Add malformed JSON & signature-envelope fuzz seeds for crates/sources and crates/vault updater` |
| 7 | Package manifests | G | packaging | `[Packaging] Validate generated winget manifests against winget-pkgs schema and silent installer switches` |
| 8 | Package manifests | G | packaging | `[Packaging] Test and refine Homebrew Cask, Flatpak metainfo, and AUR PKGBUILD/.SRCINFO generation` |
| 9 | Troubleshooting guide | F | writing | `[Docs] Expand Windows OEM USB & fastboot driver troubleshooting matrix by brand` |
| 10 | Troubleshooting guide | F | writing | `[Docs] Add non-Debian Linux udev setup instructions (Fedora, Arch, openSUSE) to user guides` |
| 11 | CI checks | E, F | YAML | `[CI] Add automated relative Markdown link & GitHub Action SHA-pinning lint check to PR CI` |
| 12 | CI checks | G | YAML | `[CI] Expand .github/workflows/test_release_scripts.py edge-case tests for generate_release_notes.py and notify_telegram.py` |
| 13 | Landing page audit | F | web | `[Web] Wire Phase B static devices.json and O10 truth badges into rompilot.vercel.app` |
| 14 | Android Scout | F | Java | `[Scout] Refresh apps/android-scout/assets/devices.tsv from LineageOS wiki with CC BY-SA 3.0 check` |
| 15 | Android Scout | F | Java | `[Scout] Expand ScanTest.java unit tests for DER key-attestation edge cases and getprop redaction` |

---

## Hindi Translation Review (Phase F · Skill: `Hindi`)

### Issue 1
- **Title:** `[i18n] Audit desktop UI Hindi translations in apps/desktop/src/i18n.ts for natural phrasing and safety accuracy`
- **Labels:** `good first issue`, `i18n`, `documentation`
- **Phase:** `F`
- **Skills:** `Hindi`
- **Scope:** Review every entry under `hi:` in [`apps/desktop/src/i18n.ts`](../../apps/desktop/src/i18n.ts) (no phone needed). Focus especially on **S12** data-erasure consents, **S7** anti-relock warnings, **L1** Expert-lane full-access warnings, and `Nightly` write-disabled notices so Devanagari हिन्दी phrasing is natural, unambiguous, and never softens a safety refusal.
- **Acceptance Criteria:**
  - [ ] Every key in `TRANSLATIONS.hi` is reviewed against `TRANSLATIONS.en` for accurate safety meaning and natural Devanagari grammar.
  - [ ] Technical identifiers (`USB`, `Wi-Fi`, `SHA-256`, `Drop & Check`, `L0`/`L1`/`L2`/`L3`, `S4`/`S7`/`S12`) remain consistent across all screens.
  - [ ] `npm --prefix apps/desktop run lint && npm --prefix apps/desktop run typecheck && npm --prefix apps/desktop test` pass cleanly.

### Issue 2
- **Title:** `[i18n] Review Hindi user guide and CanIFlash Hindi summaries for terminology parity`
- **Labels:** `good first issue`, `i18n`, `documentation`
- **Phase:** `F`
- **Skills:** `Hindi`
- **Scope:** Proofread [`docs/guides/user-guide-hi.md`](../guides/user-guide-hi.md) against [`docs/guides/user-guide-en.md`](../guides/user-guide-en.md), plus the 4-line `hindiSummary(...)` verdicts and button labels in [`apps/android-scout/src/dev/rompilot/scout/MainActivity.java`](../../apps/android-scout/src/dev/rompilot/scout/MainActivity.java).
- **Acceptance Criteria:**
  - [ ] All command blocks, URLs, file paths (`/sdcard/DCIM`, `Pictures`, `Documents`, `Download`), and `udev`/`plugdev` commands match `user-guide-en.md` verbatim.
  - [ ] Data-erasure and backup-limitation warnings in `user-guide-hi.md` match the tone and precision of the English guide.
  - [ ] If `MainActivity.java` strings change, `./apps/android-scout/test.sh` passes cleanly.

---

## Primary-Source Draft Recipe Research (Phase B, D · Skill: `Android knowledge`)

### Issue 3
- **Title:** `[Device] Research primary-source unsigned experimental draft recipe for another unlockable Pixel or Nothing phone`
- **Labels:** `good first issue`, `device-support`, `documentation`
- **Phase:** `B`, `D`
- **Skills:** `Android knowledge`
- **Scope:** Beyond the existing `4` unsigned drafts (`bluejay`, `dubai`, `kebab`, `cupid`), research one additional carrier-free, unlockable Google Pixel (e.g., `lynx` / `panther` / `cheetah`) or Nothing device using **only primary sources** (manufacturer support docs + official LineageOS wiki YAML/install guide + LineageOS API v2 build metadata), following [`registry/recipes/README.md`](../../registry/recipes/README.md) and [`registry/recipe.schema.json`](../../registry/recipe.schema.json). Mark strictly `"experimental": true`, `"hardware_attested": false`, `"tested_units": 0`, and `"unsigned: owner signs offline"`. Do **not** invent hashes or firmware versions.
- **Acceptance Criteria:**
  - [ ] New `registry/recipes/<codename>.json` file validates cleanly under `python3 -B scripts/validate_registry.py`.
  - [ ] Every codename, model/SKU, carrier exclusion, partition name, and SHA-256 cites an exact primary `https://` URL and `YYYY-MM-DD` retrieval date in `hardware_attestation.notes`.
  - [ ] Zero shell scripts or unverified mirror URLs appear in the recipe.

### Issue 4
- **Title:** `[Device] Document primary-source unlock policy & carrier exclusions for an additional Motorola or global OnePlus model`
- **Labels:** `good first issue`, `device-support`, `documentation`
- **Phase:** `B`, `D`
- **Skills:** `Android knowledge`
- **Scope:** Beyond `dubai.json` and `kebab.json`, verify and document exact carrier exclusions (e.g., Verizon/AT&T/T-Mobile SKUs), vendor prerequisite wait periods, and `ab_copy_partitions` or firmware prerequisites for another candidate Motorola or global OnePlus codename in [`registry/recipes/`](../../registry/recipes/README.md), using official vendor pages and LineageOS wiki data only.
- **Acceptance Criteria:**
  - [ ] Carrier-locked variants are explicitly listed under `variant_constraints.blocked_carriers` / `blocked_project_ids`.
  - [ ] `unlock_policy` follows `crates/registry` Serde compatibility rules (`kind: "requires_vendor_approval"` includes a non-empty `reason`; `kind: "allowed"` omits `reason`).
  - [ ] `python3 -B scripts/validate_registry.py` passes with zero errors.

---

## Parser Fuzz Targets (Phase E · Skill: `Rust`)

### Issue 5
- **Title:** `[Fuzz] Expand OTA/fastboot/legacy archive fuzz corpus and edge-case tests in crates/inspect`
- **Labels:** `good first issue`, `rust`, `enhancement`
- **Phase:** `E`
- **Skills:** `Rust`
- **Scope:** Add deterministic malformed and adversarial seed files/unit tests for `crates/inspect` covering truncated ZIP headers, malformed `META-INF/com/android/metadata`, crafted `payload_properties.txt`, `android-info.txt` newline/whitespace tricks, and legacy `updater-script` AST edge cases (must always fail closed to `L0Refused` or `L1FitsUnknownOrigin`, never escalate to `L2`/`L3`, and never panic).
- **Acceptance Criteria:**
  - [ ] New seed corpus entries and regression tests live under `crates/inspect` / `fuzz/` without touching real phones or adding `unsafe` code.
  - [ ] Zero panics, infinite loops, or out-of-memory allocations on bounded inputs.
  - [ ] `cargo clippy -p inspect --all-targets --locked -- -D warnings` and `cargo test -p inspect --locked` pass.

### Issue 6
- **Title:** `[Fuzz] Add malformed JSON & signature-envelope fuzz seeds for crates/sources and crates/vault updater`
- **Labels:** `good first issue`, `rust`, `enhancement`
- **Phase:** `E`
- **Skills:** `Rust`
- **Scope:** Build structured and corrupted JSON seed inputs targeting `crates/sources` (LineageOS/crDroid/`/e/OS` feed parsers + `rompilot.json` Path B publisher manifests) and `crates/vault` (`rompilot.update.v1` update manifest verifier), verifying deep nesting, huge numeric fields, URL authority smuggling (`@`, `\`, non-`443` ports), and verify-before-parse failure paths.
- **Acceptance Criteria:**
  - [ ] Adversarial URL/JSON cases are rejected cleanly without panicking.
  - [ ] `cargo test -p sources -p vault --locked` and `cargo clippy -p sources -p vault --all-targets --locked -- -D warnings` pass.

---

## Packaging Manifests: winget, Homebrew, Flatpak & AUR (Phase G · Skill: `packaging`)

### Issue 7
- **Title:** `[Packaging] Validate generated winget manifests against winget-pkgs schema and silent installer switches`
- **Labels:** `good first issue`, `packaging`, `enhancement`
- **Phase:** `G`
- **Skills:** `packaging`
- **Scope:** Review the `winget/manifests/v/virtual-atharvv/RomPilot/<ver>/` templates generated by [`scripts/generate_package_manifests.py`](../../scripts/generate_package_manifests.py) against official `microsoft/winget-pkgs` validation rules (`wingetcreate` / `winget validate`), including locale metadata, SPDX `GPL-3.0-only` license fields, uppercase `InstallerSha256`, and NSIS vs MSI installer entries.
- **Acceptance Criteria:**
  - [ ] Generated `winget` YAML files validate cleanly against the `1.6.0` (or latest) `winget-manifest` JSON schemas.
  - [ ] `python3 -B scripts/generate_package_manifests.py --self-test` continues to pass cleanly.

### Issue 8
- **Title:** `[Packaging] Test and refine Homebrew Cask, Flatpak metainfo, and AUR PKGBUILD/.SRCINFO generation`
- **Labels:** `good first issue`, `packaging`, `enhancement`
- **Phase:** `G`
- **Skills:** `packaging`
- **Scope:** Audit the Homebrew Cask (`homebrew/Casks/rompilot.rb`), Flatpak (`flatpak/io.rompilot.desktop.yml` + `io.rompilot.desktop.metainfo.xml`), and AUR (`aur/PKGBUILD` + `aur/.SRCINFO`) output templates in [`scripts/generate_package_manifests.py`](../../scripts/generate_package_manifests.py) using standard static linters (`brew audit` / `appstreamcli validate` / `namcap` or `shellcheck` on `PKGBUILD`).
- **Acceptance Criteria:**
  - [ ] `io.rompilot.desktop.metainfo.xml` passes `appstreamcli validate` / XML validation with accurate `<id>io.rompilot.desktop</id>` and `<project_license>GPL-3.0-only</project_license>`.
  - [ ] `aur/.SRCINFO` stays 100% synchronized with `aur/PKGBUILD` (including pre-release `pkgver` sanitization and `android-udev` / WebKitGTK runtime dependencies).
  - [ ] `python3 -B scripts/generate_package_manifests.py --self-test` passes cleanly.

---

## Troubleshooting Documentation (Phase F · Skill: `writing`)

### Issue 9
- **Title:** `[Docs] Expand Windows OEM USB & fastboot driver troubleshooting matrix by brand`
- **Labels:** `good first issue`, `documentation`
- **Phase:** `F`
- **Skills:** `writing`
- **Scope:** Enhance Section 7 of [`docs/guides/user-guide-en.md`](../guides/user-guide-en.md) (and mirror in [`docs/guides/user-guide-hi.md`](../guides/user-guide-hi.md)) with official vendor driver URLs and Windows Device Manager troubleshooting steps for Google Pixel, Motorola, OnePlus, Xiaomi, and Samsung (explicitly preserving RomPilot's rule of never bundling or silently installing third-party drivers).
- **Acceptance Criteria:**
  - [ ] Only verified official manufacturer support URLs are included (no third-party repackaged driver sites).
  - [ ] Both `ADB` and `Bootloader / Fastboot` Device Manager states are explained clearly for non-technical users.

### Issue 10
- **Title:** `[Docs] Add non-Debian Linux udev setup instructions (Fedora, Arch, openSUSE) to user guides`
- **Labels:** `good first issue`, `documentation`
- **Phase:** `F`
- **Skills:** `writing`
- **Scope:** Document verified package names and `udevadm` reload commands for Fedora, Arch Linux, and openSUSE alongside the existing Debian/Ubuntu `android-sdk-platform-tools-common` + `plugdev` instructions in [`docs/guides/user-guide-en.md`](../guides/user-guide-en.md) and [`docs/guides/user-guide-hi.md`](../guides/user-guide-hi.md).
- **Acceptance Criteria:**
  - [ ] Exact distro package names (`android-tools` / `android-udev`) are verified against official distribution package docs.
  - [ ] Commands include safe non-root `udev` group setup and `adb kill-server && adb devices` verification.

---

## CI Checks (Phase E, F, G · Skill: `YAML`)

### Issue 11
- **Title:** `[CI] Add automated relative Markdown link & GitHub Action SHA-pinning lint check to PR CI`
- **Labels:** `good first issue`, `ci`, `enhancement`
- **Phase:** `E`, `F`
- **Skills:** `YAML`
- **Scope:** While `scripts/check_i18n_parity.py` and `scripts/validate_registry.py` already run in [`.github/workflows/build_pull_request.yml`](../../.github/workflows/build_pull_request.yml), there is not yet an automated PR check verifying that relative `[text](path)` Markdown links resolve across `README.md`, `CONTRIBUTING.md`, `mind.md`, and `docs/**/*.md` (nor flagging stale pre-archive `docs/next/` links) or asserting every third-party `uses:` step in `.github/workflows/*.yml` stays pinned to a 40-character hex commit SHA. Add a zero-dependency stdlib Python script under `scripts/` (with `--self-test`) and wire it into `build_pull_request.yml`.
- **Acceptance Criteria:**
  - [ ] Link checker verifies every relative Markdown link across repo `.md` files (excluding `target/` and `node_modules/`) and exits `1` on broken targets or unarchived `docs/next/` links.
  - [ ] Workflow lint step confirms zero unpinned third-party `uses:` references (`@vN` / branch tags without a 40-char SHA) across `.github/workflows/*.yml`.
  - [ ] Script `--self-test` covers both positive and negative fixtures cleanly and runs in `build_pull_request.yml` with read-only `GITHUB_TOKEN`.

### Issue 12
- **Title:** `[CI] Expand .github/workflows/test_release_scripts.py edge-case tests for generate_release_notes.py and notify_telegram.py`
- **Labels:** `good first issue`, `ci`, `enhancement`
- **Phase:** `G`
- **Skills:** `YAML`
- **Scope:** Extend the standard-library test suite in [`.github/workflows/test_release_scripts.py`](../../.github/workflows/test_release_scripts.py) (currently 5 tests covering `.github/workflows/generate_release_notes.py`) to test missing/empty/malformed `SHA256SUMS` handling, pre-release vs GA release-note banners, commit-fallback grouping without GitHub PRs, and [`.github/workflows/notify_telegram.py`](../../.github/workflows/notify_telegram.py) secret-redaction guarantees on HTTP/network failure paths.
- **Acceptance Criteria:**
  - [ ] `notify_telegram.py` tests prove `TELEGRAM_BOT_TOKEN` never appears in stdout, stderr, or formatted error strings when requests fail.
  - [ ] `generate_release_notes.py` tests cover pre-release vs stable badges, empty/missing `SHA256SUMS`, and fallback commit rendering without live network calls.
  - [ ] `python3 -m unittest discover -s .github/workflows -p "test_*.py" -v` runs in PR CI and passes cleanly.

---

## Landing Page Audit & Integration (Phase F · Skill: `web`)

### Issue 13
- **Title:** `[Web] Wire Phase B static devices.json and O10 truth badges into rompilot.vercel.app`
- **Labels:** `good first issue`, `web`, `documentation`
- **Phase:** `F`
- **Skills:** `web`
- **Scope:** Using [`docs/guides/landing-page-audit.md`](../guides/landing-page-audit.md) as the specification, implement a static `devices.json` renderer and automated build-time claim checker for `rompilot.vercel.app` (external web repo) so device cards always surface `experimental`, `hardware_attested`, `tested_units`, `Nightly` write-disabled warnings, and `/releases` + `/releases/tag/nightly` download links accurately.
- **Acceptance Criteria:**
  - [ ] Landing page displays explicit `Writes Disabled (Nightly Safe)` and `0 real phones flashed` notices matching `README.md`.
  - [ ] Unsigned / unattested recipes visibly show an `Experimental / Unsigned Draft` badge and never render as `Supported`.
  - [ ] Every item in Section 4 of [`docs/guides/landing-page-audit.md`](../guides/landing-page-audit.md) is checked off for Owner `O10`.

---

## Android Scout (`CanIFlash`) `devices.tsv` & Java Tests (Phase F · Skill: `Java`)

### Issue 14
- **Title:** `[Scout] Refresh apps/android-scout/assets/devices.tsv from LineageOS wiki with CC BY-SA 3.0 check`
- **Labels:** `good first issue`, `java`, `device-support`
- **Phase:** `F`
- **Skills:** `Java`
- **Scope:** Update [`apps/android-scout/assets/devices.tsv`](../../apps/android-scout/assets/devices.tsv) cleanly from [`LineageOS/lineage_wiki`](https://github.com/LineageOS/lineage_wiki) preserving the exact 6-column tab-separated schema (`slug`, `name`, `codename`, `models` pipe-separated, `maintained` `0|1`, `version`) and keeping CC BY-SA 3.0 attribution intact in [`apps/android-scout/README.md`](../../apps/android-scout/README.md) and [`fastlane/metadata/android/en-US/full_description.txt`](../../fastlane/metadata/android/en-US/full_description.txt).
- **Acceptance Criteria:**
  - [ ] Every line in `assets/devices.tsv` has exactly 6 tab-separated fields, zero blank codenames, and valid `0`/`1` maintained flag.
  - [ ] `./apps/android-scout/test.sh` passes cleanly (note whether `crates/probe/tests/fixtures/android-scout.json` stays identical or needs intentional review).

### Issue 15
- **Title:** `[Scout] Expand ScanTest.java unit tests for DER key-attestation edge cases and getprop redaction`
- **Labels:** `good first issue`, `java`, `enhancement`
- **Phase:** `F`
- **Skills:** `Java`
- **Scope:** Add JDK-only unit assertions in [`apps/android-scout/test/ScanTest.java`](../../apps/android-scout/test/ScanTest.java) covering `Scan.attestedUnlocked(...)` (malformed lengths, missing `[704] rootOfTrust`, hardware vs software disagreement with `ro.boot.flash.locked`), Samsung One UI 8+ / Huawei / vivo / ASUS `UnlockBlocked` logic, and `Scan.parseGetprop(...)` rejection of IMEI/serial/account lines.
- **Acceptance Criteria:**
  - [ ] New assertions test both positive and negative/malformed inputs using only JDK assertions (no external JARs or Gradle required).
  - [ ] `./apps/android-scout/test.sh` executes cleanly and passes (`ScanTest OK`).
