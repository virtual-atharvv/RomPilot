#![no_main]

use libfuzzer_sys::fuzz_target;
use vault::{
    verify_signed_update_manifest, SignedUpdateManifest, UpdatePlatform, UpdateTrustPolicy,
};

fuzz_target!(|data: &[u8]| {
    if data.is_empty() || data.len() > 512 * 1024 {
        return;
    }
    let text = String::from_utf8_lossy(data);
    let _ = SignedUpdateManifest::from_json(text.as_ref());
    let policy = UpdateTrustPolicy::production_pinned(
        "0.0.1",
        UpdatePlatform::Linux,
        Some("2026-12-20T00:00:00Z".to_string()),
    );
    if let Ok(plan) = verify_signed_update_manifest(text.as_ref(), None, &policy) {
        assert_eq!(plan.trust_tier, registry::TrustTier::PinnedProductionKey);
        assert!(plan.needs_user_confirmation);
        assert!(!plan.artifact.filename.is_empty());
    }
});
