// SPDX-License-Identifier: GPL-3.0-only
//! Prompt 2 M2 fixture harness: every redacted Scout report and getprop dump committed
//! under `tests/fixtures/` (real hardware reports from gates V1–V5/V18, plus labelled
//! synthetic seeds) must parse through the production parsers and must not leak secrets.
//! See `tests/fixtures/scout-reports/README.md` for how to add a real report.

use std::path::{Path, PathBuf};

fn fixture_files(subdir: &str, ext: &str) -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(subdir);
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|err| panic!("cannot read fixture dir {}: {err}", dir.display()))
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == ext))
        .collect();
    files.sort();
    files
}

fn contains_mac_shape(text: &str) -> bool {
    let bytes = text.as_bytes();
    let hex_pair = |i: usize| -> bool {
        i + 1 < bytes.len()
            && bytes[i].is_ascii_hexdigit()
            && bytes[i + 1].is_ascii_hexdigit()
            && (i + 2 == bytes.len() || bytes[i + 2] == b':')
    };
    let mut i = 0;
    while i + 17 <= bytes.len() {
        let mut ok = true;
        for group in 0..6 {
            let pos = i + group * 3;
            if !(bytes[pos].is_ascii_hexdigit()
                && bytes[pos + 1].is_ascii_hexdigit()
                && (group == 5 || bytes[pos + 2] == b':'))
            {
                ok = false;
                break;
            }
        }
        if ok && hex_pair(i) {
            return true;
        }
        i += 1;
    }
    false
}

fn contains_imei_shape(text: &str) -> bool {
    let mut run = 0usize;
    for ch in text.chars() {
        if ch.is_ascii_digit() {
            run += 1;
            if run >= 15 {
                return true;
            }
        } else {
            run = 0;
        }
    }
    false
}

const SENSITIVE_TOKENS: &[&str] = &["serial", "imei", "meid", "iccid", "account", "mac"];

fn key_is_sensitive(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    SENSITIVE_TOKENS.iter().any(|t| lower.contains(t))
}

#[test]
fn scout_report_fixtures_parse_and_stay_redacted() {
    let mut files = fixture_files("scout-reports", "json");
    files.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/android-scout.json"));
    assert!(
        files.len() >= 2,
        "expected at least the synthetic seed plus the legacy android-scout fixture"
    );

    for path in &files {
        let raw = std::fs::read_to_string(path)
            .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()));
        let report: probe::ScoutReport = serde_json::from_str(&raw)
            .unwrap_or_else(|err| panic!("{} must parse as ScoutReport: {err}", path.display()));

        assert_eq!(
            report.schema_version,
            probe::report::SCOUT_SCHEMA_VERSION,
            "{}",
            path.display()
        );
        assert!(
            report.redacted,
            "{} must be a redacted export",
            path.display()
        );
        assert!(
            !report.profile.codename.trim().is_empty() && !report.profile.model.trim().is_empty(),
            "{} needs codename + model",
            path.display()
        );
        assert!(
            !contains_mac_shape(&raw),
            "{} contains a MAC-shaped string; re-export redacted",
            path.display()
        );
        assert!(
            !contains_imei_shape(&raw),
            "{} contains a 15-digit (IMEI-shaped) run; re-export redacted",
            path.display()
        );
        for (key, value) in &report.profile.properties {
            if key_is_sensitive(key) {
                assert!(
                    value.to_ascii_lowercase().contains("redact") || value.trim().is_empty(),
                    "{}: sensitive property {key} is not redacted: {value}",
                    path.display()
                );
            }
        }
        for item in &report.evidence {
            if key_is_sensitive(&item.key) {
                assert_eq!(
                    item.value,
                    "[REDACTED]",
                    "{}: sensitive evidence key {} must be [REDACTED]",
                    path.display(),
                    item.key
                );
            }
        }
    }
}

#[test]
fn getprop_fixtures_parse_scrub_secrets_and_fail_closed() {
    let files = fixture_files("getprop", "txt");
    assert!(!files.is_empty(), "expected at least one getprop fixture");

    for path in &files {
        let raw = std::fs::read_to_string(path)
            .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()));
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let parsed = probe::parse_getprop_dump_to_probe_report(&raw);

        if name.starts_with("invalid-") {
            assert!(parsed.is_err(), "{} must fail closed", path.display());
            continue;
        }
        assert!(
            name.starts_with("valid-"),
            "{}: getprop fixtures must be named valid-*.txt or invalid-*.txt",
            path.display()
        );
        let report = parsed.unwrap_or_else(|err| panic!("{} must parse: {err}", path.display()));
        assert!(
            !report.profile.codename.trim().is_empty() && !report.profile.model.trim().is_empty(),
            "{} needs codename + model",
            path.display()
        );

        // Every secret-looking input value must be scrubbed from the parsed profile.
        let mut secrets: Vec<String> = Vec::new();
        for line in raw.lines() {
            if let Some((key, rest)) = line.split_once("]: [") {
                let key = key.trim_start_matches('[').trim();
                if key_is_sensitive(key) {
                    if let Some(value) = rest.strip_suffix(']') {
                        if value.len() >= 4 {
                            secrets.push(value.to_string());
                        }
                    }
                }
            }
        }
        for secret in &secrets {
            for (key, value) in &report.profile.properties {
                assert!(
                    !value.contains(secret.as_str()),
                    "{}: secret from {key} leaked into parsed property values",
                    path.display()
                );
            }
        }
        for (key, value) in &report.profile.properties {
            if key_is_sensitive(key) {
                assert!(
                    value.to_ascii_lowercase().contains("redact") || value.trim().is_empty(),
                    "{}: sensitive property {key} is not redacted after parse: {value}",
                    path.display()
                );
            }
        }
    }
}
