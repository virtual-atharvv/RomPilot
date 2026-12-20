#!/usr/bin/env python3
"""Verify relative Markdown links and GitHub Action SHA pins across the repository.

Standard-library only. Checks every Markdown file under the repo (skipping
`.git`, `target`, `node_modules`, and `.gravitas`) for broken or stale
`docs/next/` links, and validates that every third-party `uses:` reference in
`.github/workflows/*.yml` is pinned to a 40-character commit SHA (local actions
are allowed; container actions must use a digest). Ignores `http://`,
`https://`, `mailto:`, and same-file `#anchor` targets.
"""

from __future__ import annotations

import argparse
import contextlib
import io
import os
import re
import sys
import tempfile
import unicodedata
from pathlib import Path
from urllib.parse import unquote

SKIP_DIRS: frozenset[str] = frozenset({".git", "target", "node_modules", ".gravitas"})
IGNORED_SCHEMES: tuple[str, ...] = ("http://", "https://", "mailto:")
FENCE_RE = re.compile(r"^[ ]{0,3}(`{3,}|~{3,})(.*)$")
ATX_HEADING_RE = re.compile(r"^[ ]{0,3}#{1,6}[ \t]+(.+?)(?:[ \t]+#+)?[ \t]*$")
SETEXT_UNDERLINE_RE = re.compile(r"^[ ]{0,3}(=+|-+)[ \t]*$")
HTML_ID_RE = re.compile(r"<[A-Za-z][^>]*\b(?:id|name)\s*=\s*(['\"])([^'\"]+)\1", re.IGNORECASE)
LINE_FRAGMENT_RE = re.compile(r"^L\d+(?:-L\d+)?$", re.IGNORECASE)
USES_LINE_RE = re.compile(r"^[ \t]*(?:-[ \t]+)?['\"]?uses['\"]?[ \t]*:[ \t]*(?P<value>.*)$")
BLOCK_SCALAR_RE = re.compile(
    r"^[ \t]*(?:-[ \t]+)?(?:[A-Za-z0-9_.-]+|['\"][^'\"]+['\"])[ \t]*:[ \t]*[|>][-+0-9]*[ \t]*(?:#.*)?$"
)
PINNED_ACTION_RE = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.\-/]+@[0-9a-fA-F]{40}$")
PINNED_DOCKER_RE = re.compile(r"^docker://[^@\s]+@sha256:[0-9a-fA-F]{64}$")


def iter_markdown_files(root: Path) -> list[Path]:
    """Return sorted Markdown paths under `root`, pruning ignored directories."""
    files: list[Path] = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
        for name in sorted(filenames):
            if name.lower().endswith(".md"):
                files.append(Path(dirpath) / name)
    return files


def iter_workflow_files(root: Path) -> list[Path]:
    """Return sorted GitHub workflow files (`.yml`/`.yaml`) under `.github/workflows`."""
    workflows_dir = root / ".github" / "workflows"
    if not workflows_dir.is_dir():
        return []
    return sorted(
        path
        for path in workflows_dir.iterdir()
        if path.is_file() and path.suffix.lower() in {".yml", ".yaml"}
    )


def _is_stale_docs_next_path(relative_path: Path) -> bool:
    """Return True for paths pointing into the pre-archive `docs/next/` directory."""
    parts = relative_path.parts
    return len(parts) >= 2 and parts[0] == "docs" and parts[1] == "next"


def _strip_yaml_comment(raw_value: str) -> str:
    """Strip an unquoted trailing YAML comment while preserving quoted scalars."""
    quote = ""
    escaped = False
    for idx, ch in enumerate(raw_value):
        if escaped:
            escaped = False
            continue
        if quote == '"' and ch == "\\":
            escaped = True
            continue
        if quote:
            if ch == quote:
                quote = ""
            continue
        if ch in ("'", '"'):
            quote = ch
        elif ch == "#" and (idx == 0 or raw_value[idx - 1].isspace()):
            return raw_value[:idx].rstrip()
    return raw_value.strip()


def _parse_uses_value(raw_value: str) -> str:
    """Extract a scalar action reference from a YAML `uses:` line."""
    value = _strip_yaml_comment(raw_value).strip()
    if len(value) >= 2 and value[0] == value[-1] and value[0] in ("'", '"'):
        value = value[1:-1].strip()
    return value


def check_workflow_pins(root: Path) -> tuple[list[str], int, int]:
    """Check third-party `uses:` refs are SHA-pinned; return `(errors, files, refs)`."""
    root_resolved = root.resolve()
    workflow_files = iter_workflow_files(root_resolved)
    errors: list[str] = []
    pinned_refs = 0

    for workflow_path in workflow_files:
        rel_src = workflow_path.relative_to(root_resolved).as_posix()
        lines = workflow_path.read_text(encoding="utf-8", errors="replace").splitlines()
        block_scalar_indent: int | None = None

        for line_no, line in enumerate(lines, start=1):
            if not line.strip():
                continue
            indent = len(line) - len(line.lstrip(" \t"))
            if block_scalar_indent is not None:
                if indent > block_scalar_indent:
                    continue
                block_scalar_indent = None

            stripped = line.lstrip()
            if stripped.startswith("#"):
                continue
            if BLOCK_SCALAR_RE.match(line):
                block_scalar_indent = indent
                continue

            uses_match = USES_LINE_RE.match(line)
            if not uses_match:
                continue
            value = _parse_uses_value(uses_match.group("value"))
            if not value:
                errors.append(f"{rel_src}:{line_no}: empty uses: value")
                continue
            if value.startswith("./"):
                continue
            if value.startswith("docker://"):
                if PINNED_DOCKER_RE.match(value):
                    pinned_refs += 1
                    continue
                errors.append(
                    f"{rel_src}:{line_no}: container action {value!r} is not pinned by a sha256 digest"
                )
                continue
            if PINNED_ACTION_RE.match(value):
                pinned_refs += 1
                continue
            errors.append(
                f"{rel_src}:{line_no}: unpinned GitHub Action reference {value!r} "
                "(pin to a 40-character commit SHA)"
            )

    return errors, len(workflow_files), pinned_refs


def _skip_inline_code(line: str, pos: int) -> int:
    """Advance past a Markdown inline backtick span starting at `pos`, or return `pos + 1`."""
    tick_end = pos
    while tick_end < len(line) and line[tick_end] == "`":
        tick_end += 1
    fence_len = tick_end - pos
    search_pos = tick_end
    while search_pos < len(line):
        next_tick = line.find("`", search_pos)
        if next_tick == -1:
            return pos + fence_len
        end = next_tick
        while end < len(line) and line[end] == "`":
            end += 1
        if end - next_tick == fence_len:
            return end
        search_pos = end
    return pos + fence_len


def _parse_bracket_label(line: str, open_idx: int) -> tuple[str, int] | None:
    """Parse `[label]` starting at `open_idx`, respecting escapes and inline code spans."""
    depth = 1
    pos = open_idx + 1
    n = len(line)
    while pos < n:
        ch = line[pos]
        if ch == "\\":
            pos += 2
            continue
        if ch == "`":
            pos = _skip_inline_code(line, pos)
            continue
        if ch == "[":
            depth += 1
        elif ch == "]":
            depth -= 1
            if depth == 0:
                return line[open_idx + 1 : pos], pos + 1
        pos += 1
    return None


def _parse_paren_target(line: str, open_paren_idx: int) -> tuple[str, int] | None:
    """Parse `(target ...)` starting at `open_paren_idx`, returning `(target, next_pos)`."""
    n = len(line)
    pos = open_paren_idx + 1
    while pos < n and line[pos].isspace():
        pos += 1
    if pos >= n:
        return None

    if line[pos] == "<":
        end_angle = line.find(">", pos + 1)
        if end_angle == -1:
            return None
        target = line[pos + 1 : end_angle].strip()
        close_paren = line.find(")", end_angle + 1)
        if close_paren == -1:
            return None
        return target, close_paren + 1

    paren_depth = 1
    raw_chars: list[str] = []
    in_target = True
    while pos < n:
        ch = line[pos]
        if ch == "\\" and pos + 1 < n:
            if in_target:
                raw_chars.append(line[pos + 1])
            pos += 2
            continue
        if ch == "(":
            paren_depth += 1
            if in_target:
                raw_chars.append(ch)
        elif ch == ")":
            paren_depth -= 1
            if paren_depth == 0:
                return "".join(raw_chars).strip(), pos + 1
            if in_target:
                raw_chars.append(ch)
        elif ch.isspace() and paren_depth == 1:
            in_target = False
        elif in_target:
            raw_chars.append(ch)
        pos += 1
    return None


def _extract_links_from_line(line: str, out: list[str]) -> None:
    """Collect Markdown link/image targets from one non-fenced line."""
    pos = 0
    n = len(line)
    while pos < n:
        ch = line[pos]
        if ch == "\\":
            pos += 2
            continue
        if ch == "`":
            pos = _skip_inline_code(line, pos)
            continue
        if ch == "[":
            parsed_label = _parse_bracket_label(line, pos)
            if parsed_label is not None:
                label_text, after_bracket = parsed_label
                if after_bracket < n and line[after_bracket] == "(":
                    parsed_target = _parse_paren_target(line, after_bracket)
                    if parsed_target is not None:
                        target, after_paren = parsed_target
                        out.append(target)
                        if "[" in label_text:
                            _extract_links_from_line(label_text, out)
                        pos = after_paren
                        continue
        pos += 1


def extract_links_from_markdown(text: str) -> list[tuple[int, str]]:
    """Extract `(line_number, target)` pairs from Markdown, skipping fenced code blocks."""
    results: list[tuple[int, str]] = []
    fence_char = ""
    fence_len = 0

    for line_no, line in enumerate(text.splitlines(), start=1):
        fence_match = FENCE_RE.match(line)
        if fence_match:
            marker = fence_match.group(1)
            trailing = fence_match.group(2).strip()
            if not fence_char:
                if marker[0] == "~" or "`" not in trailing:
                    fence_char = marker[0]
                    fence_len = len(marker)
                continue
            if marker[0] == fence_char and len(marker) >= fence_len and not trailing:
                fence_char = ""
                fence_len = 0
                continue
        if fence_char:
            continue

        targets: list[str] = []
        _extract_links_from_line(line, targets)
        for target in targets:
            results.append((line_no, target))
    return results


def github_slug(heading_text: str) -> str:
    """Compute a GitHub-style heading anchor slug without stripping non-ASCII letters."""
    text = re.sub(r"!\[([^\]]*)\]\([^)]+\)", r"\1", heading_text)
    text = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", text)
    text = re.sub(r"<[^>]+>", "", text)
    text = text.replace("`", "")

    chars: list[str] = []
    for ch in text.strip().lower():
        code = ord(ch)
        if 0xFE00 <= code <= 0xFE0F or 0xE0100 <= code <= 0xE01EF or code == 0x20E3:
            continue
        if ch in (" ", "-"):
            chars.append("-")
        elif ch == "_":
            chars.append("_")
        else:
            cat = unicodedata.category(ch)
            if cat[0] in ("L", "N", "M"):
                chars.append(ch)
    return "".join(chars)


def _record_heading_slug(slug: str, counts: dict[str, int], anchors: set[str]) -> None:
    if not slug:
        return
    idx = counts.get(slug, 0)
    counts[slug] = idx + 1
    exact = slug if idx == 0 else f"{slug}-{idx}"
    anchors.add(exact)
    anchors.add(exact.lstrip("-"))
    collapsed = re.sub(r"-+", "-", exact).strip("-")
    if collapsed:
        anchors.add(collapsed)


def extract_heading_anchors(path: Path) -> set[str]:
    """Extract normalized heading & HTML id anchors from a Markdown file."""
    anchors: set[str] = set()
    counts: dict[str, int] = {}
    fence_char = ""
    fence_len = 0
    lines = path.read_text(encoding="utf-8", errors="replace").splitlines()

    for i, line in enumerate(lines):
        fence_match = FENCE_RE.match(line)
        if fence_match:
            marker = fence_match.group(1)
            trailing = fence_match.group(2).strip()
            if not fence_char:
                if marker[0] == "~" or "`" not in trailing:
                    fence_char = marker[0]
                    fence_len = len(marker)
                continue
            if marker[0] == fence_char and len(marker) >= fence_len and not trailing:
                fence_char = ""
                fence_len = 0
                continue
        if fence_char:
            continue

        atx = ATX_HEADING_RE.match(line)
        if atx:
            _record_heading_slug(github_slug(atx.group(1)), counts, anchors)
        elif i + 1 < len(lines) and line.strip() and not line.lstrip().startswith((">", "-", "*", "+")):
            if SETEXT_UNDERLINE_RE.match(lines[i + 1]):
                _record_heading_slug(github_slug(line.strip()), counts, anchors)

        for html_match in HTML_ID_RE.finditer(line):
            anchors.add(html_match.group(2).strip().lower())

    return anchors


def check_markdown_links(root: Path) -> tuple[list[str], int, int]:
    """Check all local Markdown links under `root`; return `(errors, file_count, link_count)`."""
    root_resolved = root.resolve()
    md_files = iter_markdown_files(root_resolved)
    anchor_cache: dict[Path, set[str]] = {}
    errors: list[str] = []
    checked_links = 0

    for md_path in md_files:
        rel_src = md_path.relative_to(root_resolved)
        text = md_path.read_text(encoding="utf-8", errors="replace")
        for line_no, raw_target in extract_links_from_markdown(text):
            target = raw_target.strip()
            if not target:
                errors.append(f"{rel_src}:{line_no}: empty link target")
                continue

            lower = target.lower()
            if lower.startswith(IGNORED_SCHEMES) or target.startswith("#"):
                continue

            path_part, has_frag, fragment = target.partition("#")
            path_part = unquote(path_part.split("?", 1)[0]).strip()
            if not path_part:
                continue

            checked_links += 1
            if path_part.startswith("/"):
                resolved = (root_resolved / path_part.lstrip("/")).resolve()
            else:
                resolved = (md_path.parent / path_part).resolve()

            if not resolved.is_relative_to(root_resolved):
                errors.append(
                    f"{rel_src}:{line_no}: link target escapes repository root: {target}"
                )
                continue
            resolved_rel = resolved.relative_to(root_resolved)
            if _is_stale_docs_next_path(resolved_rel):
                errors.append(
                    f"{rel_src}:{line_no}: stale unarchived docs/next link {target!r} "
                    "(use docs/archive/next/ or current docs)"
                )
                continue
            if not resolved.exists():
                errors.append(
                    f"{rel_src}:{line_no}: broken local link {target!r} (missing {resolved_rel})"
                )
                continue

            if has_frag and fragment and resolved.is_file() and resolved.suffix.lower() == ".md":
                frag_clean = unquote(fragment).strip().lower()
                if frag_clean.startswith("user-content-"):
                    frag_clean = frag_clean[len("user-content-") :]
                if not frag_clean or frag_clean in {"top", "readme"} or LINE_FRAGMENT_RE.match(frag_clean):
                    continue
                anchors = anchor_cache.get(resolved)
                if anchors is None:
                    anchors = extract_heading_anchors(resolved)
                    anchor_cache[resolved] = anchors
                frag_collapsed = re.sub(r"-+", "-", frag_clean).strip("-")
                if frag_clean not in anchors and frag_collapsed not in anchors:
                    errors.append(
                        f"{rel_src}:{line_no}: broken heading anchor '#{fragment}' in {target!r}"
                    )

    return errors, len(md_files), checked_links


def run_self_test() -> int:
    """Exercise valid/invalid links and workflow `uses:` pinning fixtures."""
    valid_sha = "3d3c42e5aac5ba805825da76410c181273ba90b1"
    with tempfile.TemporaryDirectory(prefix="rompilot-md-links-") as tmp:
        root = Path(tmp)
        (root / "docs").mkdir(parents=True)
        for skipped in SKIP_DIRS:
            skipped_dir = root / skipped
            skipped_dir.mkdir(parents=True)
            (skipped_dir / "ignored.md").write_text(
                "[Broken inside skipped](definitely-missing.md)\n", encoding="utf-8"
            )

        (root / "docs" / "guide.md").write_text(
            "# Guide\n\n"
            "## Usage Steps\n\n"
            "### ⚠️ Safety & Checks\n\n"
            "Back to [root](../README.md).\n",
            encoding="utf-8",
        )
        readme = root / "README.md"
        valid_readme = (
            "# Sample\n\n"
            "- Valid: [Guide](docs/guide.md)\n"
            "- Code label: [`guide`](docs/guide.md)\n"
            "- Fragment: [Usage](docs/guide.md#usage-steps)\n"
            "- Emoji heading: [Safety](docs/guide.md#safety-checks)\n"
            "- Same-file anchor: [Jump](#any-local-anchor)\n"
            "- External: [Web](https://example.com/missing) [HTTP](http://example.com) [Mail](mailto:dev@example.com)\n"
            "- Inline code ignored: `[NotALink](nonexistent.md)`\n\n"
            "```markdown\n"
            "[FencedFake](also-missing.md)\n"
            "```\n"
        )
        readme.write_text(valid_readme, encoding="utf-8")

        workflows_dir = root / ".github" / "workflows"
        workflows_dir.mkdir(parents=True)
        workflow = workflows_dir / "ci.yml"
        valid_workflow = (
            "name: CI\n"
            "on: push\n"
            "jobs:\n"
            "  test:\n"
            "    runs-on: ubuntu-latest\n"
            "    steps:\n"
            f"      - uses: actions/checkout@{valid_sha} # v7.0.1\n"
            f"      - uses: 'actions/setup-node@{valid_sha}' # quoted scalar\n"
            "      - uses: ./.github/actions/local\n"
            "      - name: Fake uses inside a shell block\n"
            "        run: |\n"
            "          echo 'uses: actions/checkout@v4'\n"
            "      # - uses: actions/checkout@main\n"
        )
        workflow.write_text(valid_workflow, encoding="utf-8")

        def run_without_output() -> int:
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                return main(["--root", str(root)])

        exit_valid = run_without_output()
        if exit_valid != 0:
            print("SELF-TEST FAIL: valid fixture unexpectedly failed", file=sys.stderr)
            return 1

        # Broken local file link must exit non-zero.
        readme.write_text(
            valid_readme + "- Broken: [Missing](docs/nope.md)\n",
            encoding="utf-8",
        )
        if run_without_output() == 0:
            print("SELF-TEST FAIL: broken file link unexpectedly exited 0", file=sys.stderr)
            return 1

        # Broken heading anchor on an existing file must exit non-zero.
        readme.write_text(
            valid_readme + "- Bad Anchor: [MissingSec](docs/guide.md#no-such-heading)\n",
            encoding="utf-8",
        )
        if run_without_output() == 0:
            print("SELF-TEST FAIL: broken heading anchor unexpectedly exited 0", file=sys.stderr)
            return 1

        # Stale docs/next link must fail even when the target file exists.
        readme.write_text(valid_readme, encoding="utf-8")
        stale_dir = root / "docs" / "next"
        stale_dir.mkdir(parents=True)
        (stale_dir / "legacy.md").write_text("# Legacy\n", encoding="utf-8")
        readme.write_text(
            valid_readme + "- Stale: [Legacy](docs/next/legacy.md)\n",
            encoding="utf-8",
        )
        if run_without_output() == 0:
            print(
                "SELF-TEST FAIL: unarchived docs/next link unexpectedly exited 0",
                file=sys.stderr,
            )
            return 1
        readme.write_text(valid_readme, encoding="utf-8")

        # Unpinned action refs (version tag, branch, short SHA) must exit non-zero.
        for bad_ref in ("v4", "main", "3d3c42e"):
            workflow.write_text(
                valid_workflow.replace(f"actions/checkout@{valid_sha}", f"actions/checkout@{bad_ref}"),
                encoding="utf-8",
            )
            if run_without_output() == 0:
                print(
                    f"SELF-TEST FAIL: unpinned action ref @{bad_ref} unexpectedly exited 0",
                    file=sys.stderr,
                )
                return 1
        workflow.write_text(valid_workflow, encoding="utf-8")

        # Container actions without a digest must fail; digest-pinned refs pass.
        workflow.write_text(
            "jobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n"
            "      - uses: docker://alpine:3.18\n",
            encoding="utf-8",
        )
        if run_without_output() == 0:
            print(
                "SELF-TEST FAIL: unpinned container action unexpectedly exited 0",
                file=sys.stderr,
            )
            return 1
        workflow.write_text(
            "jobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n"
            "      - uses: docker://alpine@sha256:"
            + "0" * 64
            + "\n",
            encoding="utf-8",
        )
        if run_without_output() != 0:
            print(
                "SELF-TEST FAIL: digest-pinned container action unexpectedly failed",
                file=sys.stderr,
            )
            return 1

    print(
        "SELF-TEST PASS: check_markdown_links.py verified valid links, #fragment anchors, "
        "skipped dirs, external URLs, stale docs/next rejection, and workflow uses: SHA pinning."
    )
    return 0


def parse_args(argv: list[str]) -> argparse.Namespace:
    default_root = Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser(
        description="Verify relative Markdown links and GitHub Action SHA pins across the repository."
    )
    parser.add_argument(
        "--root",
        type=Path,
        default=default_root,
        help="Repository root directory to scan (defaults to repo root).",
    )
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="Run built-in temporary fixture tests and exit.",
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv if argv is not None else sys.argv[1:])
    if args.self_test:
        return run_self_test()

    link_errors, file_count, link_count = check_markdown_links(args.root)
    pin_errors, workflow_count, pin_count = check_workflow_pins(args.root)
    if link_errors or pin_errors:
        if link_errors:
            print("FAIL: broken Markdown link(s) detected:", file=sys.stderr)
            for err in link_errors:
                print(f"  - {err}", file=sys.stderr)
        if pin_errors:
            print("FAIL: unpinned GitHub Action reference(s) detected:", file=sys.stderr)
            for err in pin_errors:
                print(f"  - {err}", file=sys.stderr)
        return 1

    print(
        f"PASS: verified {link_count} local Markdown link(s) across {file_count} file(s)."
    )
    print(
        f"PASS: verified {pin_count} pinned third-party uses: reference(s) across "
        f"{workflow_count} workflow file(s)."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
