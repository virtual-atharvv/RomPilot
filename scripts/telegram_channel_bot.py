#!/usr/bin/env python3
"""Post Telegram Path B build *metadata* to an opted-in channel. Standard library only.

This is a maintainer-run publisher tool, not a hosted bot service: it never downloads ROM
files (Bot API file ceiling is 20 MB; ROMs are ~1.5 GB), never scrapes Telegram, and never
verifies signatures itself (no hand-rolled crypto — that is `rompilot-signer verify`'s job,
using the audited `crates/registry` Ed25519 verifier). It structurally re-checks the signed
manifest (schema, expiry, SHA-256 shape, allowlisted HTTPS download host, no `t.me/s/`
scraping URLs, size caps) and posts the payload metadata with the standing disclaimer that a
signature means "from this publisher", never "safe".

Dry-run is the default: without `--send` the exact message is printed and nothing is posted.
`--send` additionally requires proof of signer verification — either `--verify-report PATH`
(the JSON printed by `rompilot-signer verify --kind publisher`, cross-checked against this
manifest's key_id/schema) or the explicit `--signer-verified` operator assertion.

Secrets come only from the environment (BOT_TOKEN, CHAT_ID, optional TOPIC_ID), mirroring
`.github/workflows/notify_telegram.py`; the token is never printed.

Exit codes: 0 = posted or dry-run printed; 1 = send/IO failure (or secrets not configured
when --send was requested, in which case nothing was posted); 2 = validation refusal.
"""

from __future__ import annotations

import argparse
import html
import json
import os
import re
import sys
import urllib.error
import urllib.request
from datetime import datetime, timezone
from pathlib import Path
from urllib.parse import urlsplit

MAX_MANIFEST_BYTES = 20_000_000  # Telegram Bot API getFile ceiling (roadmap product truth).
MAX_MESSAGE_CHARS = 4096  # Telegram sendMessage text limit.
PUBLISHER_SCHEMA_VERSION = "rompilot.publisher.v1"

# Mirror of inspect::KNOWN_SOURCE_HOSTS / KNOWN_SOURCE_SUFFIXES (crates/inspect/src/lib.rs):
# structural check only — the authoritative signed-manifest verification lives in Rust.
KNOWN_SOURCE_HOSTS = frozenset(
    {
        "download.lineageos.org",
        "mirrorbits.lineageos.org",
        "mirrors.ocf.berkeley.edu",
        "mirror.accum.se",
        "mirror.kumi.systems",
        "lineageos.tetaneutral.net",
        "ftp.fau.de",
        "mirrors.dotsrc.org",
        "lineageos.mirror.karneval.cz",
        "mirror.selfnet.de",
        "sourceforge.net",
        "downloads.sourceforge.net",
        "images.ecloud.global",
    }
)
KNOWN_SOURCE_SUFFIXES = (".dl.sourceforge.net",)

SHA256_RE = re.compile(r"^[a-f0-9]{64}$")


class BotValidationError(ValueError):
    """Manifest/report failed structural gates; nothing may be posted."""


def parse_rfc3339(value: object) -> datetime | None:
    if not isinstance(value, str):
        return None
    text = value.strip()
    if text.endswith(("Z", "z")):
        text = text[:-1] + "+00:00"
    try:
        parsed = datetime.fromisoformat(text)
    except ValueError:
        return None
    if parsed.tzinfo is None:
        return None
    return parsed.astimezone(timezone.utc)


def _host_allowed(download_url: str) -> bool:
    parts = urlsplit(download_url)
    if parts.scheme != "https" or parts.username or parts.password:
        return False
    host = (parts.hostname or "").lower()
    if not host:
        return False
    return host in KNOWN_SOURCE_HOSTS or host.endswith(KNOWN_SOURCE_SUFFIXES)


def _is_scraping_url(text: str) -> bool:
    lower = text.lower()
    return "t.me/s/" in lower or "telegram.me/s/" in lower


def validate_manifest(manifest: object, now: datetime) -> dict:
    """Return the parsed PublisherPayload or raise BotValidationError with all findings."""
    errors: list[str] = []
    if not isinstance(manifest, dict):
        raise BotValidationError("manifest must be a JSON object")

    if manifest.get("schema_version") != PUBLISHER_SCHEMA_VERSION:
        errors.append(f"schema_version must be {PUBLISHER_SCHEMA_VERSION!r}")
    for field in ("key_id", "publisher_id"):
        value = manifest.get(field)
        if not isinstance(value, str) or not value.strip():
            errors.append(f"{field} must be a non-empty string")
    channel = manifest.get("channel_handle")
    if not isinstance(channel, str) or not channel.strip().startswith("@"):
        errors.append("channel_handle must be a non-empty @handle")
    elif _is_scraping_url(channel):
        errors.append("channel_handle contains a Telegram scraping URL (t.me/s/)")
    signature = manifest.get("signature_hex")
    if not isinstance(signature, str) or not re.fullmatch(r"[0-9a-fA-F]{128}", signature or ""):
        errors.append("signature_hex must be 128 hex chars (Ed25519 signature)")
    payload_json = manifest.get("payload_json")
    if not isinstance(payload_json, str) or not payload_json.strip():
        errors.append("payload_json must be a non-empty string")

    issued = parse_rfc3339(manifest.get("issued_at"))
    expires = parse_rfc3339(manifest.get("expires_at"))
    if issued is None:
        errors.append("issued_at must be RFC 3339 UTC")
    if expires is None:
        errors.append("expires_at must be RFC 3339 UTC")
    if issued is not None and expires is not None:
        if expires <= issued:
            errors.append("expires_at must be strictly later than issued_at")
        elif now >= expires:
            errors.append(f"manifest expired at {manifest.get('expires_at')}")

    payload: dict = {}
    if isinstance(payload_json, str) and payload_json.strip():
        try:
            parsed_payload = json.loads(payload_json)
        except json.JSONDecodeError as exc:
            errors.append(f"payload_json is not valid JSON: {exc}")
        else:
            if not isinstance(parsed_payload, dict):
                errors.append("payload_json must decode to a JSON object")
            else:
                payload = parsed_payload

    if payload:
        for field in ("codename", "project", "version"):
            value = payload.get(field)
            if not isinstance(value, str) or not value.strip():
                errors.append(f"payload.{field} must be a non-empty string")
        sha = payload.get("sha256")
        if not isinstance(sha, str) or not SHA256_RE.fullmatch(sha):
            errors.append("payload.sha256 must be 64 lowercase hex chars")
        size = payload.get("bytes")
        if isinstance(size, bool) or not isinstance(size, int) or size <= 0:
            errors.append("payload.bytes must be a positive integer")
        if parse_rfc3339(payload.get("published_at")) is None:
            errors.append("payload.published_at must be RFC 3339 UTC")
        download_url = payload.get("download_url")
        if not isinstance(download_url, str) or not download_url.strip():
            errors.append("payload.download_url must be a non-empty string")
        elif _is_scraping_url(download_url):
            errors.append("payload.download_url contains a Telegram scraping URL (t.me/s/)")
        elif not _host_allowed(download_url):
            errors.append(
                "payload.download_url host is not on the known-source allowlist "
                "(structural check; signer verification is authoritative)"
            )

    if errors:
        raise BotValidationError("; ".join(errors))
    return payload


def check_verify_report(report: object, manifest: dict) -> None:
    """Cross-check a `rompilot-signer verify` JSON summary against this manifest."""
    if not isinstance(report, dict):
        raise BotValidationError("verify report must be a JSON object")
    if report.get("kind") != "publisher":
        raise BotValidationError("verify report kind must be 'publisher'")
    if report.get("schema_version") != PUBLISHER_SCHEMA_VERSION:
        raise BotValidationError("verify report schema_version mismatch")
    if report.get("key_id") != manifest.get("key_id"):
        raise BotValidationError("verify report key_id does not match manifest key_id")
    if report.get("trust_tier") not in ("pinned_production_key", "custom_key_unpinned"):
        raise BotValidationError("verify report trust_tier is missing or unrecognized")


def build_message(manifest: dict, payload: dict, trust_tier: str | None) -> str:
    esc = html.escape
    lines = [
        "<b>New community ROM build (signed manifest)</b>",
        f"Publisher: {esc(str(manifest.get('publisher_id', '')))} "
        f"({esc(str(manifest.get('channel_handle', '')))}, key {esc(str(manifest.get('key_id', '')))})",
        f"Project: {esc(str(payload.get('project', '')))} {esc(str(payload.get('version', '')))}"
        + (f" · Android {esc(str(payload['android']))}" if payload.get("android") else ""),
        f"Device codename: {esc(str(payload.get('codename', '')))}",
        f"SHA-256: {esc(str(payload.get('sha256', '')))}",
        f"Size: {payload.get('bytes')} bytes · Published: {esc(str(payload.get('published_at', '')))}",
        f"Download (check the hash in RomPilot Drop &amp; Check before use): {esc(str(payload.get('download_url', '')), quote=True)}",
    ]
    if trust_tier:
        lines.append(f"Signer verification tier: {esc(trust_tier)}")
    claim = payload.get("maintainer_claim")
    if isinstance(claim, str) and claim.strip():
        lines.append(f"Publisher claim (NOT verified by RomPilot): {esc(claim.strip())}")
    lines.append(
        "<i>A signature means \"from this publisher\" — never \"safe\". RomPilot has not "
        "vouched for this build; metadata only, file not transferred by this bot.</i>"
    )
    return "\n".join(lines)


def post_message(text: str) -> None:
    token = os.environ.get("BOT_TOKEN", "")
    payload: dict[str, object] = {
        "chat_id": os.environ.get("CHAT_ID", ""),
        "text": text,
        "parse_mode": "HTML",
        "disable_web_page_preview": True,
    }
    topic_id = os.environ.get("TOPIC_ID", "").strip()
    if topic_id:
        payload["message_thread_id"] = int(topic_id)
    request = urllib.request.Request(
        f"https://api.telegram.org/bot{token}/sendMessage",
        data=json.dumps(payload).encode(),
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(request, timeout=20):  # token-bearing URL is never printed
        pass


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Post signed-manifest build metadata to an opted-in Telegram channel."
    )
    parser.add_argument("--manifest", required=True, help="Path to signed rompilot.json.")
    parser.add_argument(
        "--verify-report",
        default="",
        help="JSON printed by `rompilot-signer verify --kind publisher` (required for --send "
        "unless --signer-verified is given).",
    )
    parser.add_argument(
        "--signer-verified",
        action="store_true",
        help="Operator assertion that the signer verification was run (weaker than --verify-report).",
    )
    parser.add_argument("--send", action="store_true", help="Actually post (default: dry-run).")
    parser.add_argument("--dry-run", action="store_true", help="Print payload only (default).")
    args = parser.parse_args(argv)

    manifest_path = Path(args.manifest)
    try:
        raw = manifest_path.read_bytes()
    except OSError as exc:
        print(f"Cannot read manifest: {exc}", file=sys.stderr)
        return 1
    if len(raw) > MAX_MANIFEST_BYTES:
        print(
            f"REFUSED: manifest is {len(raw)} bytes, over the {MAX_MANIFEST_BYTES}-byte "
            "Bot API ceiling; metadata manifests are a few KiB.",
            file=sys.stderr,
        )
        return 2
    try:
        manifest = json.loads(raw.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError) as exc:
        print(f"REFUSED: manifest is not valid UTF-8 JSON: {exc}", file=sys.stderr)
        return 2

    now = datetime.now(timezone.utc)
    try:
        payload = validate_manifest(manifest, now)
    except BotValidationError as exc:
        print(f"REFUSED: {exc}", file=sys.stderr)
        return 2

    trust_tier: str | None = None
    if args.verify_report:
        try:
            report = json.loads(Path(args.verify_report).read_text(encoding="utf-8"))
            check_verify_report(report, manifest)
        except BotValidationError as exc:
            print(f"REFUSED: {exc}", file=sys.stderr)
            return 2
        except (OSError, json.JSONDecodeError) as exc:
            print(f"REFUSED: cannot read verify report: {exc}", file=sys.stderr)
            return 2
        trust_tier = str(report.get("trust_tier"))

    text = build_message(manifest, payload, trust_tier)
    if len(text) > MAX_MESSAGE_CHARS:
        print(
            f"REFUSED: rendered message is {len(text)} chars, over Telegram's "
            f"{MAX_MESSAGE_CHARS}-char limit.",
            file=sys.stderr,
        )
        return 2

    send = args.send and not args.dry_run
    if send:
        if trust_tier is None and not args.signer_verified:
            print(
                "REFUSED: --send requires --verify-report (rompilot-signer verify output) "
                "or the explicit --signer-verified assertion. This script never verifies "
                "signatures itself.",
                file=sys.stderr,
            )
            return 2
        if not os.environ.get("BOT_TOKEN") or not os.environ.get("CHAT_ID"):
            print("Telegram secrets not configured (BOT_TOKEN/CHAT_ID); skipping send.")
            return 1
    elif not args.signer_verified and trust_tier is None:
        print(
            "WARNING: manifest signature has NOT been checked by this script. Run "
            "`rompilot-signer verify --kind publisher` and pass --verify-report before posting.",
            file=sys.stderr,
        )

    print(json.dumps({"dry_run": not send, "text": text}, indent=2, ensure_ascii=False))
    if not send:
        return 0
    try:
        post_message(text)
    except (urllib.error.HTTPError, urllib.error.URLError, ValueError) as exc:
        detail = getattr(exc, "read", None)
        body = detail().decode(errors="replace") if callable(detail) else str(exc)
        print(f"Telegram rejected the message: {body}", file=sys.stderr)
        return 1
    print("Message sent.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
