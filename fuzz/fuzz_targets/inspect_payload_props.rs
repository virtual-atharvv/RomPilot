#![no_main]

use inspect::ota::evaluate_ota_metadata;
use libfuzzer_sys::fuzz_target;
use probe::{DeviceProfile, TransportMode};
use std::collections::BTreeMap;

const VALID_OTA_METADATA: &str = "\
pre-device=bluejay
post-build=lineage/bluejay:15/AP4A/123456:userdebug/release-keys
post-security-patch-level=2026-06-01
post-timestamp=1780000000
ota-type=AB
";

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
    let props_text = String::from_utf8_lossy(data);
    let profile = bluejay_profile();
    let eval = evaluate_ota_metadata(
        &profile,
        VALID_OTA_METADATA,
        Some(props_text.as_ref()),
        true,
        false,
    );
    assert!(eval.matches_device);
});
