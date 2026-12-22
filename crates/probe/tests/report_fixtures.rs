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

#[test]
fn synthetic_samsung_and_realme_redaction_fixtures_verify_cleanly() {
    let scout_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scout-reports");
    let getprop_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/getprop");

    // 1. Synthetic Samsung SM-T225 / gta7lite Android 14 seed (hardware_verified: false per R6)
    let samsung_path = scout_dir.join("synthetic-samsung-gta7lite.json");
    let samsung_raw = std::fs::read_to_string(&samsung_path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", samsung_path.display()));
    let samsung: probe::ScoutReport = serde_json::from_str(&samsung_raw).unwrap_or_else(|err| {
        panic!(
            "{} must parse as ScoutReport: {err}",
            samsung_path.display()
        )
    });
    assert_eq!(samsung.schema_version, probe::report::SCOUT_SCHEMA_VERSION);
    assert!(!samsung.hardware_verified);
    assert!(samsung.read_only_verified);
    assert!(samsung.redacted);
    assert_eq!(samsung.target_display, "[REDACTED]");
    assert_eq!(samsung.profile.codename, "gta7lite");
    assert_eq!(samsung.profile.model, "SM-T225");
    assert_eq!(samsung.profile.sku, None);
    assert_eq!(samsung.profile.android_version.as_deref(), Some("14"));
    assert_eq!(
        samsung.profile.security_patch.as_deref(),
        Some("2025-05-01")
    );
    assert_eq!(samsung.profile.bootloader_unlocked, Some(true));
    assert_eq!(samsung.profile.battery_percent, Some(95));
    assert_eq!(samsung.profile.ab_slots, None);
    assert_eq!(samsung.profile.transport_mode, probe::TransportMode::UsbAdb);
    assert_eq!(
        samsung
            .profile
            .properties
            .get("ro.product.brand")
            .map(String::as_str),
        Some("samsung")
    );
    assert_eq!(
        samsung
            .profile
            .properties
            .get("ro.serialno")
            .map(String::as_str),
        Some("[REDACTED]")
    );
    assert_eq!(
        samsung
            .profile
            .properties
            .get("ro.boot.serialno")
            .map(String::as_str),
        Some("[REDACTED]")
    );
    assert_eq!(
        samsung.to_pretty_json().expect("pretty json"),
        samsung_raw.replace("\r\n", "\n")
    );

    // 2. Synthetic realme RMX5030 getprop redaction seed (inside fixtures/getprop/)
    let rmx_path = getprop_dir.join("valid-synthetic-realme-redaction.txt");
    let rmx_raw = std::fs::read_to_string(&rmx_path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", rmx_path.display()));
    let rmx_probe = probe::parse_getprop_dump_to_probe_report(&rmx_raw)
        .unwrap_or_else(|err| panic!("{} must parse cleanly: {err}", rmx_path.display()));
    assert_eq!(rmx_probe.profile.codename, "RMX5030");
    assert_eq!(rmx_probe.profile.model, "realme NARZO 70 Turbo");
    assert_eq!(rmx_probe.profile.android_version.as_deref(), Some("16"));
    assert_eq!(
        rmx_probe.profile.security_patch.as_deref(),
        Some("2026-11-05")
    );
    assert_eq!(rmx_probe.profile.bootloader_unlocked, None);
    assert_eq!(rmx_probe.profile.ab_slots, None);
    assert_eq!(rmx_probe.profile.battery_percent, None);
    assert!(rmx_probe.redacted);
    assert!(!rmx_probe.profile.properties.contains_key("ril.imei"));
    assert!(!rmx_probe
        .profile
        .properties
        .contains_key("ro.boot.wifi.mac"));
    assert_eq!(
        rmx_probe
            .profile
            .properties
            .get("ro.serialno")
            .map(String::as_str),
        Some("[REDACTED]")
    );
    assert_eq!(
        rmx_probe
            .profile
            .properties
            .get("ro.build.fingerprint")
            .map(String::as_str),
        Some("realme/RMX5030/[REDACTED]:16/user")
    );
    assert_eq!(
        rmx_probe
            .profile
            .properties
            .get("ro.product.manufacturer")
            .map(String::as_str),
        Some("realme")
    );

    let rmx_scout = probe::ScoutReport::new(
        rmx_probe,
        false,
        true,
        1,
        None,
        "synthetic offline getprop fixture",
        "NeedsPrerequisite",
        "Synthetic test: realme In-Depth Test policy check.",
        Vec::new(),
    );
    let rmx_json = rmx_scout.to_pretty_json().expect("rmx scout json");
    assert!(!contains_mac_shape(&rmx_json));
    assert!(!contains_imei_shape(&rmx_json));
    assert!(!rmx_json.contains("SYNTHETIC_RMX_SERIAL"));
}
