#!/usr/bin/env python3
"""Parse and optionally file the 15 Good First Issues from docs/contributors/good-first-issues.md.

Standard-library only. Strictly defaults to `--dry-run` (prints planned labels and
issue titles with ZERO GitHub API calls or writes). Requires explicit `--apply` by the
repository owner to create labels or issues via the GitHub CLI (`gh`).
"""

from __future__ import annotations

import argparse
import contextlib
from dataclasses import dataclass
import io
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

DEFAULT_SPEC_REL_PATH = Path("docs/contributors/good-first-issues.md")
DEFAULT_REPO = "virtual-atharvv/RomPilot"
REPO_RE = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$")
ISSUE_HEADING_RE = re.compile(r"^###\s+Issue\s+(\d+)\s*$")
SECTION_STOP_RE = re.compile(r"^(?:##\s+|---\s*$)")
META_FIELD_RE = re.compile(r"^\s*-\s+\*\*(Title|Labels|Phase|Skills):\*\*\s*(.+?)\s*$")
BACKTICK_TOKEN_RE = re.compile(r"`([^`]+)`")

LABEL_DEFAULTS: dict[str, tuple[str, str]] = {
    "good first issue": ("7057ff", "Good for newcomers"),
    "documentation": ("0075ca", "Improvements or additions to documentation"),
    "enhancement": ("a2eeef", "New feature or request"),
    "i18n": ("fbca04", "Translations and localization"),
    "device-support": ("0e8a16", "Device recipes, unlock policies, and hardware metadata"),
    "rust": ("dea584", "Rust crates and workspace tests"),
    "packaging": ("bfdadc", "Downstream OS package manifests"),
    "ci": ("ededed", "GitHub Actions workflows and CI scripts"),
    "web": ("1d76db", "Landing page and web integration"),
    "java": ("b07219", "Android Scout (CanIFlash) JDK/Android codebase"),
}


class IssueSpecError(ValueError):
    """Raised when an issue specification markdown file is malformed or incomplete."""


@dataclass(frozen=True)
class IssueSpec:
    """Structured contributor issue parsed from good-first-issues.md."""

    number: int
    title: str
    labels: tuple[str, ...]
    phases: tuple[str, ...]
    skills: tuple[str, ...]
    body: str


def _unwrap_single_backticks(raw: str) -> str:
    cleaned = raw.strip()
    if len(cleaned) >= 2 and cleaned.startswith("`") and cleaned.endswith("`"):
        inner = cleaned[1:-1].strip()
        if "`" not in inner:
            return inner
    return cleaned


def _parse_token_list(raw: str) -> tuple[str, ...]:
    tokens = [tok.strip() for tok in BACKTICK_TOKEN_RE.findall(raw) if tok.strip()]
    if not tokens:
        tokens = [part.strip(" `") for part in raw.split(",") if part.strip(" `")]
    deduped: list[str] = []
    for tok in tokens:
        if tok not in deduped:
            deduped.append(tok)
    return tuple(deduped)


def parse_issue_specs(markdown_text: str, source_label: str = "good-first-issues.md") -> list[IssueSpec]:
    """Parse `### Issue N` blocks into validated `IssueSpec` records."""
    lines = markdown_text.splitlines()
    blocks: list[tuple[int, list[str]]] = []
    current_num: int | None = None
    current_lines: list[str] = []

    for line in lines:
        heading = ISSUE_HEADING_RE.match(line.strip())
        if heading:
            if current_num is not None:
                blocks.append((current_num, current_lines))
            current_num = int(heading.group(1))
            current_lines = []
            continue
        if current_num is not None:
            if SECTION_STOP_RE.match(line.strip()):
                blocks.append((current_num, current_lines))
                current_num = None
                current_lines = []
            else:
                current_lines.append(line)

    if current_num is not None:
        blocks.append((current_num, current_lines))

    if not blocks:
        raise IssueSpecError(f"No `### Issue N` sections found in {source_label}")

    specs: list[IssueSpec] = []
    seen_numbers: set[int] = set()
    seen_titles: set[str] = set()

    for num, block_lines in blocks:
        if num in seen_numbers:
            raise IssueSpecError(f"Duplicate issue heading `### Issue {num}` in {source_label}")
        seen_numbers.add(num)

        meta: dict[str, str] = {}
        body_lines: list[str] = []
        in_body = False

        for raw_line in block_lines:
            if not in_body:
                meta_match = META_FIELD_RE.match(raw_line)
                if meta_match:
                    field_name = meta_match.group(1)
                    if field_name in meta:
                        raise IssueSpecError(
                            f"Issue {num} defines duplicate field `{field_name}`"
                        )
                    meta[field_name] = meta_match.group(2)
                    continue
                if not raw_line.strip():
                    continue
                in_body = True
            body_lines.append(raw_line)

        missing_fields = [
            field for field in ("Title", "Labels", "Phase", "Skills") if not meta.get(field)
        ]
        if missing_fields:
            raise IssueSpecError(
                f"Issue {num} missing required metadata field(s): {', '.join(missing_fields)}"
            )

        title = _unwrap_single_backticks(meta["Title"])
        if not title or "\x00" in title:
            raise IssueSpecError(f"Issue {num} has an empty or invalid Title")
        title_key = " ".join(title.split()).lower()
        if title_key in seen_titles:
            raise IssueSpecError(f"Duplicate issue title at Issue {num}: {title!r}")
        seen_titles.add(title_key)

        labels = _parse_token_list(meta["Labels"])
        phases = _parse_token_list(meta["Phase"])
        skills = _parse_token_list(meta["Skills"])
        if not labels:
            raise IssueSpecError(f"Issue {num} has empty Labels")
        if not phases:
            raise IssueSpecError(f"Issue {num} has empty Phase")
        if not skills:
            raise IssueSpecError(f"Issue {num} has empty Skills")

        while body_lines and not body_lines[-1].strip():
            body_lines.pop()
        raw_body = "\n".join(body_lines).strip()
        if not raw_body or "\x00" in raw_body:
            raise IssueSpecError(f"Issue {num} has an empty or invalid body")

        formatted_body = (
            f"**Phase:** {', '.join(phases)} · **Skills:** {', '.join(skills)}\n\n"
            f"{raw_body}\n\n"
            f"---\n"
            f"_Tracked from `{source_label}` (Issue #{num})._"
        )
        specs.append(
            IssueSpec(
                number=num,
                title=title,
                labels=labels,
                phases=phases,
                skills=skills,
                body=formatted_body,
            )
        )

    return specs


def validate_repo_slug(repo: str) -> str:
    cleaned = repo.strip()
    if not REPO_RE.fullmatch(cleaned):
        raise IssueSpecError(f"Invalid GitHub repository slug {repo!r} (expected owner/repo)")
    return cleaned


def run_gh(args: list[str], cwd: Path) -> subprocess.CompletedProcess[str]:
    """Invoke GitHub CLI safely without shell interpolation."""
    return subprocess.run(
        ["gh", *args],
        cwd=cwd,
        text=True,
        encoding="utf-8",
        errors="replace",
        capture_output=True,
        timeout=30,
        check=False,
    )


def apply_issues(specs: list[IssueSpec], repo: str, repo_root: Path) -> int:
    """Create missing labels and non-duplicate GitHub issues via `gh`."""
    safe_repo = validate_repo_slug(repo)
    if shutil.which("gh") is None:
        print("Error: `gh` CLI is required for --apply mode.", file=sys.stderr)
        return 1

    label_res = run_gh(
        ["label", "list", "--repo", safe_repo, "--limit", "200", "--json", "name"],
        cwd=repo_root,
    )
    if label_res.returncode != 0:
        print(
            f"Error listing labels in {safe_repo}: {label_res.stderr.strip()}",
            file=sys.stderr,
        )
        return 1
    try:
        existing_labels = {
            str(item.get("name") or "").strip().lower()
            for item in json.loads(label_res.stdout or "[]")
            if isinstance(item, dict)
        }
    except json.JSONDecodeError as exc:
        print(f"Error parsing gh label list output: {exc}", file=sys.stderr)
        return 1

    planned_labels: list[str] = []
    for spec in specs:
        for lbl in spec.labels:
            if lbl not in planned_labels:
                planned_labels.append(lbl)

    for lbl in planned_labels:
        if lbl.lower() in existing_labels:
            continue
        color, desc = LABEL_DEFAULTS.get(lbl, ("ededed", f"RomPilot {lbl} tasks"))
        create_lbl = run_gh(
            [
                "label",
                "create",
                lbl,
                "--repo",
                safe_repo,
                "--color",
                color,
                "--description",
                desc,
            ],
            cwd=repo_root,
        )
        if create_lbl.returncode != 0:
            print(
                f"Error creating label {lbl!r} in {safe_repo}: {create_lbl.stderr.strip()}",
                file=sys.stderr,
            )
            return 1
        print(f"Created label: {lbl}")

    list_res = run_gh(
        [
            "issue",
            "list",
            "--repo",
            safe_repo,
            "--state",
            "all",
            "--limit",
            "1000",
            "--json",
            "number,title,url",
        ],
        cwd=repo_root,
    )
    if list_res.returncode != 0:
        print(
            f"Error listing existing issues in {safe_repo}: {list_res.stderr.strip()}",
            file=sys.stderr,
        )
        return 1
    try:
        existing_titles = {
            " ".join(str(item.get("title") or "").split()).lower()
            for item in json.loads(list_res.stdout or "[]")
            if isinstance(item, dict)
        }
    except json.JSONDecodeError as exc:
        print(f"Error parsing gh issue list output: {exc}", file=sys.stderr)
        return 1

    created = 0
    skipped = 0
    for spec in specs:
        norm_title = " ".join(spec.title.split()).lower()
        if norm_title in existing_titles:
            print(f"[SKIP] Issue #{spec.number} already exists: {spec.title}")
            skipped += 1
            continue

        with tempfile.NamedTemporaryFile(
            mode="w",
            encoding="utf-8",
            suffix=".md",
            prefix="rompilot-issue-",
            delete=False,
        ) as body_tmp:
            body_tmp.write(spec.body + "\n")
            body_path = Path(body_tmp.name)

        try:
            cmd = [
                "issue",
                "create",
                "--repo",
                safe_repo,
                "--title",
                spec.title,
                "--body-file",
                str(body_path),
            ]
            for lbl in spec.labels:
                cmd.extend(["--label", lbl])
            res = run_gh(cmd, cwd=repo_root)
            if res.returncode != 0:
                print(
                    f"Error creating Issue #{spec.number} ({spec.title}): {res.stderr.strip()}",
                    file=sys.stderr,
                )
                return 1
            print(f"[CREATED] Issue #{spec.number}: {res.stdout.strip() or spec.title}")
            created += 1
            existing_titles.add(norm_title)
        finally:
            body_path.unlink(missing_ok=True)

    print(f"Apply complete for {safe_repo}: created={created}, skipped={skipped}.")
    return 0


def format_dry_run_plan(specs: list[IssueSpec], repo: str) -> str:
    """Format planned labels and issue specs without making any API calls."""
    unique_labels: list[str] = []
    for spec in specs:
        for lbl in spec.labels:
            if lbl not in unique_labels:
                unique_labels.append(lbl)

    lines = [
        f"DRY-RUN (no GitHub API calls or writes; pass --apply to create in {repo})",
        f"Planned labels ({len(unique_labels)}): {', '.join(unique_labels)}",
        f"Planned issues ({len(specs)}):",
    ]
    for spec in specs:
        lines.append(
            f"  - #{spec.number}: {spec.title} "
            f"[labels: {', '.join(spec.labels)} | phase: {', '.join(spec.phases)} | skills: {', '.join(spec.skills)}]"
        )
    return "\n".join(lines)


def run_self_test(repo_root: Path) -> int:
    """Verify markdown parsing, dry-run zero-API guarantee, and fail-closed error handling."""
    sample_md = """# Sample Good First Issues

## Category A

### Issue 1
- **Title:** `[i18n] Sample translation review task`
- **Labels:** `good first issue`, `i18n`, `documentation`
- **Phase:** `F`
- **Skills:** `Hindi`
- **Scope:** Review sample translation entries carefully.
- **Acceptance Criteria:**
  - [ ] Every key checked.

### Issue 2
- **Title:** `[Device] Sample multi-phase device draft`
- **Labels:** `good first issue`, `device-support`
- **Phase:** `B`, `D`
- **Skills:** `Android knowledge`
- **Scope:** Research primary sources for one model.
- **Acceptance Criteria:**
  - [ ] `python3 -B scripts/validate_registry.py` passes.

---
"""
    with tempfile.TemporaryDirectory(prefix="rompilot-issues-test-") as tmp:
        tmp_path = Path(tmp) / "good-first-issues.md"
        tmp_path.write_text(sample_md, encoding="utf-8")

        specs = parse_issue_specs(tmp_path.read_text(encoding="utf-8"), str(tmp_path))
        if len(specs) != 2:
            print(f"SELF-TEST FAIL: expected 2 parsed issues, got {len(specs)}", file=sys.stderr)
            return 1
        if specs[0].title != "[i18n] Sample translation review task":
            print(f"SELF-TEST FAIL: unexpected title {specs[0].title!r}", file=sys.stderr)
            return 1
        if specs[0].labels != ("good first issue", "i18n", "documentation"):
            print(f"SELF-TEST FAIL: unexpected labels {specs[0].labels!r}", file=sys.stderr)
            return 1
        if specs[1].phases != ("B", "D") or specs[1].skills != ("Android knowledge",):
            print(f"SELF-TEST FAIL: unexpected phase/skills {specs[1]!r}", file=sys.stderr)
            return 1
        if "Research primary sources for one model." not in specs[1].body:
            print("SELF-TEST FAIL: missing Scope text in parsed body", file=sys.stderr)
            return 1

        # Verify default mode and explicit --dry-run never invoke subprocess.run.
        orig_subprocess_run = subprocess.run

        def forbid_subprocess(*_args, **_kwargs):  # type: ignore[no-untyped-def]
            raise AssertionError("subprocess.run must never be called in default/dry-run mode")

        subprocess.run = forbid_subprocess  # type: ignore[assignment]
        try:
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                rc_default = main(["--file", str(tmp_path)])
                rc_dry = main(["--file", str(tmp_path), "--dry-run"])
            if rc_default != 0 or rc_dry != 0:
                print("SELF-TEST FAIL: dry-run invocation failed", file=sys.stderr)
                return 1
        finally:
            subprocess.run = orig_subprocess_run

    # Verify mutually exclusive flags fail closed.
    with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
        conflict_rc = main(["--dry-run", "--apply"])
    if conflict_rc == 0:
        print("SELF-TEST FAIL: --dry-run + --apply should fail", file=sys.stderr)
        return 1

    # Negative parsing checks.
    bad_cases = (
        ("missing_title", "### Issue 1\n- **Labels:** `ci`\n- **Phase:** `F`\n- **Skills:** `YAML`\n- **Scope:** x\n"),
        ("empty_body", "### Issue 1\n- **Title:** `T`\n- **Labels:** `ci`\n- **Phase:** `F`\n- **Skills:** `YAML`\n"),
        (
            "duplicate_title",
            "### Issue 1\n- **Title:** `Dup`\n- **Labels:** `ci`\n- **Phase:** `F`\n- **Skills:** `YAML`\n- **Scope:** a\n"
            "### Issue 2\n- **Title:** `Dup`\n- **Labels:** `ci`\n- **Phase:** `F`\n- **Skills:** `YAML`\n- **Scope:** b\n",
        ),
    )
    for label, content in bad_cases:
        try:
            parse_issue_specs(content, label)
        except IssueSpecError:
            continue
        print(f"SELF-TEST FAIL: expected IssueSpecError for {label}", file=sys.stderr)
        return 1

    # Also verify live docs/contributors/good-first-issues.md parses all 15 Section 9 issues cleanly if present.
    live_file = repo_root / DEFAULT_SPEC_REL_PATH
    if live_file.is_file():
        live_specs = parse_issue_specs(
            live_file.read_text(encoding="utf-8"), str(DEFAULT_SPEC_REL_PATH)
        )
        if len(live_specs) != 15:
            print(
                f"SELF-TEST FAIL: expected 15 issues in {DEFAULT_SPEC_REL_PATH}, got {len(live_specs)}",
                file=sys.stderr,
            )
            return 1

    print(
        "SELF-TEST PASS: create_good_first_issues.py parsed sample & 15-issue specs cleanly, enforced zero-API dry-run default, and rejected malformed inputs."
    )
    return 0


def parse_args(argv: list[str]) -> argparse.Namespace:
    repo_root = Path(__file__).resolve().parent.parent
    default_file = repo_root / DEFAULT_SPEC_REL_PATH
    default_repo = (
        os.environ.get("GH_REPO") or os.environ.get("GITHUB_REPOSITORY") or DEFAULT_REPO
    ).strip()
    parser = argparse.ArgumentParser(
        description="Parse docs/contributors/good-first-issues.md and dry-run or apply GitHub issues."
    )
    parser.add_argument(
        "--file",
        type=Path,
        default=default_file,
        help=f"Path to issue spec markdown (default: {DEFAULT_SPEC_REL_PATH}).",
    )
    parser.add_argument(
        "--repo",
        default=default_repo,
        help=f"Target GitHub owner/repo for --apply (default: {DEFAULT_REPO}).",
    )
    parser.add_argument(
        "--only",
        default="",
        help="Optional comma-separated issue numbers to include (e.g. 1,3,11).",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Print planned labels & issue titles without making GitHub API calls (default behavior).",
    )
    parser.add_argument(
        "--apply",
        action="store_true",
        help="Actually create missing labels and issues via `gh` CLI (owner-only explicit opt-in).",
    )
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="Run built-in unit self-tests on temporary sample markdown and exit.",
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    repo_root = Path(__file__).resolve().parent.parent
    args = parse_args(argv if argv is not None else sys.argv[1:])

    if args.dry_run and args.apply:
        print("Error: --dry-run and --apply cannot be combined.", file=sys.stderr)
        return 2

    if args.self_test:
        return run_self_test(repo_root)

    if not args.file.is_file():
        print(f"Error: issue spec file not found: {args.file}", file=sys.stderr)
        return 1

    try:
        source_label = (
            str(args.file.resolve().relative_to(repo_root.resolve()))
            if args.file.resolve().is_relative_to(repo_root.resolve())
            else args.file.name
        )
        specs = parse_issue_specs(
            args.file.read_text(encoding="utf-8"), source_label=source_label
        )
    except IssueSpecError as exc:
        print(f"Error: {exc}", file=sys.stderr)
        return 1

    if args.only.strip():
        try:
            wanted = {int(part.strip()) for part in args.only.split(",") if part.strip()}
        except ValueError:
            print(f"Error: invalid --only issue number list {args.only!r}", file=sys.stderr)
            return 2
        specs = [spec for spec in specs if spec.number in wanted]
        if not specs:
            print("Error: --only matched zero issues.", file=sys.stderr)
            return 1

    if not args.apply:
        print(format_dry_run_plan(specs, args.repo))
        return 0

    return apply_issues(specs, args.repo, repo_root)


if __name__ == "__main__":
    raise SystemExit(main())
