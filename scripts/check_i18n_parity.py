#!/usr/bin/env python3
"""Verifies strict multi-locale (en/hi/es, extensible) translation key, value, and placeholder parity in apps/desktop/src/i18n.ts."""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

PLACEHOLDER_RE = re.compile(r"\{([A-Za-z0-9_]+)\}")


class I18nParseError(ValueError):
    """Raised when TypeScript translation blocks cannot be parsed deterministically."""


def _skip_ws_and_comments(text: str, pos: int) -> int:
    n = len(text)
    while pos < n:
        ch = text[pos]
        if ch.isspace():
            pos += 1
        elif text.startswith("//", pos):
            nl = text.find("\n", pos)
            pos = n if nl == -1 else nl + 1
        elif text.startswith("/*", pos):
            end = text.find("*/", pos + 2)
            if end == -1:
                raise I18nParseError("Unterminated block comment in i18n source")
            pos = end + 2
        else:
            break
    return pos


def _read_quoted_string(text: str, pos: int) -> tuple[str, int]:
    quote = text[pos]
    if quote not in ("'", '"'):
        raise I18nParseError(f"Expected string literal at offset {pos}")
    pos += 1
    out: list[str] = []
    n = len(text)
    while pos < n:
        ch = text[pos]
        if ch == "\\":
            pos += 1
            if pos >= n:
                raise I18nParseError("Unterminated escape sequence in string literal")
            esc = text[pos]
            mapping = {"n": "\n", "r": "\r", "t": "\t", "\\": "\\", "'": "'", '"': '"'}
            out.append(mapping.get(esc, esc))
            pos += 1
        elif ch == quote:
            return "".join(out), pos + 1
        else:
            out.append(ch)
            pos += 1
    raise I18nParseError("Unterminated string literal")


def _extract_brace_block(text: str, open_brace_pos: int) -> tuple[str, int]:
    if open_brace_pos < 0 or open_brace_pos >= len(text) or text[open_brace_pos] != "{":
        raise I18nParseError("Expected '{' starting block")
    pos = open_brace_pos + 1
    depth = 1
    n = len(text)
    while pos < n and depth > 0:
        ch = text[pos]
        if ch in ("'", '"'):
            _, pos = _read_quoted_string(text, pos)
            continue
        if text.startswith("//", pos):
            nl = text.find("\n", pos)
            pos = n if nl == -1 else nl + 1
            continue
        if text.startswith("/*", pos):
            end = text.find("*/", pos + 2)
            if end == -1:
                raise I18nParseError("Unterminated block comment inside block")
            pos = end + 2
            continue
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return text[open_brace_pos + 1 : pos], pos + 1
        pos += 1
    raise I18nParseError("Unbalanced braces while parsing i18n block")


def _parse_interface_keys(text: str) -> list[str]:
    match = re.search(r"\bexport\s+interface\s+TranslationDictionary\s*\{", text)
    if not match:
        raise I18nParseError("Could not find `export interface TranslationDictionary`")
    body, _ = _extract_brace_block(text, match.end() - 1)
    keys: list[str] = []
    for raw_line in body.splitlines():
        line = re.sub(r"//.*$", "", raw_line).strip()
        if not line:
            continue
        key_match = re.match(r"^([A-Za-z_][A-Za-z0-9_]*)\s*:\s*string\s*;?$", line)
        if not key_match:
            raise I18nParseError(f"Unexpected TranslationDictionary entry: {raw_line!r}")
        key = key_match.group(1)
        if key in keys:
            raise I18nParseError(f"Duplicate key `{key}` in TranslationDictionary")
        keys.append(key)
    return keys


def _parse_locale_entries(block_text: str, locale: str) -> dict[str, str]:
    entries: dict[str, str] = {}
    pos = 0
    n = len(block_text)
    while True:
        pos = _skip_ws_and_comments(block_text, pos)
        if pos >= n:
            break
        key_match = re.match(r"([A-Za-z_][A-Za-z0-9_]*)", block_text[pos:])
        if not key_match:
            snippet = block_text[pos : pos + 40]
            raise I18nParseError(f"Expected key in `{locale}` dictionary near {snippet!r}")
        key = key_match.group(1)
        pos += len(key)
        pos = _skip_ws_and_comments(block_text, pos)
        if pos >= n or block_text[pos] != ":":
            raise I18nParseError(f"Expected ':' after key `{key}` in `{locale}`")
        pos += 1
        pos = _skip_ws_and_comments(block_text, pos)
        value, pos = _read_quoted_string(block_text, pos)
        if key in entries:
            raise I18nParseError(f"Duplicate key `{key}` in `{locale}` dictionary")
        entries[key] = value
        pos = _skip_ws_and_comments(block_text, pos)
        if pos < n and block_text[pos] == ",":
            pos += 1
    return entries


def parse_i18n_ts(source: str) -> tuple[list[str], dict[str, dict[str, str]]]:
    interface_keys = _parse_interface_keys(source)
    trans_match = re.search(r"\bexport\s+const\s+TRANSLATIONS\b[^=]*=\s*\{", source)
    if not trans_match:
        raise I18nParseError("Could not find `export const TRANSLATIONS`")
    trans_body, _ = _extract_brace_block(source, trans_match.end() - 1)

    locales: dict[str, dict[str, str]] = {}
    pos = 0
    n = len(trans_body)
    while True:
        pos = _skip_ws_and_comments(trans_body, pos)
        if pos >= n:
            break
        loc_match = re.match(r"([A-Za-z_][A-Za-z0-9_]*)\s*:\s*\{", trans_body[pos:])
        if not loc_match:
            snippet = trans_body[pos : pos + 40]
            raise I18nParseError(f"Expected locale block near {snippet!r}")
        locale_name = loc_match.group(1)
        brace_offset = pos + loc_match.end() - 1
        block_inner, pos = _extract_brace_block(trans_body, brace_offset)
        locales[locale_name] = _parse_locale_entries(block_inner, locale_name)
        pos = _skip_ws_and_comments(trans_body, pos)
        if pos < n and trans_body[pos] == ",":
            pos += 1

    if "en" not in locales or "hi" not in locales:
        raise I18nParseError("TRANSLATIONS must contain both `en` and `hi` blocks")
    return interface_keys, locales


def check_i18n_parity(source: str) -> list[str]:
    """Returns a list of human-readable parity errors (empty means strict pass).

    Every locale block present in TRANSLATIONS must match the interface and `en` exactly:
    same key set, non-empty values, identical placeholder multisets. Locales beyond en/hi
    (e.g. es) are checked identically — never silently ignored.
    """
    errors: list[str] = []
    try:
        interface_keys, locales = parse_i18n_ts(source)
    except I18nParseError as exc:
        return [f"Parse error: {exc}"]

    iface_set = set(interface_keys)
    en = locales["en"]
    en_set = set(en.keys())
    all_keys: set[str] = set()
    for entries in locales.values():
        all_keys.update(entries.keys())

    for locale in sorted(locales):
        loc_set = set(locales[locale].keys())
        if locale != "en":
            missing_in_loc = sorted(en_set - loc_set)
            if missing_in_loc:
                errors.append(f"missing_in_{locale}: {missing_in_loc}")
            extra_vs_en = sorted(loc_set - en_set)
            if extra_vs_en:
                errors.append(f"extra_in_{locale}_vs_en: {extra_vs_en}")
        missing_vs_iface = sorted(iface_set - loc_set)
        if missing_vs_iface:
            errors.append(f"missing_in_{locale}_vs_interface: {missing_vs_iface}")

    extra_vs_iface = sorted(all_keys - iface_set)
    if extra_vs_iface:
        errors.append(f"undeclared_in_interface: {extra_vs_iface}")

    for key in sorted(all_keys):
        en_val = en.get(key)
        if en_val is not None and not en_val.strip():
            errors.append(f"empty_en_value: {key}")
        for locale in sorted(locales):
            if locale == "en":
                continue
            loc_val = locales[locale].get(key)
            if loc_val is not None and not loc_val.strip():
                errors.append(f"empty_{locale}_value: {key}")
            if en_val is not None and loc_val is not None:
                en_placeholders = sorted(PLACEHOLDER_RE.findall(en_val))
                loc_placeholders = sorted(PLACEHOLDER_RE.findall(loc_val))
                if en_placeholders != loc_placeholders:
                    errors.append(
                        f"placeholder_mismatch[{key}]: en={en_placeholders} {locale}={loc_placeholders}"
                    )

    return errors


def run_self_test() -> int:
    valid_sample = """
export interface TranslationDictionary {
  greeting: string;
  progress: string;
}
export const TRANSLATIONS: Record<UiLocale, TranslationDictionary> = {
  en: {
    greeting: 'Hello',
    progress: 'Step {done} of {total}',
  },
  hi: {
    greeting: 'नमस्ते',
    progress: '{total} में से {done} चरण',
  },
  es: {
    greeting: 'Hola',
    progress: 'Paso {done} de {total}',
  },
};
"""
    valid_errors = check_i18n_parity(valid_sample)
    if valid_errors:
        print(f"SELF-TEST FAIL: valid sample returned errors: {valid_errors}", file=sys.stderr)
        return 1

    missing_hi_sample = """
export interface TranslationDictionary {
  greeting: string;
  onlyEn: string;
}
export const TRANSLATIONS: Record<UiLocale, TranslationDictionary> = {
  en: {
    greeting: 'Hello',
    onlyEn: 'Only English',
  },
  hi: {
    greeting: 'नमस्ते',
  },
};
"""
    missing_hi_errors = check_i18n_parity(missing_hi_sample)
    if not any("missing_in_hi" in err and "onlyEn" in err for err in missing_hi_errors):
        print(
            f"SELF-TEST FAIL: synthetic missing_in_hi check failed: {missing_hi_errors}",
            file=sys.stderr,
        )
        return 1

    placeholder_mismatch_sample = """
export interface TranslationDictionary {
  progress: string;
}
export const TRANSLATIONS: Record<UiLocale, TranslationDictionary> = {
  en: {
    progress: 'Step {done} of {total}',
  },
  hi: {
    progress: 'चरण {done} मात्र',
  },
};
"""
    placeholder_errors = check_i18n_parity(placeholder_mismatch_sample)
    if not any("placeholder_mismatch[progress]" in err for err in placeholder_errors):
        print(
            f"SELF-TEST FAIL: synthetic placeholder mismatch check failed: {placeholder_errors}",
            file=sys.stderr,
        )
        return 1

    empty_value_sample = """
export interface TranslationDictionary {
  blank: string;
}
export const TRANSLATIONS: Record<UiLocale, TranslationDictionary> = {
  en: {
    blank: 'Ready',
  },
  hi: {
    blank: '   ',
  },
};
"""
    empty_errors = check_i18n_parity(empty_value_sample)
    if not any("empty_hi_value: blank" in err for err in empty_errors):
        print(f"SELF-TEST FAIL: synthetic empty string check failed: {empty_errors}", file=sys.stderr)
        return 1

    missing_es_sample = """
export interface TranslationDictionary {
  greeting: string;
  onlyEs: string;
}
export const TRANSLATIONS: Record<UiLocale, TranslationDictionary> = {
  en: {
    greeting: 'Hello',
    onlyEs: 'Only English',
  },
  hi: {
    greeting: 'नमस्ते',
    onlyEs: 'केवल अंग्रेज़ी',
  },
  es: {
    greeting: 'Hola',
  },
};
"""
    missing_es_errors = check_i18n_parity(missing_es_sample)
    if not any("missing_in_es" in err and "onlyEs" in err for err in missing_es_errors):
        print(
            f"SELF-TEST FAIL: synthetic missing_in_es check failed: {missing_es_errors}",
            file=sys.stderr,
        )
        return 1

    placeholder_es_sample = """
export interface TranslationDictionary {
  progress: string;
}
export const TRANSLATIONS: Record<UiLocale, TranslationDictionary> = {
  en: {
    progress: 'Step {done} of {total}',
  },
  hi: {
    progress: '{total} में से {done} चरण',
  },
  es: {
    progress: 'Paso {done}',
  },
};
"""
    placeholder_es_errors = check_i18n_parity(placeholder_es_sample)
    if not any("placeholder_mismatch[progress]" in err and "es=" in err for err in placeholder_es_errors):
        print(
            f"SELF-TEST FAIL: synthetic es placeholder mismatch check failed: {placeholder_es_errors}",
            file=sys.stderr,
        )
        return 1

    print("check_i18n_parity.py --self-test PASSED (valid + missing-key + missing_in_es + placeholder-mismatch + es-placeholder + empty-value gates verified)")
    return 0


def main() -> int:
    default_file = Path(__file__).resolve().parent.parent / "apps" / "desktop" / "src" / "i18n.ts"
    parser = argparse.ArgumentParser(description="Check EN/HI/ES (all locales) translation parity for RomPilot.")
    parser.add_argument(
        "--file",
        type=Path,
        default=default_file,
        help="Path to i18n.ts (defaults to apps/desktop/src/i18n.ts)",
    )
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="Run built-in unit self-tests for missing keys, empty values, and placeholder mismatches.",
    )
    args = parser.parse_args()

    if args.self_test:
        return run_self_test()

    source = args.file.read_text(encoding="utf-8")
    errors = check_i18n_parity(source)
    if errors:
        for err in errors:
            print(f"i18n parity failure: {err}", file=sys.stderr)
        return 1

    interface_keys, locales = parse_i18n_ts(source)
    locale_counts = ", ".join(
        f"{locale} ({len(locales[locale])})" for locale in sorted(locales)
    )
    print(
        f"i18n parity OK: {len(interface_keys)} keys matched across TranslationDictionary, {locale_counts}."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
