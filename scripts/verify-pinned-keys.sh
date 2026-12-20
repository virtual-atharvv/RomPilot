#!/usr/bin/env bash
# Verify compiled-in production pinned Ed25519 keys in crates/registry/src/pinned_keys.rs.
# Usage:
#   scripts/verify-pinned-keys.sh [--file PATH]
#   scripts/verify-pinned-keys.sh --self-test
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

exec python3 - "$REPO_ROOT" "$@" <<'PY'
from __future__ import annotations

import hashlib
import re
import sys
import tempfile
from pathlib import Path

# RFC 8032 Ed25519 prime field and twisted Edwards curve parameters.
Q = 2**255 - 19
L = 2**252 + 27742317777372353535851937790883648493
D = (-121665 * pow(121666, -1, Q)) % Q
I = pow(2, (Q - 1) // 4, Q)

def xrecover(y: int) -> int:
    xx = (y * y - 1) * pow(D * y * y + 1, -1, Q) % Q
    x = pow(xx, (Q + 3) // 8, Q)
    if (x * x - xx) % Q != 0:
        x = (x * I) % Q
    if x % 2 != 0:
        x = Q - x
    return x

BY = (4 * pow(5, -1, Q)) % Q
BX = xrecover(BY)
B = (BX, BY, 1, (BX * BY) % Q)
IDENT = (0, 1, 1, 0)

def edwards_add(p1: tuple[int, int, int, int], p2: tuple[int, int, int, int]) -> tuple[int, int, int, int]:
    x1, y1, z1, t1 = p1
    x2, y2, z2, t2 = p2
    a = ((y1 - x1) * (y2 - x2)) % Q
    b = ((y1 + x1) * (y2 + x2)) % Q
    c = (2 * D * t1 * t2) % Q
    d = (2 * z1 * z2) % Q
    e = (b - a) % Q
    f = (d - c) % Q
    g = (d + c) % Q
    h = (b + a) % Q
    return ((e * f) % Q, (g * h) % Q, (f * g) % Q, (e * h) % Q)

def scalarmult(point: tuple[int, int, int, int], scalar: int) -> tuple[int, int, int, int]:
    acc = IDENT
    addend = point
    k = scalar
    while k > 0:
        if k & 1:
            acc = edwards_add(acc, addend)
        addend = edwards_add(addend, addend)
        k >>= 1
    return acc

def encode_point(pt: tuple[int, int, int, int]) -> bytes:
    x, y, z, _ = pt
    zi = pow(z, -1, Q)
    xp = (x * zi) % Q
    yp = (y * zi) % Q
    bits = bytearray(yp.to_bytes(32, "little"))
    if xp & 1:
        bits[31] |= 0x80
    return bytes(bits)

def pubkey_hex_from_seed(seed: bytes) -> str:
    h = hashlib.sha512(seed).digest()
    a = bytearray(h[:32])
    a[0] &= 248
    a[31] &= 127
    a[31] |= 64
    scalar = int.from_bytes(a, "little")
    return encode_point(scalarmult(B, scalar)).hex()

def decode_and_check_canonical_non_weak(hex_str: str) -> str | None:
    raw = bytes.fromhex(hex_str)
    y = int.from_bytes(raw, "little") & ((1 << 255) - 1)
    if y >= Q:
        return "non-canonical y >= p"
    x_sign = raw[31] >> 7
    yy = (y * y) % Q
    u = (yy - 1) % Q
    v = (D * yy + 1) % Q
    # Verify (u/v) is a quadratic residue and recover x cleanly.
    uv3 = (u * pow(v, 3, Q)) % Q
    uv7 = (u * pow(v, 7, Q)) % Q
    x = (uv3 * pow(uv7, (Q - 5) // 8, Q)) % Q
    check = (v * x * x) % Q
    if check != u:
        if check == (Q - u) % Q:
            x = (x * I) % Q
        else:
            return "point is not on the Ed25519 curve"
    if x == 0 and x_sign == 1:
        return "non-canonical negative zero x coordinate"
    if (x & 1) != x_sign:
        x = (Q - x) % Q
    # Reject identity and all small-order torsion points ([8]P == identity).
    pt = (x, y, 1, (x * y) % Q)
    p2 = edwards_add(pt, pt)
    p4 = edwards_add(p2, p2)
    p8 = edwards_add(p4, p4)
    px, py, pz, _ = p8
    zi = pow(pz, -1, Q)
    if (px * zi) % Q == 0 and (py * zi) % Q == 1:
        return "weak/small-order Ed25519 point (torsion subgroup)"
    return None

def build_forbidden_test_pubkeys() -> dict[str, str]:
    forbidden: dict[str, str] = {}
    # Known RFC 8032 section 7.1 test vector public keys used in crates/registry/src/crypto.rs.
    rfc_vectors = {
        "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a": "RFC 8032 test vector 1",
        "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c": "RFC 8032 test vector 2",
        "fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025": "RFC 8032 test vector 3",
    }
    forbidden.update(rfc_vectors)

    # All uniform repeated-byte seeds [0x00; 32]..[0xff; 32] (covers 0x31, 0x32, 0x33, 0x55, 0x5a, 0x6a, 0x7a, etc.).
    for byte_val in range(256):
        pk = pubkey_hex_from_seed(bytes([byte_val] * 32))
        forbidden[pk] = f"uniform test seed [0x{byte_val:02x}u8; 32]"

    # Signer deterministic test seeds in crates/signer/src/{lib,main}.rs (tag + idx * 17 or idx * 13).
    for mul in (13, 17):
        for tag in range(256):
            seed = bytes(((tag + idx * mul) & 0xFF) for idx in range(32))
            forbidden[pubkey_hex_from_seed(seed)] = f"signer test_seed({tag}, stride={mul})"

    return forbidden

FORBIDDEN_TEST_KEY_ID_PREFIXES = (
    "test-",
    "test_",
    "dev-",
    "dev_",
    "sim-",
    "sim_",
    "mock-",
    "mock_",
    "example-",
    "dummy-",
    "ephemeral-",
)

def strip_rust_comments(src: str) -> str:
    out: list[str] = []
    i = 0
    n = len(src)
    in_str = False
    block_depth = 0
    while i < n:
        if block_depth > 0:
            if src[i : i + 2] == "/*":
                block_depth += 1
                i += 2
            elif src[i : i + 2] == "*/":
                block_depth -= 1
                i += 2
            else:
                if src[i] == "\n":
                    out.append("\n")
                i += 1
            continue
        if in_str:
            out.append(src[i])
            if src[i] == "\\" and i + 1 < n:
                out.append(src[i + 1])
                i += 2
                continue
            if src[i] == '"':
                in_str = False
            i += 1
            continue
        if src[i : i + 2] == "//":
            while i < n and src[i] != "\n":
                i += 1
            continue
        if src[i : i + 2] == "/*":
            block_depth = 1
            i += 2
            continue
        if src[i] == '"':
            in_str = True
        out.append(src[i])
        i += 1
    return "".join(out)

def parse_pinned_table(clean_src: str, const_name: str) -> list[tuple[str, str]]:
    pattern = re.compile(
        rf"pub\s+const\s+{re.escape(const_name)}\s*:\s*&\s*\[\s*\(\s*&str\s*,\s*&str\s*\)\s*\]\s*=\s*&\[(.*?)\]\s*;",
        re.DOTALL,
    )
    m = pattern.search(clean_src)
    if not m:
        raise ValueError(f"Could not find `pub const {const_name}` slice definition")
    body = m.group(1).strip()
    if not body:
        return []
    entries: list[tuple[str, str]] = []
    pair_re = re.compile(r'\(\s*"([^"]*)"\s*,\s*"([^"]*)"\s*\)')
    pos = 0
    for pm in pair_re.finditer(body):
        between = body[pos : pm.start()].strip()
        if between not in ("", ","):
            raise ValueError(f"Unexpected token `{between}` inside `{const_name}`")
        entries.append((pm.group(1), pm.group(2)))
        pos = pm.end()
    tail = body[pos:].strip()
    if tail not in ("", ","):
        raise ValueError(f"Unexpected trailing token `{tail}` inside `{const_name}` (non-literal expressions forbidden)")
    return entries

def parse_publisher_bindings(clean_src: str) -> list[tuple[str, str, str, list[str]]]:
    """Parse PRODUCTION_PUBLISHER_BINDINGS (&[(&str,&str,&str,&[&str])]); absent const = no bindings."""
    head = re.search(r"pub\s+const\s+PRODUCTION_PUBLISHER_BINDINGS[^=]*=\s*&\s*\[", clean_src)
    if not head:
        return []
    rest = clean_src[head.end():]
    end = rest.find("];")
    if end < 0:
        raise ValueError("Could not find closing `];` of `PRODUCTION_PUBLISHER_BINDINGS`")
    body = rest[:end].strip()
    if not body:
        return []
    entry_re = re.compile(r'\(\s*"([^"]*)"\s*,\s*"([^"]*)"\s*,\s*"([^"]*)"\s*,\s*&\s*\[([^\]]*)\]\s*\)')
    entries: list[tuple[str, str, str, list[str]]] = []
    remainder = entry_re.sub("", body).replace(",", " ").strip()
    if remainder:
        raise ValueError(f"Unexpected token `{remainder[:60]}` inside `PRODUCTION_PUBLISHER_BINDINGS` (non-literal expressions forbidden)")
    for m in entry_re.finditer(body):
        hosts = re.findall(r'"([^"]*)"', m.group(4))
        entries.append((m.group(1), m.group(2), m.group(3), hosts))
    return entries

def validate_pinned_file(path: Path, forbidden_pubkeys: dict[str, str]) -> list[str]:
    errors: list[str] = []
    src = path.read_text(encoding="utf-8")
    clean = strip_rust_comments(src)

    try:
        reg_keys = parse_pinned_table(clean, "PRODUCTION_REGISTRY_PINNED_KEYS")
        upd_keys = parse_pinned_table(clean, "PRODUCTION_UPDATE_PINNED_KEYS")
        pub_keys = parse_pinned_table(clean, "PRODUCTION_PUBLISHER_PINNED_KEYS")
    except ValueError as exc:
        return [str(exc)]

    if not reg_keys:
        errors.append("PRODUCTION_REGISTRY_PINNED_KEYS is empty (offline key ceremony required)")
    if not upd_keys:
        errors.append("PRODUCTION_UPDATE_PINNED_KEYS is empty (offline key ceremony required)")

    seen_ids: dict[str, str] = {}
    seen_hex: dict[str, str] = {}

    for table_name, entries in (
        ("PRODUCTION_REGISTRY_PINNED_KEYS", reg_keys),
        ("PRODUCTION_UPDATE_PINNED_KEYS", upd_keys),
        ("PRODUCTION_PUBLISHER_PINNED_KEYS", pub_keys),
    ):
        for key_id, hex_key in entries:
            if not key_id or any(c.isspace() for c in key_id):
                errors.append(f"{table_name}: invalid empty or whitespace key_id `{key_id}`")
            if key_id.lower().startswith(FORBIDDEN_TEST_KEY_ID_PREFIXES):
                errors.append(f"{table_name}: key_id `{key_id}` uses a forbidden dev/test prefix")
            if key_id in seen_ids:
                errors.append(
                    f"{table_name}: duplicate key_id `{key_id}` (already used in {seen_ids[key_id]})"
                )
            else:
                seen_ids[key_id] = table_name

            if not re.fullmatch(r"[0-9a-f]{64}", hex_key):
                errors.append(
                    f"{table_name} ({key_id}): verifying key must be exactly 64 lowercase hex characters (32 bytes)"
                )
                continue

            if hex_key in seen_hex:
                errors.append(
                    f"{table_name} ({key_id}): public key matches key already listed in {seen_hex[hex_key]} (tables must use distinct keys)"
                )
            else:
                seen_hex[hex_key] = f"{table_name}:{key_id}"

            if hex_key in forbidden_pubkeys:
                errors.append(
                    f"{table_name} ({key_id}): public key matches known test/dev key ({forbidden_pubkeys[hex_key]})"
                )
                continue

            point_err = decode_and_check_canonical_non_weak(hex_key)
            if point_err is not None:
                errors.append(f"{table_name} ({key_id}): {point_err}")

    # Publisher identity bindings (Phase H): every binding must reference a pinned publisher
    # key, and once bindings are provisioned every pinned publisher key needs one.
    try:
        bindings = parse_publisher_bindings(clean)
    except ValueError as exc:
        errors.append(str(exc))
        bindings = []
    publisher_key_ids = {key_id for key_id, _ in pub_keys}
    bound_key_ids: set[str] = set()
    for key_id, publisher_id, channel_handle, hosts in bindings:
        if key_id not in publisher_key_ids:
            errors.append(
                f"PRODUCTION_PUBLISHER_BINDINGS: binding for unpinned publisher key `{key_id}`"
            )
        if key_id in bound_key_ids:
            errors.append(f"PRODUCTION_PUBLISHER_BINDINGS: duplicate binding for key_id `{key_id}`")
        bound_key_ids.add(key_id)
        if not publisher_id or any(c.isspace() for c in publisher_id):
            errors.append(f"PRODUCTION_PUBLISHER_BINDINGS ({key_id}): invalid publisher_id `{publisher_id}`")
        lower_channel = channel_handle.lower()
        if (
            not channel_handle.startswith("@")
            or "t.me/s/" in lower_channel
            or "telegram.me/s/" in lower_channel
            or any(c.isspace() for c in channel_handle)
        ):
            errors.append(f"PRODUCTION_PUBLISHER_BINDINGS ({key_id}): invalid channel_handle `{channel_handle}` (expected @handle, no scraping URLs)")
        for host in hosts:
            if not re.fullmatch(r"[a-z0-9]([a-z0-9.-]*[a-z0-9])?", host) or "://" in host or "/" in host:
                errors.append(f"PRODUCTION_PUBLISHER_BINDINGS ({key_id}): invalid allowed host `{host}` (bare lowercase hostname only)")
    if bindings:
        for key_id, _ in pub_keys:
            if key_id not in bound_key_ids:
                errors.append(
                    f"PRODUCTION_PUBLISHER_PINNED_KEYS ({key_id}): no binding in PRODUCTION_PUBLISHER_BINDINGS (required once bindings are provisioned)"
                )

    return errors

def run_self_test(repo_root: Path, forbidden: dict[str, str]) -> int:
    real_file = repo_root / "crates/registry/src/pinned_keys.rs"
    real_errs = validate_pinned_file(real_file, forbidden)
    if not real_errs:
        print("SELF-TEST FAIL: pre-ceremony pinned_keys.rs unexpectedly passed", file=sys.stderr)
        return 1

    # Valid distinct production-shaped keys derived from high-entropy non-test test inputs.
    good_reg = pubkey_hex_from_seed(hashlib.sha256(b"self-test-registry-key-material-alpha").digest())
    good_upd = pubkey_hex_from_seed(hashlib.sha256(b"self-test-update-key-material-beta").digest())
    good_pub = pubkey_hex_from_seed(hashlib.sha256(b"self-test-publisher-key-material-gamma").digest())
    good_pub_bob = pubkey_hex_from_seed(hashlib.sha256(b"self-test-publisher-key-material-delta").digest())

    test_5a = pubkey_hex_from_seed(bytes([0x5A] * 32))
    test_6a = pubkey_hex_from_seed(bytes([0x6A] * 32))

    template = """pub const PRODUCTION_REGISTRY_PINNED_KEYS: &[(&str, &str)] = &[{reg}];
pub const PRODUCTION_UPDATE_PINNED_KEYS: &[(&str, &str)] = &[{upd}];
pub const PRODUCTION_PUBLISHER_PINNED_KEYS: &[(&str, &str)] = &[{pub}];
"""

    cases: list[tuple[str, str, bool, str]] = [
        (
            "valid_distinct_keys",
            template.format(
                reg=f'("prod-registry-2026-01", "{good_reg}")',
                upd=f'("prod-update-2026-01", "{good_upd}")',
                pub="",
            ),
            True,
            "",
        ),
        (
            "valid_with_publisher_key",
            template.format(
                reg=f'("prod-registry-2026-01", "{good_reg}")',
                upd=f'("prod-update-2026-01", "{good_upd}")',
                pub=f'("maint-alice-01", "{good_pub}")',
            ),
            True,
            "",
        ),
        (
            "reject_empty_update",
            template.format(reg=f'("prod-registry-2026-01", "{good_reg}")', upd="", pub=""),
            False,
            "PRODUCTION_UPDATE_PINNED_KEYS is empty",
        ),
        (
            "reject_shared_key_across_tables",
            template.format(
                reg=f'("prod-registry-2026-01", "{good_reg}")',
                upd=f'("prod-update-2026-01", "{good_reg}")',
                pub="",
            ),
            False,
            "public key matches key already listed",
        ),
        (
            "reject_duplicate_key_id",
            template.format(
                reg=f'("prod-key-01", "{good_reg}")',
                upd=f'("prod-key-01", "{good_upd}")',
                pub="",
            ),
            False,
            "duplicate key_id",
        ),
        (
            "reject_uppercase_hex",
            template.format(
                reg=f'("prod-registry-2026-01", "{good_reg.upper()}")',
                upd=f'("prod-update-2026-01", "{good_upd}")',
                pub="",
            ),
            False,
            "64 lowercase hex",
        ),
        (
            "reject_test_key_0x5a",
            template.format(
                reg=f'("prod-registry-2026-01", "{test_5a}")',
                upd=f'("prod-update-2026-01", "{good_upd}")',
                pub="",
            ),
            False,
            "0x5au8",
        ),
        (
            "reject_test_key_0x6a",
            template.format(
                reg=f'("prod-registry-2026-01", "{good_reg}")',
                upd=f'("prod-update-2026-01", "{test_6a}")',
                pub="",
            ),
            False,
            "0x6au8",
        ),
        (
            "reject_weak_small_order_identity",
            template.format(
                reg='("prod-registry-2026-01", "0100000000000000000000000000000000000000000000000000000000000000")',
                upd=f'("prod-update-2026-01", "{good_upd}")',
                pub="",
            ),
            False,
            "weak/small-order",
        ),
        (
            "valid_with_publisher_binding",
            template.format(
                reg=f'("prod-registry-2026-01", "{good_reg}")',
                upd=f'("prod-update-2026-01", "{good_upd}")',
                pub=f'("maint-alice-01", "{good_pub}")',
            )
            + 'pub const PRODUCTION_PUBLISHER_BINDINGS: &[(&str, &str, &str, &[&str])] = &[("maint-alice-01", "maintainer-alice", "@rompilot_maintainer", &["sourceforge.net"])];\n',
            True,
            "",
        ),
        (
            "reject_binding_unpinned_key",
            template.format(
                reg=f'("prod-registry-2026-01", "{good_reg}")',
                upd=f'("prod-update-2026-01", "{good_upd}")',
                pub=f'("maint-alice-01", "{good_pub}")',
            )
            + 'pub const PRODUCTION_PUBLISHER_BINDINGS: &[(&str, &str, &str, &[&str])] = &[("maint-ghost-01", "maintainer-ghost", "@ghost_builds", &[])];\n',
            False,
            "binding for unpinned publisher key",
        ),
        (
            "reject_binding_bad_channel",
            template.format(
                reg=f'("prod-registry-2026-01", "{good_reg}")',
                upd=f'("prod-update-2026-01", "{good_upd}")',
                pub=f'("maint-alice-01", "{good_pub}")',
            )
            + 'pub const PRODUCTION_PUBLISHER_BINDINGS: &[(&str, &str, &str, &[&str])] = &[("maint-alice-01", "maintainer-alice", "rompilot_maintainer", &[])];\n',
            False,
            "invalid channel_handle",
        ),
        (
            "reject_pinned_publisher_without_binding",
            template.format(
                reg=f'("prod-registry-2026-01", "{good_reg}")',
                upd=f'("prod-update-2026-01", "{good_upd}")',
                pub=f'("maint-alice-01", "{good_pub}"), ("maint-bob-01", "{good_pub_bob}")',
            )
            + 'pub const PRODUCTION_PUBLISHER_BINDINGS: &[(&str, &str, &str, &[&str])] = &[("maint-alice-01", "maintainer-alice", "@rompilot_maintainer", &[])];\n',
            False,
            "no binding in PRODUCTION_PUBLISHER_BINDINGS",
        ),
    ]

    with tempfile.TemporaryDirectory() as tmp:
        for name, content, expect_ok, expected_substr in cases:
            tf = Path(tmp) / f"{name}.rs"
            tf.write_text(content, encoding="utf-8")
            errs = validate_pinned_file(tf, forbidden)
            if expect_ok and errs:
                print(f"SELF-TEST FAIL [{name}]: unexpected errors: {errs}", file=sys.stderr)
                return 1
            if not expect_ok and not errs:
                print(f"SELF-TEST FAIL [{name}]: expected failure, got pass", file=sys.stderr)
                return 1
            if not expect_ok and expected_substr and not any(expected_substr in e for e in errs):
                print(
                    f"SELF-TEST FAIL [{name}]: expected `{expected_substr}` in {errs}",
                    file=sys.stderr,
                )
                return 1

    print(
        f"SELF-TEST PASS: {len(cases)} pinned-key validation cases + pre-ceremony empty check verified cleanly."
    )
    return 0

def main() -> int:
    repo_root = Path(sys.argv[1])
    args = sys.argv[2:]
    forbidden = build_forbidden_test_pubkeys()

    target = repo_root / "crates/registry/src/pinned_keys.rs"
    i = 0
    while i < len(args):
        arg = args[i]
        if arg == "--self-test":
            return run_self_test(repo_root, forbidden)
        elif arg == "--file":
            if i + 1 >= len(args):
                print("Usage: verify-pinned-keys.sh [--file PATH] [--self-test]", file=sys.stderr)
                return 2
            target = Path(args[i + 1])
            i += 2
        else:
            print(f"Unknown argument: {arg}", file=sys.stderr)
            return 2

    if not target.is_file():
        print(f"ERROR: pinned keys file not found: {target}", file=sys.stderr)
        return 1

    errors = validate_pinned_file(target, forbidden)
    if errors:
        print(f"FAIL: pinned production key check failed for {target}:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print(f"PASS: production pinned keys verified in {target}.")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
PY
