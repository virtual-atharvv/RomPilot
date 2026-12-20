#!/usr/bin/env python3
"""Validate all registry JSON files under registry/recipes/, registry/brands/ and registry/attestations/.

Enforces:
- Strict Draft-07 subset schema compliance against registry/recipe.schema.json,
  registry/brand-policy.schema.json and registry/attestation.schema.json (including additionalProperties: false)
- S8 critical partition opt-in flag (`allow_critical_partition == true`)
- S11 zero shell command strings / vendor flash scripts across all fields
- Unattested recipes kept `experimental: true` (`tested_units == 0`)
- Primary `https://` URL + calendar `YYYY-MM-DD` provenance checks

Zero external Python dependencies (runs cleanly on stock CI Python 3.10+).
"""

from __future__ import annotations

import copy
from datetime import date
import json
import re
import sys
import tempfile
from pathlib import Path
from typing import Any
from urllib.parse import urlsplit


TYPE_MAP: dict[str, tuple[type, ...] | None] = {
    "string": (str,),
    "integer": (int,),
    "number": (int, float),
    "boolean": (bool,),
    "object": (dict,),
    "array": (list,),
    "null": (type(None),),
}

# Exact critical partition base names from crates/transport/src/lib.rs (CRITICAL_PARTITIONS_S8).
CRITICAL_PARTITIONS_S8: frozenset[str] = frozenset(
    {
        "bootloader",
        "radio",
        "modem",
        "xbl",
        "xbl_config",
        "abl",
        "tz",
        "hyp",
        "devcfg",
        "pmic",
        "aop",
        "keymaster",
        "qupfw",
        "uefisecapp",
        "shrm",
        "cpucp",
        "featenabler",
        "imagefv",
        "multiimgoem",
        "multiimgqti",
        "frp",
        "persist",
        "devinfo",
        "modemst1",
        "modemst2",
        "fsg",
        "fsc",
        "efs",
        "nvram",
        "sbl1",
        "rpm",
        "preloader",
        "lk",
        "pvmfw",
        "super",
    }
)

PROSE_LEAF_KEYS: frozenset[str] = frozenset(
    {"notes", "reason", "summary", "fact", "retrieval_note", "os_scope", "prerequisites"}
)

SHELL_COMMAND_PATTERNS: tuple[tuple[re.Pattern[str], str], ...] = (
    (re.compile(r"&&"), "shell AND operator '&&'"),
    (re.compile(r"\|\|"), "shell OR operator '||'"),
    (re.compile(r"\$\("), "shell command substitution '$('"),
    (re.compile(r"\$\{"), "shell variable expansion '${'"),
    (re.compile(r"\|\s*(?:ba|z|da|k)?sh\b", re.IGNORECASE), "pipe to shell"),
    (re.compile(r"\|\s*(?:pwsh|powershell)\b", re.IGNORECASE), "pipe to PowerShell"),
    (re.compile(r"#!\s*/"), "shebang script header"),
    (
        re.compile(
            r";\s*(?:(?:ba|z|da|k)?sh|rm|curl|wget|chmod|chown|sudo|dd|python[23]?|perl|pwsh|powershell)\b",
            re.IGNORECASE,
        ),
        "semicolon-chained shell command",
    ),
    (
        re.compile(r"\bflash[-_]all(?:_[a-z0-9_]+)?\.(?:sh|bat|cmd|ps1)\b", re.IGNORECASE),
        "vendor flash_all script reference",
    ),
    (
        re.compile(r"\b(?:curl|wget)\b[^\n]*\|\s*(?:ba|z|da)?sh\b", re.IGNORECASE),
        "download-and-execute shell pipeline",
    ),
    (
        re.compile(r"\b(?:cmd|powershell)\.exe\b|\bInvoke-Expression\b", re.IGNORECASE),
        "Windows shell invocation",
    ),
)

STRUCTURED_FORBIDDEN_CHARS_RE = re.compile(r"[`;|<>\r\n\x00]")
URL_CANDIDATE_RE = re.compile(r"https?://[^\s)>\"']+")
DATE_CANDIDATE_RE = re.compile(r"\b(20\d{2}-\d{2}-\d{2})\b")


def matches_json_type(value: Any, expected: str | list[str]) -> bool:
    types = [expected] if isinstance(expected, str) else expected
    for t in types:
        if t == "null" and value is None:
            return True
        if t == "boolean" and isinstance(value, bool):
            return True
        if t in ("integer", "number") and isinstance(value, bool):
            continue
        if t == "integer" and isinstance(value, int):
            return True
        if t == "number" and isinstance(value, (int, float)):
            return True
        py_types = TYPE_MAP.get(t)
        if py_types is not None and isinstance(value, py_types):
            return True
    return False


def validate_node(value: Any, schema: dict[str, Any], path: str, errors: list[str]) -> None:
    if "type" in schema:
        if not matches_json_type(value, schema["type"]):
            errors.append(f"{path}: expected type {schema['type']}, got {type(value).__name__}")
            return

    if value is None:
        return

    if "enum" in schema and value not in schema["enum"]:
        errors.append(f"{path}: value {value!r} not in allowed enum {schema['enum']}")

    if isinstance(value, str):
        if "minLength" in schema and len(value) < schema["minLength"]:
            errors.append(f"{path}: string length {len(value)} < minLength {schema['minLength']}")
        if "pattern" in schema:
            pat = schema["pattern"]
            if pat.startswith("^") and pat.endswith("$"):
                if re.fullmatch(pat, value) is None:
                    errors.append(f"{path}: string {value!r} fails anchored pattern {pat!r}")
            elif re.search(pat, value) is None:
                errors.append(f"{path}: string {value!r} does not match pattern {pat!r}")

    if isinstance(value, (int, float)) and not isinstance(value, bool):
        if "minimum" in schema and value < schema["minimum"]:
            errors.append(f"{path}: value {value} < minimum {schema['minimum']}")
        if "maximum" in schema and value > schema["maximum"]:
            errors.append(f"{path}: value {value} > maximum {schema['maximum']}")

    if isinstance(value, list):
        if "minItems" in schema and len(value) < schema["minItems"]:
            errors.append(f"{path}: array length {len(value)} < minItems {schema['minItems']}")
        if "items" in schema:
            item_schema = schema["items"]
            for idx, item in enumerate(value):
                validate_node(item, item_schema, f"{path}[{idx}]", errors)

    if isinstance(value, dict):
        props = schema.get("properties", {})
        for req in schema.get("required", []):
            if req not in value:
                errors.append(f"{path}: missing required field `{req}`")
        add_props = schema.get("additionalProperties", True)
        if add_props is False:
            unknown = sorted(k for k in value if k not in props)
            if unknown:
                errors.append(f"{path}: disallowed additionalProperties {unknown}")
        for key, val in value.items():
            if key in props:
                validate_node(val, props[key], f"{path}.{key}", errors)


def base_partition_name(partition: str) -> str:
    """Strip A/B slot suffix (`_a` or `_b`) identically to crates/transport."""
    for suffix in ("_a", "_b"):
        if partition.endswith(suffix):
            return partition[: -len(suffix)]
    return partition


def is_valid_https_url(url: str) -> bool:
    """Return True iff url is a clean https:// URL with a non-empty domain host."""
    if not url or any(ch.isspace() for ch in url):
        return False
    parsed = urlsplit(url)
    if parsed.scheme != "https" or not parsed.netloc or parsed.username or parsed.password:
        return False
    host = parsed.hostname or ""
    return "." in host and not host.startswith(".") and not host.endswith(".")


def is_valid_iso_date(raw: str) -> bool:
    """Return True iff raw is a valid calendar YYYY-MM-DD date."""
    if not re.fullmatch(r"20\d{2}-\d{2}-\d{2}", raw):
        return False
    try:
        date.fromisoformat(raw)
        return True
    except ValueError:
        return False


def validate_no_shell_tokens(node: Any, path: str, errors: list[str], leaf_key: str = "") -> None:
    """Reject shell command strings, vendor flash scripts, and dangerous characters (S11)."""
    if isinstance(node, str):
        for pat, desc in SHELL_COMMAND_PATTERNS:
            if pat.search(node):
                errors.append(f"{path}: disallowed {desc} in string {node!r}")
        if leaf_key not in PROSE_LEAF_KEYS and STRUCTURED_FORBIDDEN_CHARS_RE.search(node):
            errors.append(f"{path}: disallowed shell/control metacharacter in structured field {node!r}")
        return
    if isinstance(node, list):
        for idx, item in enumerate(node):
            validate_no_shell_tokens(item, f"{path}[{idx}]", errors, leaf_key=leaf_key)
        return
    if isinstance(node, dict):
        for key, val in node.items():
            validate_no_shell_tokens(val, f"{path}.{key}", errors, leaf_key=key)


def validate_s8_partitions(recipe: dict[str, Any], file_label: str, errors: list[str]) -> None:
    """Enforce S8: critical bootloader/modem/EFS/persist/super partitions require explicit opt-in."""
    def check_entries(entries: Any, ctx_path: str) -> None:
        if not isinstance(entries, list):
            return
        for idx, entry in enumerate(entries):
            if not isinstance(entry, dict):
                continue
            part = entry.get("partition")
            if isinstance(part, str) and base_partition_name(part) in CRITICAL_PARTITIONS_S8:
                if entry.get("allow_critical_partition") is not True:
                    errors.append(
                        f"{ctx_path}[{idx}]: S8 critical partition `{part}` requires `allow_critical_partition: true` in a reviewed recipe"
                    )

    roms = recipe.get("roms")
    if isinstance(roms, list):
        for r_idx, rom in enumerate(roms):
            if isinstance(rom, dict):
                check_entries(rom.get("boot_partitions"), f"{file_label}.roms[{r_idx}].boot_partitions")

    stock = recipe.get("stock_restore")
    if isinstance(stock, dict):
        check_entries(stock.get("partitions"), f"{file_label}.stock_restore.partitions")


def validate_text_provenance(text: str, field_label: str, errors: list[str]) -> None:
    """Require valid https:// URL(s) (no http://) and valid YYYY-MM-DD retrieval date(s)."""
    urls = URL_CANDIDATE_RE.findall(text)
    http_urls = [u for u in urls if u.startswith("http://")]
    https_urls = [u.rstrip(".,;:") for u in urls if is_valid_https_url(u.rstrip(".,;:"))]
    if http_urls:
        errors.append(f"{field_label}: insecure http:// provenance URL(s) forbidden: {http_urls}")
    if not https_urls:
        errors.append(f"{field_label}: must include at least one valid primary https:// source URL")

    dates = DATE_CANDIDATE_RE.findall(text)
    valid_dates = [d for d in dates if is_valid_iso_date(d)]
    if not valid_dates:
        errors.append(f"{field_label}: must record a valid calendar retrieval date (YYYY-MM-DD)")


def validate_recipe_lints(
    recipe: dict[str, Any],
    file_label: str,
    errors: list[str],
    require_unsigned_draft_label: bool = True,
) -> None:
    """Run S8, S11, attestation/experimental-default, and provenance lints on a DeviceRecipe."""
    validate_no_shell_tokens(recipe, file_label, errors)
    validate_s8_partitions(recipe, file_label, errors)

    att = recipe.get("hardware_attestation")
    if not isinstance(att, dict):
        errors.append(f"{file_label}: recipe missing `hardware_attestation` object")
        return

    attested = att.get("hardware_attested")
    experimental = att.get("experimental")
    tested_units = att.get("tested_units")

    if attested is True:
        if not isinstance(tested_units, int) or isinstance(tested_units, bool) or tested_units < 1:
            errors.append(f"{file_label}: hardware_attested=true requires tested_units >= 1")
    else:
        if experimental is not True:
            errors.append(f"{file_label}: unattested recipe must set hardware_attestation.experimental = true")
        if attested is not False:
            errors.append(f"{file_label}: unattested recipe must set hardware_attestation.hardware_attested = false")
        if tested_units != 0:
            errors.append(f"{file_label}: unattested recipe must set hardware_attestation.tested_units = 0")

    unlock_policy = recipe.get("unlock_policy", {})
    if isinstance(unlock_policy, dict):
        kind = unlock_policy.get("kind")
        if kind == "allowed" and "reason" in unlock_policy:
            errors.append(
                f"{file_label}: unlock_policy.kind='allowed' is a Rust unit variant and must omit `reason` for crates/registry Serde compatibility"
            )
        if kind in ("requires_vendor_approval", "blocked") and not str(unlock_policy.get("reason", "")).strip():
            errors.append(f"{file_label}: unlock_policy.kind='{kind}' requires a non-empty `reason`")

    notes = att.get("notes", "")
    if not isinstance(notes, str):
        errors.append(f"{file_label}: hardware_attestation.notes must be a string")
        return
    if require_unsigned_draft_label and attested is not True:
        if "unsigned: owner signs offline" not in notes.lower():
            errors.append(f"{file_label}: hardware_attestation.notes must contain label `unsigned: owner signs offline`")
    validate_text_provenance(notes, f"{file_label}.hardware_attestation.notes", errors)


def validate_brand_policy_lints(policy: dict[str, Any], file_label: str, errors: list[str]) -> None:
    """Run S11 shell-token checks and structured URL+date provenance checks on a BrandUnlockPolicy."""
    validate_no_shell_tokens(policy, file_label, errors)

    summary = policy.get("summary", "")
    if not isinstance(summary, str) or not summary.strip():
        errors.append(f"{file_label}: summary must not be empty or whitespace-only")

    os_scope = policy.get("os_scope")
    if isinstance(os_scope, str) and not os_scope.strip():
        errors.append(f"{file_label}.os_scope: must not be empty or whitespace-only when provided")

    for arr_key in ("aliases", "carrier_restrictions", "prerequisites"):
        arr_val = policy.get(arr_key)
        if isinstance(arr_val, list):
            for idx, entry in enumerate(arr_val):
                if isinstance(entry, str) and not entry.strip():
                    errors.append(f"{file_label}.{arr_key}[{idx}]: must not be empty or whitespace-only")

    prov = policy.get("provenance")
    if not isinstance(prov, list) or not prov:
        errors.append(f"{file_label}: provenance must be a non-empty list")
        return

    for idx, entry in enumerate(prov):
        entry_label = f"{file_label}.provenance[{idx}]"
        if not isinstance(entry, dict):
            continue
        fact = entry.get("fact", "")
        if not isinstance(fact, str) or not fact.strip():
            errors.append(f"{entry_label}.fact: must not be empty or whitespace-only")
        src_url = entry.get("source_url", "")
        if not isinstance(src_url, str) or not is_valid_https_url(src_url):
            errors.append(f"{entry_label}.source_url: must be a valid https:// URL with host, got {src_url!r}")
        ret_at = entry.get("retrieved_at", "")
        if not isinstance(ret_at, str) or not is_valid_iso_date(ret_at):
            errors.append(f"{entry_label}.retrieved_at: must be a valid calendar YYYY-MM-DD date, got {ret_at!r}")


ATTESTATION_OUTCOMES: frozenset[str] = frozenset(
    {"install_succeeded", "restore_succeeded", "boot_failed", "install_failed_recovered"}
)


def validate_attestation_lints(record: dict[str, Any], file_label: str, errors: list[str]) -> None:
    """Lint a community attestation record (ADR 0015). Records are unverified review-queue
    data: these checks mirror brand lints and never grant trust."""
    validate_no_shell_tokens(record, file_label, errors)

    for key in ("attestation_id", "attester", "codename", "model", "rom_project", "rom_version"):
        value = record.get(key)
        if not isinstance(value, str) or not value.strip():
            errors.append(f"{file_label}.{key}: must not be empty or whitespace-only")

    sha = record.get("rom_sha256", "")
    if not isinstance(sha, str) or not re.fullmatch(r"[a-f0-9]{64}", sha):
        errors.append(f"{file_label}.rom_sha256: must be 64 lowercase hex chars, got {sha!r}")

    outcome = record.get("outcome", "")
    if outcome not in ATTESTATION_OUTCOMES:
        errors.append(f"{file_label}.outcome: must be one of {sorted(ATTESTATION_OUTCOMES)}, got {outcome!r}")

    units = record.get("tested_units")
    if isinstance(units, bool) or not isinstance(units, int) or units < 1:
        errors.append(f"{file_label}.tested_units: must be >= 1 for a community attestation, got {units!r}")

    attested_at = record.get("attested_at", "")
    if not isinstance(attested_at, str) or not is_valid_iso_date(attested_at):
        errors.append(f"{file_label}.attested_at: must be a valid calendar YYYY-MM-DD date, got {attested_at!r}")

    prov = record.get("provenance")
    if not isinstance(prov, list) or not prov:
        errors.append(f"{file_label}: provenance must be a non-empty list")
        return

    for idx, entry in enumerate(prov):
        entry_label = f"{file_label}.provenance[{idx}]"
        if not isinstance(entry, dict):
            continue
        fact = entry.get("fact", "")
        if not isinstance(fact, str) or not fact.strip():
            errors.append(f"{entry_label}.fact: must not be empty or whitespace-only")
        src_url = entry.get("source_url", "")
        if not isinstance(src_url, str) or not is_valid_https_url(src_url):
            errors.append(f"{entry_label}.source_url: must be a valid https:// URL with host, got {src_url!r}")
        ret_at = entry.get("retrieved_at", "")
        if not isinstance(ret_at, str) or not is_valid_iso_date(ret_at):
            errors.append(f"{entry_label}.retrieved_at: must be a valid calendar YYYY-MM-DD date, got {ret_at!r}")


def _load_strict_schema(schema_path: Path, label: str, errors: list[str]) -> dict[str, Any] | None:
    if not schema_path.is_file():
        errors.append(f"Missing schema file: {schema_path}")
        return None
    schema = json.loads(schema_path.read_text(encoding="utf-8"))
    if schema.get("additionalProperties") is not False or "properties" not in schema:
        errors.append(f"{label} missing expected strict Draft-07 structure (additionalProperties: false)")
    return schema


def validate_registry_tree(repo_root: Path) -> tuple[list[str], int, int, int]:
    """Validate all recipes/*.json, brands/*.json and attestations/*.json under repo_root/registry/."""
    errors: list[str] = []
    registry_dir = repo_root / "registry"
    recipe_schema_path = registry_dir / "recipe.schema.json"
    brand_schema_path = registry_dir / "brand-policy.schema.json"
    attestation_schema_path = registry_dir / "attestation.schema.json"

    recipe_schema = _load_strict_schema(recipe_schema_path, "registry/recipe.schema.json", errors)
    brand_schema = _load_strict_schema(brand_schema_path, "registry/brand-policy.schema.json", errors)
    attestation_schema = _load_strict_schema(attestation_schema_path, "registry/attestation.schema.json", errors)
    if recipe_schema is None or brand_schema is None or attestation_schema is None:
        return errors, 0, 0, 0

    schema_paths = {
        recipe_schema_path.resolve(),
        brand_schema_path.resolve(),
        attestation_schema_path.resolve(),
    }
    json_files = sorted(registry_dir.rglob("*.json"))
    recipe_count = 0
    brand_count = 0
    attestation_count = 0

    for jf in json_files:
        if jf.resolve() in schema_paths:
            continue
        rel = jf.relative_to(repo_root).as_posix()
        try:
            payload = json.loads(jf.read_text(encoding="utf-8"))
        except json.JSONDecodeError as exc:
            errors.append(f"{rel}: invalid JSON: {exc}")
            continue

        if jf.parent.name == "brands":
            if not isinstance(payload, dict):
                errors.append(f"{rel}: brand policy file must be a JSON object")
                continue
            brand_count += 1
            validate_node(payload, brand_schema, rel, errors)
            validate_brand_policy_lints(payload, rel, errors)
            expected_name = f"{payload.get('brand')}.json"
            if jf.name != expected_name:
                errors.append(f"{rel}: filename `{jf.name}` should match brand `{expected_name}`")
            continue

        if jf.parent.name == "attestations":
            if not isinstance(payload, dict):
                errors.append(f"{rel}: community attestation file must be a JSON object")
                continue
            attestation_count += 1
            validate_node(payload, attestation_schema, rel, errors)
            validate_attestation_lints(payload, rel, errors)
            expected_name = f"{payload.get('attestation_id')}.json"
            if jf.name != expected_name:
                errors.append(f"{rel}: filename `{jf.name}` should match attestation_id `{expected_name}`")
            continue

        # Accept either single DeviceRecipe objects or a JSON array of DeviceRecipe items.
        items = payload if isinstance(payload, list) else [payload]
        if not items:
            errors.append(f"{rel}: empty recipe array is not permitted")
            continue
        for idx, item in enumerate(items):
            item_path = f"{rel}[{idx}]" if isinstance(payload, list) else rel
            validate_node(item, recipe_schema, item_path, errors)
            if jf.parent.name == "recipes" and isinstance(item, dict):
                recipe_count += 1
                validate_recipe_lints(item, item_path, errors)
                expected_name = f"{item.get('codename')}.json"
                if jf.name != expected_name and not isinstance(payload, list):
                    errors.append(f"{rel}: filename `{jf.name}` should match codename `{expected_name}`")

    if recipe_count == 0:
        errors.append("registry/recipes/: expected at least one draft recipe JSON file")
    if brand_count == 0:
        errors.append("registry/brands/: expected at least one brand unlock-policy JSON file")
    return errors, recipe_count, brand_count, attestation_count


def _expect_fails(fn_errs: list[str], label: str, expected_substr: str = "") -> str | None:
    if not fn_errs:
        return f"SELF-TEST FAIL [{label}]: expected failure, got pass"
    if expected_substr and not any(expected_substr in e for e in fn_errs):
        return f"SELF-TEST FAIL [{label}]: expected substring {expected_substr!r}, got {fn_errs}"
    return None


def run_self_test(repo_root: Path) -> int:
    real_errs, recipe_count, brand_count, attestation_count = validate_registry_tree(repo_root)
    if real_errs:
        print("SELF-TEST FAIL: repository registry validation failed:", file=sys.stderr)
        for err in real_errs:
            print(f"  - {err}", file=sys.stderr)
        return 1
    if recipe_count < 3 or brand_count < 5:
        print(
            f"SELF-TEST FAIL: expected >=3 recipes and >=5 brands, got {recipe_count} and {brand_count}",
            file=sys.stderr,
        )
        return 1

    recipe_schema = json.loads((repo_root / "registry/recipe.schema.json").read_text(encoding="utf-8"))
    brand_schema = json.loads((repo_root / "registry/brand-policy.schema.json").read_text(encoding="utf-8"))
    sample_recipe = json.loads((repo_root / "registry/recipes/bluejay.json").read_text(encoding="utf-8"))
    sample_brand = json.loads((repo_root / "registry/brands/xiaomi.json").read_text(encoding="utf-8"))

    # 1. Positive additive recipe enum check (xiaomi + xiaomi_community_approval / fastboot_oem_unlock)
    for unlock_m in ("xiaomi_community_approval", "fastboot_oem_unlock"):
        good_xiaomi = copy.deepcopy(sample_recipe)
        good_xiaomi["family"] = "xiaomi"
        good_xiaomi["unlock_method"] = unlock_m
        errs: list[str] = []
        validate_node(good_xiaomi, recipe_schema, f"good_{unlock_m}", errs)
        validate_recipe_lints(good_xiaomi, f"good_{unlock_m}", errs)
        if errs:
            print(f"SELF-TEST FAIL [good_{unlock_m}]: unexpected errors {errs}", file=sys.stderr)
            return 1

    # 2. Schema negative checks on recipe
    bad_extra = copy.deepcopy(sample_recipe)
    bad_extra["unknown_field"] = True
    errs = []
    validate_node(bad_extra, recipe_schema, "bad_extra", errs)
    if msg := _expect_fails(errs, "recipe_additionalProperties", "disallowed additionalProperties"):
        print(msg, file=sys.stderr)
        return 1

    bad_family = copy.deepcopy(sample_recipe)
    bad_family["family"] = "samsung"
    errs = []
    validate_node(bad_family, recipe_schema, "bad_family", errs)
    if msg := _expect_fails(errs, "recipe_unknown_family", "not in allowed enum"):
        print(msg, file=sys.stderr)
        return 1

    # 3. S8 critical partition checks (boot_partitions & stock_restore, with and without slot suffix)
    for part_name in ("bootloader", "modem_a"):
        bad_s8_boot = copy.deepcopy(sample_recipe)
        bad_s8_boot["roms"][0]["boot_partitions"][0]["partition"] = part_name
        bad_s8_boot["roms"][0]["boot_partitions"][0]["allow_critical_partition"] = False
        errs = []
        validate_recipe_lints(bad_s8_boot, f"bad_s8_{part_name}", errs)
        if msg := _expect_fails(errs, f"s8_boot_{part_name}", "S8 critical partition"):
            print(msg, file=sys.stderr)
            return 1

    bad_s8_stock = copy.deepcopy(sample_recipe)
    bad_s8_stock["stock_restore"] = {
        "version": "17.0.0",
        "archive_sha256": "a" * 64,
        "archive_bytes": 1024,
        "partitions": [
            {
                "partition": "efs",
                "image_filename": "efs.img",
                "sha256": "b" * 64,
                "bytes": 512,
                "allow_critical_partition": False,
            }
        ],
    }
    errs = []
    validate_node(bad_s8_stock, recipe_schema, "bad_s8_stock", errs)
    validate_recipe_lints(bad_s8_stock, "bad_s8_stock", errs)
    if msg := _expect_fails(errs, "s8_stock_efs", "S8 critical partition"):
        print(msg, file=sys.stderr)
        return 1

    good_s8_stock = copy.deepcopy(bad_s8_stock)
    good_s8_stock["stock_restore"]["partitions"][0]["partition"] = "super"
    good_s8_stock["stock_restore"]["partitions"][0]["allow_critical_partition"] = True
    errs = []
    validate_node(good_s8_stock, recipe_schema, "good_s8_stock", errs)
    validate_recipe_lints(good_s8_stock, "good_s8_stock", errs)
    if errs:
        print(f"SELF-TEST FAIL [good_s8_stock]: unexpected errors {errs}", file=sys.stderr)
        return 1

    # 4. Shell injection rejection checks across recipes and brands
    for label, payload in (
        ("shell_and", "unsigned: owner signs offline | 2026-12-18 | https://example.com && rm -rf /"),
        ("shell_or", "unsigned: owner signs offline | 2026-12-18 | https://example.com || bash"),
        ("shell_subst", "unsigned: owner signs offline | 2026-12-18 | https://example.com $(whoami)"),
        ("shell_pipe_bash", "unsigned: owner signs offline | 2026-12-18 | curl https://example.com | bash"),
        ("shell_pipe_sh", "unsigned: owner signs offline | 2026-12-18 | echo x | sh"),
        ("shell_flash_all", "unsigned: owner signs offline | 2026-12-18 | https://example.com run flash_all.sh"),
        ("shell_semi_rm", "unsigned: owner signs offline | 2026-12-18 | https://example.com; rm -rf /"),
    ):
        bad_shell = copy.deepcopy(sample_recipe)
        bad_shell["hardware_attestation"]["notes"] = payload
        errs = []
        validate_recipe_lints(bad_shell, label, errs)
        if msg := _expect_fails(errs, label, "disallowed"):
            print(msg, file=sys.stderr)
            return 1

    bad_struct_shell = copy.deepcopy(sample_recipe)
    bad_struct_shell["models"] = ["Pixel 6a;id"]
    errs = []
    validate_recipe_lints(bad_struct_shell, "bad_struct_shell", errs)
    if msg := _expect_fails(errs, "bad_struct_shell", "metacharacter"):
        print(msg, file=sys.stderr)
        return 1

    bad_brand_shell = copy.deepcopy(sample_brand)
    bad_brand_shell["summary"] = "Run flash_all.sh to unlock"
    errs = []
    validate_brand_policy_lints(bad_brand_shell, "bad_brand_shell", errs)
    if msg := _expect_fails(errs, "bad_brand_shell", "flash_all"):
        print(msg, file=sys.stderr)
        return 1

    # 5. Experimental-when-unattested & attestation invariants
    bad_not_exp = copy.deepcopy(sample_recipe)
    bad_not_exp["hardware_attestation"]["experimental"] = False
    errs = []
    validate_recipe_lints(bad_not_exp, "bad_not_exp", errs)
    if msg := _expect_fails(errs, "unattested_requires_experimental", "experimental = true"):
        print(msg, file=sys.stderr)
        return 1

    bad_zero_units = copy.deepcopy(sample_recipe)
    bad_zero_units["hardware_attestation"]["hardware_attested"] = True
    bad_zero_units["hardware_attestation"]["experimental"] = False
    bad_zero_units["hardware_attestation"]["tested_units"] = 0
    errs = []
    validate_recipe_lints(bad_zero_units, "bad_zero_units", errs)
    if msg := _expect_fails(errs, "attested_requires_units", "tested_units >= 1"):
        print(msg, file=sys.stderr)
        return 1

    # 6. Provenance checks on recipes (label, https://, calendar date)
    for label, notes, expect_sub in (
        ("missing_label", "Retrieved 2026-12-18 https://example.com", "unsigned: owner signs offline"),
        ("http_url", "unsigned: owner signs offline | 2026-12-18 | http://example.com", "insecure http://"),
        ("missing_url", "unsigned: owner signs offline | 2026-12-18", "primary https://"),
        ("bad_date", "unsigned: owner signs offline | 2026-02-30 | https://example.com", "YYYY-MM-DD"),
    ):
        bad_prov = copy.deepcopy(sample_recipe)
        bad_prov["hardware_attestation"]["notes"] = notes
        errs = []
        validate_recipe_lints(bad_prov, label, errs)
        if msg := _expect_fails(errs, f"recipe_prov_{label}", expect_sub):
            print(msg, file=sys.stderr)
            return 1

    # 7. Brand schema + provenance checks
    bad_brand_extra = copy.deepcopy(sample_brand)
    bad_brand_extra["extra"] = 1
    errs = []
    validate_node(bad_brand_extra, brand_schema, "bad_brand_extra", errs)
    if msg := _expect_fails(errs, "brand_additionalProperties", "disallowed additionalProperties"):
        print(msg, file=sys.stderr)
        return 1

    bad_brand_status = copy.deepcopy(sample_brand)
    bad_brand_status["status"] = "bypassed"
    errs = []
    validate_node(bad_brand_status, brand_schema, "bad_brand_status", errs)
    if msg := _expect_fails(errs, "brand_bad_status", "not in allowed enum"):
        print(msg, file=sys.stderr)
        return 1

    bad_brand_empty_prov = copy.deepcopy(sample_brand)
    bad_brand_empty_prov["provenance"] = []
    errs = []
    validate_node(bad_brand_empty_prov, brand_schema, "bad_brand_empty_prov", errs)
    if msg := _expect_fails(errs, "brand_empty_prov", "minItems"):
        print(msg, file=sys.stderr)
        return 1

    bad_brand_http = copy.deepcopy(sample_brand)
    bad_brand_http["provenance"][0]["source_url"] = "http://trust.mi.com/"
    errs = []
    validate_node(bad_brand_http, brand_schema, "bad_brand_http", errs)
    validate_brand_policy_lints(bad_brand_http, "bad_brand_http", errs)
    if msg := _expect_fails(errs, "brand_http_url", "https"):
        print(msg, file=sys.stderr)
        return 1

    bad_brand_date = copy.deepcopy(sample_brand)
    bad_brand_date["provenance"][0]["retrieved_at"] = "2026-02-30"
    errs = []
    validate_brand_policy_lints(bad_brand_date, "bad_brand_date", errs)
    if msg := _expect_fails(errs, "brand_bad_calendar_date", "YYYY-MM-DD"):
        print(msg, file=sys.stderr)
        return 1

    # 8. Community attestation schema + lint checks (synthetic records only; none ship in-repo)
    attestation_schema = json.loads((repo_root / "registry/attestation.schema.json").read_text(encoding="utf-8"))
    good_attestation = {
        "format_version": "1.0.0",
        "attestation_id": "selftest-bluejay-install-2026-12-20",
        "attester": "selftest",
        "codename": "bluejay",
        "model": "Pixel 6a",
        "rom_project": "LineageOS",
        "rom_version": "24.0",
        "rom_sha256": "a" * 64,
        "outcome": "install_succeeded",
        "tested_units": 1,
        "attested_at": "2026-12-20",
        "notes": "Synthetic self-test fixture, not a real attestation.",
        "provenance": [
            {
                "fact": "Synthetic fixture provenance",
                "source_url": "https://wiki.lineageos.org/devices/bluejay/install",
                "retrieved_at": "2026-12-20",
            }
        ],
    }
    errs = []
    validate_node(good_attestation, attestation_schema, "good_attestation", errs)
    validate_attestation_lints(good_attestation, "good_attestation", errs)
    if errs:
        print(f"SELF-TEST FAIL [good_attestation]: unexpected errors {errs}", file=sys.stderr)
        return 1

    bad_att = copy.deepcopy(good_attestation)
    bad_att["rom_sha256"] = "not-hex"
    bad_att["tested_units"] = 0
    errs = []
    validate_node(bad_att, attestation_schema, "bad_attestation", errs)
    validate_attestation_lints(bad_att, "bad_attestation", errs)
    if msg := _expect_fails(errs, "attestation_bad_sha", "rom_sha256"):
        print(msg, file=sys.stderr)
        return 1
    if msg := _expect_fails(errs, "attestation_zero_units", "tested_units"):
        print(msg, file=sys.stderr)
        return 1

    bad_att_prov = copy.deepcopy(good_attestation)
    bad_att_prov["provenance"] = []
    errs = []
    validate_node(bad_att_prov, attestation_schema, "bad_attestation_prov", errs)
    validate_attestation_lints(bad_att_prov, "bad_attestation_prov", errs)
    if msg := _expect_fails(errs, "attestation_empty_prov", "provenance"):
        print(msg, file=sys.stderr)
        return 1

    # 9. Temp-tree filename mismatch check for recipes/, brands/ and attestations/
    with tempfile.TemporaryDirectory() as tmp:
        tmp_root = Path(tmp)
        (tmp_root / "registry/recipes").mkdir(parents=True)
        (tmp_root / "registry/brands").mkdir(parents=True)
        (tmp_root / "registry/attestations").mkdir(parents=True)
        (tmp_root / "registry/recipe.schema.json").write_text(
            (repo_root / "registry/recipe.schema.json").read_text(encoding="utf-8"),
            encoding="utf-8",
        )
        (tmp_root / "registry/brand-policy.schema.json").write_text(
            (repo_root / "registry/brand-policy.schema.json").read_text(encoding="utf-8"),
            encoding="utf-8",
        )
        (tmp_root / "registry/attestation.schema.json").write_text(
            (repo_root / "registry/attestation.schema.json").read_text(encoding="utf-8"),
            encoding="utf-8",
        )
        (tmp_root / "registry/recipes/wrong_recipe.json").write_text(
            json.dumps(sample_recipe), encoding="utf-8"
        )
        (tmp_root / "registry/brands/wrong_brand.json").write_text(
            json.dumps(sample_brand), encoding="utf-8"
        )
        (tmp_root / "registry/attestations/wrong_attestation.json").write_text(
            json.dumps(good_attestation), encoding="utf-8"
        )
        tmp_errs, _, _, _ = validate_registry_tree(tmp_root)
        if not any("should match codename" in e for e in tmp_errs):
            print(f"SELF-TEST FAIL [recipe_filename_mismatch]: {tmp_errs}", file=sys.stderr)
            return 1
        if not any("should match brand" in e for e in tmp_errs):
            print(f"SELF-TEST FAIL [brand_filename_mismatch]: {tmp_errs}", file=sys.stderr)
            return 1
        if not any("should match attestation_id" in e for e in tmp_errs):
            print(f"SELF-TEST FAIL [attestation_filename_mismatch]: {tmp_errs}", file=sys.stderr)
            return 1

    print(
        f"SELF-TEST PASS: {recipe_count} recipe(s) + {brand_count} brand policy record(s) + {attestation_count} community attestation record(s) + all schema/S8/S11/provenance negative checks verified."
    )
    return 0


def main() -> int:
    repo_root = Path(__file__).resolve().parent.parent
    if len(sys.argv) > 1 and sys.argv[1] == "--self-test":
        return run_self_test(repo_root)
    if len(sys.argv) > 1:
        print("Usage: validate_registry.py [--self-test]", file=sys.stderr)
        return 2

    errors, recipe_count, brand_count, attestation_count = validate_registry_tree(repo_root)
    if errors:
        print("FAIL: registry validation errors found:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print(
        f"PASS: validated {recipe_count} recipe draft(s), {brand_count} brand policy record(s) and {attestation_count} community attestation record(s) strictly against registry schemas."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
