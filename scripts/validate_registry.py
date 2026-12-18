#!/usr/bin/env python3
"""Validate all registry JSON files against registry/recipe.schema.json (Draft-07 subset)
plus unsigned-draft provenance requirements for registry/recipes/*.json.

Zero external Python dependencies (runs cleanly on stock CI Python 3.10+).
"""

from __future__ import annotations

import json
import re
import sys
import tempfile
from pathlib import Path
from typing import Any


TYPE_MAP: dict[str, tuple[type, ...] | None] = {
    "string": (str,),
    "integer": (int,),
    "number": (int, float),
    "boolean": (bool,),
    "object": (dict,),
    "array": (list,),
    "null": (type(None),),
}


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
            if re.fullmatch(schema["pattern"], value) is None and re.search(schema["pattern"], value) is None:
                errors.append(f"{path}: string {value!r} does not match pattern {schema['pattern']!r}")
            elif schema["pattern"].startswith("^") and schema["pattern"].endswith("$"):
                if re.fullmatch(schema["pattern"], value) is None:
                    errors.append(f"{path}: string {value!r} fails anchored pattern {schema['pattern']!r}")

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


def validate_unsigned_draft_provenance(recipe: dict[str, Any], file_label: str, errors: list[str]) -> None:
    att = recipe.get("hardware_attestation")
    if not isinstance(att, dict):
        errors.append(f"{file_label}: draft recipe missing `hardware_attestation` object")
        return

    if att.get("experimental") is not True:
        errors.append(f"{file_label}: unsigned draft must set hardware_attestation.experimental = true")
    if att.get("hardware_attested") is not False:
        errors.append(f"{file_label}: unsigned draft must set hardware_attestation.hardware_attested = false")
    if att.get("tested_units") != 0:
        errors.append(f"{file_label}: unsigned draft must set hardware_attestation.tested_units = 0")

    notes = att.get("notes", "")
    unlock_policy = recipe.get("unlock_policy", {})
    kind = unlock_policy.get("kind")
    if kind == "allowed" and "reason" in unlock_policy:
        errors.append(
            f"{file_label}: unlock_policy.kind='allowed' is a Rust unit variant and must omit `reason` for crates/registry Serde compatibility"
        )
    if kind in ("requires_vendor_approval", "blocked") and not str(unlock_policy.get("reason", "")).strip():
        errors.append(f"{file_label}: unlock_policy.kind='{kind}' requires a non-empty `reason`")
    if "unsigned: owner signs offline" not in notes.lower():
        errors.append(f"{file_label}: hardware_attestation.notes must contain label `unsigned: owner signs offline`")
    if "https://" not in notes:
        errors.append(f"{file_label}: hardware_attestation.notes must include primary https:// source URLs")
    if not re.search(r"\b20\d{2}-\d{2}-\d{2}\b", notes):
        errors.append(f"{file_label}: hardware_attestation.notes must record retrieval date (YYYY-MM-DD)")


def validate_registry_tree(repo_root: Path) -> list[str]:
    errors: list[str] = []
    registry_dir = repo_root / "registry"
    schema_path = registry_dir / "recipe.schema.json"
    if not schema_path.is_file():
        return [f"Missing schema file: {schema_path}"]

    schema = json.loads(schema_path.read_text(encoding="utf-8"))
    if schema.get("additionalProperties") is not False or "properties" not in schema:
        errors.append("registry/recipe.schema.json missing expected strict Draft-07 structure")

    json_files = sorted(registry_dir.rglob("*.json"))
    draft_count = 0
    for jf in json_files:
        if jf.resolve() == schema_path.resolve():
            continue
        rel = jf.relative_to(repo_root).as_posix()
        try:
            payload = json.loads(jf.read_text(encoding="utf-8"))
        except json.JSONDecodeError as exc:
            errors.append(f"{rel}: invalid JSON: {exc}")
            continue

        # Accept either single DeviceRecipe objects or a JSON array of DeviceRecipe items.
        items = payload if isinstance(payload, list) else [payload]
        if not items:
            errors.append(f"{rel}: empty recipe array is not permitted")
            continue
        for idx, item in enumerate(items):
            item_path = f"{rel}[{idx}]" if isinstance(payload, list) else rel
            validate_node(item, schema, item_path, errors)
            if jf.parent.name == "recipes" and isinstance(item, dict):
                draft_count += 1
                validate_unsigned_draft_provenance(item, item_path, errors)
                expected_name = f"{item.get('codename')}.json"
                if jf.name != expected_name and not isinstance(payload, list):
                    errors.append(f"{rel}: filename `{jf.name}` should match codename `{expected_name}`")

    if draft_count == 0:
        errors.append("registry/recipes/: expected at least one draft recipe JSON file")
    return errors


def run_self_test(repo_root: Path) -> int:
    real_errs = validate_registry_tree(repo_root)
    if real_errs:
        print("SELF-TEST FAIL: repository registry validation failed:", file=sys.stderr)
        for err in real_errs:
            print(f"  - {err}", file=sys.stderr)
        return 1

    schema = json.loads((repo_root / "registry/recipe.schema.json").read_text(encoding="utf-8"))
    sample = json.loads((repo_root / "registry/recipes/bluejay.json").read_text(encoding="utf-8"))

    bad_extra = dict(sample)
    bad_extra["unknown_field"] = True
    errs: list[str] = []
    validate_node(bad_extra, schema, "bad_extra", errs)
    if not any("disallowed additionalProperties" in e for e in errs):
        print(f"SELF-TEST FAIL: expected additionalProperties rejection, got {errs}", file=sys.stderr)
        return 1

    bad_family = dict(sample)
    bad_family["family"] = "samsung"
    errs = []
    validate_node(bad_family, schema, "bad_family", errs)
    if not errs:
        print("SELF-TEST FAIL: expected enum rejection for unknown family `samsung`", file=sys.stderr)
        return 1

    bad_unsigned = json.loads(json.dumps(sample))
    bad_unsigned["hardware_attestation"]["notes"] = "missing label and url"
    errs = []
    validate_unsigned_draft_provenance(bad_unsigned, "bad_unsigned", errs)
    if len(errs) < 2:
        print(f"SELF-TEST FAIL: expected provenance failures, got {errs}", file=sys.stderr)
        return 1

    print("SELF-TEST PASS: registry/recipe.schema.json + 3 draft recipes + negative checks verified.")
    return 0


def main() -> int:
    repo_root = Path(__file__).resolve().parent.parent
    if len(sys.argv) > 1 and sys.argv[1] == "--self-test":
        return run_self_test(repo_root)
    if len(sys.argv) > 1:
        print("Usage: validate_registry.py [--self-test]", file=sys.stderr)
        return 2

    errors = validate_registry_tree(repo_root)
    if errors:
        print("FAIL: registry validation errors found:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    count = len(list((repo_root / "registry/recipes").glob("*.json")))
    print(f"PASS: validated {count} recipe draft(s) in registry/recipes/ strictly against registry/recipe.schema.json.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
