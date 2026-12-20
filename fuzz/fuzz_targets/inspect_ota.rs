#![no_main]

use inspect::ota::evaluate_ota_metadata;
use libfuzzer_sys::fuzz_target;
use probe::{DeviceProfile, TransportMode};
use std::collections::BTreeMap;

fn bluejay_profile() -> DeviceProfile {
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
        properties: BTreeMap::new(),
    }
}

fuzz_target!(|data: &[u8]| {
    if data.len() > 256 * 1024 {
        return;
    }
    // Normalize CRLF so fuzz seeds behave identically across host platforms.
    let text = String::from_utf8_lossy(data).replace("\r\n", "\n");
    let (meta_text, props_text) = match text.split_once("\n---\n") {
        Some((m, p)) => (m, Some(p)),
        None => (text.as_str(), None),
    };
    let profile = bluejay_profile();
    let _ = evaluate_ota_metadata(&profile, meta_text, props_text, true, false);
    let _ = evaluate_ota_metadata(&profile, meta_text, props_text, false, true);
});
