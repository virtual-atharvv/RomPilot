#!/usr/bin/env python3
"""Verify RomPilot version and title alignment across Cargo, Tauri, HTML, npm, release-please, and lockfiles."""

from __future__ import annotations

import argparse
from html.parser import HTMLParser
import json
import re
import sys
import tempfile
from pathlib import Path
from typing import Callable

try:
    import tomllib  # Python 3.11+
except ModuleNotFoundError:  # Python 3.10 (e.g. ubuntu-22.04 system python3)
    tomllib = None  # type: ignore[assignment]

SEMVER_BASE_RE = re.compile(r"^[0-9]+\.[0-9]+\.[0-9]+$")
TAG_RE = re.compile(r"^v(?P<base>[0-9]+\.[0-9]+\.[0-9]+)(?:-[0-9A-Za-z.-]+)?$")
BARE_KEY_RE = re.compile(r"^[A-Za-z0-9_-]+")
INT_RE = re.compile(r"^[+-]?(?:0[xX][0-9a-fA-F_]+|0[oO][0-7_]+|0[bB][01_]+|[0-9][0-9_]*)$")
FLOAT_RE = re.compile(r"^[+-]?[0-9][0-9_]*(?:\.[0-9_]+)?(?:[eE][+-]?[0-9_]+)?$")


class _TomlParser:
    """Minimal pure-stdlib TOML parser for Cargo.toml and Cargo.lock on Python 3.10."""

    def __init__(self, text: str) -> None:
        self.text = text.lstrip("\ufeff").replace("\r\n", "\n").replace("\r", "\n")
        self.n = len(self.text)
        self.pos = 0

    def _skip_inline_ws(self) -> None:
        while self.pos < self.n and self.text[self.pos] in (" ", "\t"):
            self.pos += 1

    def _skip_ws_and_comments(self) -> None:
        while self.pos < self.n:
            ch = self.text[self.pos]
            if ch in (" ", "\t", "\n"):
                self.pos += 1
            elif ch == "#":
                nl = self.text.find("\n", self.pos)
                self.pos = self.n if nl == -1 else nl + 1
            else:
                break

    def _expect_line_end(self) -> None:
        self._skip_inline_ws()
        if self.pos < self.n and self.text[self.pos] == "#":
            nl = self.text.find("\n", self.pos)
            self.pos = self.n if nl == -1 else nl
        if self.pos < self.n:
            if self.text[self.pos] != "\n":
                raise ValueError(
                    f"Unexpected trailing token in TOML at offset {self.pos}: {self.text[self.pos:self.pos + 24]!r}"
                )
            self.pos += 1

    def _read_basic_string(self, multiline: bool) -> str:
        delim = '"""' if multiline else '"'
        self.pos += len(delim)
        if multiline and self.pos < self.n and self.text[self.pos] == "\n":
            self.pos += 1
        out: list[str] = []
        escapes = {"b": "\b", "t": "\t", "n": "\n", "f": "\f", "r": "\r", '"': '"', "\\": "\\"}
        while self.pos < self.n:
            if multiline and self.text.startswith('"""', self.pos):
                self.pos += 3
                while self.pos < self.n and self.text[self.pos] == '"' and len(out) < 2:
                    # Allow up to two extra quotes at closing delimiter per TOML spec.
                    break
                extra = 0
                while extra < 2 and self.pos < self.n and self.text[self.pos] == '"':
                    out.append('"')
                    self.pos += 1
                    extra += 1
                return "".join(out)
            ch = self.text[self.pos]
            if not multiline and ch == '"':
                self.pos += 1
                return "".join(out)
            if not multiline and ch == "\n":
                raise ValueError("Unterminated TOML basic string")
            if ch == "\\":
                self.pos += 1
                if self.pos >= self.n:
                    raise ValueError("Unterminated TOML escape sequence")
                esc = self.text[self.pos]
                if multiline and esc in (" ", "\t", "\n"):
                    while self.pos < self.n and self.text[self.pos] in (" ", "\t"):
                        self.pos += 1
                    if self.pos < self.n and self.text[self.pos] == "\n":
                        while self.pos < self.n and self.text[self.pos] in (" ", "\t", "\n"):
                            self.pos += 1
                        continue
                    raise ValueError("Invalid whitespace after line-ending backslash in TOML")
                if esc in escapes:
                    out.append(escapes[esc])
                    self.pos += 1
                elif esc == "u":
                    hex_digits = self.text[self.pos + 1 : self.pos + 5]
                    if len(hex_digits) != 4:
                        raise ValueError("Invalid \\uXXXX escape in TOML")
                    out.append(chr(int(hex_digits, 16)))
                    self.pos += 5
                elif esc == "U":
                    hex_digits = self.text[self.pos + 1 : self.pos + 9]
                    if len(hex_digits) != 8:
                        raise ValueError("Invalid \\UXXXXXXXX escape in TOML")
                    out.append(chr(int(hex_digits, 16)))
                    self.pos += 9
                else:
                    raise ValueError(f"Unsupported TOML escape \\{esc}")
            else:
                out.append(ch)
                self.pos += 1
        raise ValueError("Unterminated TOML string")

    def _read_literal_string(self, multiline: bool) -> str:
        delim = "'''" if multiline else "'"
        self.pos += len(delim)
        if multiline and self.pos < self.n and self.text[self.pos] == "\n":
            self.pos += 1
        end = self.text.find(delim, self.pos)
        if end == -1:
            raise ValueError("Unterminated TOML literal string")
        content = self.text[self.pos : end]
        if not multiline and "\n" in content:
            raise ValueError("Newline inside single-line TOML literal string")
        self.pos = end + len(delim)
        if multiline:
            extra = 0
            while extra < 2 and self.pos < self.n and self.text[self.pos] == "'":
                content += "'"
                self.pos += 1
                extra += 1
        return content

    def _read_key_part(self) -> str:
        self._skip_inline_ws()
        if self.pos >= self.n:
            raise ValueError("Unexpected EOF reading TOML key")
        ch = self.text[self.pos]
        if ch == '"':
            return self._read_basic_string(multiline=False)
        if ch == "'":
            return self._read_literal_string(multiline=False)
        m = BARE_KEY_RE.match(self.text[self.pos :])
        if not m:
            raise ValueError(f"Invalid TOML key at offset {self.pos}: {self.text[self.pos:self.pos + 16]!r}")
        self.pos += m.end()
        return m.group(0)

    def _read_dotted_key(self) -> list[str]:
        parts = [self._read_key_part()]
        while True:
            self._skip_inline_ws()
            if self.pos < self.n and self.text[self.pos] == ".":
                self.pos += 1
                parts.append(self._read_key_part())
            else:
                break
        return parts

    def _read_array(self) -> list[object]:
        self.pos += 1  # consume '['
        items: list[object] = []
        while True:
            self._skip_ws_and_comments()
            if self.pos >= self.n:
                raise ValueError("Unterminated TOML array")
            if self.text[self.pos] == "]":
                self.pos += 1
                return items
            items.append(self._read_value())
            self._skip_ws_and_comments()
            if self.pos >= self.n:
                raise ValueError("Unterminated TOML array")
            if self.text[self.pos] == ",":
                self.pos += 1
                continue
            if self.text[self.pos] == "]":
                self.pos += 1
                return items
            raise ValueError(f"Expected ',' or ']' in TOML array at offset {self.pos}")

    def _read_inline_table(self) -> dict[str, object]:
        self.pos += 1  # consume '{'
        table: dict[str, object] = {}
        while True:
            self._skip_inline_ws()
            if self.pos >= self.n:
                raise ValueError("Unterminated TOML inline table")
            if self.text[self.pos] == "}":
                self.pos += 1
                return table
            key_parts = self._read_dotted_key()
            self._skip_inline_ws()
            if self.pos >= self.n or self.text[self.pos] != "=":
                raise ValueError(f"Expected '=' in TOML inline table at offset {self.pos}")
            self.pos += 1
            self._skip_inline_ws()
            val = self._read_value()
            _assign_key_path(table, key_parts, val)
            self._skip_inline_ws()
            if self.pos >= self.n:
                raise ValueError("Unterminated TOML inline table")
            if self.text[self.pos] == ",":
                self.pos += 1
                continue
            if self.text[self.pos] == "}":
                self.pos += 1
                return table
            raise ValueError(f"Expected ',' or '}}' in TOML inline table at offset {self.pos}")

    def _read_value(self) -> object:
        self._skip_inline_ws()
        if self.pos >= self.n:
            raise ValueError("Expected TOML value at EOF")
        if self.text.startswith('"""', self.pos):
            return self._read_basic_string(multiline=True)
        if self.text.startswith("'''", self.pos):
            return self._read_literal_string(multiline=True)
        ch = self.text[self.pos]
        if ch == '"':
            return self._read_basic_string(multiline=False)
        if ch == "'":
            return self._read_literal_string(multiline=False)
        if ch == "[":
            return self._read_array()
        if ch == "{":
            return self._read_inline_table()

        start = self.pos
        while self.pos < self.n and self.text[self.pos] not in (",", "]", "}", "#", "\n"):
            self.pos += 1
        token = self.text[start:self.pos].strip()
        if not token:
            raise ValueError(f"Missing TOML value at offset {start}")
        if token == "true":
            return True
        if token == "false":
            return False
        if INT_RE.match(token):
            return int(token.replace("_", ""), 0)
        if FLOAT_RE.match(token):
            return float(token.replace("_", ""))
        return token

    def parse(self) -> dict[str, object]:
        root: dict[str, object] = {}
        current: dict[str, object] = root
        while True:
            self._skip_ws_and_comments()
            if self.pos >= self.n:
                return root
            if self.text.startswith("[[", self.pos):
                self.pos += 2
                parts = self._read_dotted_key()
                self._skip_inline_ws()
                if not self.text.startswith("]]", self.pos):
                    raise ValueError(f"Expected ']]' closing array table header at offset {self.pos}")
                self.pos += 2
                self._expect_line_end()
                current = _open_array_table(root, parts)
            elif self.text[self.pos] == "[":
                self.pos += 1
                parts = self._read_dotted_key()
                self._skip_inline_ws()
                if self.pos >= self.n or self.text[self.pos] != "]":
                    raise ValueError(f"Expected ']' closing table header at offset {self.pos}")
                self.pos += 1
                self._expect_line_end()
                current = _open_table(root, parts)
            else:
                key_parts = self._read_dotted_key()
                self._skip_inline_ws()
                if self.pos >= self.n or self.text[self.pos] != "=":
                    raise ValueError(f"Expected '=' after key {'.'.join(key_parts)!r} at offset {self.pos}")
                self.pos += 1
                val = self._read_value()
                self._expect_line_end()
                _assign_key_path(current, key_parts, val)


def _open_table(root: dict[str, object], parts: list[str]) -> dict[str, object]:
    node: dict[str, object] = root
    for part in parts:
        existing = node.get(part)
        if existing is None:
            child: dict[str, object] = {}
            node[part] = child
            node = child
        elif isinstance(existing, dict):
            node = existing
        elif isinstance(existing, list) and existing and isinstance(existing[-1], dict):
            node = existing[-1]
        else:
            raise ValueError(f"TOML table conflict at {'.'.join(parts)}")
    return node


def _open_array_table(root: dict[str, object], parts: list[str]) -> dict[str, object]:
    parent = _open_table(root, parts[:-1]) if len(parts) > 1 else root
    leaf = parts[-1]
    existing = parent.get(leaf)
    if existing is None:
        arr: list[object] = []
        parent[leaf] = arr
    elif isinstance(existing, list):
        arr = existing
    else:
        raise ValueError(f"TOML array-of-tables conflict at {'.'.join(parts)}")
    entry: dict[str, object] = {}
    arr.append(entry)
    return entry


def _assign_key_path(table: dict[str, object], parts: list[str], value: object) -> None:
    node = _open_table(table, parts[:-1]) if len(parts) > 1 else table
    leaf = parts[-1]
    if leaf in node:
        raise ValueError(f"Duplicate TOML key {'.'.join(parts)!r}")
    node[leaf] = value


def _parse_toml_fallback(text: str) -> dict[str, object]:
    """Pure-stdlib TOML parser fallback for Python 3.10 environments lacking tomllib."""
    return _TomlParser(text).parse()


def loads_toml(text: str) -> dict[str, object]:
    """Parse TOML using stdlib tomllib (3.11+) or the Python 3.10 fallback parser."""
    if tomllib is not None:
        return tomllib.loads(text)
    return _parse_toml_fallback(text)


def workspace_crate_names(
    repo_root: Path,
    cargo_data: dict[str, object],
    toml_loader: Callable[[str], dict[str, object]] = loads_toml,
) -> set[str]:
    """Resolve package names for every local member listed in root Cargo.toml."""
    workspace = cargo_data.get("workspace")
    if not isinstance(workspace, dict):
        raise ValueError("Cargo.toml missing [workspace] table")
    members = workspace.get("members")
    if not isinstance(members, list) or not members:
        raise ValueError("Cargo.toml [workspace].members must be a non-empty list")
    names: set[str] = set()
    for rel in members:
        if not isinstance(rel, str):
            raise ValueError(f"Non-string workspace member entry: {rel!r}")
        member_toml = repo_root / rel / "Cargo.toml"
        if not member_toml.is_file():
            raise ValueError(f"Workspace member manifest missing: {member_toml}")
        member_data = toml_loader(member_toml.read_text(encoding="utf-8"))
        pkg = member_data.get("package")
        if not isinstance(pkg, dict) or not isinstance(pkg.get("name"), str):
            raise ValueError(f"Member {member_toml} missing [package].name")
        names.add(pkg["name"])
    return names


def expected_title_prefix(version: str) -> str:
    """Return required title prefix (`RomPilot <ver> Preview` for 0.x, `RomPilot <ver>` for >=1.x)."""
    major = int(version.split(".", 1)[0])
    return f"RomPilot {version} Preview" if major == 0 else f"RomPilot {version}"


class _HtmlTitleParser(HTMLParser):
    """Extract the first `<title>...</title>` element text while ignoring comments."""

    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self._in_title = False
        self._chunks: list[str] = []
        self.title: str | None = None

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        if tag.lower() == "title" and self.title is None:
            self._in_title = True
            self._chunks = []

    def handle_endtag(self, tag: str) -> None:
        if tag.lower() == "title" and self._in_title:
            self._in_title = False
            self.title = "".join(self._chunks).strip()

    def handle_data(self, data: str) -> None:
        if self._in_title:
            self._chunks.append(data)


def _validate_title(title: object, aligned_version: str, label: str) -> None:
    if not isinstance(title, str) or not title.strip():
        raise ValueError(f"{label} must be a non-empty string")
    major = int(aligned_version.split(".", 1)[0])
    prefix = expected_title_prefix(aligned_version)
    if not title.startswith(prefix) or (
        len(title) > len(prefix) and (title[len(prefix)].isalnum() or title[len(prefix)] == ".")
    ):
        raise ValueError(f"{label}={title!r} must begin with {prefix!r}")
    if major >= 1 and title[len(prefix) :].lstrip(" -—·:").lower().startswith("preview"):
        raise ValueError(
            f"{label}={title!r} must not retain 'Preview' when major version >= 1 ({aligned_version})"
        )


def _extract_html_title(html_path: Path) -> str:
    if not html_path.is_file():
        raise ValueError(f"Missing {html_path}")
    parser = _HtmlTitleParser()
    parser.feed(html_path.read_text(encoding="utf-8"))
    parser.close()
    if parser.title is None:
        raise ValueError(f"{html_path} missing <title>...</title>")
    return parser.title


def check_repo_versions(
    repo_root: Path,
    tag: str | None = None,
    toml_loader: Callable[[str], dict[str, object]] = loads_toml,
) -> str:
    """Return the aligned X.Y.Z version string or raise ValueError on any mismatch."""
    cargo_path = repo_root / "Cargo.toml"
    tauri_path = repo_root / "apps" / "desktop" / "src-tauri" / "tauri.conf.json"
    index_html_path = repo_root / "apps" / "desktop" / "index.html"
    pkg_path = repo_root / "apps" / "desktop" / "package.json"
    rp_manifest_path = repo_root / ".release-please-manifest.json"
    cargo_lock_path = repo_root / "Cargo.lock"
    npm_lock_path = repo_root / "apps" / "desktop" / "package-lock.json"

    cargo_data = toml_loader(cargo_path.read_text(encoding="utf-8"))
    cargo_version = (
        cargo_data.get("workspace", {}).get("package", {}).get("version")  # type: ignore[union-attr]
    )
    tauri_data = json.loads(tauri_path.read_text(encoding="utf-8"))
    tauri_version = tauri_data.get("version")
    pkg_data = json.loads(pkg_path.read_text(encoding="utf-8"))
    pkg_version = pkg_data.get("version")
    rp_data = json.loads(rp_manifest_path.read_text(encoding="utf-8"))
    rp_version = rp_data.get(".")

    found: dict[str, object] = {
        "Cargo.toml [workspace.package].version": cargo_version,
        "apps/desktop/src-tauri/tauri.conf.json .version": tauri_version,
        "apps/desktop/package.json .version": pkg_version,
        ".release-please-manifest.json '.'": rp_version,
    }
    for label, val in found.items():
        if not isinstance(val, str) or not SEMVER_BASE_RE.match(val):
            raise ValueError(f"{label} must be X.Y.Z semver, found {val!r}")

    distinct = set(str(v) for v in found.values())
    if len(distinct) != 1:
        details = ", ".join(f"{k}={v}" for k, v in found.items())
        raise ValueError(f"Version mismatch across manifests: {details}")

    aligned_version = next(iter(distinct))

    app_cfg = tauri_data.get("app")
    windows = app_cfg.get("windows") if isinstance(app_cfg, dict) else None
    if not isinstance(windows, list) or not windows or not isinstance(windows[0], dict):
        raise ValueError("apps/desktop/src-tauri/tauri.conf.json missing app.windows[0]")
    _validate_title(
        windows[0].get("title"),
        aligned_version,
        "apps/desktop/src-tauri/tauri.conf.json app.windows[0].title",
    )
    _validate_title(
        _extract_html_title(index_html_path),
        aligned_version,
        "apps/desktop/index.html <title>",
    )

    # Validate Cargo.lock workspace crate entries stay synchronized (--locked requires this).
    if not cargo_lock_path.is_file():
        raise ValueError(f"Missing {cargo_lock_path}")
    cargo_lock = toml_loader(cargo_lock_path.read_text(encoding="utf-8"))
    lock_pkgs = cargo_lock.get("package", [])
    if not isinstance(lock_pkgs, list):
        raise ValueError("Cargo.lock [[package]] list malformed")
    expected_members = workspace_crate_names(repo_root, cargo_data, toml_loader=toml_loader)
    seen_members: set[str] = set()
    for entry in lock_pkgs:
        if not isinstance(entry, dict):
            continue
        name = entry.get("name")
        if name in expected_members and "source" not in entry:
            seen_members.add(name)
            if entry.get("version") != aligned_version:
                raise ValueError(
                    f"Cargo.lock package '{name}' has version {entry.get('version')!r}, "
                    f"expected {aligned_version!r} (run `cargo update --workspace --offline`)"
                )
    missing_members = sorted(expected_members - seen_members)
    if missing_members:
        raise ValueError(f"Workspace crate(s) missing from Cargo.lock: {missing_members}")

    # Validate package-lock.json root version fields stay synchronized when present.
    if npm_lock_path.is_file():
        npm_lock = json.loads(npm_lock_path.read_text(encoding="utf-8"))
        if npm_lock.get("version") != aligned_version:
            raise ValueError(
                f"apps/desktop/package-lock.json .version={npm_lock.get('version')!r}, "
                f"expected {aligned_version!r}"
            )
        root_pkg = npm_lock.get("packages", {}).get("", {})
        if not isinstance(root_pkg, dict) or root_pkg.get("version") != aligned_version:
            raise ValueError(
                f"apps/desktop/package-lock.json packages[''].version={root_pkg.get('version')!r}, "
                f"expected {aligned_version!r}"
            )

    if tag is not None:
        m = TAG_RE.match(tag.strip())
        if not m:
            raise ValueError(f"Tag {tag!r} must follow vX.Y.Z or vX.Y.Z-<prerelease>")
        tag_base = m.group("base")
        if tag_base != aligned_version:
            raise ValueError(
                f"Tag base version {tag_base!r} ({tag}) does not match manifests {aligned_version!r}"
            )

    return aligned_version


def _write_fixture(
    root: Path,
    *,
    ver: str = "0.1.0",
    lock_ver: str = "0.1.0",
    tauri_title: str | None = None,
    html_title: str | None = None,
) -> None:
    default_title = f"{expected_title_prefix(ver)} — Read-Only Phone Scout"
    (root / "crates" / "transport").mkdir(parents=True, exist_ok=True)
    (root / "apps" / "desktop" / "src-tauri").mkdir(parents=True, exist_ok=True)
    (root / "Cargo.toml").write_text(
        "# Root Cargo workspace manifest\n"
        "[workspace]\n"
        'resolver = "2"\n'
        "members = [\n"
        '  "crates/transport", # local crate\n'
        "]\n\n"
        "[workspace.package]\n"
        f'version = "{ver}" # aligned version\n\n'
        "[workspace.dependencies]\n"
        'serde = { version = "1", features = ["derive"] }\n',
        encoding="utf-8",
    )
    (root / "crates" / "transport" / "Cargo.toml").write_text(
        '[package]\nname = "transport"\nversion.workspace = true\n',
        encoding="utf-8",
    )
    (root / "apps" / "desktop" / "src-tauri" / "tauri.conf.json").write_text(
        json.dumps(
            {
                "productName": "RomPilot",
                "version": ver,
                "app": {"windows": [{"label": "main", "title": tauri_title if tauri_title is not None else default_title}]},
            }
        ),
        encoding="utf-8",
    )
    (root / "apps" / "desktop" / "index.html").write_text(
        "<!doctype html>\n"
        '<html lang="en">\n'
        "  <head>\n"
        f"    <title>{html_title if html_title is not None else default_title}</title>\n"
        "  </head>\n"
        "  <body></body>\n"
        "</html>\n",
        encoding="utf-8",
    )
    (root / "apps" / "desktop" / "package.json").write_text(
        json.dumps({"name": "rompilot-desktop", "version": ver}),
        encoding="utf-8",
    )
    (root / "apps" / "desktop" / "package-lock.json").write_text(
        json.dumps(
            {"name": "rompilot-desktop", "version": ver, "packages": {"": {"version": ver}}}
        ),
        encoding="utf-8",
    )
    (root / ".release-please-manifest.json").write_text(
        json.dumps({".": ver}),
        encoding="utf-8",
    )
    (root / "Cargo.lock").write_text(
        "# Lockfile with external + workspace entries\n"
        "version = 4\n\n"
        "[[package]]\n"
        'name = "serde"\n'
        'version = "1.0.215"\n'
        'source = "registry+https://github.com/rust-lang/crates.io-index"\n'
        'checksum = "deadbeef"\n\n'
        "[[package]]\n"
        'name = "transport"\n'
        f'version = "{lock_ver}"\n'
        "dependencies = [\n"
        ' "serde",\n'
        "]\n",
        encoding="utf-8",
    )


def _run_alignment_matrix(
    root: Path,
    loader_name: str,
    toml_loader: Callable[[str], dict[str, object]],
) -> None:
    _write_fixture(root, ver="0.0.1", lock_ver="0.0.1")
    assert check_repo_versions(root, toml_loader=toml_loader) == "0.0.1"

    _write_fixture(root, ver="0.1.0", lock_ver="0.1.0")
    assert check_repo_versions(root, toml_loader=toml_loader) == "0.1.0"
    assert check_repo_versions(root, tag="v0.1.0", toml_loader=toml_loader) == "0.1.0"
    assert check_repo_versions(root, tag="v0.1.0-rc.1", toml_loader=toml_loader) == "0.1.0"

    _write_fixture(root, ver="1.0.0", lock_ver="1.0.0")
    assert check_repo_versions(root, toml_loader=toml_loader) == "1.0.0"
    assert check_repo_versions(root, tag="v1.0.0", toml_loader=toml_loader) == "1.0.0"
    _write_fixture(
        root,
        ver="1.0.0",
        lock_ver="1.0.0",
        tauri_title="RomPilot 1.0.0",
        html_title="RomPilot 1.0.0",
    )
    assert check_repo_versions(root, toml_loader=toml_loader) == "1.0.0"

    for case_name, mutator in [
        (
            "stale_cargo_lock",
            lambda r: _write_fixture(r, ver="0.1.0", lock_ver="0.0.1"),
        ),
        (
            "mismatched_package_json",
            lambda r: (r / "apps" / "desktop" / "package.json").write_text(
                json.dumps({"version": "0.2.0"}), encoding="utf-8"
            ),
        ),
        (
            "mismatched_tauri_conf",
            lambda r: (
                r / "apps" / "desktop" / "src-tauri" / "tauri.conf.json"
            ).write_text(json.dumps({"version": "0.2.0"}), encoding="utf-8"),
        ),
        (
            "mismatched_manifest",
            lambda r: (r / ".release-please-manifest.json").write_text(
                json.dumps({".": "0.2.0"}), encoding="utf-8"
            ),
        ),
        (
            "mismatched_npm_lock",
            lambda r: (r / "apps" / "desktop" / "package-lock.json").write_text(
                json.dumps({"version": "0.0.1", "packages": {"": {"version": "0.0.1"}}}),
                encoding="utf-8",
            ),
        ),
        (
            "stale_tauri_title",
            lambda r: _write_fixture(
                r,
                ver="0.1.0",
                lock_ver="0.1.0",
                tauri_title="RomPilot 0.0.1 Preview — Read-Only Phone Scout",
            ),
        ),
        (
            "missing_preview_in_0x_tauri_title",
            lambda r: _write_fixture(
                r,
                ver="0.1.0",
                lock_ver="0.1.0",
                tauri_title="RomPilot 0.1.0 — Read-Only Phone Scout",
            ),
        ),
        (
            "stale_html_title",
            lambda r: _write_fixture(
                r,
                ver="0.1.0",
                lock_ver="0.1.0",
                html_title="RomPilot 0.0.1 Preview — Read-Only Phone Scout",
            ),
        ),
        (
            "missing_preview_in_0x_html_title",
            lambda r: _write_fixture(
                r,
                ver="0.1.0",
                lock_ver="0.1.0",
                html_title="RomPilot 0.1.0 — Read-Only Phone Scout",
            ),
        ),
        (
            "missing_html_title_tag",
            lambda r: (r / "apps" / "desktop" / "index.html").write_text(
                "<!doctype html><html><head></head><body></body></html>\n",
                encoding="utf-8",
            ),
        ),
        (
            "stale_preview_in_1x_tauri_title",
            lambda r: _write_fixture(
                r,
                ver="1.0.0",
                lock_ver="1.0.0",
                tauri_title="RomPilot 1.0.0 Preview — Read-Only Phone Scout",
            ),
        ),
        (
            "stale_1x_html_title",
            lambda r: _write_fixture(
                r,
                ver="1.0.0",
                lock_ver="1.0.0",
                html_title="RomPilot 0.9.0 Preview — Read-Only Phone Scout",
            ),
        ),
        (
            "missing_tauri_windows",
            lambda r: (
                r / "apps" / "desktop" / "src-tauri" / "tauri.conf.json"
            ).write_text(json.dumps({"version": "0.1.0"}), encoding="utf-8"),
        ),
    ]:
        _write_fixture(root, ver="0.1.0", lock_ver="0.1.0")
        mutator(root)
        try:
            check_repo_versions(root, toml_loader=toml_loader)
        except ValueError:
            pass
        else:
            raise AssertionError(f"[{loader_name}] Expected failure for {case_name}")

    _write_fixture(root, ver="0.1.0", lock_ver="0.1.0")
    for bad_tag in ["v0.2.0", "0.1.0", "v0.1.0+dirty"]:
        try:
            check_repo_versions(root, tag=bad_tag, toml_loader=toml_loader)
        except ValueError:
            pass
        else:
            raise AssertionError(f"[{loader_name}] Expected failure for tag {bad_tag!r}")


def run_self_test() -> int:
    """Exercise valid alignment, tag matching, and fail-closed drift detection for both parsers."""
    loaders: list[tuple[str, Callable[[str], dict[str, object]]]] = [
        ("pure-stdlib-fallback", _parse_toml_fallback)
    ]
    if tomllib is not None:
        loaders.insert(0, ("tomllib", tomllib.loads))

    with tempfile.TemporaryDirectory() as tmp:
        for loader_name, loader in loaders:
            sub = Path(tmp) / loader_name
            sub.mkdir(parents=True, exist_ok=True)
            _run_alignment_matrix(sub, loader_name, loader)

    # Verify fallback parser handles comments/hashes inside strings and rejects malformed TOML.
    parsed_hash = _parse_toml_fallback(
        '[workspace.package]\nversion = "1.2.3" # comment\nnote = "keep # literal"\n'
    )
    assert parsed_hash["workspace"]["package"]["version"] == "1.2.3"  # type: ignore[index]
    assert parsed_hash["workspace"]["package"]["note"] == "keep # literal"  # type: ignore[index]
    for bad_toml in ['[workspace\nversion = "1.0.0"', '[p]\na = "unterminated']:
        try:
            _parse_toml_fallback(bad_toml)
        except ValueError:
            pass
        else:
            raise AssertionError(f"Fallback parser accepted malformed TOML: {bad_toml!r}")

    # Verify exact parity against tomllib on the live repo Cargo.toml & Cargo.lock when present.
    repo_root = Path(__file__).resolve().parent.parent
    if tomllib is not None and (repo_root / "Cargo.toml").is_file() and (repo_root / "Cargo.lock").is_file():
        fb_ver = check_repo_versions(repo_root, toml_loader=_parse_toml_fallback)
        tl_ver = check_repo_versions(repo_root, toml_loader=tomllib.loads)
        assert fb_ver == tl_ver, f"Fallback {fb_ver!r} != tomllib {tl_ver!r}"

    tested = ", ".join(name for name, _ in loaders)
    print(
        f"SELF-TEST PASS: check_version_alignment.py verified aligned manifests/lockfiles, "
        f"tag matching, and fail-closed drift detection across [{tested}]."
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parent.parent,
        help="Repository root directory",
    )
    parser.add_argument(
        "--tag",
        default=None,
        help="Optional release git tag (vX.Y.Z or vX.Y.Z-<pre>) to assert against manifests",
    )
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="Run offline fixture self-tests and exit",
    )
    args = parser.parse_args(argv)

    if args.self_test:
        return run_self_test()

    try:
        aligned = check_repo_versions(args.root, tag=args.tag)
    except ValueError as err:
        print(f"ERROR: {err}", file=sys.stderr)
        return 1

    if args.tag:
        print(
            f"PASS: tag {args.tag} matches aligned Cargo.toml, tauri.conf.json (version + title), "
            f"index.html (<title>), package.json, .release-please-manifest.json, Cargo.lock, "
            f"and package-lock.json ({aligned})."
        )
    else:
        print(
            f"PASS: Cargo.toml, tauri.conf.json (version + title), index.html (<title>), "
            f"package.json, .release-please-manifest.json, Cargo.lock, and package-lock.json "
            f"all align at {aligned}."
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
