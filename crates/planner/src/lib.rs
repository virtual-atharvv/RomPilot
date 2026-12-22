#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

use inspect::{ArtifactKind, InspectionReport, TrustLevel};
use probe::DeviceProfile;
use registry::{
    is_critical_partition_s8, DeviceRecipe, RecipeActionKind, RomEntry, StockRestoreSpec,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use thiserror::Error;
use verdict::{OracleAssessment, Verdict};

/// Plain-language data-erasure consent statement required before destructive planning (S12).
pub const ERASURE_CONSENT_STATEMENT: &str =
    "I understand that unlocking the bootloader and flashing a custom ROM erases all apps, settings, and user files on this phone, and that RomPilot backs up media/shared files only.";

/// Typed confirmation phrase required to opt into the Expert lane for an `L1 Fits, unknown origin` file (D-011).
pub const EXPERT_LANE_CONFIRMATION_PHRASE: &str = "I ACCEPT UNVERIFIED ROM RISK";

/// Typed action carried by a [`PlanStep`]; never contains shell commands (S11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlanAction {
    VerifyPreflight,
    RequireUserUnlockConfirm,
    VerifyStockRestore,
    FlashVerifiedRom,
    VerifyBoot,
}

/// Single safety-gated step inside a [`FlashPlan`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanStep {
    pub id: String,
    pub action: PlanAction,
    pub preconditions: Vec<String>,
    pub postcondition: String,
    pub on_failure: String,
    pub needs_user: bool,
    pub destructive: bool,
    pub interrupt_safe: bool,
}

/// Ordered flashing plan generated only after a `Supported` [`Verdict`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlashPlan {
    pub codename: String,
    pub steps: Vec<PlanStep>,
}

/// Errors returned when a plan cannot be safely constructed.
#[derive(Debug, Error)]
pub enum PlannerError {
    #[error("cannot build flash plan for verdict '{verdict_kind}'")]
    NotSupported { verdict_kind: String },
    #[error("cannot build flash plan without a signature-verified registry")]
    UnverifiedRegistry,
    #[error("explicit plain-language data erasure consent is required before planning (S12)")]
    ConsentRequired,
    #[error("battery below 60% minimum threshold for safe flashing (S5)")]
    InsufficientBattery,
    #[error("missing or invalid SHA-256 digest for {0}")]
    InvalidArtifactDigest(&'static str),
    #[error("trust level '{trust_label}' cannot be used in guided installs (invariant S3, D-011)")]
    TrustLevelBlocked { trust_label: String },
    #[error("plan safety invariant violated: {0}")]
    InvariantViolation(String),
}

/// Builds a safety-gated [`FlashPlan`] when `verdict` is [`Verdict::Supported`].
pub fn build_plan(profile: &DeviceProfile, verdict: &Verdict) -> Result<FlashPlan, PlannerError> {
    if !matches!(verdict, Verdict::Supported { .. }) {
        return Err(PlannerError::NotSupported {
            verdict_kind: verdict.kind_label().to_string(),
        });
    }

    let mut steps = vec![
        PlanStep {
            id: "preflight".to_string(),
            action: PlanAction::VerifyPreflight,
            preconditions: vec![
                "USB connection is active".to_string(),
                "Battery level is at least 60%".to_string(),
                "Host disk space is sufficient for stock and ROM images".to_string(),
            ],
            postcondition: "Preflight invariants and device identity confirmed".to_string(),
            on_failure: "Abort plan without altering device state".to_string(),
            needs_user: false,
            destructive: false,
            interrupt_safe: true,
        },
        PlanStep {
            id: "verify-stock-restore".to_string(),
            action: PlanAction::VerifyStockRestore,
            preconditions: vec!["Preflight checks passed".to_string()],
            postcondition: "Verified stock restore image SHA-256 confirmed on disk".to_string(),
            on_failure: "Abort before any destructive step".to_string(),
            needs_user: false,
            destructive: false,
            interrupt_safe: true,
        },
    ];

    if profile.bootloader_unlocked != Some(true) {
        steps.push(PlanStep {
            id: "unlock-confirm".to_string(),
            action: PlanAction::RequireUserUnlockConfirm,
            preconditions: vec![
                "Verified stock restore image present on disk".to_string(),
                "Explicit plain-language data erasure consent recorded".to_string(),
            ],
            postcondition: "Bootloader unlock confirmed on device by user".to_string(),
            on_failure: "Stop plan with bootloader unchanged".to_string(),
            needs_user: true,
            destructive: true,
            interrupt_safe: false,
        });
    }

    steps.push(PlanStep {
        id: "flash-verified-rom".to_string(),
        action: PlanAction::FlashVerifiedRom,
        preconditions: vec![
            "Verified stock restore image present on disk".to_string(),
            "ROM archive SHA-256 matches signed registry entry".to_string(),
            "Explicit plain-language data erasure consent recorded".to_string(),
        ],
        postcondition: "Verified ROM partitions written and checksum verified".to_string(),
        on_failure: "Recover device to verified stock restore image".to_string(),
        needs_user: true,
        destructive: true,
        interrupt_safe: false,
    });

    steps.push(PlanStep {
        id: "verify-boot".to_string(),
        action: PlanAction::VerifyBoot,
        preconditions: vec!["Verified ROM partitions flashed cleanly".to_string()],
        postcondition: "Device boots cleanly into newly installed ROM".to_string(),
        on_failure: "Return to bootloader and run stock recovery".to_string(),
        needs_user: false,
        destructive: false,
        interrupt_safe: true,
    });

    let plan = FlashPlan {
        codename: profile.codename.clone(),
        steps,
    };
    validate_plan_invariants(&plan)?;
    Ok(plan)
}

/// Enforces invariant S3 (D-011): guided installs only accept `L3Verified` or `L2SourceMatched`.
pub fn ensure_guided_trust_level(trust: TrustLevel) -> Result<(), PlannerError> {
    if trust.may_flash_guided() {
        Ok(())
    } else {
        Err(PlannerError::TrustLevelBlocked {
            trust_label: trust.label().to_string(),
        })
    }
}

/// Validates the ADR 0016 GSI expert-lane planning gate (Proposal §2, pre-M5).
///
/// Pure planning checks only — passing this gate does **not** authorize execution: the
/// executor still refuses every `GsiZip` until the M5 hardware gates pass (ADR 0016).
/// Requires a Treble-confirmed profile, `L1` trust, unlocked bootloader, ≥60% battery,
/// the exact expert typed confirmation, a valid stock-restore spec (S4), and requested
/// partitions limited to `system`/`vbmeta` (slot variants included).
pub fn validate_gsi_expert_plan(
    profile: &DeviceProfile,
    report: &InspectionReport,
    stock_spec: &StockRestoreSpec,
    typed_confirmation: &str,
    requested_partitions: &[String],
) -> Result<(), PlannerError> {
    if report.artifact_kind != ArtifactKind::GsiZip {
        return Err(PlannerError::InvariantViolation(
            "GSI expert plan requires a GsiZip inspection report (ADR 0016)".to_string(),
        ));
    }
    if report.trust_level != TrustLevel::L1FitsUnknownOrigin {
        return Err(PlannerError::TrustLevelBlocked {
            trust_label: report.trust_level.label().to_string(),
        });
    }
    let treble = profile
        .properties
        .get("ro.treble.enabled")
        .is_some_and(|v| v.trim().eq_ignore_ascii_case("true"));
    if !treble {
        return Err(PlannerError::InvariantViolation(
            "GSI expert plan requires a Treble-capable device (ro.treble.enabled=true)".to_string(),
        ));
    }
    if profile.bootloader_unlocked != Some(true) {
        return Err(PlannerError::InvariantViolation(
            "GSI expert plan requires the bootloader to already be unlocked by the user"
                .to_string(),
        ));
    }
    if !matches!(profile.battery_percent, Some(pct) if pct >= 60) {
        return Err(PlannerError::InsufficientBattery);
    }
    if typed_confirmation.trim() != EXPERT_LANE_CONFIRMATION_PHRASE {
        return Err(PlannerError::ConsentRequired);
    }
    if requested_partitions.is_empty() {
        return Err(PlannerError::InvariantViolation(
            "GSI expert plan must request at least the system partition".to_string(),
        ));
    }
    const GSI_ALLOWED_PARTITIONS: &[&str] = &[
        "system", "system_a", "system_b", "vbmeta", "vbmeta_a", "vbmeta_b",
    ];
    for part in requested_partitions {
        let lower = part.trim().to_ascii_lowercase();
        if !GSI_ALLOWED_PARTITIONS.contains(&lower.as_str()) {
            return Err(PlannerError::InvariantViolation(format!(
                "GSI expert plan allows only system/vbmeta partitions, got '{part}' (ADR 0016)"
            )));
        }
    }
    stock_spec.validate().map_err(|err| {
        PlannerError::InvariantViolation(format!("verified stock restore spec invalid (S4): {err}"))
    })?;
    Ok(())
}

/// Enforces Rule R4 and `roadmap.md` §7 Tier A physical hardware attestation before
/// authorizing a production guided install.
///
/// Experimental or unattested Tier B recipes (`experimental == true`,
/// `hardware_attested == false`, or `tested_units == 0`) remain eligible for `crates/sim`
/// dry-run rehearsals and `--features test-flash` M5 reference-device test builds via
/// [`build_verified_plan`] / [`build_verified_plan_for_trust`], but cannot authorize a
/// production guided install.
pub fn ensure_production_attested_recipe(recipe: &DeviceRecipe) -> Result<(), PlannerError> {
    let att = &recipe.hardware_attestation;
    if !att.experimental && att.hardware_attested && att.tested_units >= 1 {
        Ok(())
    } else {
        Err(PlannerError::InvariantViolation(format!(
            "R4: experimental or unattested recipe cannot authorize a production guided install (codename='{}', experimental={}, hardware_attested={}, tested_units={})",
            recipe.codename, att.experimental, att.hardware_attested, att.tested_units
        )))
    }
}

/// Builds a [`FlashPlan`] after checking Oracle verification, S3/S4 digests, S5 battery, and S12 consent.
///
/// Permits Tier B (`experimental`) recipes for `crates/sim` dry-run rehearsals and M5 test-build
/// validation. Production guided installs must use [`build_production_attested_plan_for_trust`]
/// to enforce strict Rule R4 / §7 Tier A hardware attestation.
pub fn build_verified_plan(
    profile: &DeviceProfile,
    assessment: &OracleAssessment,
    stock_sha256: &str,
    rom_sha256: &str,
    erasure_consent_granted: bool,
) -> Result<FlashPlan, PlannerError> {
    build_verified_plan_for_trust(
        profile,
        assessment,
        stock_sha256,
        rom_sha256,
        TrustLevel::L3Verified,
        erasure_consent_granted,
    )
}

/// Builds a [`FlashPlan`] under amended invariant S3 (D-011), refusing `L0` and `L1` in guided mode.
///
/// Permits Tier B (`experimental`) recipes for `crates/sim` dry-run rehearsals and M5 test-build
/// validation. Production guided installs must use [`build_production_attested_plan_for_trust`]
/// to enforce strict Rule R4 / §7 Tier A hardware attestation.
pub fn build_verified_plan_for_trust(
    profile: &DeviceProfile,
    assessment: &OracleAssessment,
    stock_sha256: &str,
    rom_sha256: &str,
    artifact_trust: TrustLevel,
    erasure_consent_granted: bool,
) -> Result<FlashPlan, PlannerError> {
    ensure_guided_trust_level(artifact_trust)?;

    if !assessment.registry_verified {
        return Err(PlannerError::UnverifiedRegistry);
    }
    if !matches!(assessment.verdict, Verdict::Supported { .. }) {
        return Err(PlannerError::NotSupported {
            verdict_kind: assessment.verdict_kind.clone(),
        });
    }
    if !erasure_consent_granted {
        return Err(PlannerError::ConsentRequired);
    }
    if !matches!(profile.battery_percent, Some(pct) if pct >= 60) {
        return Err(PlannerError::InsufficientBattery);
    }
    if !is_valid_sha256(stock_sha256) {
        return Err(PlannerError::InvalidArtifactDigest("stock restore image"));
    }
    if !is_valid_sha256(rom_sha256) {
        return Err(PlannerError::InvalidArtifactDigest("ROM archive"));
    }

    let Some(recipe) = &assessment.matched_recipe else {
        return Err(PlannerError::UnverifiedRegistry);
    };

    let selected_rom = if artifact_trust == TrustLevel::L3Verified {
        let Some(selected) = recipe.roms.iter().find(|rom| rom.sha256 == rom_sha256) else {
            return Err(PlannerError::InvalidArtifactDigest(
                "ROM archive not listed in matched signed recipe",
            ));
        };
        if let Some(req_arb) = selected.min_anti_rollback {
            check_min_anti_rollback(profile.anti_rollback_index, req_arb, "selected ROM (S6)")?;
        }
        Some(selected)
    } else {
        None
    };

    validate_recipe_for_planning(recipe, selected_rom)?;

    if let Some(stock) = &recipe.stock_restore {
        if let Some(stock_arb) = stock.min_anti_rollback {
            check_min_anti_rollback(
                profile.anti_rollback_index,
                stock_arb,
                "stock restore (S4, S6)",
            )?;
        }
    }
    if !recipe.actions.contains(&RecipeActionKind::FlashPartition) {
        return Err(PlannerError::InvariantViolation(
            "matched recipe does not permit FlashPartition action".to_string(),
        ));
    }

    build_plan(profile, &assessment.verdict)
}

/// Builds a strict Rule R4 / §7 Tier A [`FlashPlan`] for production guided installs.
///
/// Refuses unverified registries, non-`Supported` verdicts, and any recipe failing
/// [`ensure_production_attested_recipe`] (`!experimental && hardware_attested && tested_units >= 1`)
/// before delegating to [`build_verified_plan_for_trust`].
pub fn build_production_attested_plan_for_trust(
    profile: &DeviceProfile,
    assessment: &OracleAssessment,
    stock_sha256: &str,
    rom_sha256: &str,
    artifact_trust: TrustLevel,
    erasure_consent_granted: bool,
) -> Result<FlashPlan, PlannerError> {
    ensure_guided_trust_level(artifact_trust)?;

    if !assessment.registry_verified {
        return Err(PlannerError::UnverifiedRegistry);
    }
    if !matches!(assessment.verdict, Verdict::Supported { .. }) {
        return Err(PlannerError::NotSupported {
            verdict_kind: assessment.verdict_kind.clone(),
        });
    }
    let Some(recipe) = &assessment.matched_recipe else {
        return Err(PlannerError::UnverifiedRegistry);
    };
    ensure_production_attested_recipe(recipe)?;

    build_verified_plan_for_trust(
        profile,
        assessment,
        stock_sha256,
        rom_sha256,
        artifact_trust,
        erasure_consent_granted,
    )
}

fn check_min_anti_rollback(
    current_arb: Option<u64>,
    required_arb: u64,
    context: &str,
) -> Result<(), PlannerError> {
    match current_arb {
        Some(current) if current >= required_arb => Ok(()),
        Some(current) => Err(PlannerError::InvariantViolation(format!(
            "device anti-rollback index ({current}) is below {context} floor ({required_arb})"
        ))),
        None => Err(PlannerError::InvariantViolation(format!(
            "device anti-rollback index is unknown; {context} requires >= {required_arb}"
        ))),
    }
}

/// Rejects vendor flash script filenames/payloads and shell metacharacters/operators (S11).
pub fn validate_no_vendor_scripts_or_shell(context: &str, value: &str) -> Result<(), PlannerError> {
    if value.chars().any(|c| c == '\0' || c.is_control()) {
        return Err(PlannerError::InvariantViolation(format!(
            "{context} contains disallowed control characters (S11)"
        )));
    }
    if value
        .chars()
        .any(|c| matches!(c, ';' | '&' | '|' | '$' | '`' | '<' | '>' | '\\'))
    {
        return Err(PlannerError::InvariantViolation(format!(
            "{context} contains disallowed shell operator or metacharacter (S11)"
        )));
    }
    let lower = value.to_ascii_lowercase();
    if lower.contains("flash_all") || lower.contains("flash-all") {
        return Err(PlannerError::InvariantViolation(format!(
            "{context} references vendor flash-all script, which RomPilot never runs (S11)"
        )));
    }
    if ["/bin/sh", "/bin/bash", "cmd /c", "powershell"]
        .iter()
        .any(|needle| lower.contains(needle))
    {
        return Err(PlannerError::InvariantViolation(format!(
            "{context} references a shell interpreter payload (S11)"
        )));
    }
    for token in lower.split(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                '/' | '\\' | '"' | '\'' | ',' | ';' | '&' | '|' | '(' | ')' | '[' | ']'
            )
    }) {
        let trimmed = token.trim_end_matches(['.', ':', '!', '?']);
        if [".sh", ".bat", ".cmd", ".ps1"]
            .iter()
            .any(|ext| trimmed.ends_with(ext))
        {
            return Err(PlannerError::InvariantViolation(format!(
                "{context} references script payload '{trimmed}', which is forbidden (S11)"
            )));
        }
    }
    Ok(())
}

/// Rejects bootloader relocking instructions or commands per safety invariant S7.
pub fn validate_no_bootloader_relock(context: &str, value: &str) -> Result<(), PlannerError> {
    let normalized: String = value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    for forbidden in [
        "flashing lock",
        "flashing lock_critical",
        "oem lock",
        "relock",
    ] {
        if normalized.contains(forbidden) {
            return Err(PlannerError::InvariantViolation(format!(
                "{context} attempts bootloader relock ('{forbidden}'), violating invariant S7"
            )));
        }
    }
    Ok(())
}

/// Validates partition safety against S8 critical bootloader/radio/modem/dynamic exclusions.
pub fn validate_recipe_partition_s8(
    partition: &str,
    allow_critical_partition: bool,
) -> Result<(), PlannerError> {
    let trimmed = partition.trim();
    if trimmed.is_empty() {
        return Err(PlannerError::InvariantViolation(
            "partition name must not be empty".to_string(),
        ));
    }
    validate_no_vendor_scripts_or_shell("partition", trimmed)?;
    validate_no_bootloader_relock("partition", trimmed)?;
    if is_critical_partition_s8(trimmed) && !allow_critical_partition {
        return Err(PlannerError::InvariantViolation(format!(
            "S8: critical partition '{trimmed}' cannot be planned without reviewed allow_critical_partition=true"
        )));
    }
    Ok(())
}

/// Validates recipe archive filenames and partition lists before planning (`S7`, `S8`, `S11`).
pub fn validate_recipe_for_planning(
    recipe: &DeviceRecipe,
    selected_rom: Option<&RomEntry>,
) -> Result<(), PlannerError> {
    validate_no_vendor_scripts_or_shell("recipe.codename", &recipe.codename)?;
    validate_no_bootloader_relock("recipe.codename", &recipe.codename)?;

    if let Some(rom) = selected_rom {
        if let Some(archive_filename) = &rom.archive_filename {
            validate_no_vendor_scripts_or_shell("rom.archive_filename", archive_filename)?;
            validate_no_bootloader_relock("rom.archive_filename", archive_filename)?;
        }
        for part in &rom.boot_partitions {
            validate_recipe_partition_s8(&part.partition, part.allow_critical_partition)?;
            validate_no_vendor_scripts_or_shell(
                "rom.boot_partitions.image_filename",
                &part.image_filename,
            )?;
            validate_no_bootloader_relock(
                "rom.boot_partitions.image_filename",
                &part.image_filename,
            )?;
        }
    }

    if let Some(stock) = &recipe.stock_restore {
        for part in &stock.partitions {
            validate_recipe_partition_s8(&part.partition, part.allow_critical_partition)?;
            validate_no_vendor_scripts_or_shell(
                "stock_restore.partitions.image_filename",
                &part.image_filename,
            )?;
            validate_no_bootloader_relock(
                "stock_restore.partitions.image_filename",
                &part.image_filename,
            )?;
        }
    }

    Ok(())
}

/// Verifies structural and ordering safety invariants (S4, S5, S7, S8, S9, S11) on any [`FlashPlan`].
pub fn validate_plan_invariants(plan: &FlashPlan) -> Result<(), PlannerError> {
    if plan.codename.trim().is_empty() {
        return Err(PlannerError::InvariantViolation(
            "plan codename must not be empty".to_string(),
        ));
    }
    validate_no_vendor_scripts_or_shell("plan.codename", &plan.codename)?;
    validate_no_bootloader_relock("plan.codename", &plan.codename)?;
    if plan.steps.is_empty() {
        return Err(PlannerError::InvariantViolation(
            "plan must contain at least one step".to_string(),
        ));
    }

    let mut seen_ids = BTreeSet::new();
    let mut preflight_idx = None;
    let mut stock_idx = None;
    let mut first_destructive_idx = None;

    for (idx, step) in plan.steps.iter().enumerate() {
        if step.id.trim().is_empty() || !seen_ids.insert(step.id.as_str()) {
            return Err(PlannerError::InvariantViolation(format!(
                "duplicate or empty step id '{}'",
                step.id
            )));
        }
        if step.preconditions.is_empty()
            || step.preconditions.iter().any(|p| p.trim().is_empty())
            || step.postcondition.trim().is_empty()
            || step.on_failure.trim().is_empty()
        {
            return Err(PlannerError::InvariantViolation(format!(
                "step '{}' lacks complete preconditions/postcondition/recovery metadata",
                step.id
            )));
        }
        validate_no_vendor_scripts_or_shell("step.id", &step.id)?;
        validate_no_bootloader_relock("step.id", &step.id)?;
        validate_no_vendor_scripts_or_shell("step.postcondition", &step.postcondition)?;
        validate_no_bootloader_relock("step.postcondition", &step.postcondition)?;
        validate_no_vendor_scripts_or_shell("step.on_failure", &step.on_failure)?;
        validate_no_bootloader_relock("step.on_failure", &step.on_failure)?;
        for pre in &step.preconditions {
            validate_no_vendor_scripts_or_shell("step.precondition", pre)?;
            validate_no_bootloader_relock("step.precondition", pre)?;
        }
        if (step.action == PlanAction::FlashVerifiedRom || step.destructive) && step.interrupt_safe
        {
            return Err(PlannerError::InvariantViolation(format!(
                "destructive mid-write step '{}' ({:?}) cannot mark interrupt_safe=true",
                step.id, step.action
            )));
        }
        if step.action == PlanAction::VerifyPreflight && preflight_idx.is_none() {
            preflight_idx = Some(idx);
        }
        if step.action == PlanAction::VerifyStockRestore && stock_idx.is_none() {
            stock_idx = Some(idx);
        }
        if step.destructive && first_destructive_idx.is_none() {
            first_destructive_idx = Some(idx);
        }
    }

    if let Some(destructive_at) = first_destructive_idx {
        match preflight_idx {
            Some(pre) if pre < destructive_at => {}
            _ => {
                return Err(PlannerError::InvariantViolation(
                    "VerifyPreflight must precede the first destructive step (S5)".to_string(),
                ));
            }
        }
        match stock_idx {
            Some(stock) if stock < destructive_at => {}
            _ => {
                return Err(PlannerError::InvariantViolation(
                    "VerifyStockRestore must precede the first destructive step (S4)".to_string(),
                ));
            }
        }
    }

    Ok(())
}

fn is_valid_sha256(digest: &str) -> bool {
    digest.len() == 64
        && digest
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(test)]
mod tests {
    use super::{
        build_verified_plan, validate_gsi_expert_plan, validate_plan_invariants, PlanAction,
        PlannerError,
    };
    use probe::{DeviceProfile, TransportMode};
    use registry::{
        BootloaderUnlockMethod, DeviceFamily, DeviceRecipe, EphemeralSigningKey,
        HardwareAttestation, RecipeActionKind, Registry, RomEntry, SignedRegistryBundle,
        StockPartitionImage, StockRestoreSpec, UnlockPolicy, VariantConstraints,
    };
    use std::collections::BTreeMap;
    use verdict::{assess, EvidenceItem, Verdict};

    fn test_profile(unlocked: Option<bool>) -> DeviceProfile {
        DeviceProfile {
            codename: "sim-device".to_string(),
            model: "RomPilot Sim Phone".to_string(),
            sku: Some("SIM-01".to_string()),
            android_version: Some("16".to_string()),
            security_patch: Some("2026-10-05".to_string()),
            bootloader_unlocked: unlocked,
            battery_percent: Some(85),
            ab_slots: Some(true),
            anti_rollback_index: Some(2),
            transport_mode: TransportMode::UsbAdb,
            properties: BTreeMap::new(),
        }
    }

    #[test]
    fn build_plan_refuses_unknown_and_non_supported_verdicts() {
        let profile = test_profile(Some(false));
        let unknown = Verdict::UnknownDevice {
            reason: "unverified registry".to_string(),
            evidence: vec![EvidenceItem {
                source: "registry".to_string(),
                key: "signature_status".to_string(),
                value: "Unverified".to_string(),
            }],
        };

        let err = super::build_plan(&profile, &unknown).expect_err("UnknownDevice must be refused");
        assert!(matches!(
            err,
            PlannerError::NotSupported { ref verdict_kind } if verdict_kind == "UnknownDevice"
        ));

        let blocked = Verdict::UnlockBlocked {
            reason: "vendor blocked".to_string(),
            evidence: Vec::new(),
        };
        assert!(matches!(
            super::build_plan(&profile, &blocked),
            Err(PlannerError::NotSupported { .. })
        ));
    }

    #[test]
    fn build_plan_creates_ordered_steps_for_supported_verdict() {
        let profile = test_profile(Some(true));
        let supported = Verdict::Supported {
            evidence: Vec::new(),
        };

        let plan =
            super::build_plan(&profile, &supported).expect("Supported verdict should yield plan");
        assert_eq!(plan.codename, "sim-device");
        assert_eq!(plan.steps.len(), 4);
        assert_eq!(plan.steps[0].action, PlanAction::VerifyPreflight);
        assert_eq!(plan.steps[1].action, PlanAction::VerifyStockRestore);
        assert_eq!(plan.steps[2].action, PlanAction::FlashVerifiedRom);
        assert_eq!(plan.steps[3].action, PlanAction::VerifyBoot);
        assert!(validate_plan_invariants(&plan).is_ok());

        let locked_plan = super::build_plan(&test_profile(Some(false)), &supported)
            .expect("locked profile gets unlock-confirm step");
        assert_eq!(locked_plan.steps.len(), 5);
        assert_eq!(
            locked_plan.steps[2].action,
            PlanAction::RequireUserUnlockConfirm
        );
    }

    #[test]
    fn gsi_expert_plan_gate_enforces_adr0016_boundaries() {
        use inspect::{ArtifactKind, InspectRow, InspectionReport, TrustLevel};

        fn row(label: &str) -> InspectRow {
            InspectRow {
                label: label.to_string(),
                status: "ok".to_string(),
                detail: "ok".to_string(),
            }
        }
        fn report(kind: ArtifactKind, trust: TrustLevel) -> InspectionReport {
            InspectionReport {
                trust_level: trust,
                trust_label: trust.label().to_string(),
                headline: "test".to_string(),
                may_flash_guided: trust.may_flash_guided(),
                may_flash_expert_only: trust.may_flash_expert_only(),
                artifact_kind: kind,
                staged_sha256: "a".repeat(64),
                staged_bytes: 123,
                redacted_file_label: "<FILE>.zip".to_string(),
                device_row: row("Device"),
                firmware_row: row("Firmware"),
                rollback_row: row("Rollback"),
                origin_row: row("Origin"),
                not_checked_row: row("Not Checked"),
                malware_notice: inspect::MALWARE_DISCLAIMER.to_string(),
                expert_warning: Some(inspect::GSI_WARNING.to_string()),
                warnings: vec![inspect::GSI_WARNING.to_string()],
            }
        }
        let stock_spec = StockRestoreSpec {
            version: "stock-1".to_string(),
            min_anti_rollback: None,
            archive_sha256: "b".repeat(64),
            archive_bytes: 4096,
            target_slot: None,
            partitions: vec![StockPartitionImage {
                partition: "boot".to_string(),
                image_filename: "boot.img".to_string(),
                sha256: "c".repeat(64),
                bytes: 1024,
                allow_critical_partition: false,
            }],
        };
        let mut treble_profile = test_profile(Some(true));
        treble_profile
            .properties
            .insert("ro.treble.enabled".to_string(), "true".to_string());
        let gsi = report(ArtifactKind::GsiZip, TrustLevel::L1FitsUnknownOrigin);
        let phrase = super::EXPERT_LANE_CONFIRMATION_PHRASE;

        // Happy path: Treble + unlocked + battery + phrase + system/vbmeta only.
        assert!(validate_gsi_expert_plan(
            &treble_profile,
            &gsi,
            &stock_spec,
            phrase,
            &["system".to_string()],
        )
        .is_ok());
        assert!(validate_gsi_expert_plan(
            &treble_profile,
            &gsi,
            &stock_spec,
            phrase,
            &["system_a".to_string(), "vbmeta_a".to_string()],
        )
        .is_ok());

        // Non-GSI artifact kind is rejected even with everything else valid.
        let ota = report(ArtifactKind::OtaZip, TrustLevel::L1FitsUnknownOrigin);
        assert!(matches!(
            validate_gsi_expert_plan(
                &treble_profile,
                &ota,
                &stock_spec,
                phrase,
                &["system".to_string()]
            ),
            Err(PlannerError::InvariantViolation(_))
        ));

        // GSI above L1 is rejected (inspect caps at L1; planner must not trust a higher claim).
        let l2_gsi = report(ArtifactKind::GsiZip, TrustLevel::L2SourceMatched);
        assert!(matches!(
            validate_gsi_expert_plan(
                &treble_profile,
                &l2_gsi,
                &stock_spec,
                phrase,
                &["system".to_string()]
            ),
            Err(PlannerError::TrustLevelBlocked { .. })
        ));

        // Non-Treble profile is rejected.
        let plain = test_profile(Some(true));
        assert!(matches!(
            validate_gsi_expert_plan(&plain, &gsi, &stock_spec, phrase, &["system".to_string()]),
            Err(PlannerError::InvariantViolation(_))
        ));

        // Locked bootloader, low battery, wrong phrase, forbidden partitions, empty list.
        assert!(validate_gsi_expert_plan(
            &test_profile(Some(false)),
            &gsi,
            &stock_spec,
            phrase,
            &["system".to_string()],
        )
        .is_err());
        let mut low_battery = treble_profile.clone();
        low_battery.battery_percent = Some(50);
        assert!(matches!(
            validate_gsi_expert_plan(
                &low_battery,
                &gsi,
                &stock_spec,
                phrase,
                &["system".to_string()]
            ),
            Err(PlannerError::InsufficientBattery)
        ));
        assert!(matches!(
            validate_gsi_expert_plan(
                &treble_profile,
                &gsi,
                &stock_spec,
                "wrong phrase",
                &["system".to_string()]
            ),
            Err(PlannerError::ConsentRequired)
        ));
        for bad in ["boot", "modem", "bootloader"] {
            assert!(
                matches!(
                    validate_gsi_expert_plan(
                        &treble_profile,
                        &gsi,
                        &stock_spec,
                        phrase,
                        &[bad.to_string()]
                    ),
                    Err(PlannerError::InvariantViolation(_))
                ),
                "partition {bad} must be rejected"
            );
        }
        assert!(validate_gsi_expert_plan(&treble_profile, &gsi, &stock_spec, phrase, &[]).is_err());
    }

    #[test]
    fn build_verified_plan_enforces_consent_and_signed_rom_digest() {
        let rom_sha = "a".repeat(64);
        let stock_sha = "b".repeat(64);
        let recipe = DeviceRecipe {
            codename: "sim-device".to_string(),
            models: vec!["RomPilot Sim Phone".to_string()],
            skus: vec!["SIM-01".to_string()],
            roms: vec![RomEntry {
                project: "SimOS".to_string(),
                version: "24.0".to_string(),
                sha256: rom_sha.clone(),
                min_anti_rollback: Some(1),
                archive_filename: None,
                archive_bytes: None,
                boot_partitions: Vec::new(),
            }],
            actions: vec![
                RecipeActionKind::UnlockGuidance,
                RecipeActionKind::FlashPartition,
                RecipeActionKind::VerifyBoot,
            ],
            unlock_policy: UnlockPolicy::Allowed,
            stock_restore: None,
            family: DeviceFamily::Pixel,
            unlock_method: BootloaderUnlockMethod::FastbootFlashingUnlock,
            variant_constraints: VariantConstraints::default(),
            hardware_attestation: HardwareAttestation::default(),
            format_version: None,
        };
        let signer = EphemeralSigningKey::from_seed([0x41; 32]);
        let bundle = SignedRegistryBundle::sign_with(
            "planner-test-key",
            "2026-12-14T12:00:00Z",
            &[recipe],
            &signer,
        )
        .expect("planner test bundle signs");
        let registry = Registry::from_signed_bundle(&bundle, &signer.verifying_key())
            .expect("planner test bundle verifies");
        let profile = test_profile(Some(true));
        let assessment = assess(&profile, &registry);

        assert!(matches!(
            build_verified_plan(&profile, &assessment, &stock_sha, &rom_sha, false),
            Err(PlannerError::ConsentRequired)
        ));
        assert!(matches!(
            build_verified_plan(&profile, &assessment, &stock_sha, &"f".repeat(64), true),
            Err(PlannerError::InvalidArtifactDigest(_))
        ));
        assert!(build_verified_plan(&profile, &assessment, &stock_sha, &rom_sha, true).is_ok());

        let mut missing_arb = profile.clone();
        missing_arb.anti_rollback_index = None;
        assert!(matches!(
            build_verified_plan(&missing_arb, &assessment, &stock_sha, &rom_sha, true),
            Err(PlannerError::InvariantViolation(_))
        ));
        let mut low_arb = profile.clone();
        low_arb.anti_rollback_index = Some(0);
        assert!(matches!(
            build_verified_plan(&low_arb, &assessment, &stock_sha, &rom_sha, true),
            Err(PlannerError::InvariantViolation(_))
        ));

        // D-011 / amended S3: guided mode allows L3 and L2, and refuses L1 and L0 cleanly.
        let l2_sha = "c".repeat(64);
        assert!(super::build_verified_plan_for_trust(
            &profile,
            &assessment,
            &stock_sha,
            &l2_sha,
            super::TrustLevel::L2SourceMatched,
            true
        )
        .is_ok());
        assert!(matches!(
            super::build_verified_plan_for_trust(
                &profile,
                &assessment,
                &stock_sha,
                &l2_sha,
                super::TrustLevel::L1FitsUnknownOrigin,
                true
            ),
            Err(PlannerError::TrustLevelBlocked { .. })
        ));
        assert!(matches!(
            super::build_verified_plan_for_trust(
                &profile,
                &assessment,
                &stock_sha,
                &l2_sha,
                super::TrustLevel::L0Refused,
                true
            ),
            Err(PlannerError::TrustLevelBlocked { .. })
        ));
    }

    #[test]
    fn phase_c_guards_reject_vendor_scripts_relocks_unflagged_s8_and_unsafe_interrupt_flag() {
        use registry::{StockPartitionImage, StockRestoreSpec};

        for bad_script in [
            "flash_all.sh",
            "flash-all.bat",
            "update.cmd",
            "deploy.ps1",
            "boot.img && rm -rf /",
            "rom.zip; echo pwned",
            "payload | sh",
        ] {
            assert!(
                matches!(
                    super::validate_no_vendor_scripts_or_shell("test", bad_script),
                    Err(PlannerError::InvariantViolation(_))
                ),
                "must reject vendor script or shell operator: {bad_script}"
            );
        }
        // Legitimate .sha256 sidecar filename or safe prose must NOT trigger .sh check.
        assert!(super::validate_no_vendor_scripts_or_shell(
            "archive",
            "lineage-24.0-bluejay.zip.sha256"
        )
        .is_ok());

        for relock in [
            "fastboot flashing lock",
            "fastboot oem lock",
            "relock bootloader after install",
        ] {
            assert!(
                matches!(
                    super::validate_no_bootloader_relock("test", relock),
                    Err(PlannerError::InvariantViolation(_))
                ),
                "must reject relock attempt: {relock}"
            );
        }

        // Unflagged S8 critical partitions must be rejected; explicitly reviewed flag passes.
        for crit in ["bootloader", "modem", "super", "persist"] {
            assert!(matches!(
                super::validate_recipe_partition_s8(crit, false),
                Err(PlannerError::InvariantViolation(_))
            ));
            assert!(super::validate_recipe_partition_s8(crit, true).is_ok());
        }

        // FlashVerifiedRom marking interrupt_safe=true must fail validate_plan_invariants.
        let mut plan = super::build_plan(
            &test_profile(Some(true)),
            &Verdict::Supported {
                evidence: Vec::new(),
            },
        )
        .expect("baseline plan succeeds");
        if let Some(flash_step) = plan
            .steps
            .iter_mut()
            .find(|s| s.action == PlanAction::FlashVerifiedRom)
        {
            flash_step.interrupt_safe = true;
        }
        assert!(matches!(
            validate_plan_invariants(&plan),
            Err(PlannerError::InvariantViolation(_))
        ));

        // Relock or script inside plan step metadata must fail validate_plan_invariants.
        let mut relock_plan = super::build_plan(
            &test_profile(Some(true)),
            &Verdict::Supported {
                evidence: Vec::new(),
            },
        )
        .expect("baseline plan succeeds");
        relock_plan.steps[0]
            .preconditions
            .push("Run fastboot flashing lock".to_string());
        assert!(matches!(
            validate_plan_invariants(&relock_plan),
            Err(PlannerError::InvariantViolation(_))
        ));

        // Recipe with unflagged S8 critical partition or vendor script filename fails build_verified_plan.
        let rom_sha = "a".repeat(64);
        let stock_sha = "b".repeat(64);
        let mut poisoned_recipe = DeviceRecipe {
            codename: "sim-device".to_string(),
            models: vec!["RomPilot Sim Phone".to_string()],
            skus: vec!["SIM-01".to_string()],
            roms: vec![RomEntry {
                project: "SimOS".to_string(),
                version: "24.0".to_string(),
                sha256: rom_sha.clone(),
                min_anti_rollback: Some(1),
                archive_filename: Some("flash_all.sh".to_string()),
                archive_bytes: Some(100),
                boot_partitions: Vec::new(),
            }],
            actions: vec![
                RecipeActionKind::UnlockGuidance,
                RecipeActionKind::FlashPartition,
                RecipeActionKind::VerifyBoot,
            ],
            unlock_policy: UnlockPolicy::Allowed,
            stock_restore: Some(StockRestoreSpec {
                version: "stock-1".to_string(),
                min_anti_rollback: Some(1),
                archive_sha256: stock_sha.clone(),
                archive_bytes: 100,
                target_slot: None,
                partitions: vec![StockPartitionImage {
                    partition: "bootloader".to_string(),
                    image_filename: "bootloader.img".to_string(),
                    sha256: stock_sha.clone(),
                    bytes: 100,
                    allow_critical_partition: false,
                }],
            }),
            family: DeviceFamily::Pixel,
            unlock_method: BootloaderUnlockMethod::FastbootFlashingUnlock,
            variant_constraints: VariantConstraints::default(),
            hardware_attestation: HardwareAttestation::default(),
            format_version: None,
        };
        let signer = EphemeralSigningKey::from_seed([0x43; 32]);
        let bad_bundle = SignedRegistryBundle::sign_with(
            "planner-phasec-key",
            "2026-12-18T00:00:00Z",
            &[poisoned_recipe.clone()],
            &signer,
        )
        .expect("bundle signs");
        let bad_reg = Registry::from_signed_bundle(&bad_bundle, &signer.verifying_key())
            .expect("bundle verifies");
        let profile = test_profile(Some(true));
        let bad_assess = assess(&profile, &bad_reg);
        assert!(matches!(
            build_verified_plan(&profile, &bad_assess, &stock_sha, &rom_sha, true),
            Err(PlannerError::InvariantViolation(_))
        ));

        // Fix archive_filename while keeping unflagged S8 stock partition -> still rejected.
        poisoned_recipe.roms[0].archive_filename = Some("rom.zip".to_string());
        let s8_bundle = SignedRegistryBundle::sign_with(
            "planner-phasec-key",
            "2026-12-18T00:00:00Z",
            &[poisoned_recipe],
            &signer,
        )
        .expect("bundle signs");
        let s8_reg = Registry::from_signed_bundle(&s8_bundle, &signer.verifying_key())
            .expect("bundle verifies");
        let s8_assess = assess(&profile, &s8_reg);
        assert!(matches!(
            build_verified_plan(&profile, &s8_assess, &stock_sha, &rom_sha, true),
            Err(PlannerError::InvariantViolation(_))
        ));
    }

    #[test]
    fn production_attested_plan_enforces_strict_rule_r4_tier_a_gate() {
        let rom_sha = "a".repeat(64);
        let stock_sha = "b".repeat(64);
        let l2_sha = "c".repeat(64);
        let base_recipe = |att: HardwareAttestation| DeviceRecipe {
            codename: "sim-device".to_string(),
            models: vec!["RomPilot Sim Phone".to_string()],
            skus: vec!["SIM-01".to_string()],
            roms: vec![RomEntry {
                project: "SimOS".to_string(),
                version: "24.0".to_string(),
                sha256: rom_sha.clone(),
                min_anti_rollback: Some(1),
                archive_filename: None,
                archive_bytes: None,
                boot_partitions: Vec::new(),
            }],
            actions: vec![
                RecipeActionKind::UnlockGuidance,
                RecipeActionKind::FlashPartition,
                RecipeActionKind::VerifyBoot,
            ],
            unlock_policy: UnlockPolicy::Allowed,
            stock_restore: None,
            family: DeviceFamily::Pixel,
            unlock_method: BootloaderUnlockMethod::FastbootFlashingUnlock,
            variant_constraints: VariantConstraints::default(),
            hardware_attestation: att,
            format_version: None,
        };

        let signer = EphemeralSigningKey::from_seed([0x51; 32]);
        let profile = test_profile(Some(true));

        // 1. Default experimental=true recipe yields Verdict::Supported (Tier B) and works for
        //    rehearsal (`build_verified_plan_for_trust`), but MUST be refused by Rule R4 production gate.
        let exp_recipe = base_recipe(HardwareAttestation::default());
        assert!(matches!(
            super::ensure_production_attested_recipe(&exp_recipe),
            Err(PlannerError::InvariantViolation(ref msg))
                if msg.starts_with("R4: experimental or unattested recipe cannot authorize a production guided install")
        ));
        let exp_bundle = SignedRegistryBundle::sign_with(
            "planner-r4-exp",
            "2026-12-20T00:00:00Z",
            &[exp_recipe],
            &signer,
        )
        .expect("exp bundle signs");
        let exp_reg = Registry::from_signed_bundle(&exp_bundle, &signer.verifying_key())
            .expect("exp bundle verifies");
        let exp_assess = assess(&profile, &exp_reg);
        assert!(matches!(exp_assess.verdict, Verdict::Supported { .. }));
        assert!(super::build_verified_plan_for_trust(
            &profile,
            &exp_assess,
            &stock_sha,
            &rom_sha,
            super::TrustLevel::L3Verified,
            true
        )
        .is_ok());
        assert!(matches!(
            super::build_production_attested_plan_for_trust(
                &profile,
                &exp_assess,
                &stock_sha,
                &rom_sha,
                super::TrustLevel::L3Verified,
                true
            ),
            Err(PlannerError::InvariantViolation(ref msg))
                if msg.starts_with("R4: experimental or unattested recipe cannot authorize a production guided install")
        ));

        // 2. tested_units == 0 or experimental == true even with hardware_attested == true must be refused.
        let zero_units_recipe = base_recipe(HardwareAttestation {
            experimental: false,
            hardware_attested: true,
            tested_units: 0,
            notes: "invalid zero units".to_string(),
        });
        assert!(matches!(
            super::ensure_production_attested_recipe(&zero_units_recipe),
            Err(PlannerError::InvariantViolation(ref msg)) if msg.contains("R4:")
        ));
        let mut zero_assess = exp_assess.clone();
        zero_assess.matched_recipe = Some(zero_units_recipe);
        assert!(matches!(
            super::build_production_attested_plan_for_trust(
                &profile,
                &zero_assess,
                &stock_sha,
                &rom_sha,
                super::TrustLevel::L3Verified,
                true
            ),
            Err(PlannerError::InvariantViolation(ref msg)) if msg.contains("R4:")
        ));

        let still_exp_recipe = base_recipe(HardwareAttestation {
            experimental: true,
            hardware_attested: true,
            tested_units: 3,
            notes: "tested but still marked experimental".to_string(),
        });
        assert!(matches!(
            super::ensure_production_attested_recipe(&still_exp_recipe),
            Err(PlannerError::InvariantViolation(ref msg)) if msg.contains("R4:")
        ));

        // 3. Tier A attested recipe (hardware_attested: true, experimental: false, tested_units >= 1)
        //    is accepted for L3Verified and L2SourceMatched, while L1 / unverified / non-Supported still fail closed.
        let tier_a_recipe = base_recipe(HardwareAttestation {
            experimental: false,
            hardware_attested: true,
            tested_units: 1,
            notes: "Attested Tier A test unit".to_string(),
        });
        assert!(super::ensure_production_attested_recipe(&tier_a_recipe).is_ok());

        let tier_a_bundle = SignedRegistryBundle::sign_with(
            "planner-r4-tier-a",
            "2026-12-20T00:00:00Z",
            &[tier_a_recipe],
            &signer,
        )
        .expect("tier A bundle signs");
        let tier_a_reg = Registry::from_signed_bundle(&tier_a_bundle, &signer.verifying_key())
            .expect("tier A bundle verifies");
        let tier_a_assess = assess(&profile, &tier_a_reg);
        assert!(tier_a_assess.is_guided_flash_eligible());

        let l3_plan = super::build_production_attested_plan_for_trust(
            &profile,
            &tier_a_assess,
            &stock_sha,
            &rom_sha,
            super::TrustLevel::L3Verified,
            true,
        )
        .expect("Tier A L3Verified plan succeeds");
        assert!(validate_plan_invariants(&l3_plan).is_ok());

        assert!(super::build_production_attested_plan_for_trust(
            &profile,
            &tier_a_assess,
            &stock_sha,
            &l2_sha,
            super::TrustLevel::L2SourceMatched,
            true,
        )
        .is_ok());

        assert!(matches!(
            super::build_production_attested_plan_for_trust(
                &profile,
                &tier_a_assess,
                &stock_sha,
                &l2_sha,
                super::TrustLevel::L1FitsUnknownOrigin,
                true,
            ),
            Err(PlannerError::TrustLevelBlocked { .. })
        ));
    }
}
