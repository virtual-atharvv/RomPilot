#!/usr/bin/env python3
"""Standard-library tests for scripts/telegram_channel_bot.py (metadata-only publisher)."""

from __future__ import annotations

import importlib.util
import io
import json
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest import mock

SCRIPTS_DIR = Path(__file__).resolve().parent


def load_module(name: str, filename: str):
    spec = importlib.util.spec_from_file_location(name, SCRIPTS_DIR / filename)
    assert spec is not None and spec.loader is not None
    mod = importlib.util.module_from_spec(spec)
    sys.modules[name] = mod
    spec.loader.exec_module(mod)
    return mod


bot = load_module("telegram_channel_bot", "telegram_channel_bot.py")


def sample_manifest(**overrides) -> dict:
    payload = {
        "codename": "bluejay",
        "project": "ExampleROM",
        "version": "1.0",
        "android": "17",
        "download_url": "https://sourceforge.net/projects/examplerom/files/bluejay/rom.zip/download",
        "sha256": "a" * 64,
        "bytes": 1442246519,
        "published_at": "2026-12-15T12:00:00Z",
        "maintainer_claim": "Booted on my Pixel 6a; camera not verified",
    }
    payload.update(overrides.pop("payload_overrides", {}))
    manifest = {
        "schema_version": "rompilot.publisher.v1",
        "key_id": "maint-alice-01",
        "publisher_id": "maintainer-alice",
        "channel_handle": "@rompilot_maintainer",
        "manifest_version": 1,
        "issued_at": "2026-12-15T12:00:00Z",
        "expires_at": "2999-01-01T12:00:00Z",
        "payload_json": json.dumps(payload),
        "signature_hex": "ab" * 64,
    }
    manifest.update(overrides)
    return manifest


def verify_report(**overrides) -> dict:
    report = {
        "kind": "publisher",
        "schema_version": "rompilot.publisher.v1",
        "key_id": "maint-alice-01",
        "trust_tier": "pinned_production_key",
        "details": "verified signed by publisher 'maintainer-alice' — NOT vouched safe",
    }
    report.update(overrides)
    return report


class TelegramChannelBotTests(unittest.TestCase):
    def setUp(self) -> None:
        preserved_tmp = {
            key: os.environ[key]
            for key in ("TMPDIR", "TEMP", "TMP")
            if key in os.environ
        }
        self._env = mock.patch.dict(os.environ, preserved_tmp, clear=True)
        self._env.start()
        self.addCleanup(self._env.stop)
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.dir = Path(self._tmp.name)

    def write_manifest(self, manifest: dict, name: str = "rompilot.json") -> Path:
        path = self.dir / name
        path.write_text(json.dumps(manifest), encoding="utf-8")
        return path

    def run_main(self, argv: list[str]) -> tuple[int, str, str]:
        out, err = io.StringIO(), io.StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            code = bot.main(argv)
        return code, out.getvalue(), err.getvalue()

    def test_dry_run_builds_metadata_message_with_disclaimer_and_claim(self) -> None:
        path = self.write_manifest(sample_manifest())
        code, out, err = self.run_main(["--manifest", str(path)])
        self.assertEqual(code, 0, err)
        printed = json.loads(out)
        self.assertTrue(printed["dry_run"])
        text = printed["text"]
        self.assertIn("maintainer-alice", text)
        self.assertIn("a" * 64, text)
        self.assertIn("NOT verified by RomPilot): Booted on my Pixel 6a", text)
        self.assertIn("never \"safe\"", text)
        self.assertIn("WARNING: manifest signature has NOT been checked", err)

    def test_expired_manifest_is_refused(self) -> None:
        path = self.write_manifest(
            sample_manifest(issued_at="2025-12-01T12:00:00Z", expires_at="2026-01-01T12:00:00Z")
        )
        code, out, err = self.run_main(["--manifest", str(path), "--send"])
        self.assertEqual(code, 2)
        self.assertIn("expired", err)
        self.assertEqual(out, "")

    def test_scraping_url_is_refused(self) -> None:
        path = self.write_manifest(
            sample_manifest(payload_overrides={"download_url": "https://t.me/s/somechannel/42"})
        )
        code, _, err = self.run_main(["--manifest", str(path)])
        self.assertEqual(code, 2)
        self.assertIn("scraping", err)

    def test_off_allowlist_host_is_refused(self) -> None:
        path = self.write_manifest(
            sample_manifest(payload_overrides={"download_url": "https://downloads.example.org/rom.zip"})
        )
        code, _, err = self.run_main(["--manifest", str(path)])
        self.assertEqual(code, 2)
        self.assertIn("allowlist", err)

    def test_oversize_manifest_is_refused(self) -> None:
        path = self.dir / "huge.json"
        with path.open("wb") as fh:
            fh.seek(bot.MAX_MANIFEST_BYTES)
            fh.write(b"x")
        code, _, err = self.run_main(["--manifest", str(path)])
        self.assertEqual(code, 2)
        self.assertIn("Bot API ceiling", err)

    def test_send_without_verification_is_refused_and_never_posts(self) -> None:
        path = self.write_manifest(sample_manifest())
        os.environ["BOT_TOKEN"] = "test-token-value"
        os.environ["CHAT_ID"] = "-1001"
        with mock.patch.object(bot, "post_message") as post:
            code, _, err = self.run_main(["--manifest", str(path), "--send"])
        self.assertEqual(code, 2)
        self.assertIn("--verify-report", err)
        post.assert_not_called()

    def test_send_with_mismatched_verify_report_is_refused(self) -> None:
        path = self.write_manifest(sample_manifest())
        report_path = self.dir / "report.json"
        report_path.write_text(json.dumps(verify_report(key_id="maint-bob-99")), encoding="utf-8")
        os.environ["BOT_TOKEN"] = "test-token-value"
        os.environ["CHAT_ID"] = "-1001"
        with mock.patch.object(bot, "post_message") as post:
            code, _, err = self.run_main(
                ["--manifest", str(path), "--send", "--verify-report", str(report_path)]
            )
        self.assertEqual(code, 2)
        self.assertIn("key_id", err)
        post.assert_not_called()

    def test_send_with_matching_verify_report_posts_once_without_leaking_token(self) -> None:
        path = self.write_manifest(sample_manifest())
        report_path = self.dir / "report.json"
        report_path.write_text(json.dumps(verify_report()), encoding="utf-8")
        os.environ["BOT_TOKEN"] = "super-secret-token-value"
        os.environ["CHAT_ID"] = "-1001"
        sent: list[str] = []
        with mock.patch.object(bot, "post_message", side_effect=sent.append):
            code, out, err = self.run_main(
                ["--manifest", str(path), "--send", "--verify-report", str(report_path)]
            )
        self.assertEqual(code, 0, err)
        self.assertEqual(len(sent), 1)
        self.assertIn("pinned_production_key", sent[0])
        self.assertNotIn("super-secret-token-value", out)
        self.assertNotIn("super-secret-token-value", err)
        self.assertIn("Message sent.", out)

    def test_send_with_signer_verified_assertion_and_no_secrets_skips(self) -> None:
        path = self.write_manifest(sample_manifest())
        with mock.patch.object(bot, "post_message") as post:
            code, out, _ = self.run_main(
                ["--manifest", str(path), "--send", "--signer-verified"]
            )
        self.assertEqual(code, 1)
        self.assertIn("skipping send", out)
        post.assert_not_called()

    def test_html_escaping_in_message(self) -> None:
        path = self.write_manifest(sample_manifest(publisher_id="<script>alert(1)</script>"))
        code, out, err = self.run_main(["--manifest", str(path)])
        self.assertEqual(code, 0, err)
        text = json.loads(out)["text"]
        self.assertIn("&lt;script&gt;", text)
        self.assertNotIn("<script>alert", text)


if __name__ == "__main__":
    unittest.main()
