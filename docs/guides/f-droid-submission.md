# F-Droid Submission & Reproducible Build Guide (`CanIFlash` / Android Scout)

This guide documents how [`apps/android-scout`](../../apps/android-scout/README.md) (`CanIFlash`, package ID `dev.rompilot.scout`) is packaged for **F-Droid** using its pure-JDK/SDK [`build.sh`](../../apps/android-scout/build.sh) pipeline without Gradle or network dependencies during compilation.

---

## 1. Current Readiness & Open Gates

Do **not** open an upstream `fdroiddata` merge request until the remaining hardware/owner prerequisites are satisfied:

| Gate | Status | Requirement |
|---|---|---|
| **Pure-SDK deterministic build & JDK tests** | Ready | [`test.sh`](../../apps/android-scout/test.sh) & [`build.sh --unsigned`](../../apps/android-scout/build.sh) run offline with JDK 17+ and Android SDK (`platforms;android-36`, `build-tools;36.0.0`). |
| **Zero-permission manifest & privacy statement** | Ready | [`AndroidManifest.xml`](../../apps/android-scout/AndroidManifest.xml) declares zero `<uses-permission>` entries (`android:allowBackup="false"`); documented in [`PRIVACY.md`](../../apps/android-scout/PRIVACY.md). |
| **Fastlane text, icon & feature graphic** | Ready | `title.txt`, `short_description.txt`, `full_description.txt`, `changelogs/1.txt`, `images/icon.png` (`512×512`), and `images/featureGraphic.png` (`1024×500`). |
| **Physical phone screenshots (`V18`)** | **Open (`[HARDWARE]`)** | `fastlane/metadata/android/en-US/images/phoneScreenshots/` is intentionally absent until genuine captures are taken on physical Android hardware under [`V18`](../BUILD_README.md#6-parked-testing-ledger). Never submit simulated or emulator-faked screenshots. |
| **Android Scout release keystore (`O9`)** | **Open (`[OWNER]`)** | Optional for F-Droid-signed APKs, **required** before attaching `Binaries:` for F-Droid reproducible-build verification against GitHub Releases (until [`O9`](../BUILD_README.md#7-owner-actions), CI APKs are debug-signed). |
| **Tagged release on `main`** | **Open** | Upstream `fdroiddata` requires a real, tagged commit on `main` matching `android:versionCode` and `android:versionName`. |

---

## 2. Licensing Separation (`ADR 0014` / `D-014`)

Per [ADR `0014`](../adr/0014-lineage-wiki-licence-and-scout-distribution.md):

- **Application source code (`GPL-3.0-only`):** All Java source files (`apps/android-scout/src/**`, `apps/android-scout/test/**`), manifest, icons, and build/test scripts are licensed under **`GPL-3.0-only`**.
- **Bundled device list (`CC BY-SA 3.0`, kept separate):** [`apps/android-scout/assets/devices.tsv`](../../apps/android-scout/assets/devices.tsv) is derived from [`LineageOS/lineage_wiki`](https://github.com/LineageOS/lineage_wiki) and remains strictly licensed under **`CC BY-SA 3.0`** (`https://creativecommons.org/licenses/by-sa/3.0/`). Because CC BY-SA 3.0 does not have one-way GPLv3 compatibility, `devices.tsv` is **never** relicensed as `GPL-3.0-only` and keeps explicit upstream attribution in:
  - [`apps/android-scout/README.md`](../../apps/android-scout/README.md)
  - [`apps/android-scout/PRIVACY.md`](../../apps/android-scout/PRIVACY.md)
  - [`fastlane/metadata/android/en-US/full_description.txt`](../../fastlane/metadata/android/en-US/full_description.txt)
  - Runtime UI footer in [`MainActivity.java`](../../apps/android-scout/src/dev/rompilot/scout/MainActivity.java) (`Source: LineageOS wiki, CC BY-SA 3.0` in EN/HI/ES)

Include this boundary explicitly in the `fdroiddata` merge request description so reviewers can audit the mixed code/data asset attribution immediately.

---

## 3. Fastlane Metadata Layout

[`fastlane/metadata/android/en-US/`](../../fastlane/metadata/android/en-US/full_description.txt) provides F-Droid store metadata directly in-repo:

- [`title.txt`](../../fastlane/metadata/android/en-US/title.txt) — `CanIFlash (RomPilot Scout)`
- [`short_description.txt`](../../fastlane/metadata/android/en-US/short_description.txt) — concise one-line store summary
- [`full_description.txt`](../../fastlane/metadata/android/en-US/full_description.txt) — accurate read-only scope, `rompilot.scout.v1` JSON export, and `GPL-3.0-only` / `CC BY-SA 3.0` licence notice
- [`changelogs/1.txt`](../../fastlane/metadata/android/en-US/changelogs/1.txt) — matches `android:versionCode="1"`
- [`images/icon.png`](../../fastlane/metadata/android/en-US/images/icon.png) — `512×512` launcher emblem
- [`images/featureGraphic.png`](../../fastlane/metadata/android/en-US/images/featureGraphic.png) — `1024×500` feature banner (`RomPilot · CanIFlash` / `Know before you flash`)
- `images/phoneScreenshots/` — **omitted intentionally until [`V18`](../BUILD_README.md#6-parked-testing-ledger) physical hardware capture**

---

## 4. `fdroiddata` Metadata Template (`metadata/dev.rompilot.scout.yml`)

Use this metadata file when preparing the `fdroiddata` submission fork after tagging a release commit on `main`:

```yaml
Categories:
  - System
License: GPL-3.0-only
WebSite: https://rompilot.vercel.app
SourceCode: https://github.com/virtual-atharvv/RomPilot
IssueTracker: https://github.com/virtual-atharvv/RomPilot/issues
Changelog: https://github.com/virtual-atharvv/RomPilot/releases

AutoName: CanIFlash (RomPilot Scout)

RepoType: git
Repo: https://github.com/virtual-atharvv/RomPilot.git

Builds:
  - versionName: '0.1.0'
    versionCode: 1
    commit: v0.1.0
    subdir: apps/android-scout
    output: build/RomPilot-android-scout-unsigned.apk
    test: ./test.sh
    build: ./build.sh --unsigned

AutoUpdateMode: None
UpdateCheckMode: None
```

### Build & Metadata Notes for F-Droid Reviewers

- **Gradle-free pure-SDK build:** `build.sh --unsigned` compiles Java 17 bytecode (`javac --release 17`), converts to DEX (`d8 --min-api 24`), compiles/links resources and `assets/devices.tsv` (`aapt2`), packages `classes.dex` (`zip -q -X`), and aligns (`zipalign -f 4`) into `apps/android-scout/build/RomPilot-android-scout-unsigned.apk`. No Gradle daemon, Maven repository, or third-party `.jar`/`.aar` dependencies are fetched at build time.
- **SDK resolution:** `build.sh` resolves the Android SDK root via `$ANDROID_HOME` (falling back to `$ANDROID_SDK_ROOT` or `$HOME/Android/Sdk`) and targets `platforms;android-36` + `build-tools;36.0.0`.
- **Deterministic timestamps (`SOURCE_DATE_EPOCH`):** `build.sh` normalizes file mtimes under `build/` from `SOURCE_DATE_EPOCH` (defaulting to `git log -1 --format=%ct`) with `TZ=UTC` and `LC_ALL=C`.
- **Shared fixture test (`./test.sh`):** Running inside `subdir: apps/android-scout` preserves access to `../../crates/probe/tests/fixtures/android-scout.json`, verifying JSON schema compatibility with the Rust desktop app offline using only `javac` + `java -ea`.
- **Versioning & reproducible `Binaries:`:** Keep `AutoUpdateMode: None` / `UpdateCheckMode: None` (manual `fdroiddata` bumps) unless Android Scout's `android:versionName` and `android:versionCode` are kept synchronized with repository `v*.*.*` tags. Once `O9` release signing is active and a signed GitHub Release APK (`RomPilot-<ver>-android-scout.apk`) ships, `Binaries: https://github.com/virtual-atharvv/RomPilot/releases/download/v%v/RomPilot-%v-android-scout.apk` may be added for F-Droid reproducible-build verification.

---

## 5. Pre-Submission Local Verification

Run these checks locally before submitting to `fdroiddata`:

```bash
# 1. Run pure-JDK Scout unit & fixture tests
./apps/android-scout/test.sh

# 2. Verify deterministic unsigned APK build
export SOURCE_DATE_EPOCH="$(git log -1 --format=%ct)"
./apps/android-scout/build.sh --unsigned
sha256sum apps/android-scout/build/RomPilot-android-scout-unsigned.apk

./apps/android-scout/build.sh --unsigned
sha256sum apps/android-scout/build/RomPilot-android-scout-unsigned.apk

# 3. Inspect manifest permissions and metadata in the built APK
"${ANDROID_HOME:-$HOME/Android/Sdk}/build-tools/36.0.0/aapt2" dump badging \
  apps/android-scout/build/RomPilot-android-scout-unsigned.apk
"${ANDROID_HOME:-$HOME/Android/Sdk}/build-tools/36.0.0/aapt2" dump permissions \
  apps/android-scout/build/RomPilot-android-scout-unsigned.apk
```

In a local `fdroiddata` checkout (with `fdroidserver` installed), validate the metadata file and isolated build before opening the upstream MR:

```bash
fdroid readmeta
fdroid lint dev.rompilot.scout
fdroid build --verbose --test dev.rompilot.scout
```
