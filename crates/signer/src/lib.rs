#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

//! Offline maintainer & repository owner Ed25519 signing library and CLI (`rompilot-signer`).
//!
//! Strictly isolated from `apps/desktop/src-tauri` so release desktop binaries contain zero
//! signing functionality or private key handling. Validates payloads using the exact production
//! verification rules from `registry`, `vault`, and `sources` before emitting signed JSON.

pub mod key_loader;

pub use key_loader::{LoadedSigningKey, MAX_PRIVATE_KEY_FILE_BYTES};

use registry::{
    check_recipe_safety_invariants, lint_attestation_value, lint_brand_policy_value,
    lint_recipe_value, parse_rfc3339_utc_components, validate_brand_policies,
    validate_bundle_metadata, validate_recipe_collection, validate_recipe_lint,
    validate_signing_metadata, BootloaderUnlockMethod, BrandUnlockPolicy, CommunityAttestation,
    DeviceFamily, DeviceRecipe, PinnedVerifyingKey, RecipeLintViolation, Registry, RegistryError,
    RegistryTrustPolicy, SignedRegistryBundle, TrustTier, UnlockPolicy, VerifyingKey,
    REGISTRY_BUNDLE_SCHEMA_VERSION,
};
use serde::{Deserialize, Serialize};
use sources::{
    current_epoch_secs, epoch_secs_to_iso_utc, validate_no_telegram_scraping_url,
    validate_publisher_payload, PublisherPayload, PublisherTrustPolicy, SignedPublisherManifest,
    DEFAULT_SOURCE_DOWNLOAD_HOSTS, DEFAULT_SOURCE_DOWNLOAD_SUFFIXES,
    PUBLISHER_MANIFEST_SCHEMA_VERSION,
};
use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use thiserror::Error;
use vault::{
    open_regular_non_symlink_bounded, validate_semver, validate_update_payload,
    verify_signed_update_manifest, SignedUpdateManifest, UpdateChannel, UpdatePayload,
    UpdateTrustPolicy, DEFAULT_ALLOWED_UPDATE_HOSTS, UPDATE_MANIFEST_SCHEMA_VERSION,
};

/// Maximum JSON file size read by signer helpers (16 MiB).
pub const MAX_INPUT_JSON_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Error)]
pub enum SignerError {
    #[error("{0}")]
    Usage(String),
    #[error("I/O error: {0}")]
    Io(String),
    #[error("invalid signing key: {0}")]
    InvalidKeyFormat(String),
    #[error("invalid registry bundle input: {0}")]
    Registry(#[from] registry::RegistryError),
    #[error("invalid update manifest input: {0}")]
    Vault(#[from] vault::VaultError),
    #[error("invalid publisher manifest input: {0}")]
    Source(#[from] sources::SourceError),
    #[error("JSON serialization/deserialization failed: {0}")]
    Json(#[from] serde_json::Error),
    #[error("post-sign self-verification failed: {0}")]
    SelfVerifyFailed(String),
}

/// Artifact kind supported by offline verification (`verify` subcommand).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactKind {
    Registry,
    Update,
    Publisher,
}

impl ArtifactKind {
    pub fn parse(raw: &str) -> Result<Self, SignerError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "registry" => Ok(Self::Registry),
            "update" => Ok(Self::Update),
            "publisher" => Ok(Self::Publisher),
            other => Err(SignerError::Usage(format!(
                "unknown artifact kind '{other}' (expected registry, update, or publisher)"
            ))),
        }
    }
}

/// Parses an update channel (`stable` or `beta`).
pub fn parse_update_channel(raw: &str) -> Result<UpdateChannel, SignerError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "stable" => Ok(UpdateChannel::Stable),
        "beta" => Ok(UpdateChannel::Beta),
        other => Err(SignerError::Usage(format!(
            "invalid update channel '{other}' (expected stable or beta)"
        ))),
    }
}

/// Structured offline verification summary printed by `rompilot-signer verify`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerificationSummary {
    pub kind: String,
    pub schema_version: String,
    pub key_id: String,
    pub trust_tier: TrustTier,
    pub details: String,
}

/// Formats an entry suitable for `crates/registry/src/pinned_keys.rs` after validating `key_id` & public key hex.
pub fn format_pinned_key_rust_snippet(
    key_id: &str,
    pubkey_hex: &str,
) -> Result<String, SignerError> {
    validate_bundle_metadata(key_id, "2026-01-01T00:00:00Z", 1, None)?;
    let vk = VerifyingKey::from_hex(pubkey_hex.trim())
        .map_err(|err| SignerError::InvalidKeyFormat(format!("invalid public key hex: {err}")))?;
    Ok(format!("(\"{key_id}\", \"{}\"),", vk.to_hex()))
}

/// Validates recipes + metadata, signs `rompilot.registry.v1` offline, and round-trip verifies via `Registry::from_signed_bundle_with_policy`.
pub fn sign_registry_bundle(
    key_id: &str,
    issued_at: &str,
    bundle_version: u64,
    expires_at: Option<&str>,
    recipes: &[DeviceRecipe],
    key: &LoadedSigningKey,
) -> Result<SignedRegistryBundle, SignerError> {
    sign_registry_bundle_with_brands(
        key_id,
        issued_at,
        bundle_version,
        expires_at,
        recipes,
        &[],
        key,
    )
}

/// Validates recipes, optional `brand_policies`, and metadata, signs `rompilot.registry.v1`
/// offline, and round-trip verifies via `Registry::from_signed_bundle_with_policy`.
pub fn sign_registry_bundle_with_brands(
    key_id: &str,
    issued_at: &str,
    bundle_version: u64,
    expires_at: Option<&str>,
    recipes: &[DeviceRecipe],
    brand_policies: &[BrandUnlockPolicy],
    key: &LoadedSigningKey,
) -> Result<SignedRegistryBundle, SignerError> {
    validate_bundle_metadata(key_id, issued_at, bundle_version, expires_at)?;
    validate_recipe_collection(recipes)?;
    for recipe in recipes {
        let safety_violations = check_recipe_safety_invariants(recipe);
        if !safety_violations.is_empty() {
            let joined = safety_violations
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ");
            return Err(SignerError::Registry(RegistryError::InvalidRecipe(joined)));
        }
    }
    validate_brand_policies(brand_policies)?;
    let recipes_json = serde_json::to_string(recipes)?;

    let mut bundle = SignedRegistryBundle {
        schema_version: REGISTRY_BUNDLE_SCHEMA_VERSION.to_string(),
        key_id: key_id.to_string(),
        issued_at: issued_at.to_string(),
        bundle_version,
        expires_at: expires_at.map(str::to_string),
        recipes_json,
        brand_policies: brand_policies.to_vec(),
        signature_hex: String::new(),
    };
    let payload = bundle.canonical_signing_payload()?;
    bundle.signature_hex = key.sign_hex(&payload);

    let pub_hex = key.verifying_key_hex()?;
    let pretty = bundle.to_pretty_json()?;
    let policy = RegistryTrustPolicy {
        pinned_keys: vec![PinnedVerifyingKey {
            key_id: key_id.to_string(),
            verifying_key_hex: pub_hex,
        }],
        revoked_key_ids: Vec::new(),
        min_bundle_version: bundle_version,
        min_issued_at_utc: None,
        current_time_utc: expires_at.map(|_| issued_at.to_string()),
        allow_unpinned_custom_key: false,
    };
    Registry::from_signed_bundle_with_policy(&pretty, None, &policy)
        .map_err(|err| SignerError::SelfVerifyFailed(err.to_string()))?;

    Ok(bundle)
}

/// Validates metadata, SemVer, and payload URLs/digests, signs `rompilot.update.v1` offline,
/// and round-trip verifies every platform artifact against `verify_signed_update_manifest`.
#[allow(clippy::too_many_arguments)]
pub fn sign_update_manifest(
    key_id: &str,
    issued_at: &str,
    expires_at: Option<&str>,
    manifest_version: u64,
    channel: UpdateChannel,
    app_version: &str,
    payload: &UpdatePayload,
    allowed_hosts: &[&str],
    key: &LoadedSigningKey,
) -> Result<SignedUpdateManifest, SignerError> {
    validate_signing_metadata(key_id, issued_at, manifest_version, expires_at)
        .map_err(SignerError::Registry)?;
    validate_semver(app_version)?;
    validate_update_payload(payload, allowed_hosts)?;
    let payload_json = serde_json::to_string(payload)?;

    let mut manifest = SignedUpdateManifest {
        schema_version: UPDATE_MANIFEST_SCHEMA_VERSION.to_string(),
        key_id: key_id.to_string(),
        issued_at: issued_at.to_string(),
        expires_at: expires_at.map(str::to_string),
        manifest_version,
        channel,
        app_version: app_version.to_string(),
        payload_json,
        signature_hex: String::new(),
    };
    let msg = manifest.signing_payload();
    manifest.signature_hex = key.sign_hex(&msg);

    let pub_hex = key.verifying_key_hex()?;
    let pretty = manifest.to_pretty_json()?;
    for entry in &payload.artifacts {
        let policy = UpdateTrustPolicy {
            pinned_keys: vec![PinnedVerifyingKey {
                key_id: key_id.to_string(),
                verifying_key_hex: pub_hex.clone(),
            }],
            revoked_key_ids: Vec::new(),
            current_app_version: "0.0.0".to_string(),
            min_manifest_version: manifest_version,
            target_platform: entry.platform,
            allowed_hosts: allowed_hosts.iter().map(|h| (*h).to_string()).collect(),
            allow_prerelease: true,
            current_time_utc: expires_at.map(|_| issued_at.to_string()),
            allow_unpinned_custom_key: false,
        };
        verify_signed_update_manifest(&pretty, None, &policy)
            .map_err(|err| SignerError::SelfVerifyFailed(err.to_string()))?;
    }

    Ok(manifest)
}

/// Validates metadata, non-scraping rules, expiry (`expires_at > issued_at`), and payload rules,
/// signs `rompilot.publisher.v1` offline, and round-trip verifies via `SignedPublisherManifest::verify_with_policy`.
#[allow(clippy::too_many_arguments)]
pub fn sign_publisher_manifest(
    key_id: &str,
    publisher_id: &str,
    channel_handle: &str,
    manifest_version: u64,
    issued_at: &str,
    expires_at: &str,
    payload: &PublisherPayload,
    allowed_hosts: &[&str],
    allowed_suffixes: &[&str],
    key: &LoadedSigningKey,
) -> Result<SignedPublisherManifest, SignerError> {
    if publisher_id.trim().is_empty() || !channel_handle.trim().starts_with('@') {
        return Err(SignerError::Usage(
            "publisher manifest requires non-empty --publisher-id and --channel-handle starting with '@'"
                .to_string(),
        ));
    }
    validate_no_telegram_scraping_url(channel_handle)?;
    validate_signing_metadata(key_id, issued_at, manifest_version, Some(expires_at))?;
    let issued_ts = parse_rfc3339_utc_components(issued_at)?;
    let expires_ts = parse_rfc3339_utc_components(expires_at)?;
    if expires_ts <= issued_ts {
        return Err(SignerError::Usage(
            "publisher manifest expires_at must be strictly later than issued_at".to_string(),
        ));
    }
    validate_publisher_payload(payload, None, allowed_hosts, allowed_suffixes)?;

    let payload_json = serde_json::to_string(payload)?;
    let mut manifest = SignedPublisherManifest {
        schema_version: PUBLISHER_MANIFEST_SCHEMA_VERSION.to_string(),
        key_id: key_id.to_string(),
        publisher_id: publisher_id.trim().to_string(),
        channel_handle: channel_handle.trim().to_string(),
        manifest_version,
        issued_at: issued_at.to_string(),
        expires_at: expires_at.to_string(),
        payload_json,
        signature_hex: String::new(),
    };
    let msg = manifest.signing_payload();
    manifest.signature_hex = key.sign_hex(&msg);

    let pub_hex = key.verifying_key_hex()?;
    let policy = PublisherTrustPolicy {
        pinned_keys: vec![PinnedVerifyingKey {
            key_id: key_id.to_string(),
            verifying_key_hex: pub_hex,
        }],
        publisher_bindings: Vec::new(),
        revoked_key_ids: Default::default(),
        current_utc: Some(issued_at.to_string()),
        allow_unpinned_custom_key: false,
        allowed_download_hosts: allowed_hosts.iter().map(|h| (*h).to_string()).collect(),
        allowed_download_host_suffixes: allowed_suffixes.iter().map(|s| (*s).to_string()).collect(),
    };
    manifest
        .verify_with_policy(None, &policy, None)
        .map_err(|err| SignerError::SelfVerifyFailed(err.to_string()))?;

    Ok(manifest)
}

/// Options governing offline verification via `rompilot-signer verify`.
#[derive(Debug, Clone)]
pub struct VerifyOptions<'a> {
    pub pubkey_hex: &'a str,
    pub now_utc: Option<&'a str>,
    pub current_app_version: Option<&'a str>,
    pub allow_prerelease: bool,
    pub expected_codename: Option<&'a str>,
    pub allowed_hosts: &'a [&'a str],
    pub allowed_suffixes: &'a [&'a str],
}

/// Verifies a signed JSON artifact offline against an explicit public key using production policy checks.
pub fn verify_signed_artifact(
    kind: ArtifactKind,
    raw_json: &str,
    opts: &VerifyOptions<'_>,
) -> Result<VerificationSummary, SignerError> {
    let vk = VerifyingKey::from_hex(opts.pubkey_hex.trim())
        .map_err(|err| SignerError::InvalidKeyFormat(format!("invalid public key hex: {err}")))?;
    let pub_hex = vk.to_hex();
    let default_now = epoch_secs_to_iso_utc(current_epoch_secs());
    let now_utc = opts.now_utc.unwrap_or(&default_now);

    match kind {
        ArtifactKind::Registry => {
            let parsed = SignedRegistryBundle::from_json(raw_json)?;
            let policy = RegistryTrustPolicy {
                pinned_keys: vec![PinnedVerifyingKey {
                    key_id: parsed.key_id.clone(),
                    verifying_key_hex: pub_hex,
                }],
                revoked_key_ids: Vec::new(),
                min_bundle_version: 1,
                min_issued_at_utc: None,
                current_time_utc: Some(now_utc.to_string()),
                allow_unpinned_custom_key: false,
            };
            let (reg, tier) = Registry::from_signed_bundle_with_policy(raw_json, None, &policy)?;
            let details = if reg.brand_policies().is_empty() {
                format!(
                    "verified bundle_version={} with {} device recipe(s)",
                    parsed.bundle_version,
                    reg.recipes().len()
                )
            } else {
                format!(
                    "verified bundle_version={} with {} device recipe(s) and {} brand policy/policies",
                    parsed.bundle_version,
                    reg.recipes().len(),
                    reg.brand_policies().len()
                )
            };
            Ok(VerificationSummary {
                kind: "registry".to_string(),
                schema_version: parsed.schema_version,
                key_id: parsed.key_id,
                trust_tier: tier,
                details,
            })
        }
        ArtifactKind::Update => {
            let parsed = SignedUpdateManifest::from_json(raw_json)?;
            let hosts: Vec<&str> = if opts.allowed_hosts.is_empty() {
                DEFAULT_ALLOWED_UPDATE_HOSTS.to_vec()
            } else {
                opts.allowed_hosts.to_vec()
            };
            let raw_payload: UpdatePayload = serde_json::from_str(&parsed.payload_json)?;
            let first_platform = raw_payload
                .artifacts
                .first()
                .map(|a| a.platform)
                .ok_or_else(|| {
                    SignerError::Usage("update payload has no platform artifacts".to_string())
                })?;
            let policy = UpdateTrustPolicy {
                pinned_keys: vec![PinnedVerifyingKey {
                    key_id: parsed.key_id.clone(),
                    verifying_key_hex: pub_hex,
                }],
                revoked_key_ids: Vec::new(),
                current_app_version: opts.current_app_version.unwrap_or("0.0.0").to_string(),
                min_manifest_version: 1,
                target_platform: first_platform,
                allowed_hosts: hosts.into_iter().map(str::to_string).collect(),
                allow_prerelease: opts.allow_prerelease || parsed.channel == UpdateChannel::Beta,
                current_time_utc: Some(now_utc.to_string()),
                allow_unpinned_custom_key: false,
            };
            let verified = verify_signed_update_manifest(raw_json, None, &policy)?;
            for extra in raw_payload.artifacts.iter().skip(1) {
                let mut extra_policy = policy.clone();
                extra_policy.target_platform = extra.platform;
                verify_signed_update_manifest(raw_json, None, &extra_policy)?;
            }
            Ok(VerificationSummary {
                kind: "update".to_string(),
                schema_version: verified.schema_version,
                key_id: verified.key_id,
                trust_tier: verified.trust_tier,
                details: format!(
                    "verified channel={} app_version={} manifest_version={} ({} platform artifact(s))",
                    verified.channel.as_str(),
                    verified.app_version,
                    verified.manifest_version,
                    raw_payload.artifacts.len()
                ),
            })
        }
        ArtifactKind::Publisher => {
            let parsed = SignedPublisherManifest::from_json(raw_json)?;
            let hosts: Vec<String> = if opts.allowed_hosts.is_empty() {
                DEFAULT_SOURCE_DOWNLOAD_HOSTS
                    .iter()
                    .map(|s| (*s).to_string())
                    .collect()
            } else {
                opts.allowed_hosts
                    .iter()
                    .map(|s| (*s).to_string())
                    .collect()
            };
            let suffixes: Vec<String> = if opts.allowed_suffixes.is_empty() {
                DEFAULT_SOURCE_DOWNLOAD_SUFFIXES
                    .iter()
                    .map(|s| (*s).to_string())
                    .collect()
            } else {
                opts.allowed_suffixes
                    .iter()
                    .map(|s| (*s).to_string())
                    .collect()
            };
            let policy = PublisherTrustPolicy {
                pinned_keys: vec![PinnedVerifyingKey {
                    key_id: parsed.key_id.clone(),
                    verifying_key_hex: pub_hex,
                }],
                publisher_bindings: Vec::new(),
                revoked_key_ids: Default::default(),
                current_utc: Some(now_utc.to_string()),
                allow_unpinned_custom_key: false,
                allowed_download_hosts: hosts,
                allowed_download_host_suffixes: suffixes,
            };
            let verified = parsed.verify_with_policy(None, &policy, opts.expected_codename)?;
            Ok(VerificationSummary {
                kind: "publisher".to_string(),
                schema_version: parsed.schema_version,
                key_id: verified.key_id,
                trust_tier: verified.trust_tier,
                details: format!(
                    "verified signed by publisher '{}' ({}) — NOT vouched safe (build {} {})",
                    verified.publisher_id,
                    verified.channel_handle,
                    verified.build.project,
                    verified.build.version
                ),
            })
        }
    }
}

/// Lint violation bound to a source file path during `lint-registry`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LintFileViolation {
    pub file: String,
    pub violation: RecipeLintViolation,
}

/// Structured summary produced by `rompilot-signer lint-registry`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LintRegistryReport {
    pub recipes_checked: usize,
    pub brand_policies_checked: usize,
    #[serde(default)]
    pub attestations_checked: usize,
    pub violations: Vec<LintFileViolation>,
}

/// Index entry emitted into `<out-dir>/devices.json` by `rompilot-signer export-pages`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevicePageSummary {
    pub codename: String,
    pub models: Vec<String>,
    pub skus: Vec<String>,
    pub family: DeviceFamily,
    pub unlock_method: BootloaderUnlockMethod,
    pub unlock_policy: UnlockPolicy,
    pub experimental: bool,
    pub hardware_attested: bool,
    pub tested_units: u32,
    pub rom_count: usize,
    pub has_stock_restore: bool,
    pub bundle_key_id: String,
    pub bundle_issued_at: String,
    pub bundle_version: u64,
    pub trust_tier: TrustTier,
    pub page_file: String,
}

/// Per-device landing-page payload emitted to `<out-dir>/<codename>.json` by `export-pages`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevicePageDetail {
    pub schema_version: String,
    pub bundle_key_id: String,
    pub bundle_issued_at: String,
    pub bundle_version: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle_expires_at: Option<String>,
    pub trust_tier: TrustTier,
    pub recipe: DeviceRecipe,
}

/// Brand unlock-policy entry emitted into `<out-dir>/brands.json` by `rompilot-signer export-pages`
/// when a verified [`SignedRegistryBundle`] includes `brand_policies`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrandPageEntry {
    pub bundle_key_id: String,
    pub bundle_issued_at: String,
    pub bundle_version: u64,
    pub trust_tier: TrustTier,
    #[serde(flatten)]
    pub policy: BrandUnlockPolicy,
}

/// Summary report returned by `export_pages_from_bundle_json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportPagesReport {
    pub out_dir: String,
    pub devices_count: usize,
    pub index_path: String,
    pub device_files: Vec<String>,
    #[serde(default)]
    pub brand_policies_count: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brands_path: Option<String>,
    pub key_id: String,
    pub bundle_version: u64,
    pub trust_tier: TrustTier,
}

/// Reads a bounded UTF-8 text file safely after refusing symlinks and non-regular files.
pub fn read_bounded_non_symlink_text(path: &Path, max_bytes: u64) -> Result<String, SignerError> {
    let (file, _) = open_regular_non_symlink_bounded(path, Some(max_bytes))
        .map_err(|err| SignerError::Io(format!("refusing input '{}': {err}", path.display())))?;
    let mut raw = Vec::new();
    let mut limited = file.take(max_bytes + 1);
    limited
        .read_to_end(&mut raw)
        .map_err(|err| SignerError::Io(format!("failed reading '{}': {err}", path.display())))?;
    if (raw.len() as u64) > max_bytes {
        return Err(SignerError::Io(format!(
            "input '{}' exceeds {} bytes limit",
            path.display(),
            max_bytes
        )));
    }
    String::from_utf8(raw)
        .map_err(|err| SignerError::Io(format!("input '{}' is not UTF-8: {err}", path.display())))
}

/// Writes UTF-8 output to `path`, refusing to overwrite symlinks or non-regular files.
pub fn write_non_symlink_file(path: &Path, content: &str) -> Result<(), SignerError> {
    if let Ok(meta) = fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() || !meta.file_type().is_file() {
            return Err(SignerError::Io(format!(
                "refusing to overwrite symlink or non-regular output '{}'",
                path.display()
            )));
        }
    }
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|err| {
            SignerError::Io(format!(
                "failed creating output parent '{}': {err}",
                parent.display()
            ))
        })?;
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
        .map_err(|err| {
            SignerError::Io(format!("failed opening output '{}': {err}", path.display()))
        })?;
    file.write_all(content.as_bytes())
        .and_then(|_| file.write_all(b"\n"))
        .and_then(|_| file.flush())
        .map_err(|err| {
            SignerError::Io(format!("failed writing output '{}': {err}", path.display()))
        })?;
    Ok(())
}

fn collect_sorted_json_files(dir: &Path) -> Result<Vec<PathBuf>, SignerError> {
    collect_sorted_json_files_inner(dir, false)
}

fn collect_sorted_json_files_inner(
    dir: &Path,
    allow_empty: bool,
) -> Result<Vec<PathBuf>, SignerError> {
    let dir_meta = fs::symlink_metadata(dir).map_err(|err| {
        SignerError::Io(format!(
            "cannot inspect directory '{}': {err}",
            dir.display()
        ))
    })?;
    if dir_meta.file_type().is_symlink() || !dir_meta.is_dir() {
        return Err(SignerError::Io(format!(
            "refusing non-directory or symlink path '{}'",
            dir.display()
        )));
    }
    let entries = fs::read_dir(dir).map_err(|err| {
        SignerError::Io(format!(
            "failed reading directory '{}': {err}",
            dir.display()
        ))
    })?;
    let mut paths = Vec::new();
    for entry_res in entries {
        let entry = entry_res.map_err(|err| {
            SignerError::Io(format!(
                "failed iterating directory '{}': {err}",
                dir.display()
            ))
        })?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let meta = fs::symlink_metadata(&path).map_err(|err| {
            SignerError::Io(format!("cannot inspect '{}': {err}", path.display()))
        })?;
        if meta.file_type().is_symlink() || !meta.is_file() {
            return Err(SignerError::Io(format!(
                "refusing symlink or non-regular JSON file '{}'",
                path.display()
            )));
        }
        paths.push(path);
    }
    paths.sort();
    if paths.is_empty() && !allow_empty {
        return Err(SignerError::Usage(format!(
            "directory '{}' contains no .json files",
            dir.display()
        )));
    }
    Ok(paths)
}

/// Inspects a recipe file/array/directory and optional brand-policy and community-attestation
/// directories, returning all structured lint findings without failing on individual violations.
pub fn inspect_registry_lint(
    recipe_target: Option<&Path>,
    brands_dir: Option<&Path>,
    attestations_dir: Option<&Path>,
) -> Result<LintRegistryReport, SignerError> {
    if recipe_target.is_none() && brands_dir.is_none() && attestations_dir.is_none() {
        return Err(SignerError::Usage(
            "lint-registry requires a recipe input (--input/--recipes/--recipes-dir), --brands-dir, or --attestations-dir"
                .to_string(),
        ));
    }

    let mut recipes_checked = 0usize;
    let mut brand_policies_checked = 0usize;
    let mut attestations_checked = 0usize;
    let mut violations = Vec::new();

    if let Some(target) = recipe_target {
        let meta = fs::symlink_metadata(target).map_err(|err| {
            SignerError::Io(format!("cannot inspect '{}': {err}", target.display()))
        })?;
        if meta.file_type().is_symlink() {
            return Err(SignerError::Io(format!(
                "refusing symlink input '{}'",
                target.display()
            )));
        }
        let files = if meta.is_dir() {
            collect_sorted_json_files(target)?
        } else if meta.is_file() {
            vec![target.to_path_buf()]
        } else {
            return Err(SignerError::Io(format!(
                "refusing non-regular input '{}'",
                target.display()
            )));
        };

        let mut seen_codenames = BTreeSet::new();
        for file_path in files {
            let file_label = file_path.display().to_string();
            let raw = read_bounded_non_symlink_text(&file_path, MAX_INPUT_JSON_BYTES)?;
            let parsed: serde_json::Value = serde_json::from_str(&raw)?;
            let items: Vec<&serde_json::Value> = match &parsed {
                serde_json::Value::Array(arr) => {
                    if arr.is_empty() {
                        violations.push(LintFileViolation {
                            file: file_label.clone(),
                            violation: RecipeLintViolation {
                                code: "EMPTY_ARRAY".to_string(),
                                field: "$".to_string(),
                                message: "recipe array must not be empty".to_string(),
                            },
                        });
                        continue;
                    }
                    arr.iter().collect()
                }
                other => vec![other],
            };

            for (idx, item) in items.iter().enumerate() {
                recipes_checked += 1;
                let item_label = if parsed.is_array() {
                    format!("{file_label}[{idx}]")
                } else {
                    file_label.clone()
                };
                for v in lint_recipe_value(item) {
                    violations.push(LintFileViolation {
                        file: item_label.clone(),
                        violation: v,
                    });
                }
                if let Some(codename) = item.get("codename").and_then(|c| c.as_str()) {
                    if !seen_codenames.insert(codename.to_string()) {
                        violations.push(LintFileViolation {
                            file: item_label,
                            violation: RecipeLintViolation {
                                code: "DUPLICATE_CODENAME".to_string(),
                                field: "codename".to_string(),
                                message: format!("duplicate recipe codename '{codename}'"),
                            },
                        });
                    }
                }
            }
        }
    }

    if let Some(bdir) = brands_dir {
        let files = collect_sorted_json_files(bdir)?;
        let mut seen_brands = BTreeSet::new();
        for file_path in files {
            let file_label = file_path.display().to_string();
            let raw = read_bounded_non_symlink_text(&file_path, MAX_INPUT_JSON_BYTES)?;
            let parsed: serde_json::Value = serde_json::from_str(&raw)?;
            let items: Vec<&serde_json::Value> = match &parsed {
                serde_json::Value::Array(arr) => {
                    if arr.is_empty() {
                        violations.push(LintFileViolation {
                            file: file_label.clone(),
                            violation: RecipeLintViolation {
                                code: "EMPTY_ARRAY".to_string(),
                                field: "$".to_string(),
                                message: "brand policy array must not be empty".to_string(),
                            },
                        });
                        continue;
                    }
                    arr.iter().collect()
                }
                other => vec![other],
            };

            for (idx, item) in items.iter().enumerate() {
                brand_policies_checked += 1;
                let item_label = if parsed.is_array() {
                    format!("{file_label}[{idx}]")
                } else {
                    file_label.clone()
                };
                for v in lint_brand_policy_value(item) {
                    violations.push(LintFileViolation {
                        file: item_label.clone(),
                        violation: v,
                    });
                }
                if let Ok(policy) = serde_json::from_value::<BrandUnlockPolicy>((*item).clone()) {
                    let norm = policy.brand.trim().to_ascii_lowercase();
                    if !seen_brands.insert(norm) {
                        violations.push(LintFileViolation {
                            file: item_label,
                            violation: RecipeLintViolation {
                                code: "DUPLICATE_BRAND".to_string(),
                                field: "brand".to_string(),
                                message: format!(
                                    "duplicate brand unlock policy '{}'",
                                    policy.brand
                                ),
                            },
                        });
                    }
                }
            }
        }
    }

    if let Some(adirs) = attestations_dir {
        // Zero records is a valid state (ADR 0015 ships schema/validators first).
        let files = collect_sorted_json_files_inner(adirs, true)?;
        let mut seen_attestations = BTreeSet::new();
        for file_path in files {
            let file_label = file_path.display().to_string();
            let raw = read_bounded_non_symlink_text(&file_path, MAX_INPUT_JSON_BYTES)?;
            let parsed: serde_json::Value = serde_json::from_str(&raw)?;
            let items: Vec<&serde_json::Value> = match &parsed {
                serde_json::Value::Array(arr) => {
                    if arr.is_empty() {
                        violations.push(LintFileViolation {
                            file: file_label.clone(),
                            violation: RecipeLintViolation {
                                code: "EMPTY_ARRAY".to_string(),
                                field: "$".to_string(),
                                message: "community attestation array must not be empty"
                                    .to_string(),
                            },
                        });
                        continue;
                    }
                    arr.iter().collect()
                }
                other => vec![other],
            };

            for (idx, item) in items.iter().enumerate() {
                attestations_checked += 1;
                let item_label = if parsed.is_array() {
                    format!("{file_label}[{idx}]")
                } else {
                    file_label.clone()
                };
                for v in lint_attestation_value(item) {
                    violations.push(LintFileViolation {
                        file: item_label.clone(),
                        violation: v,
                    });
                }
                if let Ok(attestation) =
                    serde_json::from_value::<CommunityAttestation>((*item).clone())
                {
                    let norm = attestation.attestation_id.trim().to_ascii_lowercase();
                    if !seen_attestations.insert(norm) {
                        violations.push(LintFileViolation {
                            file: item_label,
                            violation: RecipeLintViolation {
                                code: "DUPLICATE_ATTESTATION".to_string(),
                                field: "attestation_id".to_string(),
                                message: format!(
                                    "duplicate community attestation '{}'",
                                    attestation.attestation_id
                                ),
                            },
                        });
                    }
                }
            }
        }
    }

    Ok(LintRegistryReport {
        recipes_checked,
        brand_policies_checked,
        attestations_checked,
        violations,
    })
}

/// Validates recipes and optional brand policies, failing closed if any lint violation is present.
pub fn lint_registry(
    recipe_target: Option<&Path>,
    brands_dir: Option<&Path>,
    attestations_dir: Option<&Path>,
) -> Result<LintRegistryReport, SignerError> {
    let report = inspect_registry_lint(recipe_target, brands_dir, attestations_dir)?;
    if !report.violations.is_empty() {
        let joined = report
            .violations
            .iter()
            .map(|fv| format!("{}: {}", fv.file, fv.violation))
            .collect::<Vec<_>>()
            .join("; ");
        return Err(SignerError::Registry(RegistryError::InvalidRecipe(joined)));
    }
    Ok(report)
}

fn load_json_objects_from_dir(
    dir: &Path,
    item_kind: &str,
    empty_array_err: fn(String) -> RegistryError,
) -> Result<Vec<serde_json::Value>, SignerError> {
    let files = collect_sorted_json_files(dir)?;
    let mut values = Vec::new();
    for file_path in files {
        let raw = read_bounded_non_symlink_text(&file_path, MAX_INPUT_JSON_BYTES)?;
        let parsed: serde_json::Value = serde_json::from_str(&raw)?;
        match parsed {
            serde_json::Value::Array(items) => {
                if items.is_empty() {
                    return Err(SignerError::Registry(empty_array_err(format!(
                        "{item_kind} array in '{}' must not be empty",
                        file_path.display()
                    ))));
                }
                values.extend(items);
            }
            other => values.push(other),
        }
    }
    Ok(values)
}

/// Collects, lint-validates, deduplicates, and canonically sorts all `*.json` recipe files in `dir`.
pub fn bundle_registry_dir(dir: &Path) -> Result<Vec<DeviceRecipe>, SignerError> {
    let items = load_json_objects_from_dir(dir, "recipe", RegistryError::InvalidRecipe)?;
    let mut recipes = Vec::with_capacity(items.len());
    for item in items {
        recipes.push(validate_recipe_lint(&item)?);
    }
    validate_recipe_collection(&recipes)?;
    recipes.sort_by(|a, b| a.codename.cmp(&b.codename));
    Ok(recipes)
}

/// Collects, lint-validates, deduplicates, and canonically sorts all `*.json` brand policy files in `dir`.
pub fn bundle_brands_dir(dir: &Path) -> Result<Vec<BrandUnlockPolicy>, SignerError> {
    let items = load_json_objects_from_dir(dir, "brand policy", RegistryError::InvalidBrandPolicy)?;
    let mut policies = Vec::with_capacity(items.len());
    for item in items {
        let violations = lint_brand_policy_value(&item);
        if !violations.is_empty() {
            let joined = violations
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ");
            return Err(SignerError::Registry(RegistryError::InvalidBrandPolicy(
                joined,
            )));
        }
        let policy: BrandUnlockPolicy = serde_json::from_value(item)?;
        policy.validate()?;
        policies.push(policy);
    }
    validate_brand_policies(&policies)?;
    policies.sort_by(|a, b| {
        a.brand
            .to_ascii_lowercase()
            .cmp(&b.brand.to_ascii_lowercase())
            .then_with(|| a.brand.cmp(&b.brand))
    });
    Ok(policies)
}

/// Verifies `bundle_json` signature & policy FIRST via `Registry::from_signed_bundle_with_policy`
/// (`TrustTier::PinnedProductionKey`), then exports `<out_dir>/devices.json` and per-device
/// `<out_dir>/<codename>.json` landing-page JSON files.
pub fn export_pages_from_bundle_json(
    bundle_json: &str,
    pubkey_hex: &str,
    out_dir: &Path,
    current_utc: Option<&str>,
) -> Result<ExportPagesReport, SignerError> {
    let vk = VerifyingKey::from_hex(pubkey_hex.trim())
        .map_err(|err| SignerError::InvalidKeyFormat(format!("invalid public key hex: {err}")))?;
    let pub_hex = vk.to_hex();
    if let Some(ts) = current_utc {
        parse_rfc3339_utc_components(ts)?;
    }
    let now_utc = current_utc
        .map(str::to_string)
        .unwrap_or_else(|| epoch_secs_to_iso_utc(current_epoch_secs()));

    let parsed = SignedRegistryBundle::from_json(bundle_json)?;
    let policy = RegistryTrustPolicy {
        pinned_keys: vec![PinnedVerifyingKey {
            key_id: parsed.key_id.clone(),
            verifying_key_hex: pub_hex.clone(),
        }],
        revoked_key_ids: Vec::new(),
        min_bundle_version: 1,
        min_issued_at_utc: None,
        current_time_utc: Some(now_utc),
        allow_unpinned_custom_key: false,
    };

    let (registry, trust_tier) =
        Registry::from_signed_bundle_with_policy(bundle_json, Some(&pub_hex), &policy)?;
    if trust_tier != TrustTier::PinnedProductionKey {
        return Err(SignerError::Registry(RegistryError::UntrustedKey(
            parsed.key_id,
        )));
    }

    if let Ok(meta) = fs::symlink_metadata(out_dir) {
        if meta.file_type().is_symlink() || !meta.is_dir() {
            return Err(SignerError::Io(format!(
                "refusing non-directory or symlink out-dir '{}'",
                out_dir.display()
            )));
        }
    }
    fs::create_dir_all(out_dir).map_err(|err| {
        SignerError::Io(format!(
            "failed creating out-dir '{}': {err}",
            out_dir.display()
        ))
    })?;

    let bundle_key_id = registry.key_id().unwrap_or_default().to_string();
    let bundle_issued_at = registry.issued_at().unwrap_or_default().to_string();
    let bundle_version = registry.bundle_version().unwrap_or(1);
    let bundle_expires_at = registry.expires_at().map(str::to_string);

    let mut recipes: Vec<DeviceRecipe> = registry.recipes().to_vec();
    recipes.sort_by(|a, b| a.codename.cmp(&b.codename));

    let mut summaries = Vec::with_capacity(recipes.len());
    let mut device_files = Vec::with_capacity(recipes.len());

    for recipe in recipes {
        if recipe.codename.is_empty()
            || recipe.codename == "."
            || recipe.codename == ".."
            || recipe.codename == "devices"
            || recipe.codename.contains("..")
            || recipe.codename.contains('/')
            || recipe.codename.contains('\\')
        {
            return Err(SignerError::Registry(RegistryError::InvalidRecipe(
                format!("unsafe codename '{}' for page export", recipe.codename),
            )));
        }

        let page_file = format!("{}.json", recipe.codename);
        let detail = DevicePageDetail {
            schema_version: parsed.schema_version.clone(),
            bundle_key_id: bundle_key_id.clone(),
            bundle_issued_at: bundle_issued_at.clone(),
            bundle_version,
            bundle_expires_at: bundle_expires_at.clone(),
            trust_tier,
            recipe: recipe.clone(),
        };
        let detail_json = serde_json::to_string_pretty(&detail)?;
        let detail_path = out_dir.join(&page_file);
        write_non_symlink_file(&detail_path, &detail_json)?;
        device_files.push(detail_path.display().to_string());

        summaries.push(DevicePageSummary {
            codename: recipe.codename,
            models: recipe.models,
            skus: recipe.skus,
            family: recipe.family,
            unlock_method: recipe.unlock_method,
            unlock_policy: recipe.unlock_policy,
            experimental: recipe.hardware_attestation.experimental,
            hardware_attested: recipe.hardware_attestation.hardware_attested,
            tested_units: recipe.hardware_attestation.tested_units,
            rom_count: recipe.roms.len(),
            has_stock_restore: recipe.stock_restore.is_some(),
            bundle_key_id: bundle_key_id.clone(),
            bundle_issued_at: bundle_issued_at.clone(),
            bundle_version,
            trust_tier,
            page_file,
        });
    }

    let index_path = out_dir.join("devices.json");
    let index_json = serde_json::to_string_pretty(&summaries)?;
    write_non_symlink_file(&index_path, &index_json)?;

    let mut brand_policies = registry.brand_policies().to_vec();
    let (brand_policies_count, brands_path) = if !brand_policies.is_empty() {
        brand_policies.sort_by(|a, b| {
            a.brand
                .to_ascii_lowercase()
                .cmp(&b.brand.to_ascii_lowercase())
                .then_with(|| a.brand.cmp(&b.brand))
        });
        let brand_entries: Vec<BrandPageEntry> = brand_policies
            .into_iter()
            .map(|policy| BrandPageEntry {
                bundle_key_id: bundle_key_id.clone(),
                bundle_issued_at: bundle_issued_at.clone(),
                bundle_version,
                trust_tier,
                policy,
            })
            .collect();
        let brands_file_path = out_dir.join("brands.json");
        let brands_json = serde_json::to_string_pretty(&brand_entries)?;
        write_non_symlink_file(&brands_file_path, &brands_json)?;
        (
            brand_entries.len(),
            Some(brands_file_path.display().to_string()),
        )
    } else {
        (0, None)
    };

    Ok(ExportPagesReport {
        out_dir: out_dir.display().to_string(),
        devices_count: summaries.len(),
        index_path: index_path.display().to_string(),
        device_files,
        brand_policies_count,
        brands_path,
        key_id: bundle_key_id,
        bundle_version,
        trust_tier,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::key_loader::encode_lower_hex;
    use ed25519_dalek::SigningKey;
    use registry::{
        BootloaderUnlockMethod, DeviceFamily, HardwareAttestation, RecipeActionKind, RomEntry,
        UnlockPolicy, VariantConstraints,
    };
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};
    use vault::{UpdateArtifactEntry, UpdatePlatform};

    fn test_seed(tag: u8) -> [u8; 32] {
        let mut seed = [0u8; 32];
        for (idx, slot) in seed.iter_mut().enumerate() {
            *slot = tag.wrapping_add((idx as u8).wrapping_mul(17));
        }
        seed
    }

    fn pkcs8_v1_der_from_seed(seed: [u8; 32]) -> Vec<u8> {
        let mut der = vec![
            0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22,
            0x04, 0x20,
        ];
        der.extend_from_slice(&seed);
        der
    }

    fn pem_from_der(der: &[u8]) -> String {
        const TABLE: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut b64 = String::new();
        for chunk in der.chunks(3) {
            let b0 = chunk[0] as usize;
            let b1 = *chunk.get(1).unwrap_or(&0) as usize;
            let b2 = *chunk.get(2).unwrap_or(&0) as usize;
            let triple = (b0 << 16) | (b1 << 8) | b2;
            b64.push(TABLE[(triple >> 18) & 0x3f] as char);
            b64.push(TABLE[(triple >> 12) & 0x3f] as char);
            b64.push(if chunk.len() > 1 {
                TABLE[(triple >> 6) & 0x3f] as char
            } else {
                '='
            });
            b64.push(if chunk.len() > 2 {
                TABLE[triple & 0x3f] as char
            } else {
                '='
            });
        }
        format!("-----BEGIN PRIVATE KEY-----\r\n{b64}\r\n-----END PRIVATE KEY-----\r\n")
    }

    fn temp_dir_for(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock valid")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("rompilot-signer-{label}-{nanos}"));
        fs::create_dir_all(&dir).expect("temp dir creates");
        dir
    }

    fn sample_recipe() -> DeviceRecipe {
        let digest = "a".repeat(64);
        DeviceRecipe {
            format_version: Some(registry::STABLE_REGISTRY_FORMAT_VERSION.to_string()),
            codename: "bluejay".to_string(),
            models: vec!["Pixel 6a".to_string()],
            skus: vec!["GX7AS".to_string()],
            roms: vec![RomEntry {
                project: "LineageOS".to_string(),
                version: "24.0".to_string(),
                sha256: digest,
                min_anti_rollback: Some(1),
                archive_filename: Some("lineage-24.0.zip".to_string()),
                archive_bytes: Some(1_024_000),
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
    fn key_loader_parses_pkcs8_pem_der_hex_and_raw_and_rejects_bad_keys() {
        let seed = test_seed(0x41);
        let expected_vk_hex =
            encode_lower_hex(&SigningKey::from_bytes(&seed).verifying_key().to_bytes());
        let der = pkcs8_v1_der_from_seed(seed);
        let pem = pem_from_der(&der);
        let hex_seed = encode_lower_hex(&seed);

        let k_pem = LoadedSigningKey::from_bytes_auto(pem.as_bytes()).expect("pem loads");
        let k_der = LoadedSigningKey::from_bytes_auto(&der).expect("der loads");
        let k_hex =
            LoadedSigningKey::from_bytes_auto(format!("{hex_seed}\n").as_bytes()).expect("hex");
        let k_raw = LoadedSigningKey::from_bytes_auto(&seed).expect("raw 32-byte seed");

        assert_eq!(k_pem.verifying_key_hex().unwrap(), expected_vk_hex);
        assert_eq!(k_der.verifying_key_hex().unwrap(), expected_vk_hex);
        assert_eq!(k_hex.verifying_key_hex().unwrap(), expected_vk_hex);
        assert_eq!(k_raw.verifying_key_hex().unwrap(), expected_vk_hex);
        assert!(format!("{k_pem:?}").contains("REDACTED"));

        // PKCS#8 v2 OneAsymmetricKey with embedded [1] BIT STRING public key
        let mut der_v2 = vec![
            0x30, 0x51, 0x02, 0x01, 0x01, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22,
            0x04, 0x20,
        ];
        der_v2.extend_from_slice(&seed);
        der_v2.extend_from_slice(&[0x81, 0x21, 0x00]);
        der_v2.extend_from_slice(&SigningKey::from_bytes(&seed).verifying_key().to_bytes());
        let k_v2 = LoadedSigningKey::from_bytes_auto(&der_v2).expect("v2 pkcs8 loads");
        assert_eq!(k_v2.verifying_key_hex().unwrap(), expected_vk_hex);

        // Mismatched v2 embedded public key is rejected.
        let mut bad_v2 = der_v2.clone();
        let last = bad_v2.len() - 1;
        bad_v2[last] ^= 0xff;
        assert!(matches!(
            LoadedSigningKey::from_bytes_auto(&bad_v2),
            Err(SignerError::InvalidKeyFormat(_))
        ));

        // Encrypted PEM rejected with actionable error.
        let encrypted =
            "-----BEGIN ENCRYPTED PRIVATE KEY-----\nAAAA\n-----END ENCRYPTED PRIVATE KEY-----\n";
        assert!(matches!(
            LoadedSigningKey::from_bytes_auto(encrypted.as_bytes()),
            Err(SignerError::InvalidKeyFormat(_))
        ));

        // Trailing DER garbage rejected.
        let mut trailing_der = der;
        trailing_der.push(0x00);
        assert!(LoadedSigningKey::from_bytes_auto(&trailing_der).is_err());

        // Non-Ed25519 OID rejected.
        let bad_oid_der = pkcs8_v1_der_from_seed(seed)
            .into_iter()
            .enumerate()
            .map(|(idx, b)| if idx == 11 { 0x6e } else { b })
            .collect::<Vec<_>>();
        assert!(LoadedSigningKey::from_bytes_auto(&bad_oid_der).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn key_loader_rejects_symlinks_on_disk() {
        let dir = temp_dir_for("symlink");
        let real_path = dir.join("real.pem");
        let link_path = dir.join("link.pem");
        let pem = pem_from_der(&pkcs8_v1_der_from_seed(test_seed(0x12)));
        fs::write(&real_path, pem).expect("writes real key");
        std::os::unix::fs::symlink(&real_path, &link_path).expect("creates symlink");

        let res = LoadedSigningKey::from_key_file(&link_path);
        assert!(matches!(res, Err(SignerError::Io(_))));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn signs_and_verifies_registry_update_and_publisher_round_trip() {
        let key = LoadedSigningKey::from_bytes_auto(&pkcs8_v1_der_from_seed(test_seed(0x55)))
            .expect("key parses");
        let pub_hex = key.verifying_key_hex().expect("pub hex");

        // 1. Registry
        let bundle = sign_registry_bundle(
            "rompilot-registry-prod-v1",
            "2026-12-16T00:00:00Z",
            2,
            Some("2027-01-01T00:00:00Z"),
            &[sample_recipe()],
            &key,
        )
        .expect("registry signs");
        let bundle_json = bundle.to_pretty_json().expect("pretty json");
        let summary = verify_signed_artifact(
            ArtifactKind::Registry,
            &bundle_json,
            &VerifyOptions {
                pubkey_hex: &pub_hex,
                now_utc: Some("2026-12-16T01:00:00Z"),
                current_app_version: None,
                allow_prerelease: false,
                expected_codename: None,
                allowed_hosts: &[],
                allowed_suffixes: &[],
            },
        )
        .expect("registry verifies offline");
        assert_eq!(summary.key_id, "rompilot-registry-prod-v1");
        assert_eq!(summary.trust_tier, TrustTier::PinnedProductionKey);

        // 2. Auto-Update
        let upd_payload = UpdatePayload {
            release_notes_url: Some(
                "https://github.com/virtual-atharvv/RomPilot/releases/tag/v0.1.0".to_string(),
            ),
            summary: "Offline test release".to_string(),
            artifacts: vec![
                UpdateArtifactEntry {
                    platform: UpdatePlatform::Linux,
                    filename: "RomPilot-0.1.0.deb".to_string(),
                    url: "https://github.com/virtual-atharvv/RomPilot/releases/download/v0.1.0/RomPilot-0.1.0.deb".to_string(),
                    sha256: "b".repeat(64),
                    bytes: 42_000_000,
                },
                UpdateArtifactEntry {
                    platform: UpdatePlatform::Windows,
                    filename: "RomPilot-0.1.0-setup.exe".to_string(),
                    url: "https://github.com/virtual-atharvv/RomPilot/releases/download/v0.1.0/RomPilot-0.1.0-setup.exe".to_string(),
                    sha256: "c".repeat(64),
                    bytes: 48_000_000,
                },
            ],
        };
        let upd = sign_update_manifest(
            "rompilot-release-prod-v1",
            "2026-12-16T00:00:00Z",
            Some("2027-02-01T00:00:00Z"),
            3,
            UpdateChannel::Stable,
            "0.1.0",
            &upd_payload,
            DEFAULT_ALLOWED_UPDATE_HOSTS,
            &key,
        )
        .expect("update signs");
        let upd_json = upd.to_pretty_json().expect("pretty json");
        let upd_summary = verify_signed_artifact(
            ArtifactKind::Update,
            &upd_json,
            &VerifyOptions {
                pubkey_hex: &pub_hex,
                now_utc: Some("2026-12-16T01:00:00Z"),
                current_app_version: Some("0.0.1"),
                allow_prerelease: false,
                expected_codename: None,
                allowed_hosts: DEFAULT_ALLOWED_UPDATE_HOSTS,
                allowed_suffixes: &[],
            },
        )
        .expect("update verifies offline");
        assert!(upd_summary.details.contains("2 platform artifact(s)"));

        // 3. Telegram Path B Publisher Manifest
        let pub_payload = PublisherPayload {
            codename: "bluejay".to_string(),
            project: "CustomOSS".to_string(),
            version: "1.2".to_string(),
            android: Some("16".to_string()),
            download_url:
                "https://sourceforge.net/projects/crdroid/files/bluejay/custom.zip/download"
                    .to_string(),
            sha256: "d".repeat(64),
            bytes: 999_000_000,
            published_at: "2026-12-15T12:00:00Z".to_string(),
            maintainer_claim: Some("Tested VoLTE on Airtel".to_string()),
        };
        let pub_manifest = sign_publisher_manifest(
            "alice-k1",
            "alice",
            "@alice_bluejay",
            2,
            "2026-12-16T00:00:00Z",
            "2026-12-30T00:00:00Z",
            &pub_payload,
            DEFAULT_SOURCE_DOWNLOAD_HOSTS,
            DEFAULT_SOURCE_DOWNLOAD_SUFFIXES,
            &key,
        )
        .expect("publisher manifest signs");
        let pub_json = serde_json::to_string_pretty(&pub_manifest).expect("pretty json");
        let pub_summary = verify_signed_artifact(
            ArtifactKind::Publisher,
            &pub_json,
            &VerifyOptions {
                pubkey_hex: &pub_hex,
                now_utc: Some("2026-12-16T01:00:00Z"),
                current_app_version: None,
                allow_prerelease: false,
                expected_codename: Some("bluejay"),
                allowed_hosts: &[],
                allowed_suffixes: &[],
            },
        )
        .expect("publisher verifies offline");
        assert!(pub_summary.details.contains("NOT vouched safe"));

        // Tamper test: flipped signature/payload must fail verification.
        let tampered_pub_json = pub_json.replace("CustomOSS", "FakeOSS");
        assert!(verify_signed_artifact(
            ArtifactKind::Publisher,
            &tampered_pub_json,
            &VerifyOptions {
                pubkey_hex: &pub_hex,
                now_utc: Some("2026-12-16T01:00:00Z"),
                current_app_version: None,
                allow_prerelease: false,
                expected_codename: None,
                allowed_hosts: &[],
                allowed_suffixes: &[],
            },
        )
        .is_err());
    }

    #[test]
    fn formats_pinned_key_snippet() {
        let vk = LoadedSigningKey::from_bytes_auto(&test_seed(0x7a))
            .expect("key loads")
            .verifying_key_hex()
            .expect("pub hex");
        let snippet = format_pinned_key_rust_snippet("rompilot-registry-prod-v1", &vk)
            .expect("snippet formats");
        assert_eq!(
            snippet,
            format!("(\"rompilot-registry-prod-v1\", \"{vk}\"),")
        );
        assert!(format_pinned_key_rust_snippet("bad key id", &vk).is_err());
    }

    fn attested_or_provenanced_recipe(codename: &str, model: &str) -> DeviceRecipe {
        let mut r = sample_recipe();
        r.codename = codename.to_string();
        r.models = vec![model.to_string()];
        r.hardware_attestation.notes =
            "Retrieved 2026-12-18 UTC | Source: https://wiki.lineageos.org/devices/bluejay/install"
                .to_string();
        r
    }

    #[test]
    fn lint_registry_and_bundle_registry_validate_recipes_and_brands() {
        let dir = temp_dir_for("lint-bundle");
        let recipes_dir = dir.join("recipes");
        let brands_dir = dir.join("brands");
        fs::create_dir_all(&recipes_dir).expect("recipes dir");
        fs::create_dir_all(&brands_dir).expect("brands dir");

        let r1 = attested_or_provenanced_recipe("bluejay", "Pixel 6a");
        let r2 = attested_or_provenanced_recipe("dubai", "XT2203-1");
        fs::write(
            recipes_dir.join("bluejay.json"),
            serde_json::to_string_pretty(&r1).expect("json"),
        )
        .expect("write bluejay");
        fs::write(
            recipes_dir.join("dubai.json"),
            serde_json::to_string_pretty(&r2).expect("json"),
        )
        .expect("write dubai");
        fs::write(recipes_dir.join("README.md"), "# Ignored non-json\n").expect("write readme");

        let brand = serde_json::json!({
            "format_version": "1.0.0",
            "brand": "huawei",
            "display_name": "Huawei",
            "status": "discontinued",
            "unlock_method": "none",
            "summary": "Huawei discontinued official bootloader unlock codes in May 2018.",
            "provenance": [
                {
                    "source_url": "https://consumer.huawei.com/en/community/details/Unlock-HUAWEI-bootloader/topicId-153194/",
                    "retrieved_at": "2026-12-18"
                }
            ]
        });
        fs::write(
            brands_dir.join("huawei.json"),
            serde_json::to_string_pretty(&brand).expect("brand json"),
        )
        .expect("write brand");

        let attestations_dir = dir.join("attestations");
        fs::create_dir_all(&attestations_dir).expect("attestations dir");
        let attestation = serde_json::json!({
            "format_version": "1.0.0",
            "attestation_id": "signer-test-bluejay-install-2026-12-20",
            "attester": "signer-test",
            "codename": "bluejay",
            "model": "Pixel 6a",
            "rom_project": "LineageOS",
            "rom_version": "24.0",
            "rom_sha256": "a".repeat(64),
            "outcome": "install_succeeded",
            "tested_units": 1,
            "attested_at": "2026-12-20",
            "notes": "Synthetic signer test fixture, not a real attestation.",
            "provenance": [
                {
                    "fact": "Synthetic fixture provenance",
                    "source_url": "https://wiki.lineageos.org/devices/bluejay/install",
                    "retrieved_at": "2026-12-20"
                }
            ]
        });
        fs::write(
            attestations_dir.join("signer-test-bluejay-install-2026-12-20.json"),
            serde_json::to_string_pretty(&attestation).expect("attestation json"),
        )
        .expect("write attestation");

        let report = lint_registry(
            Some(&recipes_dir),
            Some(&brands_dir),
            Some(&attestations_dir),
        )
        .expect("valid lint passes");
        assert_eq!(report.recipes_checked, 2);
        assert_eq!(report.brand_policies_checked, 1);
        assert_eq!(report.attestations_checked, 1);
        assert!(report.violations.is_empty());

        let bundled = bundle_registry_dir(&recipes_dir).expect("bundles cleanly");
        assert_eq!(bundled.len(), 2);
        assert_eq!(bundled[0].codename, "bluejay");
        assert_eq!(bundled[1].codename, "dubai");

        // Adding a shell-injected / un-provenanced recipe must fail both lint_registry and bundle_registry_dir.
        let mut bad = attested_or_provenanced_recipe("evil", "Evil && rm -rf /");
        bad.hardware_attestation.notes = "no url or date".to_string();
        fs::write(
            recipes_dir.join("evil.json"),
            serde_json::to_string_pretty(&bad).expect("bad json"),
        )
        .expect("write evil");
        assert!(lint_registry(Some(&recipes_dir), None, None).is_err());
        assert!(bundle_registry_dir(&recipes_dir).is_err());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_pages_succeeds_for_signed_bundle_and_fails_closed_when_tampered_or_wrong_key() {
        let dir = temp_dir_for("export-pages");
        let out_ok = dir.join("pages-ok");
        let out_tampered = dir.join("pages-tampered");
        let out_wrong_key = dir.join("pages-wrong-key");
        let out_expired = dir.join("pages-expired");

        let key = LoadedSigningKey::from_bytes_auto(&test_seed(0x3a)).expect("key");
        let other_key = LoadedSigningKey::from_bytes_auto(&test_seed(0x7b)).expect("other key");
        let pub_hex = key.verifying_key_hex().expect("pub hex");
        let other_pub_hex = other_key.verifying_key_hex().expect("other pub hex");

        let r1 = attested_or_provenanced_recipe("bluejay", "Pixel 6a");
        let r2 = attested_or_provenanced_recipe("kebab", "KB2005");
        let bundle = sign_registry_bundle(
            "rompilot-registry-prod-v1",
            "2026-12-18T00:00:00Z",
            1,
            Some("2027-06-01T00:00:00Z"),
            &[r2, r1],
            &key,
        )
        .expect("signs bundle");
        let bundle_json = bundle.to_pretty_json().expect("bundle json");

        let report = export_pages_from_bundle_json(
            &bundle_json,
            &pub_hex,
            &out_ok,
            Some("2026-12-18T12:00:00Z"),
        )
        .expect("signed bundle exports pages");
        assert_eq!(report.devices_count, 2);
        assert_eq!(report.brand_policies_count, 0);
        assert!(report.brands_path.is_none());
        assert_eq!(report.trust_tier, TrustTier::PinnedProductionKey);
        assert!(out_ok.join("devices.json").is_file());
        assert!(out_ok.join("bluejay.json").is_file());
        assert!(out_ok.join("kebab.json").is_file());
        assert!(!out_ok.join("brands.json").exists());

        let index: Vec<DevicePageSummary> = serde_json::from_str(
            &fs::read_to_string(out_ok.join("devices.json")).expect("reads index"),
        )
        .expect("parses index");
        assert_eq!(index.len(), 2);
        assert_eq!(index[0].codename, "bluejay");
        assert_eq!(index[0].page_file, "bluejay.json");
        assert_eq!(index[1].codename, "kebab");

        let detail: DevicePageDetail = serde_json::from_str(
            &fs::read_to_string(out_ok.join("bluejay.json")).expect("reads detail"),
        )
        .expect("parses detail");
        assert_eq!(detail.recipe.codename, "bluejay");
        assert_eq!(detail.bundle_version, 1);

        // Tampered payload fails closed and must NOT create output files.
        let tampered_json = bundle_json.replace("Pixel 6a", "Pixel 99");
        assert!(export_pages_from_bundle_json(
            &tampered_json,
            &pub_hex,
            &out_tampered,
            Some("2026-12-18T12:00:00Z"),
        )
        .is_err());
        assert!(!out_tampered.exists());

        // Wrong verifying key fails closed.
        assert!(export_pages_from_bundle_json(
            &bundle_json,
            &other_pub_hex,
            &out_wrong_key,
            Some("2026-12-18T12:00:00Z"),
        )
        .is_err());
        assert!(!out_wrong_key.exists());

        // Expired bundle fails closed.
        assert!(export_pages_from_bundle_json(
            &bundle_json,
            &pub_hex,
            &out_expired,
            Some("2028-01-01T00:00:00Z"),
        )
        .is_err());
        assert!(!out_expired.exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn bundle_brands_dir_sign_and_export_pages_handles_brand_policies_and_fails_closed() {
        let dir = temp_dir_for("brands-bundle-export");
        let brands_dir = dir.join("brands");
        let pages_dir = dir.join("pages");
        let bad_pages_dir = dir.join("pages-tampered-brand");
        fs::create_dir_all(&brands_dir).expect("brands dir");

        let samsung = serde_json::json!({
            "format_version": "1.0.0",
            "brand": "samsung",
            "display_name": "Samsung",
            "status": "never_supported",
            "unlock_method": "none",
            "summary": "Samsung One UI 8+ removes OEM unlocking.",
            "provenance": [{
                "source_url": "https://docs.samsungknox.com/admin/knox-platform-for-enterprise/",
                "retrieved_at": "2026-12-18"
            }]
        });
        let huawei = serde_json::json!({
            "format_version": "1.0.0",
            "brand": "huawei",
            "display_name": "Huawei",
            "status": "discontinued",
            "unlock_method": "none",
            "summary": "Huawei discontinued official bootloader unlock codes in May 2018.",
            "provenance": [{
                "source_url": "https://consumer.huawei.com/en/community/details/Unlock-HUAWEI-bootloader/topicId-153194/",
                "retrieved_at": "2026-12-18"
            }]
        });
        fs::write(
            brands_dir.join("samsung.json"),
            serde_json::to_string_pretty(&samsung).expect("json"),
        )
        .expect("writes samsung");
        fs::write(
            brands_dir.join("huawei.json"),
            serde_json::to_string_pretty(&huawei).expect("json"),
        )
        .expect("writes huawei");

        let bundled_brands = bundle_brands_dir(&brands_dir).expect("brands bundle cleanly");
        assert_eq!(bundled_brands.len(), 2);
        assert_eq!(bundled_brands[0].brand, "huawei");
        assert_eq!(bundled_brands[1].brand, "samsung");

        let key = LoadedSigningKey::from_bytes_auto(&test_seed(0x88)).expect("key");
        let pub_hex = key.verifying_key_hex().expect("pub hex");
        let recipe = attested_or_provenanced_recipe("bluejay", "Pixel 6a");

        let bundle = sign_registry_bundle_with_brands(
            "rompilot-registry-prod-v1",
            "2026-12-20T00:00:00Z",
            2,
            Some("2027-06-01T00:00:00Z"),
            &[recipe],
            &bundled_brands,
            &key,
        )
        .expect("signs bundle with brands");
        let bundle_json = bundle.to_pretty_json().expect("bundle json");

        let summary = verify_signed_artifact(
            ArtifactKind::Registry,
            &bundle_json,
            &VerifyOptions {
                pubkey_hex: &pub_hex,
                now_utc: Some("2026-12-20T12:00:00Z"),
                current_app_version: None,
                allow_prerelease: false,
                expected_codename: None,
                allowed_hosts: &[],
                allowed_suffixes: &[],
            },
        )
        .expect("verifies bundle with brand policies");
        assert!(summary.details.contains("2 brand policy/policies"));

        let export_report = export_pages_from_bundle_json(
            &bundle_json,
            &pub_hex,
            &pages_dir,
            Some("2026-12-20T12:00:00Z"),
        )
        .expect("exports pages with brands.json");
        assert_eq!(export_report.devices_count, 1);
        assert_eq!(export_report.brand_policies_count, 2);
        assert!(export_report.brands_path.is_some());
        assert!(pages_dir.join("devices.json").is_file());
        assert!(pages_dir.join("bluejay.json").is_file());
        assert!(pages_dir.join("brands.json").is_file());

        let exported_raw = fs::read_to_string(pages_dir.join("brands.json")).expect("reads brands");
        let exported_entries: Vec<BrandPageEntry> =
            serde_json::from_str(&exported_raw).expect("parses BrandPageEntry");
        assert_eq!(exported_entries.len(), 2);
        assert_eq!(exported_entries[0].policy.brand, "huawei");
        assert_eq!(exported_entries[1].policy.brand, "samsung");
        assert_eq!(exported_entries[0].bundle_version, 2);
        let exported_policies: Vec<BrandUnlockPolicy> =
            serde_json::from_str(&exported_raw).expect("parses BrandUnlockPolicy");
        assert_eq!(exported_policies, bundled_brands);

        // Tampering with brand_policies fails closed without creating output files.
        let tampered_brand_json = bundle_json.replace(
            "Samsung One UI 8+ removes OEM unlocking.",
            "Samsung allows all unlocks.",
        );
        assert!(export_pages_from_bundle_json(
            &tampered_brand_json,
            &pub_hex,
            &bad_pages_dir,
            Some("2026-12-20T12:00:00Z"),
        )
        .is_err());
        assert!(!bad_pages_dir.exists());

        // Invalid brand policy in brands_dir fails bundle_brands_dir.
        let bad_brand = serde_json::json!({
            "format_version": "1.0.0",
            "brand": "invalid_http",
            "display_name": "Invalid",
            "status": "never_supported",
            "unlock_method": "none",
            "summary": "Insecure provenance url.",
            "provenance": [{
                "source_url": "http://insecure.example",
                "retrieved_at": "2026-12-20"
            }]
        });
        fs::write(
            brands_dir.join("invalid.json"),
            serde_json::to_string_pretty(&bad_brand).expect("json"),
        )
        .expect("writes bad brand");
        assert!(matches!(
            bundle_brands_dir(&brands_dir),
            Err(SignerError::Registry(RegistryError::InvalidBrandPolicy(_)))
        ));

        let _ = fs::remove_dir_all(&dir);
    }
}
