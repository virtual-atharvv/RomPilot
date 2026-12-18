#![no_main]

use inspect::{inspect_staged_file, InspectLimits, InspectRequest};
use libfuzzer_sys::fuzz_target;
use probe::{DeviceProfile, TransportMode};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use vault::Sha256;

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn bluejay_profile() -> DeviceProfile {
    let mut properties = BTreeMap::new();
    properties.insert("ro.product.cpu.abi".to_string(), "arm64-v8a".to_string());
    properties.insert("ro.bootloader".to_string(), "bluejay-1.2".to_string());
    properties.insert("gsm.version.baseband".to_string(), "g5123b-10".to_string());
    properties.insert("fastboot.product".to_string(), "bluejay".to_string());
    properties.insert(
        "fastboot.version-bootloader".to_string(),
        "bluejay-1.2".to_string(),
    );
    properties.insert(
        "fastboot.version-baseband".to_string(),
        "g5123b-10".to_string(),
    );
    DeviceProfile {
        codename: "bluejay".to_string(),
        model: "Pixel 6a".to_string(),
        sku: Some("GX7AS".to_string()),
        android_version: Some("15".to_string()),
        security_patch: Some("2026-05-01".to_string()),
        bootloader_unlocked: Some(true),
        battery_percent: Some(90),
        ab_slots: Some(true),
        anti_rollback_index: Some(4),
        transport_mode: TransportMode::UsbAdb,
        properties,
    }
}

fuzz_target!(|data: &[u8]| {
    if data.is_empty() || data.len() > 2 * 1024 * 1024 {
        return;
    }

    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("rompilot-fuzz-zip-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let _guard = TempDirGuard(dir.clone());

    let path = dir.join("fuzz_artifact.zip");
    if fs::write(&path, data).is_err() {
        return;
    }

    let ext_hint = if data.starts_with(b"ANDROID!") {
        Some("img".to_string())
    } else {
        Some("zip".to_string())
    };

    let request = InspectRequest {
        staged_sha256: Sha256::digest_hex(data),
        staged_bytes: data.len() as u64,
        file_extension_hint: ext_hint,
        profile: bluejay_profile(),
        paired_rom: None,
        registry_match: None,
        official_source_match: None,
        limits: InspectLimits::default(),
    };

    if let Ok(report) = inspect_staged_file(&path, "<FUZZ>.zip", &request) {
        assert!(
            !report.may_flash_guided,
            "unmatched fuzz artifact must never enable guided flashing"
        );
    }
});
