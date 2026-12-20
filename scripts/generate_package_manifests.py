#!/usr/bin/env python3
"""Generate checksum-substituted downstream package manifests for RomPilot releases.

Produces manifests inside `--out-dir` from a release `--version` and `SHA256SUMS` file:
  - winget/manifests/v/virtual-atharvv/RomPilot/<ver>/virtual-atharvv.RomPilot.{yaml,locale.en-US.yaml,installer.yaml}
  - homebrew/Casks/rompilot.rb
  - flatpak/io.rompilot.desktop.yml + flatpak/io.rompilot.desktop.metainfo.xml
  - aur/PKGBUILD + aur/.SRCINFO

Zero external Python dependencies (runs cleanly on stock Python 3.10+).
"""

from __future__ import annotations

import argparse
from datetime import datetime, timezone
from pathlib import Path
import re
import shlex
import sys
import tempfile
from urllib.parse import quote
import xml.etree.ElementTree as ET
from xml.sax.saxutils import escape as xml_escape

from winget_manifest_validator import (
    WingetValidationError,
    validate_winget_manifest,
)

DEFAULT_REPO = "virtual-atharvv/RomPilot"
PACKAGE_ID = "virtual-atharvv.RomPilot"
APP_ID = "io.rompilot.desktop"
APP_NAME = "RomPilot"
DEVELOPER_ID = "io.github.virtual-atharvv"
DEVELOPER_NAME = "RomPilot Contributors"
SHORT_DESCRIPTION = "Fail-closed Android diagnostics and recovery installer"
LICENSE_SPDX = "GPL-3.0-only"
FLATPAK_RUNTIME_VERSION = "24.08"
AUR_PACKAGE_NAME = "rompilot-bin"
AUR_RUNTIME_DEPENDS = (
    "webkit2gtk-4.1",
    "gtk3",
    "libayatana-appindicator",
    "openssl",
    "android-udev",
)
WINGET_MANIFEST_VERSION = "1.6.0"
WINGET_VERSION_SCHEMA = f"winget-manifest.version.{WINGET_MANIFEST_VERSION}.schema.json"
WINGET_LOCALE_SCHEMA = f"winget-manifest.defaultLocale.{WINGET_MANIFEST_VERSION}.schema.json"
WINGET_INSTALLER_SCHEMA = f"winget-manifest.installer.{WINGET_MANIFEST_VERSION}.schema.json"
SILENT_SWITCHES = {
    "nullsoft": ("/S", "/S"),
    "msi": ("/qn", "/qb"),
}

MAX_CHECKSUMS_BYTES = 1024 * 1024
SEMVER_RE = re.compile(r"^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z][0-9A-Za-z.-]*)?$")
TAG_RE = re.compile(r"^v?[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z][0-9A-Za-z.-]*)?$")
REPO_RE = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$")
SHA256_LINE_RE = re.compile(r"^(?P<digest>[0-9a-fA-F]{64})\s+\*?(?P<filename>.+?)\s*$")
SAFE_FILENAME_RE = re.compile(r"^[A-Za-z0-9._+-]+$")


class ManifestError(ValueError):
    """Raised when input version, tag, repo, or SHA256SUMS fails validation."""


def normalize_version(raw: str) -> str:
    cleaned = raw.strip()
    if cleaned.startswith("v"):
        cleaned = cleaned[1:]
    if not SEMVER_RE.fullmatch(cleaned):
        raise ManifestError(f"invalid SemVer version {raw!r} (expected X.Y.Z or X.Y.Z-prerelease)")
    return cleaned


def normalize_tag(raw: str | None, version: str) -> str:
    if not raw:
        return f"v{version}"
    cleaned = raw.strip()
    if not TAG_RE.fullmatch(cleaned):
        raise ManifestError(f"invalid release tag {raw!r}")
    return cleaned if cleaned.startswith("v") else f"v{cleaned}"


def normalize_repo(raw: str) -> str:
    cleaned = raw.strip()
    if not REPO_RE.fullmatch(cleaned):
        raise ManifestError(f"invalid GitHub owner/repo {raw!r}")
    return cleaned


def normalize_release_date(raw: str | None) -> str:
    if not raw:
        return datetime.now(timezone.utc).strftime("%Y-%m-%d")
    cleaned = raw.strip()
    try:
        datetime.strptime(cleaned, "%Y-%m-%d")
    except ValueError as exc:
        raise ManifestError(f"invalid release date {raw!r} (expected YYYY-MM-DD)") from exc
    return cleaned


def validate_artifact_filename(filename: str) -> str:
    if not filename or filename in {".", ".."} or ".." in filename:
        raise ManifestError(f"unsafe artifact filename {filename!r}")
    if not SAFE_FILENAME_RE.fullmatch(filename):
        raise ManifestError(
            f"unsafe characters in artifact filename {filename!r}; only [A-Za-z0-9._+-] allowed"
        )
    return filename


def parse_sha256sums(text: str) -> dict[str, str]:
    if len(text.encode("utf-8")) > MAX_CHECKSUMS_BYTES:
        raise ManifestError(f"SHA256SUMS exceeds {MAX_CHECKSUMS_BYTES} bytes limit")
    entries: dict[str, str] = {}
    for line_no, raw_line in enumerate(text.splitlines(), start=1):
        line = raw_line.strip()
        if not line or line.startswith("#"):
            continue
        match = SHA256_LINE_RE.fullmatch(line)
        if not match:
            raise ManifestError(f"malformed SHA256SUMS line {line_no}: {raw_line!r}")
        digest = match.group("digest").lower()
        filename = validate_artifact_filename(match.group("filename").strip())
        if filename in entries:
            raise ManifestError(f"duplicate filename {filename!r} in SHA256SUMS")
        entries[filename] = digest
    if not entries:
        raise ManifestError("SHA256SUMS contains no checksum entries")
    return entries


def pick_windows_installer(checksums: dict[str, str]) -> tuple[str, str, str, str]:
    exes = sorted(name for name in checksums if name.lower().endswith(".exe"))
    setup_exes = [name for name in exes if "setup" in name.lower()]
    if setup_exes:
        chosen = setup_exes[0]
        return chosen, checksums[chosen], "nullsoft", "user"
    if exes:
        chosen = exes[0]
        return chosen, checksums[chosen], "nullsoft", "user"
    msis = sorted(name for name in checksums if name.lower().endswith(".msi"))
    if msis:
        chosen = msis[0]
        return chosen, checksums[chosen], "msi", "machine"
    raise ManifestError("SHA256SUMS is missing a Windows installer (.exe or .msi)")


def pick_macos_dmg(checksums: dict[str, str]) -> tuple[str, str]:
    dmgs = sorted(name for name in checksums if name.lower().endswith(".dmg"))
    if not dmgs:
        raise ManifestError("SHA256SUMS is missing a macOS disk image (.dmg)")
    for marker in ("universal", "aarch64", "arm64"):
        for name in dmgs:
            if marker in name.lower():
                return name, checksums[name]
    return dmgs[0], checksums[dmgs[0]]


def pick_linux_package(checksums: dict[str, str]) -> tuple[str, str, str]:
    debs = sorted(name for name in checksums if name.lower().endswith(".deb"))
    if debs:
        return debs[0], checksums[debs[0]], "deb"
    appimages = sorted(name for name in checksums if name.lower().endswith(".appimage"))
    if appimages:
        return appimages[0], checksums[appimages[0]], "appimage"
    raise ManifestError("SHA256SUMS is missing a Linux package (.deb or .AppImage)")


def download_url(repo: str, tag: str, filename: str) -> str:
    return f"https://github.com/{repo}/releases/download/{quote(tag, safe='')}/{quote(filename, safe='')}"


def render_winget_version(version: str) -> str:
    return "\n".join(
        [
            f"# yaml-language-server: $schema=https://aka.ms/winget-manifest.version.{WINGET_MANIFEST_VERSION}.schema.json",
            f"PackageIdentifier: {PACKAGE_ID}",
            f"PackageVersion: {version}",
            "DefaultLocale: en-US",
            "ManifestType: version",
            f"ManifestVersion: {WINGET_MANIFEST_VERSION}",
            "",
        ]
    )


def render_winget_locale(version: str, tag: str, repo: str) -> str:
    repo_url = f"https://github.com/{repo}"
    return "\n".join(
        [
            f"# yaml-language-server: $schema=https://aka.ms/winget-manifest.defaultLocale.{WINGET_MANIFEST_VERSION}.schema.json",
            f"PackageIdentifier: {PACKAGE_ID}",
            f"PackageVersion: {version}",
            "PackageLocale: en-US",
            f"Publisher: {repo.split('/', 1)[0]}",
            f"PublisherUrl: {repo_url}",
            f"PublisherSupportUrl: {repo_url}/issues",
            f"PackageName: {APP_NAME}",
            f"PackageUrl: {repo_url}",
            f"License: {LICENSE_SPDX}",
            f"LicenseUrl: {repo_url}/blob/main/LICENSE",
            f"ShortDescription: {SHORT_DESCRIPTION}",
            "Description: >-",
            "  RomPilot is a desktop tool for read-only Android device inspection,",
            "  offline ROM/image verification (Drop & Check), and safety-gated recovery workflows.",
            "Tags:",
            "  - android",
            "  - adb",
            "  - fastboot",
            "  - diagnostics",
            "  - recovery",
            f"ReleaseNotesUrl: {repo_url}/releases/tag/{quote(tag, safe='')}",
            "ManifestType: defaultLocale",
            f"ManifestVersion: {WINGET_MANIFEST_VERSION}",
            "",
        ]
    )


def render_winget_installer(
    version: str,
    tag: str,
    repo: str,
    win_filename: str,
    win_sha256: str,
    installer_type: str,
    scope: str,
) -> str:
    try:
        silent_switch, progress_switch = SILENT_SWITCHES[installer_type]
    except KeyError as exc:
        raise ManifestError(f"unsupported winget installer type {installer_type!r}") from exc
    return "\n".join(
        [
            f"# yaml-language-server: $schema=https://aka.ms/winget-manifest.installer.{WINGET_MANIFEST_VERSION}.schema.json",
            f"PackageIdentifier: {PACKAGE_ID}",
            f"PackageVersion: {version}",
            f"InstallerType: {installer_type}",
            f"Scope: {scope}",
            "InstallModes:",
            "  - interactive",
            "  - silent",
            "  - silentWithProgress",
            "InstallerSwitches:",
            f"  Silent: {silent_switch}",
            f"  SilentWithProgress: {progress_switch}",
            "UpgradeBehavior: install",
            "Installers:",
            "  - Architecture: x64",
            f"    InstallerUrl: {download_url(repo, tag, win_filename)}",
            f'    InstallerSha256: "{win_sha256.upper()}"',
            "ManifestType: installer",
            f"ManifestVersion: {WINGET_MANIFEST_VERSION}",
            "",
        ]
    )


def render_homebrew_cask(version: str, tag: str, repo: str, dmg_filename: str, dmg_sha256: str) -> str:
    tag_template = tag.replace(version, "#{version}") if version in tag else tag
    file_template = dmg_filename.replace(version, "#{version}") if version in dmg_filename else dmg_filename
    cask_url = f"https://github.com/{repo}/releases/download/{tag_template}/{file_template}"
    return "\n".join(
        [
            'cask "rompilot" do',
            f'  version "{version}"',
            f'  sha256 "{dmg_sha256.lower()}"',
            "",
            f'  url "{cask_url}"',
            f'  name "{APP_NAME}"',
            f'  desc "{SHORT_DESCRIPTION}"',
            f'  homepage "https://github.com/{repo}"',
            "",
            "  livecheck do",
            "    url :url",
            "    strategy :github_latest",
            "  end",
            "",
            '  depends_on macos: ">= :big_sur"',
            "",
            '  app "RomPilot.app"',
            "",
            "  zap trash: [",
            f'    "~/Library/Application Support/{APP_ID}",',
            f'    "~/Library/Caches/{APP_ID}",',
            f'    "~/Library/Logs/{APP_ID}",',
            f'    "~/Library/Saved Application State/{APP_ID}.savedState",',
            "  ]",
            "end",
            "",
        ]
    )


def render_flatpak_manifest(
    tag: str,
    repo: str,
    linux_filename: str,
    linux_sha256: str,
    linux_kind: str,
) -> str:
    if linux_kind == "deb":
        extract_cmds = [
            f"      - ar x {linux_filename}",
            "      - tar -xf data.tar.*",
            '      - bin_path=$(find usr/bin -maxdepth 1 -type f | head -n 1); test -n "$bin_path"; install -Dm755 "$bin_path" /app/bin/rompilot',
            '      - desktop_file=$(find usr/share/applications -maxdepth 1 -name "*.desktop" | head -n 1); if [ -n "$desktop_file" ]; then sed -e "s|^Exec=.*|Exec=rompilot|" -e "s|^Icon=.*|Icon='
            + APP_ID
            + '|" "$desktop_file" > '
            + APP_ID
            + '.desktop; install -Dm644 '
            + APP_ID
            + '.desktop /app/share/applications/'
            + APP_ID
            + ".desktop; fi",
            f'      - icon_128=$(find usr/share/icons/hicolor/128x128/apps -maxdepth 1 -name "*.png" 2>/dev/null | head -n 1); if [ -n "$icon_128" ]; then install -Dm644 "$icon_128" /app/share/icons/hicolor/128x128/apps/{APP_ID}.png; fi',
        ]
    else:
        extract_cmds = [
            f"      - chmod +x {linux_filename}",
            f"      - ./{linux_filename} --appimage-extract",
            '      - bin_path=$(find squashfs-root/usr/bin -maxdepth 1 -type f | head -n 1); test -n "$bin_path"; install -Dm755 "$bin_path" /app/bin/rompilot',
            '      - desktop_file=$(find squashfs-root -maxdepth 2 -name "*.desktop" | head -n 1); if [ -n "$desktop_file" ]; then sed -e "s|^Exec=.*|Exec=rompilot|" -e "s|^Icon=.*|Icon='
            + APP_ID
            + '|" "$desktop_file" > '
            + APP_ID
            + '.desktop; install -Dm644 '
            + APP_ID
            + '.desktop /app/share/applications/'
            + APP_ID
            + ".desktop; fi",
            f'      - icon_128=$(find squashfs-root -path "*/128x128/apps/*.png" 2>/dev/null | head -n 1); if [ -n "$icon_128" ]; then install -Dm644 "$icon_128" /app/share/icons/hicolor/128x128/apps/{APP_ID}.png; fi',
        ]

    return "\n".join(
        [
            f"id: {APP_ID}",
            "runtime: org.freedesktop.Platform",
            f"runtime-version: '{FLATPAK_RUNTIME_VERSION}'",
            "sdk: org.freedesktop.Sdk",
            "command: rompilot",
            "finish-args:",
            "  - --share=ipc",
            "  - --socket=wayland",
            "  - --socket=fallback-x11",
            "  - --device=all",
            "  - --share=network",
            "modules:",
            "  - name: rompilot",
            "    only-arches:",
            "      - x86_64",
            "    buildsystem: simple",
            "    build-commands:",
            *extract_cmds,
            f"      - install -Dm644 {APP_ID}.metainfo.xml /app/share/metainfo/{APP_ID}.metainfo.xml",
            "    sources:",
            "      - type: file",
            f"        url: {download_url(repo, tag, linux_filename)}",
            f"        sha256: {linux_sha256.lower()}",
            "      - type: file",
            f"        path: {APP_ID}.metainfo.xml",
            "",
        ]
    )


def render_flatpak_metainfo(version: str, tag: str, repo: str, release_date: str) -> str:
    repo_url = f"https://github.com/{repo}"
    release_url = f"{repo_url}/releases/tag/{quote(tag, safe='')}"
    return "\n".join(
        [
            '<?xml version="1.0" encoding="UTF-8"?>',
            '<component type="desktop-application">',
            f"  <id>{APP_ID}</id>",
            "  <metadata_license>CC0-1.0</metadata_license>",
            f"  <project_license>{LICENSE_SPDX}</project_license>",
            f"  <name>{xml_escape(APP_NAME)}</name>",
            f"  <summary>{xml_escape(SHORT_DESCRIPTION)}</summary>",
            f'  <developer id="{DEVELOPER_ID}"><name>{xml_escape(DEVELOPER_NAME)}</name></developer>',
            "  <description>",
            "    <p>",
            "      RomPilot provides read-only Android device inspection over USB and Wi-Fi ADB,",
            "      offline ROM and image compatibility checks (Drop &amp; Check), official HTTPS",
            "      ROM source lookup, and safety-gated recovery workflows.",
            "    </p>",
            "  </description>",
            f'  <launchable type="desktop-id">{APP_ID}</launchable>',
            f'  <url type="homepage">{xml_escape(repo_url)}</url>',
            f'  <url type="bugtracker">{xml_escape(repo_url + "/issues")}</url>',
            f'  <url type="vcs-browser">{xml_escape(repo_url)}</url>',
            "  <releases>",
            f'    <release version="{xml_escape(version)}" date="{xml_escape(release_date)}">',
            f"      <url>{xml_escape(release_url)}</url>",
            "    </release>",
            "  </releases>",
            '  <content_rating type="oars-1.1" />',
            "</component>",
            "",
        ]
    )


def validate_flatpak_manifest(
    manifest: str,
    tag: str,
    repo: str,
    linux_filename: str,
    linux_sha256: str,
    linux_kind: str,
) -> None:
    if "\t" in manifest:
        raise ManifestError("generated flatpak manifest contains a tab")
    required_lines = [
        f"id: {APP_ID}",
        "runtime: org.freedesktop.Platform",
        f"runtime-version: '{FLATPAK_RUNTIME_VERSION}'",
        "sdk: org.freedesktop.Sdk",
        "command: rompilot",
        "  - --device=all",
        "  - --share=network",
        f"        url: {download_url(repo, tag, linux_filename)}",
        f"        sha256: {linux_sha256.lower()}",
        f"        path: {APP_ID}.metainfo.xml",
        f"      - install -Dm644 {APP_ID}.metainfo.xml /app/share/metainfo/{APP_ID}.metainfo.xml",
    ]
    manifest_lines = manifest.splitlines()
    for line in required_lines:
        if line not in manifest_lines:
            raise ManifestError(f"generated flatpak manifest is missing {line!r}")
    if linux_kind == "deb":
        for fragment in ("ar x ", "tar -xf data.tar.*"):
            if fragment not in manifest:
                raise ManifestError(f"flatpak deb extraction missing {fragment!r}")
    else:
        if "--appimage-extract" not in manifest:
            raise ManifestError("flatpak AppImage extraction missing --appimage-extract")


def validate_flatpak_metainfo(
    metainfo: str,
    version: str,
    tag: str,
    repo: str,
    release_date: str,
) -> None:
    try:
        root = ET.fromstring(metainfo)
    except ET.ParseError as exc:
        raise ManifestError(f"generated flatpak metainfo is not valid XML: {exc}") from exc
    if root.tag != "component" or root.attrib.get("type") != "desktop-application":
        raise ManifestError("metainfo root must be <component type=\"desktop-application\">")

    def expect_text(tag: str, expected: str) -> None:
        actual = root.findtext(tag)
        if actual != expected:
            raise ManifestError(f"metainfo <{tag}> expected {expected!r}, got {actual!r}")

    expect_text("id", APP_ID)
    expect_text("metadata_license", "CC0-1.0")
    expect_text("project_license", LICENSE_SPDX)
    expect_text("name", APP_NAME)
    expect_text("summary", SHORT_DESCRIPTION)
    expect_text("launchable", APP_ID)
    launchable = root.find("launchable")
    if launchable is None or launchable.attrib.get("type") != "desktop-id":
        raise ManifestError("metainfo <launchable> must have type=\"desktop-id\"")
    developer = root.find("developer")
    if (
        developer is None
        or developer.attrib.get("id") != DEVELOPER_ID
        or developer.findtext("name") != DEVELOPER_NAME
    ):
        raise ManifestError("metainfo <developer> id/name is missing or incorrect")
    description = root.findtext("description/p")
    if not description or "RomPilot" not in description:
        raise ManifestError("metainfo <description> must contain a non-empty paragraph")
    repo_url = f"https://github.com/{repo}"
    urls = {node.attrib.get("type"): (node.text or "") for node in root.findall("url")}
    expected_urls = {
        "homepage": repo_url,
        "bugtracker": f"{repo_url}/issues",
        "vcs-browser": repo_url,
    }
    for url_type, expected_url in expected_urls.items():
        if urls.get(url_type) != expected_url:
            raise ManifestError(
                f"metainfo <url type={url_type!r}> expected {expected_url!r}, got {urls.get(url_type)!r}"
            )
    releases = root.findall("releases/release")
    if len(releases) != 1:
        raise ManifestError("metainfo must contain exactly one current release entry")
    release = releases[0]
    if release.attrib.get("version") != version or release.attrib.get("date") != release_date:
        raise ManifestError("metainfo release version/date mismatch")
    expected_release_url = f"{repo_url}/releases/tag/{quote(tag, safe='')}"
    if release.findtext("url") != expected_release_url:
        raise ManifestError("metainfo release URL mismatch")
    content_rating = root.find("content_rating")
    if content_rating is None or content_rating.attrib.get("type") != "oars-1.1":
        raise ManifestError("metainfo must declare content_rating type=\"oars-1.1\"")


def arch_pkgver(version: str) -> str:
    # Arch PKGBUILD pkgver forbids '-' characters.
    return version.replace("-", "_")


def aur_package_metadata(
    version: str,
    tag: str,
    repo: str,
    linux_filename: str,
    linux_sha256: str,
) -> dict[str, str | list[str]]:
    return {
        "pkgname": AUR_PACKAGE_NAME,
        "pkgdesc": SHORT_DESCRIPTION,
        "pkgver": arch_pkgver(version),
        "pkgrel": "1",
        "url": f"https://github.com/{repo}",
        "arch": ["x86_64"],
        "license": [LICENSE_SPDX],
        "depends": list(AUR_RUNTIME_DEPENDS),
        "provides": ["rompilot"],
        "conflicts": ["rompilot"],
        "options": ["!strip"],
        "source_x86_64": [download_url(repo, tag, linux_filename)],
        "sha256sums_x86_64": [linux_sha256.lower()],
    }


def _pkgbuild_scalar(value: str) -> str:
    if any(ch in value for ch in ('"', "\n", "\r")):
        raise ManifestError(f"unsafe PKGBUILD scalar value {value!r}")
    return f'"{value}"'


def _pkgbuild_array(values: list[str]) -> str:
    for value in values:
        if any(ch in value for ch in ("'", "\n", "\r")):
            raise ManifestError(f"unsafe PKGBUILD array value {value!r}")
    return "(" + " ".join(f"'{value}'" for value in values) + ")"


def render_aur_pkgbuild(
    version: str,
    tag: str,
    repo: str,
    linux_filename: str,
    linux_sha256: str,
    linux_kind: str,
) -> str:
    meta = aur_package_metadata(version, tag, repo, linux_filename, linux_sha256)
    if linux_kind == "deb":
        package_body = [
            "package() {",
            f'  bsdtar -xf "${{srcdir}}/{linux_filename}" -C "${{srcdir}}"',
            '  bsdtar -xf "${srcdir}/data.tar."* -C "${pkgdir}"',
            '  chmod 755 "${pkgdir}/usr/bin/"* 2>/dev/null || true',
            "}",
        ]
    else:
        package_body = [
            "package() {",
            f'  install -Dm755 "${{srcdir}}/{linux_filename}" "${{pkgdir}}/opt/rompilot/{linux_filename}"',
            '  install -dm755 "${pkgdir}/usr/bin"',
            f'  ln -sf "/opt/rompilot/{linux_filename}" "${{pkgdir}}/usr/bin/rompilot"',
            "}",
        ]

    return "\n".join(
        [
            f"# Maintainer: RomPilot Contributors <https://github.com/{repo}>",
            f"pkgname={meta['pkgname']}",
            f"pkgver={meta['pkgver']}",
            f"pkgrel={meta['pkgrel']}",
            f"pkgdesc={_pkgbuild_scalar(str(meta['pkgdesc']))}",
            f"arch={_pkgbuild_array(meta['arch'])}",
            f"url={_pkgbuild_scalar(str(meta['url']))}",
            f"license={_pkgbuild_array(meta['license'])}",
            f"depends={_pkgbuild_array(meta['depends'])}",
            f"provides={_pkgbuild_array(meta['provides'])}",
            f"conflicts={_pkgbuild_array(meta['conflicts'])}",
            f"options={_pkgbuild_array(meta['options'])}",
            f"source_x86_64={_pkgbuild_array(meta['source_x86_64'])}",
            f"sha256sums_x86_64={_pkgbuild_array(meta['sha256sums_x86_64'])}",
            "",
            *package_body,
            "",
        ]
    )


AUR_SRCINFO_KEYS = (
    "pkgdesc",
    "pkgver",
    "pkgrel",
    "url",
    "arch",
    "license",
    "depends",
    "provides",
    "conflicts",
    "options",
    "source_x86_64",
    "sha256sums_x86_64",
)


def render_aur_srcinfo(
    version: str,
    tag: str,
    repo: str,
    linux_filename: str,
    linux_sha256: str,
) -> str:
    meta = aur_package_metadata(version, tag, repo, linux_filename, linux_sha256)
    lines = [f"pkgbase = {meta['pkgname']}"]
    for key in AUR_SRCINFO_KEYS:
        value = meta[key]
        values = value if isinstance(value, list) else [value]
        for item in values:
            lines.append(f"\t{key} = {item}")
    lines.extend(["", f"pkgname = {meta['pkgname']}", ""])
    return "\n".join(lines)


def parse_pkgbuild_assignments(pkgbuild: str) -> dict[str, list[str]]:
    fields: dict[str, list[str]] = {}
    for line_no, raw in enumerate(pkgbuild.splitlines(), start=1):
        stripped = raw.strip()
        if not stripped or stripped.startswith("#"):
            continue
        if raw.startswith("package()"):
            break
        if raw[0].isspace():
            raise ManifestError(f"unexpected indented PKGBUILD line {line_no}")
        match = re.fullmatch(r"([A-Za-z_][A-Za-z0-9_]*)=(.*)", raw)
        if not match:
            raise ManifestError(f"malformed PKGBUILD assignment on line {line_no}")
        key, value_text = match.group(1), match.group(2).strip()
        if key in fields:
            raise ManifestError(f"duplicate PKGBUILD assignment {key!r}")
        if value_text.startswith("(") and value_text.endswith(")"):
            values = shlex.split(value_text[1:-1])
        else:
            values = shlex.split(value_text)
        if not values:
            raise ManifestError(f"empty PKGBUILD assignment {key!r}")
        fields[key] = values
    return fields


def parse_srcinfo(srcinfo: str) -> tuple[str, str, dict[str, list[str]]]:
    pkgbase: str | None = None
    pkgname: str | None = None
    fields: dict[str, list[str]] = {}
    in_pkgbase = False
    for line_no, raw in enumerate(srcinfo.splitlines(), start=1):
        if not raw.strip():
            continue
        if raw.startswith("\t"):
            if not in_pkgbase or " = " not in raw[1:]:
                raise ManifestError(f"malformed .SRCINFO field on line {line_no}")
            key, value = raw[1:].split(" = ", 1)
            fields.setdefault(key, []).append(value)
        elif raw.startswith("pkgbase = "):
            if pkgbase is not None or fields:
                raise ManifestError("duplicate or misplaced pkgbase section in .SRCINFO")
            pkgbase = raw[len("pkgbase = ") :]
            in_pkgbase = True
        elif raw.startswith("pkgname = "):
            if pkgname is not None:
                raise ManifestError("duplicate pkgname section in .SRCINFO")
            pkgname = raw[len("pkgname = ") :]
            in_pkgbase = False
        else:
            raise ManifestError(f"unexpected .SRCINFO line {line_no}")
    if pkgbase is None or pkgname is None:
        raise ManifestError(".SRCINFO must contain pkgbase and pkgname sections")
    return pkgbase, pkgname, fields


def validate_aur_sync(
    pkgbuild: str,
    srcinfo: str,
    expected_version: str | None = None,
) -> None:
    pkg_fields = parse_pkgbuild_assignments(pkgbuild)
    pkgbase, pkgname, src_fields = parse_srcinfo(srcinfo)
    expected_pkg_fields = {"pkgname", *AUR_SRCINFO_KEYS}
    if set(pkg_fields) != expected_pkg_fields:
        missing = sorted(expected_pkg_fields - set(pkg_fields))
        extra = sorted(set(pkg_fields) - expected_pkg_fields)
        raise ManifestError(f"PKGBUILD field mismatch (missing={missing}, extra={extra})")
    if pkg_fields["pkgname"] != [AUR_PACKAGE_NAME]:
        raise ManifestError(f"unexpected PKGBUILD pkgname {pkg_fields['pkgname']!r}")
    if pkgbase != AUR_PACKAGE_NAME or pkgname != AUR_PACKAGE_NAME:
        raise ManifestError("PKGBUILD and .SRCINFO package names are not synchronized")
    if set(src_fields) != set(AUR_SRCINFO_KEYS):
        missing = sorted(set(AUR_SRCINFO_KEYS) - set(src_fields))
        extra = sorted(set(src_fields) - set(AUR_SRCINFO_KEYS))
        raise ManifestError(f".SRCINFO field mismatch (missing={missing}, extra={extra})")
    for key in AUR_SRCINFO_KEYS:
        if pkg_fields[key] != src_fields[key]:
            raise ManifestError(
                f"PKGBUILD/.SRCINFO mismatch for {key}: {pkg_fields[key]!r} != {src_fields[key]!r}"
            )
    for scalar_key in ("pkgname", "pkgdesc", "pkgver", "pkgrel", "url"):
        if len(pkg_fields[scalar_key]) != 1:
            raise ManifestError(f"PKGBUILD {scalar_key} must be a scalar")
    if "-" in pkg_fields["pkgver"][0]:
        raise ManifestError("Arch pkgver must not contain '-'")
    if expected_version is not None and pkg_fields["pkgver"] != [arch_pkgver(expected_version)]:
        raise ManifestError(
            f"PKGBUILD pkgver {pkg_fields['pkgver']!r} != expected {[arch_pkgver(expected_version)]!r}"
        )
    deps = set(pkg_fields["depends"])
    for required_dep in ("webkit2gtk-4.1", "android-udev"):
        if required_dep not in deps:
            raise ManifestError(f"AUR runtime dependencies missing {required_dep!r}")


def validate_homebrew_cask(
    cask: str,
    version: str,
    tag: str,
    repo: str,
    dmg_filename: str,
    dmg_sha256: str,
) -> None:
    if "\t" in cask:
        raise ManifestError("generated Homebrew Cask contains a tab")
    tag_template = tag.replace(version, "#{version}") if version in tag else tag
    file_template = (
        dmg_filename.replace(version, "#{version}")
        if version in dmg_filename
        else dmg_filename
    )
    expected_url = (
        f"https://github.com/{repo}/releases/download/{tag_template}/{file_template}"
    )
    repo_url = f"https://github.com/{repo}"
    required_lines = [
        'cask "rompilot" do',
        f'  version "{version}"',
        f'  sha256 "{dmg_sha256.lower()}"',
        "",
        f'  url "{expected_url}"',
        f'  name "{APP_NAME}"',
        f'  desc "{SHORT_DESCRIPTION}"',
        f'  homepage "{repo_url}"',
        "",
        "  livecheck do",
        "    url :url",
        "    strategy :github_latest",
        "  end",
        "",
        '  depends_on macos: ">= :big_sur"',
        "",
        '  app "RomPilot.app"',
    ]
    cask_lines = cask.splitlines()
    if cask_lines[: len(required_lines)] != required_lines:
        raise ManifestError("generated Homebrew Cask header/stanza order is incorrect")
    for zap_path in (
        f"~/Library/Application Support/{APP_ID}",
        f"~/Library/Caches/{APP_ID}",
        f"~/Library/Logs/{APP_ID}",
        f"~/Library/Saved Application State/{APP_ID}.savedState",
    ):
        if f'    "{zap_path}",' not in cask_lines:
            raise ManifestError(f"Homebrew Cask zap stanza missing {zap_path!r}")
    if not cask.endswith("end\n"):
        raise ManifestError("Homebrew Cask must end with 'end' plus newline")
    if sum(1 for line in cask_lines if line.strip() == "end") != 2:
        raise ManifestError("Homebrew Cask do/end blocks are unbalanced")
    if any(line.rstrip() != line for line in cask_lines):
        raise ManifestError("Homebrew Cask contains trailing whitespace")


def generate_manifests(
    version: str,
    checksums_text: str,
    out_dir: Path,
    repo: str = DEFAULT_REPO,
    tag: str | None = None,
    release_date: str | None = None,
) -> list[Path]:
    clean_ver = normalize_version(version)
    clean_tag = normalize_tag(tag, clean_ver)
    clean_repo = normalize_repo(repo)
    clean_date = normalize_release_date(release_date)
    checksums = parse_sha256sums(checksums_text)

    win_file, win_sha, win_type, win_scope = pick_windows_installer(checksums)
    dmg_file, dmg_sha = pick_macos_dmg(checksums)
    linux_file, linux_sha, linux_kind = pick_linux_package(checksums)

    winget_dir = out_dir / "winget" / "manifests" / "v" / "virtual-atharvv" / "RomPilot" / clean_ver
    homebrew_dir = out_dir / "homebrew" / "Casks"
    flatpak_dir = out_dir / "flatpak"
    aur_dir = out_dir / "aur"

    winget_version_path = winget_dir / f"{PACKAGE_ID}.yaml"
    winget_locale_path = winget_dir / f"{PACKAGE_ID}.locale.en-US.yaml"
    winget_installer_path = winget_dir / f"{PACKAGE_ID}.installer.yaml"

    files_to_write: dict[Path, str] = {
        winget_version_path: render_winget_version(clean_ver),
        winget_locale_path: render_winget_locale(clean_ver, clean_tag, clean_repo),
        winget_installer_path: render_winget_installer(
            clean_ver, clean_tag, clean_repo, win_file, win_sha, win_type, win_scope
        ),
        homebrew_dir / "rompilot.rb": render_homebrew_cask(
            clean_ver, clean_tag, clean_repo, dmg_file, dmg_sha
        ),
        flatpak_dir / f"{APP_ID}.yml": render_flatpak_manifest(
            clean_tag, clean_repo, linux_file, linux_sha, linux_kind
        ),
        flatpak_dir / f"{APP_ID}.metainfo.xml": render_flatpak_metainfo(
            clean_ver, clean_tag, clean_repo, clean_date
        ),
        aur_dir / "PKGBUILD": render_aur_pkgbuild(
            clean_ver, clean_tag, clean_repo, linux_file, linux_sha, linux_kind
        ),
        aur_dir / ".SRCINFO": render_aur_srcinfo(
            clean_ver, clean_tag, clean_repo, linux_file, linux_sha
        ),
    }

    for schema_name, manifest_path in (
        (WINGET_VERSION_SCHEMA, winget_version_path),
        (WINGET_LOCALE_SCHEMA, winget_locale_path),
        (WINGET_INSTALLER_SCHEMA, winget_installer_path),
    ):
        try:
            validate_winget_manifest(files_to_write[manifest_path], schema_name)
        except WingetValidationError as exc:
            raise ManifestError(
                f"generated winget manifest {manifest_path.name} failed {schema_name}: {exc}"
            ) from exc

    try:
        validate_homebrew_cask(
            files_to_write[homebrew_dir / "rompilot.rb"],
            clean_ver,
            clean_tag,
            clean_repo,
            dmg_file,
            dmg_sha,
        )
        validate_flatpak_manifest(
            files_to_write[flatpak_dir / f"{APP_ID}.yml"],
            clean_tag,
            clean_repo,
            linux_file,
            linux_sha,
            linux_kind,
        )
        validate_flatpak_metainfo(
            files_to_write[flatpak_dir / f"{APP_ID}.metainfo.xml"],
            clean_ver,
            clean_tag,
            clean_repo,
            clean_date,
        )
        validate_aur_sync(
            files_to_write[aur_dir / "PKGBUILD"],
            files_to_write[aur_dir / ".SRCINFO"],
            expected_version=clean_ver,
        )
    except ManifestError as exc:
        raise ManifestError(f"generated package manifest failed validation: {exc}") from exc

    written: list[Path] = []
    for path, content in files_to_write.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
        written.append(path)
    return written


def run_self_test() -> int:
    sample_win_sha = "1" * 64
    sample_msi_sha = "2" * 64
    sample_dmg_sha = "3" * 64
    sample_deb_sha = "4" * 64
    sample_appimage_sha = "5" * 64

    sample_sums = "\n".join(
        [
            f"{sample_win_sha}  RomPilot_0.9.0_x64-setup.exe",
            f"{sample_msi_sha}  RomPilot_0.9.0_x64_en-US.msi",
            f"{sample_dmg_sha}  RomPilot_0.9.0_universal.dmg",
            f"{sample_deb_sha}  RomPilot_0.9.0_amd64.deb",
            f"{sample_appimage_sha}  RomPilot_0.9.0_amd64.AppImage",
        ]
    )

    with tempfile.TemporaryDirectory(prefix="rompilot-pkg-selftest-") as tmp:
        out_dir = Path(tmp) / "out"
        written = generate_manifests(
            version="0.9.0",
            checksums_text=sample_sums,
            out_dir=out_dir,
            release_date="2026-12-18",
        )
        expected_rel = {
            "winget/manifests/v/virtual-atharvv/RomPilot/0.9.0/virtual-atharvv.RomPilot.yaml",
            "winget/manifests/v/virtual-atharvv/RomPilot/0.9.0/virtual-atharvv.RomPilot.locale.en-US.yaml",
            "winget/manifests/v/virtual-atharvv/RomPilot/0.9.0/virtual-atharvv.RomPilot.installer.yaml",
            "homebrew/Casks/rompilot.rb",
            "flatpak/io.rompilot.desktop.yml",
            "flatpak/io.rompilot.desktop.metainfo.xml",
            "aur/PKGBUILD",
            "aur/.SRCINFO",
        }
        actual_rel = {p.relative_to(out_dir).as_posix() for p in written}
        assert actual_rel == expected_rel, f"Mismatch: {actual_rel} != {expected_rel}"

        winget_version = (
            out_dir
            / "winget/manifests/v/virtual-atharvv/RomPilot/0.9.0/virtual-atharvv.RomPilot.yaml"
        ).read_text(encoding="utf-8")
        winget_locale = (
            out_dir
            / "winget/manifests/v/virtual-atharvv/RomPilot/0.9.0/virtual-atharvv.RomPilot.locale.en-US.yaml"
        ).read_text(encoding="utf-8")
        winget_inst = (
            out_dir
            / "winget/manifests/v/virtual-atharvv/RomPilot/0.9.0/virtual-atharvv.RomPilot.installer.yaml"
        ).read_text(encoding="utf-8")
        assert "License: GPL-3.0-only" in winget_locale
        assert "PackageLocale: en-US" in winget_locale
        assert "InstallerType: nullsoft" in winget_inst
        assert "Scope: user" in winget_inst
        assert "Silent: /S" in winget_inst
        assert "SilentWithProgress: /S" in winget_inst
        assert re.search(r'InstallerSha256: "[0-9A-F]{64}"', winget_inst)
        assert sample_win_sha.upper() in winget_inst
        assert "RomPilot_0.9.0_x64-setup.exe" in winget_inst
        validate_winget_manifest(winget_version, WINGET_VERSION_SCHEMA)
        validate_winget_manifest(winget_locale, WINGET_LOCALE_SCHEMA)
        validate_winget_manifest(winget_inst, WINGET_INSTALLER_SCHEMA)

        # Schema validation fails closed on malformed manifests.
        for bad_yaml, schema_name in [
            (
                winget_version.replace("ManifestVersion: 1.6.0", "ManifestVersion: 1.6"),
                WINGET_VERSION_SCHEMA,
            ),
            (
                winget_inst.replace(sample_win_sha.upper(), "NOT-A-SHA256"),
                WINGET_INSTALLER_SCHEMA,
            ),
            (
                winget_locale.replace("License: GPL-3.0-only", 'License: ""'),
                WINGET_LOCALE_SCHEMA,
            ),
        ]:
            try:
                validate_winget_manifest(bad_yaml, schema_name)
            except WingetValidationError:
                continue
            raise AssertionError(f"Expected schema failure for {schema_name}")

        # MSI-only release selects the MSI installer branch with machine scope/switches.
        msi_sums = "\n".join(
            [
                f"{sample_msi_sha}  RomPilot_0.9.0_x64_en-US.msi",
                f"{sample_dmg_sha}  RomPilot_0.9.0_universal.dmg",
                f"{sample_appimage_sha}  RomPilot_0.9.0_amd64.AppImage",
            ]
        )
        msi_out = Path(tmp) / "msi"
        generate_manifests(
            version="0.9.0",
            checksums_text=msi_sums,
            out_dir=msi_out,
            release_date="2026-12-18",
        )
        msi_inst = (
            msi_out
            / "winget/manifests/v/virtual-atharvv/RomPilot/0.9.0/virtual-atharvv.RomPilot.installer.yaml"
        ).read_text(encoding="utf-8")
        assert "InstallerType: msi" in msi_inst
        assert "Scope: machine" in msi_inst
        assert "Silent: /qn" in msi_inst
        assert "SilentWithProgress: /qb" in msi_inst
        assert sample_msi_sha.upper() in msi_inst
        assert "RomPilot_0.9.0_x64_en-US.msi" in msi_inst
        validate_winget_manifest(msi_inst, WINGET_INSTALLER_SCHEMA)
        msi_flatpak = (
            msi_out / "flatpak/io.rompilot.desktop.yml"
        ).read_text(encoding="utf-8")
        assert "chmod +x RomPilot_0.9.0_amd64.AppImage" in msi_flatpak
        assert "--appimage-extract" in msi_flatpak
        assert f"sha256: {sample_appimage_sha}" in msi_flatpak
        validate_flatpak_manifest(
            msi_flatpak,
            "v0.9.0",
            DEFAULT_REPO,
            "RomPilot_0.9.0_amd64.AppImage",
            sample_appimage_sha,
            "appimage",
        )
        msi_meta = (
            msi_out / "flatpak/io.rompilot.desktop.metainfo.xml"
        ).read_text(encoding="utf-8")
        validate_flatpak_metainfo(msi_meta, "0.9.0", "v0.9.0", DEFAULT_REPO, "2026-12-18")
        msi_pkgbuild = (msi_out / "aur/PKGBUILD").read_text(encoding="utf-8")
        msi_srcinfo = (msi_out / "aur/.SRCINFO").read_text(encoding="utf-8")
        assert "ln -sf \"/opt/rompilot/RomPilot_0.9.0_amd64.AppImage\"" in msi_pkgbuild
        assert sample_appimage_sha in msi_pkgbuild
        validate_aur_sync(msi_pkgbuild, msi_srcinfo, expected_version="0.9.0")

        cask_rb = (out_dir / "homebrew/Casks/rompilot.rb").read_text(encoding="utf-8")
        assert f'sha256 "{sample_dmg_sha}"' in cask_rb
        assert 'version "0.9.0"' in cask_rb
        assert "RomPilot_#{version}_universal.dmg" in cask_rb
        validate_homebrew_cask(
            cask_rb,
            "0.9.0",
            "v0.9.0",
            DEFAULT_REPO,
            "RomPilot_0.9.0_universal.dmg",
            sample_dmg_sha,
        )

        fp_yml = (out_dir / "flatpak/io.rompilot.desktop.yml").read_text(encoding="utf-8")
        assert f"sha256: {sample_deb_sha}" in fp_yml
        assert "RomPilot_0.9.0_amd64.deb" in fp_yml
        validate_flatpak_manifest(
            fp_yml,
            "v0.9.0",
            DEFAULT_REPO,
            "RomPilot_0.9.0_amd64.deb",
            sample_deb_sha,
            "deb",
        )

        metainfo = (out_dir / "flatpak/io.rompilot.desktop.metainfo.xml").read_text(encoding="utf-8")
        root = ET.fromstring(metainfo)
        assert root.findtext("id") == APP_ID
        assert root.findtext("project_license") == LICENSE_SPDX
        assert root.findtext("launchable") == APP_ID
        validate_flatpak_metainfo(metainfo, "0.9.0", "v0.9.0", DEFAULT_REPO, "2026-12-18")

        pkgbuild = (out_dir / "aur/PKGBUILD").read_text(encoding="utf-8")
        srcinfo = (out_dir / "aur/.SRCINFO").read_text(encoding="utf-8")
        assert f"sha256sums_x86_64=('{sample_deb_sha}')" in pkgbuild
        assert f"sha256sums_x86_64 = {sample_deb_sha}" in srcinfo
        assert "depends=('webkit2gtk-4.1' 'gtk3' 'libayatana-appindicator' 'openssl' 'android-udev')" in pkgbuild
        validate_aur_sync(pkgbuild, srcinfo, expected_version="0.9.0")

        # Static validators reject tampered manifests and desynchronized .SRCINFO.
        for bad_call, label in [
            (
                lambda: validate_flatpak_metainfo(
                    metainfo.replace(f"<launchable type=\"desktop-id\">{APP_ID}</launchable>", f"<launchable type=\"desktop-id\">{APP_ID}.desktop</launchable>"),
                    "0.9.0",
                    "v0.9.0",
                    DEFAULT_REPO,
                    "2026-12-18",
                ),
                "metainfo launchable suffix",
            ),
            (
                lambda: validate_flatpak_metainfo(
                    metainfo.replace(LICENSE_SPDX, "MIT"),
                    "0.9.0",
                    "v0.9.0",
                    DEFAULT_REPO,
                    "2026-12-18",
                ),
                "metainfo project license",
            ),
            (
                lambda: validate_aur_sync(
                    pkgbuild,
                    srcinfo.replace("\tdepends = android-udev\n", ""),
                    expected_version="0.9.0",
                ),
                "aur missing dependency in .SRCINFO",
            ),
            (
                lambda: validate_aur_sync(
                    pkgbuild,
                    srcinfo.replace("pkgver = 0.9.0", "pkgver = 0.9.1"),
                    expected_version="0.9.0",
                ),
                "aur pkgver mismatch",
            ),
            (
                lambda: validate_homebrew_cask(
                    cask_rb.replace(sample_dmg_sha, "0" * 64),
                    "0.9.0",
                    "v0.9.0",
                    DEFAULT_REPO,
                    "RomPilot_0.9.0_universal.dmg",
                    sample_dmg_sha,
                ),
                "cask sha mismatch",
            ),
        ]:
            try:
                bad_call()
            except ManifestError:
                continue
            raise AssertionError(f"Expected ManifestError for {label}")

        # Pre-release tag handling (-beta.1 -> Arch pkgver _beta.1 while tag URL keeps -beta.1)
        pre_sums = "\n".join(
            [
                f"{sample_win_sha}  RomPilot_0.9.0-beta.1_x64-setup.exe",
                f"{sample_dmg_sha}  RomPilot_0.9.0-beta.1_universal.dmg",
                f"{sample_appimage_sha}  RomPilot_0.9.0-beta.1_amd64.AppImage",
            ]
        )
        pre_out = Path(tmp) / "pre"
        generate_manifests(
            version="v0.9.0-beta.1",
            checksums_text=pre_sums,
            out_dir=pre_out,
            release_date="2026-12-18",
        )
        pre_pkgbuild = (pre_out / "aur/PKGBUILD").read_text(encoding="utf-8")
        pre_srcinfo = (pre_out / "aur/.SRCINFO").read_text(encoding="utf-8")
        assert "pkgver=0.9.0_beta.1" in pre_pkgbuild
        assert "pkgver = 0.9.0_beta.1" in pre_srcinfo
        assert "/releases/download/v0.9.0-beta.1/RomPilot_0.9.0-beta.1_amd64.AppImage" in pre_pkgbuild
        assert "/releases/download/v0.9.0-beta.1/RomPilot_0.9.0-beta.1_amd64.AppImage" in pre_srcinfo
        validate_aur_sync(pre_pkgbuild, pre_srcinfo, expected_version="0.9.0-beta.1")
        pre_cask = (pre_out / "homebrew/Casks/rompilot.rb").read_text(encoding="utf-8")
        assert 'url "https://github.com/virtual-atharvv/RomPilot/releases/download/v#{version}/RomPilot_#{version}_universal.dmg"' in pre_cask
        validate_homebrew_cask(
            pre_cask,
            "0.9.0-beta.1",
            "v0.9.0-beta.1",
            DEFAULT_REPO,
            "RomPilot_0.9.0-beta.1_universal.dmg",
            sample_dmg_sha,
        )
        pre_metainfo = (
            pre_out / "flatpak/io.rompilot.desktop.metainfo.xml"
        ).read_text(encoding="utf-8")
        validate_flatpak_metainfo(
            pre_metainfo, "0.9.0-beta.1", "v0.9.0-beta.1", DEFAULT_REPO, "2026-12-18"
        )
        pre_flatpak = (
            pre_out / "flatpak/io.rompilot.desktop.yml"
        ).read_text(encoding="utf-8")
        validate_flatpak_manifest(
            pre_flatpak,
            "v0.9.0-beta.1",
            DEFAULT_REPO,
            "RomPilot_0.9.0-beta.1_amd64.AppImage",
            sample_appimage_sha,
            "appimage",
        )

        # Negative fail-closed checks
        for bad_sums, label in [
            (f"{sample_dmg_sha}  RomPilot_0.9.0_universal.dmg\n", "missing windows/linux"),
            ("notasha  RomPilot_0.9.0_universal.dmg\n", "bad sha256"),
            (f"{sample_deb_sha}  ../evil.deb\n", "path traversal filename"),
            (f"{sample_deb_sha}  evil$(id).deb\n", "shell metachar filename"),
        ]:
            try:
                generate_manifests("0.9.0", bad_sums, Path(tmp) / "bad")
            except ManifestError:
                continue
            raise AssertionError(f"Expected ManifestError for {label}")

    print("SELF-TEST PASS: generated and verified winget, Homebrew Cask, Flatpak, and AUR manifests + negative checks.")
    return 0


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Generate SHA-256-verified winget, Homebrew Cask, Flatpak, and AUR manifests."
    )
    parser.add_argument("--version", help="Release SemVer version (e.g. 0.1.0 or v0.1.0)")
    parser.add_argument(
        "--checksums",
        "--sha256sums",
        dest="checksums",
        help="Path to SHA256SUMS file covering release installers",
    )
    parser.add_argument("--out-dir", help="Target directory where manifests are written")
    parser.add_argument("--repo", default=DEFAULT_REPO, help=f"GitHub owner/repo (default: {DEFAULT_REPO})")
    parser.add_argument("--tag", default=None, help="Override git tag (defaults to v<version>)")
    parser.add_argument("--release-date", default=None, help="Release date YYYY-MM-DD (defaults to today UTC)")
    parser.add_argument("--self-test", action="store_true", help="Run built-in self-tests and exit")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv if argv is not None else sys.argv[1:])
    if args.self_test:
        return run_self_test()

    if not args.version or not args.checksums or not args.out_dir:
        print(
            "Error: --version, --checksums, and --out-dir are required unless --self-test is set.",
            file=sys.stderr,
        )
        return 2

    checksums_path = Path(args.checksums)
    if not checksums_path.is_file():
        print(f"Error: SHA256SUMS file not found: {checksums_path}", file=sys.stderr)
        return 1

    try:
        written = generate_manifests(
            version=args.version,
            checksums_text=checksums_path.read_text(encoding="utf-8"),
            out_dir=Path(args.out_dir),
            repo=args.repo,
            tag=args.tag,
            release_date=args.release_date,
        )
    except ManifestError as exc:
        print(f"Error: {exc}", file=sys.stderr)
        return 1

    for path in written:
        print(f"Generated: {path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
