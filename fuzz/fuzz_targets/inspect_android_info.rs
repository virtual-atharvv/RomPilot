#![no_main]

use inspect::fastboot::evaluate_android_info;
use libfuzzer_sys::fuzz_target;
use probe::{DeviceProfile, TransportMode};
use std::collections::BTreeMap;

fn bluejay_profile() -> DeviceProfile {
    let mut properties = BTreeMap::new();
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
        transport_mode: TransportMode::UsbFastboot,
        properties,
    }
}

fuzz_target!(|data: &[u8]| {
    if data.len() > 256 * 1024 {
        return;
    }
    let text = String::from_utf8_lossy(data);
    let profile = bluejay_profile();
    let _ = evaluate_android_info(&profile, text.as_ref());
});
