#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

use probe::DeviceProfile;
use registry::{
    BootloaderUnlockMethod, BrandPolicyStatus, BrandUnlockPolicy, DeviceFamily, DeviceRecipe,
    Registry, RomEntry, SignatureStatus, TrustTier, UnlockPolicy,
};
use serde::{Deserialize, Serialize};

/// Single observable fact contributing to a compatibility [`Verdict`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceItem {
    pub source: String,
    pub key: String,
    pub value: String,
}

/// Fail-closed compatibility determination for a probed device against a registry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    Supported {
        evidence: Vec<EvidenceItem>,
    },
    NeedsPrerequisite {
        reason: String,
        prerequisites: Vec<String>,
        evidence: Vec<EvidenceItem>,
    },
    UnlockBlocked {
        reason: String,
        evidence: Vec<EvidenceItem>,
    },
    NoVerifiedRom {
        reason: String,
        evidence: Vec<EvidenceItem>,
    },
    UnknownDevice {
        reason: String,
        evidence: Vec<EvidenceItem>,
    },
    Unverified {
        reason: String,
        evidence: Vec<EvidenceItem>,
    },
}

/// Structured "Why" explanation for UI presentation alongside matched recipe metadata.
///
/// Separates compatibility [`Verdict`] (Tier B: device identity + ROM metadata + unlock policy)
/// from physical Guided Flash Eligibility (Tier A, rule R4): a recipe with
/// `HardwareAttestation::default()` (`hardware_attested = false, experimental = true`) can yield
/// `Verdict::Supported` in simulator/dry-run harnesses, while [`Self::is_guided_flash_eligible`]
/// returns `true` only once physical hardware attestation is recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OracleAssessment {
    pub verdict: Verdict,
    pub verdict_kind: String,
    pub headline: String,
    pub why_summary: String,
    pub prerequisites: Vec<String>,
    pub next_steps: Vec<String>,
    pub safety_notes: Vec<String>,
    pub registry_verified: bool,
    pub registry_key_id: Option<String>,
    pub matched_recipe: Option<DeviceRecipe>,
    pub device_family: DeviceFamily,
    pub unlock_method: BootloaderUnlockMethod,
    /// Tier A physical hardware attestation recorded in the signed recipe (rule R4).
    pub hardware_attested: bool,
    /// Tier B / experimental flag (`true` whenever physical hardware attestation is absent).
    pub experimental: bool,
}

impl OracleAssessment {
    /// Returns `true` only when the assessment satisfies **both** compatibility
    /// (`Verdict::Supported` under a pinned-key verified registry) **and** physical hardware
    /// attestation (`hardware_attested && !experimental`, Tier A under rule R4).
    ///
    /// Simulator/dry-run harnesses and unattested (`HardwareAttestation::default()`) recipes yield
    /// `Verdict::Supported` with `hardware_attested = false, experimental = true` (Tier B), so this
    /// helper returns `false` without altering compatibility verdicts.
    pub fn is_guided_flash_eligible(&self) -> bool {
        self.registry_verified
            && self.hardware_attested
            && !self.experimental
            && matches!(self.verdict, Verdict::Supported { .. })
    }
}

impl Verdict {
    /// Returns the stable variant label for UI display and error reporting.
    pub fn kind_label(&self) -> &'static str {
        match self {
            Self::Supported { .. } => "Supported",
            Self::NeedsPrerequisite { .. } => "NeedsPrerequisite",
            Self::UnlockBlocked { .. } => "UnlockBlocked",
            Self::NoVerifiedRom { .. } => "NoVerifiedRom",
            Self::UnknownDevice { .. } => "UnknownDevice",
            Self::Unverified { .. } => "Unverified",
        }
    }

    /// Returns a human-readable explanation for this verdict.
    pub fn reason(&self) -> &str {
        match self {
            Self::Supported { .. } => {
                "Device matches a verified recipe and satisfies all checked prerequisites."
            }
            Self::NeedsPrerequisite { reason, .. }
            | Self::UnlockBlocked { reason, .. }
            | Self::NoVerifiedRom { reason, .. }
            | Self::UnknownDevice { reason, .. }
            | Self::Unverified { reason, .. } => reason.as_str(),
        }
    }

    /// Returns the ordered evidence slice recorded while evaluating this verdict.
    pub fn evidence(&self) -> &[EvidenceItem] {
        match self {
            Self::Supported { evidence }
            | Self::NeedsPrerequisite { evidence, .. }
            | Self::UnlockBlocked { evidence, .. }
            | Self::NoVerifiedRom { evidence, .. }
            | Self::UnknownDevice { evidence, .. }
            | Self::Unverified { evidence, .. } => evidence.as_slice(),
        }
    }

    /// Serializes this verdict as pretty-printed JSON with a trailing newline.
    pub fn to_pretty_json(&self) -> Result<String, serde_json::Error> {
        let mut json = serde_json::to_string_pretty(self)?;
        json.push('\n');
        Ok(json)
    }
}

/// Evaluates whether `profile` is supported by `registry` and returns a complete [`OracleAssessment`].
pub fn assess(profile: &DeviceProfile, registry: &Registry) -> OracleAssessment {
    assess_with_brands(profile, registry, &[])
}

/// Evaluates whether `profile` is supported by `registry`, consulting `brand_policies` when no
/// device recipe matches so known-blocked or approval-gated brands return an actionable verdict.
pub fn assess_with_brands(
    profile: &DeviceProfile,
    registry: &Registry,
    brand_policies: &[BrandUnlockPolicy],
) -> OracleAssessment {
    let verdict = evaluate_with_brands(profile, registry, brand_policies);
    let matched_recipe = if registry.signature_status() == SignatureStatus::Verified
        && fastboot_identity_mismatch(profile).is_none()
    {
        registry
            .find_matching(&profile.codename, &profile.model, profile.sku.as_deref())
            .cloned()
    } else {
        None
    };

    let (headline, prerequisites, mut next_steps) = match &verdict {
        Verdict::Supported { .. } => (
            format!(
                "Supported: {} ({}) is eligible for verified ROM installation",
                profile.model, profile.codename
            ),
            Vec::new(),
            vec![
                "Choose a signed ROM entry from the verified recipe below.".to_string(),
                "Future v0.3 Vault / v0.5 Lifeline steps will download and verify a stock restore image before flashing over USB.".to_string(),
            ],
        ),
        Verdict::NeedsPrerequisite { prerequisites, .. } => (
            format!(
                "Action needed before flashing {} ({})",
                profile.model, profile.codename
            ),
            prerequisites.clone(),
            vec![
                "Resolve each prerequisite listed above, then re-scan the device.".to_string(),
                "Do not attempt flashing until battery >= 60%, anti-rollback floor, and bootloader unlock prerequisites are satisfied.".to_string(),
            ],
        ),
        Verdict::UnlockBlocked { .. } => (
            format!(
                "Bootloader unlock blocked on {} ({})",
                profile.model, profile.codename
            ),
            Vec::new(),
            vec![
                "Stop: RomPilot does not bypass carrier locks, OEM unlock restrictions, or FRP (invariant S10).".to_string(),
                "Only proceed if the vendor officially unlocks this exact variant.".to_string(),
            ],
        ),
        Verdict::NoVerifiedRom { .. } => (
            format!(
                "No verified ROM build listed for {} ({})",
                profile.model, profile.codename
            ),
            Vec::new(),
            vec![
                "Device identity matched a signed recipe, but zero verified ROM entries exist yet.".to_string(),
                "Wait for a signed registry update with a SHA-256 verified build (invariant S3).".to_string(),
            ],
        ),
        Verdict::UnknownDevice { .. } => (
            format!(
                "Refused (Unknown / Unverified): {} ({})",
                profile.model, profile.codename
            ),
            Vec::new(),
            vec![
                "Fail-closed refusal: RomPilot never flashes a device without a signature-verified exact codename, model, and SKU match (invariants S1, S2).".to_string(),
                "Load a valid signed registry bundle or check whether this device variant is supported.".to_string(),
            ],
        ),
        Verdict::Unverified { .. } => (
            format!(
                "Unverified override: {} ({}) is NOT Supported for production flashing",
                profile.model, profile.codename
            ),
            Vec::new(),
            vec![
                "Rebuild without dev-key-override and supply a registry bundle signed by a compiled-in pinned production key.".to_string(),
                "Fail-closed guarantee: an unpinned development key override can inspect compatibility only and never yields Verdict::Supported.".to_string(),
            ],
        ),
    };

    if matches!(verdict, Verdict::UnknownDevice { .. }) && profile_treble_enabled(profile) {
        next_steps.push(
            "Treble-capable device (ro.treble.enabled=true): an experimental generic system image (GSI) may be possible in Drop & Check / Expert lane only — never guided — and only with a verified stock restore image on disk. No verified ROM means RomPilot still refuses a guided install."
                .to_string(),
        );
    }

    let safety_notes = vec![
        "Invariants S1/S2: Exact codename, model, and SKU must match a verified recipe in both Android and fastboot.".to_string(),
        "Invariant S3/S11: Only SHA-256 verified ROMs and typed recipe actions are permitted; no shell commands from registry data.".to_string(),
        "Invariant S7/S10: RomPilot never automatically relocks bootloaders or bypasses carrier/OEM/FRP locks.".to_string(),
    ];

    let (device_family, unlock_method, hardware_attested, experimental) =
        if let Some(recipe) = &matched_recipe {
            (
                recipe.family,
                recipe.unlock_method,
                recipe.hardware_attestation.hardware_attested,
                recipe.hardware_attestation.experimental,
            )
        } else {
            (
                DeviceFamily::default(),
                BootloaderUnlockMethod::default(),
                false,
                true,
            )
        };

    OracleAssessment {
        verdict_kind: verdict.kind_label().to_string(),
        why_summary: verdict.reason().to_string(),
        verdict,
        headline,
        prerequisites,
        next_steps,
        safety_notes,
        registry_verified: registry.signature_status() == SignatureStatus::Verified
            && registry.trust_tier() != Some(TrustTier::CustomKeyUnpinned),
        registry_key_id: registry.key_id().map(str::to_string),
        matched_recipe,
        device_family,
        unlock_method,
        hardware_attested,
        experimental,
    }
}

/// True when the scanned profile self-reports Treble support (`ro.treble.enabled=true`).
fn profile_treble_enabled(profile: &DeviceProfile) -> bool {
    profile
        .properties
        .get("ro.treble.enabled")
        .is_some_and(|v| v.trim().eq_ignore_ascii_case("true"))
}

/// Records Treble capability as evidence on no-recipe refusals (Phase H): a Treble device
/// *may* boot an experimental GSI, but the verdict stays `UnknownDevice` — GSIs are
/// Expert-lane-only and never guided (rule R4). No-op unless Treble is reported.
fn push_treble_gsi_evidence(profile: &DeviceProfile, evidence: &mut Vec<EvidenceItem>) {
    if profile_treble_enabled(profile) {
        evidence.push(EvidenceItem {
            source: "probe".to_string(),
            key: "ro.treble.enabled".to_string(),
            value: "true".to_string(),
        });
    }
}

/// Evaluates whether `profile` is supported by `registry`, failing closed on any gap.
pub fn evaluate(profile: &DeviceProfile, registry: &Registry) -> Verdict {
    evaluate_with_brands(profile, registry, &[])
}

/// Evaluates whether `profile` is supported by `registry`, falling back to `brand_policies`
/// (matched case-insensitively on `ro.product.brand` / `ro.product.manufacturer`) when no
/// device recipe matches.
pub fn evaluate_with_brands(
    profile: &DeviceProfile,
    registry: &Registry,
    brand_policies: &[BrandUnlockPolicy],
) -> Verdict {
    let mut evidence = collect_baseline_evidence(profile, registry);

    if let Some(key_id) = registry.key_id() {
        evidence.push(EvidenceItem {
            source: "registry".to_string(),
            key: "key_id".to_string(),
            value: key_id.to_string(),
        });
    }

    if registry.signature_status() != SignatureStatus::Verified {
        if !brand_policies.is_empty()
            && !profile.codename.trim().is_empty()
            && !profile.model.trim().is_empty()
            && fastboot_identity_mismatch(profile).is_none()
        {
            if let Some(brand_verdict) =
                evaluate_brand_policy_fallback(profile, brand_policies, &mut evidence)
            {
                return brand_verdict;
            }
        }
        push_treble_gsi_evidence(profile, &mut evidence);
        return Verdict::UnknownDevice {
            reason: "Device registry signature is unverified; failing closed.".to_string(),
            evidence,
        };
    }

    if registry.trust_tier() == Some(TrustTier::CustomKeyUnpinned) {
        return Verdict::Unverified {
            reason: "Registry bundle used an unpinned dev-key-override key; production trust requires a compiled-in pinned key and never reports Supported.".to_string(),
            evidence,
        };
    }

    if profile.codename.trim().is_empty() || profile.model.trim().is_empty() {
        return Verdict::UnknownDevice {
            reason: "Device codename or model is empty; failing closed.".to_string(),
            evidence,
        };
    }

    if let Some(fb_prod) = profile.properties.get("fastboot.product") {
        evidence.push(EvidenceItem {
            source: "fastboot".to_string(),
            key: "product".to_string(),
            value: fb_prod.clone(),
        });
    }
    if let Some(fb_var) = profile.properties.get("fastboot.variant") {
        evidence.push(EvidenceItem {
            source: "fastboot".to_string(),
            key: "variant".to_string(),
            value: fb_var.clone(),
        });
    }

    if let Some(mismatch_reason) = fastboot_identity_mismatch(profile) {
        return Verdict::UnknownDevice {
            reason: mismatch_reason,
            evidence,
        };
    }

    let sku = profile.sku.as_deref();
    let Some(recipe) = registry.find_matching(&profile.codename, &profile.model, sku) else {
        let codename_known = registry
            .recipes()
            .iter()
            .any(|r| r.codename == profile.codename);
        let reason = describe_identity_refusal(profile, registry, &mut evidence);
        if !codename_known && !brand_policies.is_empty() {
            if let Some(brand_verdict) =
                evaluate_brand_policy_fallback(profile, brand_policies, &mut evidence)
            {
                return brand_verdict;
            }
        }
        push_treble_gsi_evidence(profile, &mut evidence);
        return Verdict::UnknownDevice { reason, evidence };
    };

    evidence.push(EvidenceItem {
        source: "registry".to_string(),
        key: "matched_recipe".to_string(),
        value: recipe.codename.clone(),
    });

    if recipe.family != DeviceFamily::Pixel {
        let family_label = match recipe.family {
            DeviceFamily::Pixel => "pixel",
            DeviceFamily::Motorola => "motorola",
            DeviceFamily::OnePlusGlobal => "one_plus_global",
            DeviceFamily::Xiaomi => "xiaomi",
        };
        let unlock_label = match recipe.unlock_method {
            BootloaderUnlockMethod::FastbootFlashingUnlock => "fastboot_flashing_unlock",
            BootloaderUnlockMethod::FastbootOemUnlock => "fastboot_oem_unlock",
            BootloaderUnlockMethod::MotorolaOemUnlockKey => "motorola_oem_unlock_key",
            BootloaderUnlockMethod::XiaomiCommunityApproval => "xiaomi_community_approval",
        };
        evidence.push(EvidenceItem {
            source: "registry".to_string(),
            key: "device_family".to_string(),
            value: family_label.to_string(),
        });
        evidence.push(EvidenceItem {
            source: "registry".to_string(),
            key: "unlock_method".to_string(),
            value: unlock_label.to_string(),
        });
    }

    if let Some(refusal) = check_variant_constraints(profile, recipe, &mut evidence) {
        return refusal;
    }

    if profile.bootloader_unlocked != Some(true) {
        if let UnlockPolicy::Blocked { reason } = &recipe.unlock_policy {
            evidence.push(EvidenceItem {
                source: "registry".to_string(),
                key: "unlock_policy".to_string(),
                value: "blocked".to_string(),
            });
            return Verdict::UnlockBlocked {
                reason: reason.clone(),
                evidence,
            };
        }

        if profile
            .properties
            .get("ro.oem_unlock_supported")
            .map(String::as_str)
            == Some("0")
        {
            evidence.push(EvidenceItem {
                source: "probe".to_string(),
                key: "ro.oem_unlock_supported".to_string(),
                value: "0".to_string(),
            });
            return Verdict::UnlockBlocked {
                reason: "Device reports ro.oem_unlock_supported=0 while bootloader is locked; bootloader unlocking is blocked by vendor or carrier policy.".to_string(),
                evidence,
            };
        }

        if profile
            .properties
            .get("fastboot.unlock_ability")
            .map(|v| v.trim())
            == Some("0")
        {
            evidence.push(EvidenceItem {
                source: "fastboot".to_string(),
                key: "unlock_ability".to_string(),
                value: "0".to_string(),
            });
            return Verdict::UnlockBlocked {
                reason: "Fastboot reports unlock_ability=0 while bootloader is locked; bootloader unlocking is blocked by vendor or carrier policy (S10).".to_string(),
                evidence,
            };
        }
    }

    if recipe.roms.is_empty() {
        return Verdict::NoVerifiedRom {
            reason: format!(
                "Verified recipe for {} contains no verified ROM entries.",
                recipe.codename
            ),
            evidence,
        };
    }

    let mut prerequisites = Vec::new();
    if profile.bootloader_unlocked != Some(true) {
        if let UnlockPolicy::RequiresVendorApproval { reason } = &recipe.unlock_policy {
            evidence.push(EvidenceItem {
                source: "registry".to_string(),
                key: "unlock_policy".to_string(),
                value: "requires_vendor_approval".to_string(),
            });
            prerequisites.push(reason.clone());
        }
    }

    check_anti_rollback(&recipe.roms, profile, &mut prerequisites, &mut evidence);
    check_lock_and_battery_for_recipe(recipe, profile, &mut prerequisites);

    if !prerequisites.is_empty() {
        return Verdict::NeedsPrerequisite {
            reason: prerequisites.join(" "),
            prerequisites,
            evidence,
        };
    }

    Verdict::Supported { evidence }
}

fn check_variant_constraints(
    profile: &DeviceProfile,
    recipe: &DeviceRecipe,
    evidence: &mut Vec<EvidenceItem>,
) -> Option<Verdict> {
    let constraints = &recipe.variant_constraints;
    let found_region = ["ro.boot.hwc", "fastboot.hwc", "fastboot.region"]
        .into_iter()
        .find_map(|key| {
            profile
                .properties
                .get(key)
                .filter(|val| !val.trim().is_empty())
                .map(|val| (key, val))
        });

    if !constraints.allowed_regions.is_empty() {
        if let Some((key, hwc)) = found_region {
            evidence.push(EvidenceItem {
                source: if key.starts_with("fastboot.") {
                    "fastboot"
                } else {
                    "probe"
                }
                .to_string(),
                key: key.to_string(),
                value: hwc.clone(),
            });
            let trimmed = hwc.trim();
            if !constraints
                .allowed_regions
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(trimmed))
            {
                return Some(Verdict::UnknownDevice {
                    reason: format!(
                        "Hardware region '{hwc}' is outside verified allowed_regions {:?}; failing closed (S2).",
                        constraints.allowed_regions
                    ),
                    evidence: evidence.clone(),
                });
            }
        }
    }

    for key in [
        "ro.carrier",
        "ro.boot.carrier",
        "fastboot.carrier",
        "fastboot.ro.carrier",
        "fastboot.cid",
        "ro.boot.cid",
    ] {
        if let Some(val) = profile.properties.get(key) {
            let trimmed = val.trim();
            if constraints
                .blocked_carriers
                .iter()
                .any(|blocked| blocked.eq_ignore_ascii_case(trimmed))
            {
                let source = if key.starts_with("fastboot.") {
                    "fastboot"
                } else {
                    "probe"
                };
                let ev_key = key.strip_prefix("fastboot.").unwrap_or(key);
                evidence.push(EvidenceItem {
                    source: source.to_string(),
                    key: ev_key.to_string(),
                    value: val.clone(),
                });
                return Some(Verdict::UnlockBlocked {
                    reason: format!(
                        "Carrier/CID '{val}' ({key}) is permanently blocked from bootloader unlocking on '{}' (S10).",
                        recipe.codename
                    ),
                    evidence: evidence.clone(),
                });
            }
        }
    }

    for key in ["ro.boot.project_name", "fastboot.project_name"] {
        if let Some(val) = profile.properties.get(key) {
            let trimmed = val.trim();
            if constraints
                .blocked_project_ids
                .iter()
                .any(|blocked| blocked.eq_ignore_ascii_case(trimmed))
            {
                let source = if key.starts_with("fastboot.") {
                    "fastboot"
                } else {
                    "probe"
                };
                let ev_key = key.strip_prefix("fastboot.").unwrap_or(key);
                evidence.push(EvidenceItem {
                    source: source.to_string(),
                    key: ev_key.to_string(),
                    value: val.clone(),
                });
                return Some(Verdict::UnlockBlocked {
                    reason: format!(
                        "Project ID '{val}' ({key}) is a locked/unsupported regional variant on '{}' (S10).",
                        recipe.codename
                    ),
                    evidence: evidence.clone(),
                });
            }
        }
    }

    if !constraints.allowed_regions.is_empty() && found_region.is_none() {
        return Some(Verdict::UnknownDevice {
            reason: format!(
                "Hardware region (ro.boot.hwc / fastboot.hwc / fastboot.region) is absent for recipe requiring allowed_regions {:?}; failing closed (S1, S2).",
                constraints.allowed_regions
            ),
            evidence: evidence.clone(),
        });
    }

    None
}

fn fastboot_identity_mismatch(profile: &DeviceProfile) -> Option<String> {
    if let Some(fb_prod) = profile.properties.get("fastboot.product") {
        if fb_prod != &profile.codename {
            return Some(format!(
                "Fastboot product '{fb_prod}' disagrees with Android codename '{}'; failing closed (S2).",
                profile.codename
            ));
        }
    }
    if let (Some(fb_var), Some(sku)) = (
        profile.properties.get("fastboot.variant"),
        profile.sku.as_deref(),
    ) {
        if fb_var != sku {
            return Some(format!(
                "Fastboot variant '{fb_var}' disagrees with Android SKU '{sku}'; failing closed (S2)."
            ));
        }
    }
    if let (Some(fb_sku), Some(sku)) = (
        profile.properties.get("fastboot.hw-revision"),
        profile.sku.as_deref(),
    ) {
        if !fb_sku.trim().is_empty() && fb_sku != sku {
            return Some(format!(
                "Fastboot hw-revision '{fb_sku}' disagrees with Android SKU '{sku}'; failing closed (S2)."
            ));
        }
    }
    None
}

fn describe_identity_refusal(
    profile: &DeviceProfile,
    registry: &Registry,
    evidence: &mut Vec<EvidenceItem>,
) -> String {
    if let Some(candidate) = registry
        .recipes()
        .iter()
        .find(|r| r.codename == profile.codename)
    {
        if !candidate.models.iter().any(|m| m == &profile.model) {
            evidence.push(EvidenceItem {
                source: "registry".to_string(),
                key: "refusal_reason".to_string(),
                value: "model_mismatch".to_string(),
            });
            return format!(
                "Recipe for '{}' exists, but reported model '{}' is not in the verified model allowlist; failing closed (S2).",
                profile.codename, profile.model
            );
        }

        evidence.push(EvidenceItem {
            source: "registry".to_string(),
            key: "refusal_reason".to_string(),
            value: "sku_mismatch".to_string(),
        });
        let sku_label = profile.sku.as_deref().unwrap_or("<missing>");
        return format!(
            "Recipe for '{}' exists, but reported SKU '{}' does not match the verified SKU allowlist; failing closed (S2).",
            profile.codename, sku_label
        );
    }

    "No verified recipe matches the reported device identity.".to_string()
}

fn find_matching_brand_policy<'a>(
    profile: &DeviceProfile,
    brand_policies: &'a [BrandUnlockPolicy],
) -> Option<(&'static str, String, &'a BrandUnlockPolicy)> {
    for prop_key in ["ro.product.brand", "ro.product.manufacturer"] {
        if let Some(raw_val) = profile.properties.get(prop_key) {
            let trimmed = raw_val.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(policy) = brand_policies.iter().find(|p| p.matches_brand(trimmed)) {
                return Some((prop_key, trimmed.to_string(), policy));
            }
        }
    }
    None
}

fn parse_os_scope_android_min_major(scope: &str) -> Option<u32> {
    let lower = scope.to_ascii_lowercase();
    let mut rest = lower.as_str();
    while let Some(idx) = rest.find("android") {
        let after = rest[idx + "android".len()..].trim_start();
        let digits_len = after.bytes().take_while(|b| b.is_ascii_digit()).count();
        if digits_len > 0 && after.as_bytes().get(digits_len) == Some(&b'+') {
            if let Ok(major) = after[..digits_len].parse::<u32>() {
                return Some(major);
            }
        }
        rest = &rest[idx + "android".len()..];
    }
    None
}

fn parse_android_major(raw: &str) -> Option<u32> {
    let first = raw.trim().split('.').next()?.trim();
    if first.is_empty() || !first.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    first.parse::<u32>().ok()
}

fn evaluate_brand_policy_fallback(
    profile: &DeviceProfile,
    brand_policies: &[BrandUnlockPolicy],
    evidence: &mut Vec<EvidenceItem>,
) -> Option<Verdict> {
    let (prop_key, prop_val, policy) = find_matching_brand_policy(profile, brand_policies)?;
    evidence.push(EvidenceItem {
        source: "probe".to_string(),
        key: prop_key.to_string(),
        value: prop_val,
    });
    evidence.push(EvidenceItem {
        source: "brand_policy".to_string(),
        key: "brand".to_string(),
        value: policy.brand.clone(),
    });
    let status_label = match policy.status {
        BrandPolicyStatus::Allowed => "allowed",
        BrandPolicyStatus::RestrictedApproval => "restricted_approval",
        BrandPolicyStatus::Discontinued => "discontinued",
        BrandPolicyStatus::NeverSupported => "never_supported",
    };
    evidence.push(EvidenceItem {
        source: "brand_policy".to_string(),
        key: "status".to_string(),
        value: status_label.to_string(),
    });
    evidence.push(EvidenceItem {
        source: "brand_policy".to_string(),
        key: "unlock_method".to_string(),
        value: policy.unlock_method.clone(),
    });
    if let Some(scope) = &policy.os_scope {
        evidence.push(EvidenceItem {
            source: "brand_policy".to_string(),
            key: "os_scope".to_string(),
            value: scope.clone(),
        });
    }
    for prov in &policy.provenance {
        evidence.push(EvidenceItem {
            source: "brand_policy".to_string(),
            key: "provenance".to_string(),
            value: format!("{} ({})", prov.source_url, prov.retrieved_at),
        });
    }

    if let Some(min_major) = policy
        .os_scope
        .as_deref()
        .and_then(parse_os_scope_android_min_major)
    {
        let device_major = profile
            .android_version
            .as_deref()
            .and_then(parse_android_major);
        match device_major {
            Some(major) if major >= min_major => {
                evidence.push(EvidenceItem {
                    source: "probe".to_string(),
                    key: "android_version".to_string(),
                    value: major.to_string(),
                });
            }
            Some(major) => {
                evidence.push(EvidenceItem {
                    source: "probe".to_string(),
                    key: "android_version".to_string(),
                    value: major.to_string(),
                });
                evidence.push(EvidenceItem {
                    source: "brand_policy".to_string(),
                    key: "os_scope_note".to_string(),
                    value: format!(
                        "No verified device recipe exists for '{}' ({}); brand policy scopes to {} while device reports Android {} (One UI 8+ / Android {}+ blocks newer releases).",
                        profile.codename,
                        profile.model,
                        policy.os_scope.as_deref().unwrap_or("newer OS releases"),
                        major,
                        min_major
                    ),
                });
                return None;
            }
            None => {
                evidence.push(EvidenceItem {
                    source: "brand_policy".to_string(),
                    key: "os_scope_note".to_string(),
                    value: format!(
                        "Android version is unknown or unreadable while brand policy scopes to {}; failing closed as UnknownDevice with provenance evidence.",
                        policy.os_scope.as_deref().unwrap_or("an Android cutoff")
                    ),
                });
                return None;
            }
        }
    }

    let scope_suffix = policy
        .os_scope
        .as_deref()
        .map(|s| format!(" [Scope: {s}]"))
        .unwrap_or_default();

    match policy.status {
        BrandPolicyStatus::Discontinued | BrandPolicyStatus::NeverSupported => {
            let reason = format!(
                "{} bootloader unlocking is {}{}: {}",
                policy.display_name,
                match policy.status {
                    BrandPolicyStatus::Discontinued => "officially discontinued",
                    BrandPolicyStatus::NeverSupported => "not supported by vendor policy",
                    BrandPolicyStatus::Allowed | BrandPolicyStatus::RestrictedApproval => "",
                },
                scope_suffix,
                policy.summary
            );
            Some(Verdict::UnlockBlocked {
                reason,
                evidence: evidence.clone(),
            })
        }
        BrandPolicyStatus::RestrictedApproval => {
            let mut prerequisites = if !policy.prerequisites.is_empty() {
                policy.prerequisites.clone()
            } else {
                vec![policy.summary.clone()]
            };
            if !policy.carrier_restrictions.is_empty() {
                prerequisites.push(format!(
                    "Verify device is not excluded by carrier restrictions: {}.",
                    policy.carrier_restrictions.join(", ")
                ));
            }
            prerequisites.push(format!(
                "A signed device recipe for '{}' ({}) is still required before RomPilot can authorize flashing (S1, S2).",
                profile.codename, profile.model
            ));
            let reason = format!(
                "{} bootloader unlocking requires vendor approval{}: {}",
                policy.display_name, scope_suffix, policy.summary
            );
            Some(Verdict::NeedsPrerequisite {
                reason,
                prerequisites,
                evidence: evidence.clone(),
            })
        }
        BrandPolicyStatus::Allowed => None,
    }
}

fn collect_baseline_evidence(profile: &DeviceProfile, registry: &Registry) -> Vec<EvidenceItem> {
    let status_label = match registry.signature_status() {
        SignatureStatus::Verified => "Verified",
        SignatureStatus::Unverified => "Unverified",
    };

    let mut evidence = vec![
        EvidenceItem {
            source: "registry".to_string(),
            key: "signature_status".to_string(),
            value: status_label.to_string(),
        },
        EvidenceItem {
            source: "probe".to_string(),
            key: "codename".to_string(),
            value: profile.codename.clone(),
        },
        EvidenceItem {
            source: "probe".to_string(),
            key: "model".to_string(),
            value: profile.model.clone(),
        },
    ];

    if let Some(sku) = &profile.sku {
        evidence.push(EvidenceItem {
            source: "probe".to_string(),
            key: "sku".to_string(),
            value: sku.clone(),
        });
    }
    if let Some(battery) = profile.battery_percent {
        evidence.push(EvidenceItem {
            source: "probe".to_string(),
            key: "battery_percent".to_string(),
            value: battery.to_string(),
        });
    }
    if let Some(unlocked) = profile.bootloader_unlocked {
        evidence.push(EvidenceItem {
            source: "probe".to_string(),
            key: "bootloader_unlocked".to_string(),
            value: unlocked.to_string(),
        });
    }
    if let Some(arb) = profile.anti_rollback_index {
        evidence.push(EvidenceItem {
            source: "probe".to_string(),
            key: "anti_rollback_index".to_string(),
            value: arb.to_string(),
        });
    }

    evidence
}

fn check_anti_rollback(
    roms: &[RomEntry],
    profile: &DeviceProfile,
    prerequisites: &mut Vec<String>,
    evidence: &mut Vec<EvidenceItem>,
) {
    let any_rom_allowed =
        roms.iter().any(
            |rom| match (rom.min_anti_rollback, profile.anti_rollback_index) {
                (None, _) => true,
                (Some(required), Some(current)) => current >= required,
                (Some(_), None) => false,
            },
        );

    if any_rom_allowed {
        return;
    }

    if let Some(min_required) = roms.iter().filter_map(|r| r.min_anti_rollback).min() {
        evidence.push(EvidenceItem {
            source: "registry".to_string(),
            key: "required_min_anti_rollback".to_string(),
            value: min_required.to_string(),
        });
        match profile.anti_rollback_index {
            Some(current) => prerequisites.push(format!(
                "Device anti-rollback index ({current}) is below required ({min_required})."
            )),
            None => prerequisites.push(format!(
                "Verify device anti-rollback index is at least {min_required} in fastboot."
            )),
        }
    }
}

fn check_lock_and_battery_for_recipe(
    recipe: &DeviceRecipe,
    profile: &DeviceProfile,
    prerequisites: &mut Vec<String>,
) {
    match profile.bootloader_unlocked {
        Some(true) => {}
        Some(false) => {
            let unlock_msg = match recipe.unlock_method {
                BootloaderUnlockMethod::FastbootFlashingUnlock => {
                    "Unlock bootloader with user confirmation.".to_string()
                }
                BootloaderUnlockMethod::FastbootOemUnlock => {
                    "Unlock bootloader with user confirmation via `fastboot oem unlock` (verify stock firmware and copy-partitions prerequisites before flashing).".to_string()
                }
                BootloaderUnlockMethod::MotorolaOemUnlockKey => {
                    "Obtain your official Motorola bootloader unlock key and unlock with user confirmation via `fastboot oem unlock <key>`.".to_string()
                }
                BootloaderUnlockMethod::XiaomiCommunityApproval => {
                    "Complete Xiaomi Community (Global) approval (Mi Account >= 30 days, mobile-data binding, GMT+8 quota) and unlock via official Mi Unlock Tool (`https://en.miui.com/unlock/`).".to_string()
                }
            };
            prerequisites.push(unlock_msg);
        }
        None => prerequisites.push("Confirm bootloader unlock state in fastboot.".into()),
    }

    match profile.battery_percent {
        Some(level) if level >= 60 => {}
        Some(level) => prerequisites.push(format!("Battery at {level}%; at least 60% required.")),
        None => prerequisites.push("Verify battery level is at least 60%.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::Verdict;
    use probe::{DeviceProfile, TransportMode};
    use registry::{
        BootloaderUnlockMethod, DeviceFamily, DeviceRecipe, EphemeralSigningKey,
        HardwareAttestation, RecipeActionKind, Registry, RomEntry, SignedRegistryBundle,
        UnlockPolicy, VariantConstraints,
    };
    use std::collections::BTreeMap;

    fn signed_test_registry(recipes: Vec<DeviceRecipe>) -> Registry {
        let signer = EphemeralSigningKey::from_seed([0x31; 32]);
        let bundle = SignedRegistryBundle::sign_with(
            "verdict-test-key",
            "2026-12-14T12:00:00Z",
            &recipes,
            &signer,
        )
        .expect("verdict test bundle signs");
        Registry::from_signed_bundle(&bundle, &signer.verifying_key())
            .expect("verdict test bundle verifies")
    }

    fn sim_profile() -> DeviceProfile {
        DeviceProfile {
            codename: "sim-device".to_string(),
            model: "RomPilot Sim Phone".to_string(),
            sku: Some("SIM-01".to_string()),
            android_version: Some("16".to_string()),
            security_patch: Some("2026-10-05".to_string()),
            bootloader_unlocked: Some(true),
            battery_percent: Some(85),
            ab_slots: Some(true),
            anti_rollback_index: Some(2),
            transport_mode: TransportMode::WirelessAdb,
            properties: BTreeMap::new(),
        }
    }

    fn sim_recipe(
        min_arb: Option<u64>,
        with_rom: bool,
        unlock_policy: UnlockPolicy,
    ) -> DeviceRecipe {
        let roms = if with_rom {
            vec![RomEntry {
                project: "SimOS".to_string(),
                version: "1.0".to_string(),
                sha256: "b".repeat(64),
                min_anti_rollback: min_arb,
                archive_filename: None,
                archive_bytes: None,
                boot_partitions: Vec::new(),
            }]
        } else {
            Vec::new()
        };

        DeviceRecipe {
            codename: "sim-device".to_string(),
            models: vec!["RomPilot Sim Phone".to_string()],
            skus: vec!["SIM-01".to_string()],
            roms,
            actions: vec![
                RecipeActionKind::UnlockGuidance,
                RecipeActionKind::FlashPartition,
                RecipeActionKind::VerifyBoot,
            ],
            unlock_policy,
            stock_restore: None,
            family: DeviceFamily::Pixel,
            unlock_method: BootloaderUnlockMethod::FastbootFlashingUnlock,
            variant_constraints: VariantConstraints::default(),
            hardware_attestation: HardwareAttestation::default(),
            format_version: None,
        }
    }

    #[test]
    fn unverified_registry_fails_closed() {
        let verdict = super::evaluate(&sim_profile(), &Registry::empty());
        assert_eq!(verdict.kind_label(), "UnknownDevice");
        assert!(!verdict.evidence().is_empty());
    }

    #[test]
    fn matching_recipe_without_roms_returns_no_verified_rom() {
        let registry = signed_test_registry(vec![sim_recipe(None, false, UnlockPolicy::Allowed)]);
        let verdict = super::evaluate(&sim_profile(), &registry);
        assert_eq!(verdict.kind_label(), "NoVerifiedRom");
    }

    #[test]
    fn anti_rollback_and_locked_bootloader_require_prerequisites() {
        let registry = signed_test_registry(vec![sim_recipe(Some(5), true, UnlockPolicy::Allowed)]);
        let mut profile = sim_profile();
        profile.bootloader_unlocked = Some(false);
        let verdict = super::evaluate(&profile, &registry);
        assert_eq!(verdict.kind_label(), "NeedsPrerequisite");
        if let Verdict::NeedsPrerequisite { prerequisites, .. } = verdict {
            assert_eq!(prerequisites.len(), 2);
        } else {
            panic!("expected NeedsPrerequisite verdict");
        }
    }

    #[test]
    fn blocked_unlock_policy_and_oem_unsupported_return_unlock_blocked() {
        let blocked_registry = signed_test_registry(vec![sim_recipe(
            Some(1),
            true,
            UnlockPolicy::Blocked {
                reason: "Carrier/vendor permanently blocks bootloader unlocking.".to_string(),
            },
        )]);
        let mut locked = sim_profile();
        locked.bootloader_unlocked = Some(false);
        let verdict = super::evaluate(&locked, &blocked_registry);
        assert_eq!(verdict.kind_label(), "UnlockBlocked");

        let allowed_registry =
            signed_test_registry(vec![sim_recipe(Some(1), true, UnlockPolicy::Allowed)]);
        locked
            .properties
            .insert("ro.oem_unlock_supported".to_string(), "0".to_string());
        let oem_blocked = super::evaluate(&locked, &allowed_registry);
        assert_eq!(oem_blocked.kind_label(), "UnlockBlocked");
    }

    #[test]
    fn fastboot_mismatch_and_sku_mismatch_fail_closed() {
        let registry = signed_test_registry(vec![sim_recipe(Some(1), true, UnlockPolicy::Allowed)]);

        let mut bad_sku = sim_profile();
        bad_sku.sku = Some("WRONG-SKU".to_string());
        let sku_verdict = super::evaluate(&bad_sku, &registry);
        assert_eq!(sku_verdict.kind_label(), "UnknownDevice");
        assert!(sku_verdict.reason().contains("SKU"));

        let mut bad_fastboot = sim_profile();
        bad_fastboot
            .properties
            .insert("fastboot.product".to_string(), "other-board".to_string());
        let fb_verdict = super::evaluate(&bad_fastboot, &registry);
        assert_eq!(fb_verdict.kind_label(), "UnknownDevice");
        assert!(fb_verdict.reason().contains("Fastboot product"));
    }

    #[test]
    fn satisfied_verified_device_returns_supported_and_assessment() {
        let registry = signed_test_registry(vec![sim_recipe(Some(2), true, UnlockPolicy::Allowed)]);
        let assessment = super::assess(&sim_profile(), &registry);
        assert_eq!(assessment.verdict_kind, "Supported");
        assert!(assessment.registry_verified);
        assert!(assessment.matched_recipe.is_some());
        assert_eq!(assessment.device_family, DeviceFamily::Pixel);
        assert_eq!(
            assessment.unlock_method,
            BootloaderUnlockMethod::FastbootFlashingUnlock
        );
        assert!(!assessment.hardware_attested);
        assert!(assessment.experimental);
        assert!(!assessment.headline.is_empty());
        assert!(!assessment.safety_notes.is_empty());
    }

    #[test]
    fn fleet_variant_constraints_and_unlock_ability_fail_closed() {
        let mut moto = sim_recipe(Some(1), true, UnlockPolicy::Allowed);
        moto.family = DeviceFamily::Motorola;
        moto.unlock_method = BootloaderUnlockMethod::MotorolaOemUnlockKey;
        moto.variant_constraints = VariantConstraints {
            blocked_carriers: vec!["vzw".to_string(), "att".to_string()],
            allowed_regions: vec!["NA".to_string(), "EU".to_string()],
            blocked_project_ids: vec!["SIM_MOTO_TMO".to_string()],
        };
        let registry = signed_test_registry(vec![moto]);

        // Absent ro.boot.hwc/fastboot.hwc must fail closed when allowed_regions is configured (P1-1).
        let absent_region = sim_profile();
        let absent_verdict = super::evaluate(&absent_region, &registry);
        assert_eq!(absent_verdict.kind_label(), "UnknownDevice");
        assert!(absent_verdict.reason().contains("Hardware region"));

        let mut vzw_profile = sim_profile();
        vzw_profile
            .properties
            .insert("ro.carrier".to_string(), "VZW".to_string());
        let vzw_verdict = super::evaluate(&vzw_profile, &registry);
        assert_eq!(vzw_verdict.kind_label(), "UnlockBlocked");

        let mut bad_region = sim_profile();
        bad_region
            .properties
            .insert("ro.boot.hwc".to_string(), "CN".to_string());
        let region_verdict = super::evaluate(&bad_region, &registry);
        assert_eq!(region_verdict.kind_label(), "UnknownDevice");

        let mut locked_ability = sim_profile();
        locked_ability.bootloader_unlocked = Some(false);
        locked_ability
            .properties
            .insert("ro.boot.hwc".to_string(), "NA".to_string());
        locked_ability
            .properties
            .insert("fastboot.unlock_ability".to_string(), "0".to_string());
        let ability_verdict = super::evaluate(&locked_ability, &registry);
        assert_eq!(ability_verdict.kind_label(), "UnlockBlocked");

        let mut ok_profile = sim_profile();
        ok_profile
            .properties
            .insert("ro.carrier".to_string(), "retus".to_string());
        ok_profile
            .properties
            .insert("ro.boot.hwc".to_string(), "NA".to_string());
        let ok_assess = super::assess(&ok_profile, &registry);
        assert_eq!(ok_assess.verdict_kind, "Supported");
        assert_eq!(ok_assess.device_family, DeviceFamily::Motorola);
        assert_eq!(
            ok_assess.unlock_method,
            BootloaderUnlockMethod::MotorolaOemUnlockKey
        );

        let mut fastboot_hw_rev_mismatch = ok_profile;
        fastboot_hw_rev_mismatch
            .properties
            .insert("fastboot.hw-revision".to_string(), "WRONG-SKU".to_string());
        let fb_sku_verdict = super::evaluate(&fastboot_hw_rev_mismatch, &registry);
        assert_eq!(fb_sku_verdict.kind_label(), "UnknownDevice");
    }

    #[test]
    fn custom_key_override_trust_policy_behavior() {
        let signer = registry::EphemeralSigningKey::from_seed([0x66; 32]);
        let recipe = registry::DeviceRecipe {
            codename: "sim-device".to_string(),
            models: vec!["RomPilot Sim Phone".to_string()],
            skus: vec!["SIM-01".to_string()],
            roms: vec![registry::RomEntry {
                project: "SimOS".to_string(),
                version: "1.0".to_string(),
                sha256: "a".repeat(64),
                min_anti_rollback: None,
                archive_filename: None,
                archive_bytes: None,
                boot_partitions: Vec::new(),
            }],
            actions: vec![registry::RecipeActionKind::FlashPartition],
            unlock_policy: registry::UnlockPolicy::Allowed,
            stock_restore: None,
            family: registry::DeviceFamily::Pixel,
            unlock_method: registry::BootloaderUnlockMethod::FastbootFlashingUnlock,
            variant_constraints: registry::VariantConstraints::default(),
            hardware_attestation: registry::HardwareAttestation::default(),
            format_version: None,
        };
        let bundle = registry::SignedRegistryBundle::sign_with(
            "dev-override-key",
            "2026-12-15T00:00:00Z",
            &[recipe],
            &signer,
        )
        .expect("bundle signs");
        let policy = registry::RegistryTrustPolicy {
            allow_unpinned_custom_key: true,
            current_time_utc: Some("2026-12-15T01:00:00Z".to_string()),
            ..registry::RegistryTrustPolicy::default()
        };
        let res = registry::Registry::from_signed_bundle_with_policy(
            &bundle.to_pretty_json().expect("json"),
            Some(&signer.verifying_key().to_hex()),
            &policy,
        );

        #[cfg(not(feature = "dev-key-override"))]
        {
            assert!(matches!(
                res,
                Err(registry::RegistryError::UntrustedKey(ref kid)) if kid == "dev-override-key"
            ));
        }

        #[cfg(feature = "dev-key-override")]
        {
            let (override_reg, tier) = res.expect("dev-key-override parses bundle");
            assert_eq!(tier, registry::TrustTier::CustomKeyUnpinned);

            let assessment = super::assess(&sim_profile(), &override_reg);
            assert_eq!(assessment.verdict_kind, "Unverified");
            assert!(!assessment.registry_verified);
            assert!(matches!(
                assessment.verdict,
                super::Verdict::Unverified { .. }
            ));
        }
    }

    #[test]
    fn brand_policy_fallback_emits_unlock_blocked_or_needs_prerequisite_while_empty_fails_closed() {
        use registry::{BrandPolicyStatus, BrandProvenance, BrandUnlockPolicy};

        let policies = vec![
            BrandUnlockPolicy {
                format_version: Some("1.0.0".to_string()),
                brand: "huawei".to_string(),
                display_name: "Huawei".to_string(),
                aliases: Vec::new(),
                status: BrandPolicyStatus::Discontinued,
                unlock_method: "none".to_string(),
                summary: "Huawei permanently discontinued official bootloader unlock codes in 2018 (S10).".to_string(),
                os_scope: None,
                carrier_restrictions: Vec::new(),
                prerequisites: Vec::new(),
                notes: String::new(),
                provenance: vec![BrandProvenance {
                    source_url: "https://consumer.huawei.com/en/community/details/Unlock-HUAWEI-bootloader/topicId-153194/".to_string(),
                    retrieved_at: "2026-12-18".to_string(),
                    fact: None,
                    retrieval_note: None,
                }],
            },
            BrandUnlockPolicy {
                format_version: Some("1.0.0".to_string()),
                brand: "vivo".to_string(),
                display_name: "vivo".to_string(),
                aliases: vec!["iQOO".to_string()],
                status: BrandPolicyStatus::NeverSupported,
                unlock_method: "none".to_string(),
                summary: "vivo maintains a closed bootloader with no official unlock program (S10).".to_string(),
                os_scope: None,
                carrier_restrictions: Vec::new(),
                prerequisites: Vec::new(),
                notes: String::new(),
                provenance: vec![BrandProvenance {
                    source_url: "https://www.vivo.com/en/support".to_string(),
                    retrieved_at: "2026-12-18".to_string(),
                    fact: None,
                    retrieval_note: None,
                }],
            },
            BrandUnlockPolicy {
                format_version: Some("1.0.0".to_string()),
                brand: "xiaomi".to_string(),
                display_name: "Xiaomi".to_string(),
                aliases: vec!["Redmi".to_string(), "POCO".to_string()],
                status: BrandPolicyStatus::RestrictedApproval,
                unlock_method: "xiaomi_community_approval".to_string(),
                summary: "Requires Xiaomi Community Global approval and Mi Account age/SIM binding.".to_string(),
                os_scope: Some("HyperOS (Global)".to_string()),
                carrier_restrictions: vec!["china_mainland_locked_variants".to_string()],
                prerequisites: vec![
                    "Apply for bootloader unlock permission in Xiaomi Community (Global).".to_string(),
                ],
                notes: String::new(),
                provenance: vec![BrandProvenance {
                    source_url: "https://trust.mi.com/".to_string(),
                    retrieved_at: "2026-12-18".to_string(),
                    fact: None,
                    retrieval_note: None,
                }],
            },
            BrandUnlockPolicy {
                format_version: Some("1.0.0".to_string()),
                brand: "google".to_string(),
                display_name: "Google Pixel".to_string(),
                aliases: Vec::new(),
                status: BrandPolicyStatus::Allowed,
                unlock_method: "fastboot_flashing_unlock".to_string(),
                summary: "Carrier-free Pixel units support standard fastboot flashing unlock.".to_string(),
                os_scope: None,
                carrier_restrictions: vec!["verizon".to_string()],
                prerequisites: Vec::new(),
                notes: String::new(),
                provenance: vec![BrandProvenance {
                    source_url: "https://support.google.com/pixelphone/answer/7158570?hl=en".to_string(),
                    retrieved_at: "2026-12-18".to_string(),
                    fact: None,
                    retrieval_note: None,
                }],
            },
        ];

        // Standard assess(profile, &Registry::empty()) MUST remain fail-closed UnknownDevice.
        let mut huawei = sim_profile();
        huawei.codename = "lya-l29".to_string();
        huawei.model = "LYA-L29".to_string();
        huawei.sku = None;
        huawei
            .properties
            .insert("ro.product.brand".to_string(), "HUAWEI".to_string());
        let plain_assess = super::assess(&huawei, &Registry::empty());
        assert_eq!(plain_assess.verdict_kind, "UnknownDevice");
        assert!(!plain_assess.registry_verified);

        // Discontinued (matched via ro.product.brand case-insensitively) -> UnlockBlocked
        let verified_reg =
            signed_test_registry(vec![sim_recipe(Some(1), true, UnlockPolicy::Allowed)]);
        let huawei_assess = super::assess_with_brands(&huawei, &verified_reg, &policies);
        assert_eq!(huawei_assess.verdict_kind, "UnlockBlocked");
        assert!(huawei_assess.why_summary.contains("discontinued"));

        // NeverSupported (matched via ro.product.manufacturer / alias) -> UnlockBlocked even with empty registry
        let mut iqoo = sim_profile();
        iqoo.codename = "v2309a".to_string();
        iqoo.model = "V2309A".to_string();
        iqoo.sku = None;
        iqoo.properties
            .insert("ro.product.manufacturer".to_string(), "iqoo".to_string());
        let iqoo_assess = super::assess_with_brands(&iqoo, &Registry::empty(), &policies);
        assert_eq!(iqoo_assess.verdict_kind, "UnlockBlocked");
        assert!(!iqoo_assess.registry_verified);

        // RestrictedApproval -> NeedsPrerequisite with structured prerequisites
        let mut redmi = sim_profile();
        redmi.codename = "marble".to_string();
        redmi.model = "23049PCD8G".to_string();
        redmi.sku = None;
        redmi.bootloader_unlocked = Some(false);
        redmi
            .properties
            .insert("ro.product.brand".to_string(), "Redmi".to_string());
        let xiaomi_verdict = super::evaluate_with_brands(&redmi, &verified_reg, &policies);
        assert_eq!(xiaomi_verdict.kind_label(), "NeedsPrerequisite");
        if let Verdict::NeedsPrerequisite { prerequisites, .. } = xiaomi_verdict {
            assert!(prerequisites.iter().any(|p| p.contains("Xiaomi Community")));
        } else {
            panic!("expected NeedsPrerequisite for Xiaomi");
        }

        // Allowed brand without a verified device recipe MUST stay UnknownDevice (never Supported).
        let mut unknown_pixel = sim_profile();
        unknown_pixel.codename = "lynx".to_string();
        unknown_pixel.model = "Pixel 7a".to_string();
        unknown_pixel.sku = None;
        unknown_pixel
            .properties
            .insert("ro.product.brand".to_string(), "Google".to_string());
        let pixel_assess = super::assess_with_brands(&unknown_pixel, &verified_reg, &policies);
        assert_eq!(pixel_assess.verdict_kind, "UnknownDevice");

        // Known recipe with mismatched SKU must remain UnknownDevice (S2 takes precedence).
        let mut mismatched_sim = sim_profile();
        mismatched_sim.sku = Some("WRONG-SKU".to_string());
        mismatched_sim
            .properties
            .insert("ro.product.brand".to_string(), "Xiaomi".to_string());
        let mismatch_verdict =
            super::evaluate_with_brands(&mismatched_sim, &verified_reg, &policies);
        assert_eq!(mismatch_verdict.kind_label(), "UnknownDevice");
    }

    #[test]
    fn xiaomi_and_oneplus_fastboot_oem_unlock_emit_accurate_verdicts() {
        let mut xiaomi = sim_recipe(
            Some(1),
            true,
            UnlockPolicy::RequiresVendorApproval {
                reason: "Xiaomi Community Global approval and Mi Unlock Tool required.".to_string(),
            },
        );
        xiaomi.codename = "marble".to_string();
        xiaomi.models = vec!["23049PCD8G".to_string()];
        xiaomi.skus = vec!["MARBLE-GL".to_string()];
        xiaomi.family = DeviceFamily::Xiaomi;
        xiaomi.unlock_method = BootloaderUnlockMethod::XiaomiCommunityApproval;

        let mut oneplus = sim_recipe(Some(1), true, UnlockPolicy::Allowed);
        oneplus.codename = "kebab".to_string();
        oneplus.models = vec!["KB2005".to_string()];
        oneplus.skus = Vec::new();
        oneplus.family = DeviceFamily::OnePlusGlobal;
        oneplus.unlock_method = BootloaderUnlockMethod::FastbootOemUnlock;

        let registry = signed_test_registry(vec![xiaomi, oneplus]);

        // Locked Xiaomi -> NeedsPrerequisite mentioning Xiaomi Community & Mi Unlock Tool
        let mut xi_locked = sim_profile();
        xi_locked.codename = "marble".to_string();
        xi_locked.model = "23049PCD8G".to_string();
        xi_locked.sku = Some("MARBLE-GL".to_string());
        xi_locked.bootloader_unlocked = Some(false);
        let xi_locked_assess = super::assess(&xi_locked, &registry);
        assert_eq!(xi_locked_assess.verdict_kind, "NeedsPrerequisite");
        assert_eq!(xi_locked_assess.device_family, DeviceFamily::Xiaomi);
        assert_eq!(
            xi_locked_assess.unlock_method,
            BootloaderUnlockMethod::XiaomiCommunityApproval
        );
        assert!(xi_locked_assess.why_summary.contains("Xiaomi Community"));
        assert!(xi_locked_assess.why_summary.contains("Mi Unlock Tool"));
        assert!(xi_locked_assess
            .verdict
            .evidence()
            .iter()
            .any(|e| e.key == "unlock_method" && e.value == "xiaomi_community_approval"));

        // Pre-unlocked Xiaomi -> Supported
        xi_locked.bootloader_unlocked = Some(true);
        let xi_unlocked_assess = super::assess(&xi_locked, &registry);
        assert_eq!(xi_unlocked_assess.verdict_kind, "Supported");
        assert_eq!(xi_unlocked_assess.device_family, DeviceFamily::Xiaomi);
        assert_eq!(
            xi_unlocked_assess.unlock_method,
            BootloaderUnlockMethod::XiaomiCommunityApproval
        );

        // Locked OnePlus Global (FastbootOemUnlock) -> NeedsPrerequisite mentioning fastboot oem unlock & copy-partitions
        let mut op_locked = sim_profile();
        op_locked.codename = "kebab".to_string();
        op_locked.model = "KB2005".to_string();
        op_locked.sku = None;
        op_locked.bootloader_unlocked = Some(false);
        let op_locked_assess = super::assess(&op_locked, &registry);
        assert_eq!(op_locked_assess.verdict_kind, "NeedsPrerequisite");
        assert_eq!(op_locked_assess.device_family, DeviceFamily::OnePlusGlobal);
        assert_eq!(
            op_locked_assess.unlock_method,
            BootloaderUnlockMethod::FastbootOemUnlock
        );
        assert!(op_locked_assess.why_summary.contains("fastboot oem unlock"));
        assert!(op_locked_assess.why_summary.contains("copy-partitions"));

        // Unlocked OnePlus Global -> Supported
        op_locked.bootloader_unlocked = Some(true);
        let op_unlocked_assess = super::assess(&op_locked, &registry);
        assert_eq!(op_unlocked_assess.verdict_kind, "Supported");
        assert_eq!(
            op_unlocked_assess.unlock_method,
            BootloaderUnlockMethod::FastbootOemUnlock
        );
    }

    #[test]
    fn bundled_brand_policies_handle_samsung_os_scope_realme_approval_and_never_return_supported() {
        let bundled = registry::bundled_brand_unlock_policies();
        let verified_reg =
            signed_test_registry(vec![sim_recipe(Some(1), true, UnlockPolicy::Allowed)]);

        // (a) Samsung Android 14 (gta7lite / SM-T225) must NOT falsely emit One UI 8+ UnlockBlocked;
        //     instead falls through to UnknownDevice with brand provenance evidence attached.
        let mut gta7lite = sim_profile();
        gta7lite.codename = "gta7lite".to_string();
        gta7lite.model = "SM-T225".to_string();
        gta7lite.sku = None;
        gta7lite.android_version = Some("14".to_string());
        gta7lite
            .properties
            .insert("ro.product.brand".to_string(), "samsung".to_string());
        gta7lite
            .properties
            .insert("ro.product.manufacturer".to_string(), "samsung".to_string());

        let gta7_assess = super::assess_with_brands(&gta7lite, &verified_reg, &bundled);
        assert_eq!(gta7_assess.verdict_kind, "UnknownDevice");
        assert!(gta7_assess
            .verdict
            .evidence()
            .iter()
            .any(|e| e.source == "brand_policy" && e.key == "provenance"));
        assert!(gta7_assess
            .verdict
            .evidence()
            .iter()
            .any(|e| e.source == "brand_policy" && e.key == "os_scope_note"));

        // Unknown/unreadable Android version under OS-scoped Samsung policy stays fail-closed UnknownDevice.
        let mut samsung_unknown_os = gta7lite.clone();
        samsung_unknown_os.android_version = None;
        let unknown_os_assess =
            super::assess_with_brands(&samsung_unknown_os, &verified_reg, &bundled);
        assert_eq!(unknown_os_assess.verdict_kind, "UnknownDevice");
        assert!(unknown_os_assess
            .verdict
            .evidence()
            .iter()
            .any(|e| e.source == "brand_policy" && e.key == "os_scope_note"));

        // (b) Samsung Android 16+ emits UnlockBlocked as expected under One UI 8+ / Android 16+.
        let mut samsung_a16 = gta7lite;
        samsung_a16.android_version = Some("16".to_string());
        let a16_assess = super::assess_with_brands(&samsung_a16, &verified_reg, &bundled);
        assert_eq!(a16_assess.verdict_kind, "UnlockBlocked");
        assert!(a16_assess.why_summary.contains("One UI 8+"));

        // (c) realme (RMX5030, Android 16) returns NeedsPrerequisite with In-Depth Test APK / S10 guidance.
        let mut rmx5030 = sim_profile();
        rmx5030.codename = "RMX5030".to_string();
        rmx5030.model = "realme NARZO 70 Turbo".to_string();
        rmx5030.sku = None;
        rmx5030.android_version = Some("16".to_string());
        rmx5030.bootloader_unlocked = None;
        rmx5030
            .properties
            .insert("ro.product.manufacturer".to_string(), "realme".to_string());
        let rmx_assess = super::assess_with_brands(&rmx5030, &Registry::empty(), &bundled);
        assert_eq!(rmx_assess.verdict_kind, "NeedsPrerequisite");
        assert!(rmx_assess
            .prerequisites
            .iter()
            .any(|p| p.contains("In-Depth Test")));
        assert!(rmx_assess
            .prerequisites
            .iter()
            .any(|p| p.contains("S1, S2")));

        // No bundled brand policy fallback can ever return Verdict::Supported.
        for policy in &bundled {
            let mut probe_dev = sim_profile();
            probe_dev.codename = format!("unlisted-{}", policy.brand);
            probe_dev.model = format!("Unlisted {}", policy.display_name);
            probe_dev.sku = None;
            probe_dev.android_version = Some("16".to_string());
            probe_dev
                .properties
                .insert("ro.product.brand".to_string(), policy.brand.clone());
            let assessment = super::assess_with_brands(&probe_dev, &verified_reg, &bundled);
            assert_ne!(
                assessment.verdict_kind, "Supported",
                "brand policy '{}' must never yield Supported",
                policy.brand
            );
            assert!(!assessment.is_guided_flash_eligible());
        }
    }

    #[test]
    fn oracle_assessment_is_guided_flash_eligible_separates_tier_a_from_tier_b() {
        // Default HardwareAttestation (hardware_attested=false, experimental=true): Tier B only.
        let unattested_reg =
            signed_test_registry(vec![sim_recipe(Some(2), true, UnlockPolicy::Allowed)]);
        let tier_b = super::assess(&sim_profile(), &unattested_reg);
        assert_eq!(tier_b.verdict_kind, "Supported");
        assert!(!tier_b.hardware_attested);
        assert!(tier_b.experimental);
        assert!(!tier_b.is_guided_flash_eligible());

        // Tier A attested recipe: Supported + registry_verified + hardware_attested + !experimental.
        let mut attested_recipe = sim_recipe(Some(2), true, UnlockPolicy::Allowed);
        attested_recipe.hardware_attestation = HardwareAttestation {
            hardware_attested: true,
            tested_units: 2,
            experimental: false,
            notes: "Verified on physical units https://example.com/report (2026-12-20)."
                .to_string(),
        };
        let attested_reg = signed_test_registry(vec![attested_recipe]);
        let tier_a = super::assess(&sim_profile(), &attested_reg);
        assert_eq!(tier_a.verdict_kind, "Supported");
        assert!(tier_a.registry_verified);
        assert!(tier_a.hardware_attested);
        assert!(!tier_a.experimental);
        assert!(tier_a.is_guided_flash_eligible());

        // Even an attested recipe is NOT guided-flash-eligible if prerequisites are unmet.
        let mut locked = sim_profile();
        locked.bootloader_unlocked = Some(false);
        let locked_assess = super::assess(&locked, &attested_reg);
        assert_eq!(locked_assess.verdict_kind, "NeedsPrerequisite");
        assert!(!locked_assess.is_guided_flash_eligible());
    }
}
