#!/usr/bin/env python3
"""Verify RomPilot version alignment across Cargo, Tauri, npm, release-please, and lockfiles."""

from __future__ import annotations

import argparse
import json
import re
import sys
import tempfile
import tomllib
from pathlib import Path

SEMVER_BASE_RE = re.compile(r"^[0-9]+\.[0-9]+\.[0-9]+$")
TAG_RE = re.compile(r"^v(?P<base>[0-9]+\.[0-9]+\.[0-9]+)(?:-[0-9A-Za-z.-]+)?$")


def workspace_crate_names(repo_root: Path, cargo_data: dict[str, object]) -> set[str]:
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
        member_data = tomllib.loads(member_toml.read_text(encoding="utf-8"))
        pkg = member_data.get("package")
        if not isinstance(pkg, dict) or not isinstance(pkg.get("name"), str):
            raise ValueError(f"Member {member_toml} missing [package].name")
        names.add(pkg["name"])
    return names


def check_repo_versions(repo_root: Path, tag: str | None = None) -> str:
    """Return the aligned X.Y.Z version string or raise ValueError on any mismatch."""
    cargo_path = repo_root / "Cargo.toml"
    tauri_path = repo_root / "apps" / "desktop" / "src-tauri" / "tauri.conf.json"
    pkg_path = repo_root / "apps" / "desktop" / "package.json"
    rp_manifest_path = repo_root / ".release-please-manifest.json"
    cargo_lock_path = repo_root / "Cargo.lock"
    npm_lock_path = repo_root / "apps" / "desktop" / "package-lock.json"

    cargo_data = tomllib.loads(cargo_path.read_text(encoding="utf-8"))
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

    # Validate Cargo.lock workspace crate entries stay synchronized (--locked requires this).
    if not cargo_lock_path.is_file():
        raise ValueError(f"Missing {cargo_lock_path}")
    cargo_lock = tomllib.loads(cargo_lock_path.read_text(encoding="utf-8"))
    lock_pkgs = cargo_lock.get("package", [])
    if not isinstance(lock_pkgs, list):
        raise ValueError("Cargo.lock [[package]] list malformed")
    expected_members = workspace_crate_names(repo_root, cargo_data)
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


def _write_fixture(root: Path, *, ver: str = "0.1.0", lock_ver: str = "0.1.0") -> None:
    (root / "crates" / "transport").mkdir(parents=True, exist_ok=True)
    (root / "apps" / "desktop" / "src-tauri").mkdir(parents=True, exist_ok=True)
    (root / "Cargo.toml").write_text(
        f'[workspace]\nmembers = ["crates/transport"]\n\n[workspace.package]\nversion = "{ver}"\n',
        encoding="utf-8",
    )
    (root / "crates" / "transport" / "Cargo.toml").write_text(
        '[package]\nname = "transport"\nversion.workspace = true\n',
        encoding="utf-8",
    )
    (root / "apps" / "desktop" / "src-tauri" / "tauri.conf.json").write_text(
        json.dumps({"productName": "RomPilot", "version": ver}),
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
        f'version = 4\n\n[[package]]\nname = "transport"\nversion = "{lock_ver}"\n',
        encoding="utf-8",
    )


def run_self_test() -> int:
    """Exercise valid alignment, tag matching, and fail-closed drift detection."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        _write_fixture(root, ver="0.1.0", lock_ver="0.1.0")
        assert check_repo_versions(root) == "0.1.0"
        assert check_repo_versions(root, tag="v0.1.0") == "0.1.0"
        assert check_repo_versions(root, tag="v0.1.0-rc.1") == "0.1.0"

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
        ]:
            _write_fixture(root, ver="0.1.0", lock_ver="0.1.0")
            mutator(root)
            try:
                check_repo_versions(root)
            except ValueError:
                pass
            else:
                raise AssertionError(f"Expected failure for {case_name}")

        _write_fixture(root, ver="0.1.0", lock_ver="0.1.0")
        for bad_tag in ["v0.2.0", "0.1.0", "v0.1.0+dirty"]:
            try:
                check_repo_versions(root, tag=bad_tag)
            except ValueError:
                pass
            else:
                raise AssertionError(f"Expected failure for tag {bad_tag!r}")

    print(
        "SELF-TEST PASS: check_version_alignment.py verified aligned manifests/lockfiles, "
        "tag matching, and fail-closed drift detection."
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
            f"PASS: tag {args.tag} matches aligned Cargo.toml, tauri.conf.json, package.json, "
            f".release-please-manifest.json, Cargo.lock, and package-lock.json ({aligned})."
        )
    else:
        print(
            f"PASS: Cargo.toml, tauri.conf.json, package.json, .release-please-manifest.json, "
            f"Cargo.lock, and package-lock.json all align at {aligned}."
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
