#![no_main]

use libfuzzer_sys::fuzz_target;
use registry::{
    lint_brand_policy_value, lint_recipe_value, parse_brand_unlock_policy_json,
    parse_stable_recipe_json, Registry, RegistryTrustPolicy, SignedRegistryBundle, TrustTier,
};

fuzz_target!(|data: &[u8]| {
    if data.is_empty() || data.len() > 4 * 1024 * 1024 {
        return;
    }

    let text = String::from_utf8_lossy(data);
    let _ = SignedRegistryBundle::from_json(text.as_ref());

    let policy = RegistryTrustPolicy::production_pinned(Some("2026-12-18T00:00:00Z".to_string()));
    if let Ok((_registry, trust_tier)) =
        Registry::from_signed_bundle_with_policy(text.as_ref(), None, &policy)
    {
        assert_eq!(trust_tier, TrustTier::PinnedProductionKey);
    }

    let _ = parse_brand_unlock_policy_json(text.as_ref());
    let _ = parse_stable_recipe_json(text.as_ref());

    if let Ok(value) = serde_json::from_str::<serde_json::Value>(text.as_ref()) {
        let _ = lint_recipe_value(&value);
        let _ = lint_brand_policy_value(&value);
    }
});
