#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

#[cfg(all(feature = "dev-key-override", not(debug_assertions)))]
compile_error!(
    "dev-key-override cannot be enabled in release desktop builds (`not(debug_assertions)`)"
);
#[cfg(all(feature = "dev-sim", not(debug_assertions)))]
compile_error!(
    "dev-sim simulator feature cannot be enabled in release desktop builds (`not(debug_assertions)`)"
);

#[cfg(feature = "test-flash")]
use executor::first_flight::{
    execute_first_flight_install, validate_guided_inspection_gate, FirstFlightConfig,
    FirstFlightOutcome,
};
#[cfg(feature = "test-flash")]
use executor::lifeline::{execute_lifeline_restore, LifelineOutcome, LifelineRestoreConfig};
#[cfg(any(test, feature = "dev-sim"))]
use executor::InterruptPoint;
#[cfg(any(test, feature = "dev-sim", feature = "test-flash"))]
use executor::Step5ProgressLedger;
#[cfg(feature = "test-flash")]
use executor::{
    check_journal_resume_safety, evaluate_step5_preflight, execute_expert_lane_install,
    preview_step5_commands, ExecutionJournal, ExpertLaneConfig, ExpertLaneOutcome,
    Step5DryRunPlanReport, Step5Operation, Step5PreflightInput, Step5PreflightReport,
};
use inspect::{
    inspect_staged_file, redacted_file_label, InspectLimits, InspectRequest, InspectionReport,
    OfficialSourceHashMatch, PairedRomContext, TrustLevel, VerifiedRegistryMatch,
};
use planner::{build_verified_plan_for_trust, ensure_production_attested_recipe, FlashPlan};
use probe::{
    build_incident_triage_report, build_opt_in_diagnostics_bundle, discover_devices,
    discover_devices_dedup, discover_fastboot_devices, discover_mdns_services,
    pair_and_connect_with_code, pair_from_qr_mdns, parse_getprop_dump_to_probe_report,
    probe_fastboot_read_only, render_qr_svg, report::SCOUT_SCHEMA_VERSION, scan_read_only_for,
    scrub_diagnostic_text, CheckedTrustTier, DeviceConnectionState, DeviceProfile,
    DiagnosticsBundle, DiagnosticsRequest, DiscoveredDevice, FastbootDevice, FastbootProbeReport,
    IncidentTriageReport, IncidentTriageRequest, LocalCheckMetrics, MdnsService, PairingOutcome,
    PairingQrPayload, ProbeError, ProbeReport, ScoutEvidenceItem, ScoutReport, TransportMode,
};
#[cfg(feature = "test-flash")]
use registry::BootloaderUnlockMethod;
#[cfg(any(test, feature = "dev-sim"))]
use registry::DeviceFamily;
use registry::{
    pinned_keys::{PRODUCTION_REGISTRY_PINNED_KEYS, PRODUCTION_UPDATE_PINNED_KEYS},
    BrandUnlockPolicy, Registry, RegistryCompatibilityReport, RegistryTrustPolicy, SignatureStatus,
    TrustTier,
};
use serde::{Deserialize, Serialize};
#[cfg(any(test, feature = "dev-sim"))]
use sim::{
    build_sim_rehearsal_plan as build_sim_rehearsal_core, evaluate_sim_oracle_scenario,
    inspect_sim_lifeline_fastboot, run_exhaustive_rehearsal_fault_matrix, run_fake_scan,
    run_fake_scout_scan, run_sim_armor_suite as run_sim_armor_suite_core,
    run_sim_first_flight_single as run_sim_first_flight_single_core,
    run_sim_first_flight_suite as run_sim_first_flight_suite_core,
    run_sim_fleet_family as run_sim_fleet_family_core,
    run_sim_fleet_suite as run_sim_fleet_suite_core,
    run_sim_ga_readiness_suite as run_sim_ga_readiness_suite_core,
    run_sim_lifeline_consecutive_suite as run_sim_lifeline_suite_core,
    run_sim_lifeline_single as run_sim_lifeline_single_core,
    run_sim_public_beta_suite as run_sim_public_beta_suite_core,
    run_sim_vault_scenario as run_sim_vault_core, run_single_sim_rehearsal,
    RehearsalFaultCaseResult, SimArmorSuiteReport, SimFirstFlightFault, SimFirstFlightRunResult,
    SimFirstFlightSuiteReport, SimFleetFamilyGateResult, SimFleetSuiteReport, SimGaReadinessReport,
    SimLifelineRunResult, SimLifelineSuiteReport, SimOracleOutcome, SimOracleScenario,
    SimPublicBetaSuiteReport, SimRehearsalMatrixReport, SimRehearsalPlanDto, SimTransport,
    SimVaultOutcome, SimVaultScenario, SimulatedPhone,
};
use sources::{
    current_epoch_secs, search_all_sources, AggregatedSearchReport, MetadataCache,
    PublisherTrustPolicy, ReqwestSourceHttpClient, SignedPublisherManifest, SourceHttpClient,
    VerifiedPublisherManifest, DEFAULT_SOURCE_DOWNLOAD_HOSTS, DEFAULT_SOURCE_DOWNLOAD_SUFFIXES,
    MAX_SOURCE_REDIRECT_HOPS,
};
#[cfg(any(test, feature = "test-flash"))]
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use tauri::Manager;
#[cfg(feature = "test-flash")]
use transport::{
    launch_verified_update_installer, CommandOutput, CommandSpec, HostEnvironmentProvider,
    ProcessTransport, SystemHostEnvironment, Transport, TransportAction, TransportError,
};
#[cfg(not(feature = "test-flash"))]
use transport::{
    launch_verified_update_installer, CommandOutput, CommandSpec, ProcessTransport, Transport,
    TransportAction, TransportError,
};
use vault::{
    build_media_pull_spec, check_platform_tools_status, create_verified_backup,
    install_platform_tools as install_platform_tools_core, open_regular_non_symlink_bounded,
    open_verified_for_flash, resumable_download_and_verify, stage_file_for_inspection,
    stage_verified_update_download, validate_archive_member_path, verify_backup_on_disk,
    verify_signed_update_manifest as verify_signed_update_manifest_core, ArchiveEntryKind,
    BackupManifest, BackupSource, DownloadFetcher, DownloadSpec, PlatformToolsStatus,
    ReqwestBlockingFetcher, StagedUpdateInstall, UpdatePlatform, UpdateTrustPolicy, VaultError,
    VerifiedUpdatePlan, BACKUP_LIMITATION_NOTICE, DEFAULT_ALLOWED_UPDATE_HOSTS,
    PLATFORM_TOOLS_ALLOWED_HOSTS,
};
#[cfg(any(test, feature = "test-flash"))]
use vault::{build_verified_media_restore_spec, restore_and_verify_backup, RestoreTarget};
use verdict::{assess_with_brands, OracleAssessment};

/// Process-wide ADR 0013 mutual-exclusion flag guarding active flash / stock recovery vs updater.
static ACTIVE_FLASH_IN_PROGRESS: AtomicBool = AtomicBool::new(false);
static STAGED_UPDATE_STATE: OnceLock<Mutex<Option<StagedUpdateInstall>>> = OnceLock::new();

const ACTIVE_FLASH_UPDATER_BLOCK_MSG: &str =
    "Updater blocked: a device flash or stock recovery operation is currently in progress (ADR 0013 / D-013).";
const MAX_UPDATE_MANIFEST_BYTES: usize = 2 * 1024 * 1024;
const MAX_STEP5_JOURNAL_BYTES: usize = 2 * 1024 * 1024;

/// Returns `true` when any live Step 5 flash or stock-recovery command holds the ADR 0013 lock.
pub fn is_active_flash_in_progress() -> bool {
    ACTIVE_FLASH_IN_PROGRESS.load(Ordering::Acquire)
}

fn ensure_no_active_flash_for_updater() -> Result<(), String> {
    if is_active_flash_in_progress() {
        Err(ACTIVE_FLASH_UPDATER_BLOCK_MSG.to_string())
    } else {
        Ok(())
    }
}

fn shared_staged_update_state() -> &'static Mutex<Option<StagedUpdateInstall>> {
    STAGED_UPDATE_STATE.get_or_init(|| Mutex::new(None))
}

#[cfg(any(test, feature = "test-flash"))]
struct ActiveFlashLockGuard;

#[cfg(any(test, feature = "test-flash"))]
impl ActiveFlashLockGuard {
    fn try_acquire() -> Result<Self, String> {
        ACTIVE_FLASH_IN_PROGRESS
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map(|_| Self)
            .map_err(|_| {
                "Another device flash or stock recovery operation is already in progress (ADR 0013 / D-013)."
                    .to_string()
            })
    }
}

#[cfg(any(test, feature = "test-flash"))]
impl Drop for ActiveFlashLockGuard {
    fn drop(&mut self) {
        ACTIVE_FLASH_IN_PROGRESS.store(false, Ordering::Release);
    }
}

/// Compile-time capability flags & key provisioning posture surfaced read-only to the UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RuntimeModeDto {
    pub app_version: String,
    pub dev_sim_enabled: bool,
    pub dev_key_override_enabled: bool,
    pub real_flash_enabled: bool,
    pub release_keys_provisioned: bool,
    pub update_keys_provisioned: bool,
    pub active_flash_in_progress: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FetchedUpdateManifestDto {
    pub manifest_json: String,
    pub plan: VerifiedUpdatePlan,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StagedUpdateInstallDto {
    pub app_version: String,
    pub manifest_version: u64,
    pub key_id: String,
    pub trust_tier: TrustTier,
    pub filename: String,
    pub bytes: u64,
    pub staged_sha256: String,
    pub resumed_from_bytes: u64,
    pub needs_user_confirmation: bool,
    pub staged_ready: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LaunchedUpdateDto {
    pub app_version: String,
    pub filename: String,
    pub staged_sha256: String,
    pub launched: bool,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct LatestStep5IncidentContextDto {
    pub found: bool,
    pub codename: Option<String>,
    pub model: Option<String>,
    pub previous_firmware_version: Option<String>,
    pub operation_kind: Option<String>,
    pub failing_step: Option<String>,
    pub last_interrupt_safe: bool,
    pub journal_file_label: Option<String>,
    pub journal_entries_redacted: Vec<String>,
}

/// Read-only Step 5 milestone counter & safe-resume state surfaced to the UI.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct Step5ProgressDto {
    pub stock_restores_completed: u8,
    pub guided_installs_completed: u8,
    pub expert_installs_completed: u8,
    pub stock_streak_satisfied: bool,
    pub expert_lane_unlocked: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_operation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_journal_file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_interrupted_step: Option<String>,
    pub last_interrupt_safe: bool,
}

/// Read-only USB bootloader / fastboot discovery snapshot (live hardware or dev simulator).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UsbFastbootSnapshotDto {
    pub devices: Vec<FastbootDevice>,
    pub probe: Option<FastbootProbeReport>,
    pub note: String,
}

/// JSON-serializable response returned by the dev-only `run_sim_scan` command.
#[cfg(any(test, feature = "dev-sim"))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SimScanResponse {
    pub codename: String,
    pub model: String,
    pub verdict_kind: String,
    pub verdict_reason: String,
    pub evidence_count: usize,
    pub redacted: bool,
    pub all_commands_read_only: bool,
    pub recorded_commands_count: usize,
}

/// QR pairing payload SVG and URI returned by `generate_pairing_qr`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PairingQrResponse {
    pub qr_uri: String,
    pub qr_svg: String,
    pub service_name: String,
}

/// Combined device and mDNS endpoint discovery response for v0.1 Scout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScoutDiscoveryResponse {
    pub devices: Vec<DiscoveredDevice>,
    pub mdns_services: Vec<MdnsService>,
    pub m_dns_error_or_note: Option<String>,
    pub merged_duplicates_count: usize,
}

/// Exportable v0.1 Scout scan result containing the structured report, JSON, Markdown,
/// and scrubbed shareable Markdown for community/maintainer sharing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScoutScanResultDto {
    pub report: ScoutReport,
    pub json_export: String,
    pub markdown_export: String,
    pub share_markdown_export: String,
}

/// Fail-closed v0.2 Oracle evaluation response including signature verification status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OracleEvaluationDto {
    pub assessment: OracleAssessment,
    pub signature_error: Option<String>,
    pub loaded_recipes_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trust_tier: Option<TrustTier>,
}

/// Exported offline, privacy-scrubbed `v0.8 Armor` opt-in diagnostics payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OptInDiagnosticsDto {
    pub bundle: DiagnosticsBundle,
    pub json: String,
    pub markdown: String,
}

/// Fail-closed v0.3 Vault artifact SHA-256 verification response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArtifactVerifyDto {
    pub verified: bool,
    pub actual_sha256: Option<String>,
    pub bytes: Option<u64>,
    pub message: String,
    pub backup_limitation_notice: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DropCheckResultDto {
    pub report: InspectionReport,
    pub share_markdown_export: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VerifiedPublisherManifestDto {
    pub verified: VerifiedPublisherManifest,
    pub discovery_notice: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SourceDownloadResultDto {
    pub verified_path: String,
    pub sha256: String,
    pub bytes: u64,
    pub resumed_from_bytes: u64,
}

/// Zero-write v0.4 Flash Plan Rehearsal DTO returned by `preview_read_only_flash_plan`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReadOnlyFlashPlanPreviewDto {
    pub assessment: OracleAssessment,
    pub signature_error: Option<String>,
    pub loaded_recipes_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trust_tier: Option<TrustTier>,
    pub plan: Option<FlashPlan>,
    pub refusal_reason: Option<String>,
    pub production_r4_eligible: bool,
    pub production_r4_reason: Option<String>,
    pub read_only_rehearsal: bool,
    pub device_writes_executed: u32,
}

/// Read-only Vault media pull + SHA-256 manifest response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VaultBackupResultDto {
    pub manifest: BackupManifest,
    pub file_count: usize,
    pub total_bytes: u64,
    pub folders_requested: Vec<String>,
    pub folders_absent_on_device: Vec<String>,
    pub limitation_notice: String,
    pub device_writes_executed: u32,
}

/// Offline Vault manifest verification response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VaultBackupVerifyDto {
    pub verified: bool,
    pub manifest: Option<BackupManifest>,
    pub file_count: usize,
    pub total_bytes: u64,
    pub message: String,
    pub limitation_notice: String,
}

/// `test-flash`-only verified media recovery result.
#[cfg(any(test, feature = "test-flash"))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VaultRestoreResultDto {
    pub restored_files_count: usize,
    pub limitation_notice: String,
    pub note: String,
}

struct CountingTransport<T> {
    inner: T,
    commands_executed: AtomicUsize,
    all_read_only: AtomicBool,
}

impl<T> CountingTransport<T> {
    fn new(inner: T) -> Self {
        Self {
            inner,
            commands_executed: AtomicUsize::new(0),
            all_read_only: AtomicBool::new(true),
        }
    }

    fn count(&self) -> usize {
        self.commands_executed.load(Ordering::Relaxed)
    }

    fn all_commands_read_only(&self) -> bool {
        self.all_read_only.load(Ordering::Relaxed)
    }
}

impl<T: Transport> Transport for CountingTransport<T> {
    fn execute(&self, spec: &CommandSpec) -> Result<CommandOutput, TransportError> {
        let is_safe = spec.is_read_only() && spec.validate_scout_safe().is_ok();
        if !is_safe {
            self.all_read_only.store(false, Ordering::Relaxed);
        }
        self.commands_executed.fetch_add(1, Ordering::Relaxed);
        self.inner.execute(spec)
    }
}

fn resolve_app_data_root(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_local_data_dir()
        .map_err(|err| format!("failed to resolve app data directory: {err}"))
}

/// Falls back to PATH only when no managed install exists, never when one fails verification.
fn scout_transport_for_data_root(data_root: Option<&Path>) -> Result<ProcessTransport, String> {
    if let Some(root) = data_root {
        if std::fs::symlink_metadata(root.join("platform-tools")).is_ok() {
            let status = check_platform_tools_status(root).map_err(|err| err.to_string())?;
            if !status.installed {
                return Err(
                    "Managed platform-tools failed verification. Reinstall them from the app."
                        .to_string(),
                );
            }
            return Ok(ProcessTransport::scout_readonly_with_dir(PathBuf::from(
                status.install_dir,
            )));
        }
    }
    Ok(ProcessTransport::scout_readonly())
}

fn get_platform_tools_status_in_dir(data_root: &Path) -> Result<PlatformToolsStatus, String> {
    check_platform_tools_status(data_root).map_err(|err| err.to_string())
}

fn install_platform_tools_in_dir(
    data_root: &Path,
    license_accepted: bool,
) -> Result<PlatformToolsStatus, String> {
    let fetcher =
        ReqwestBlockingFetcher::new(PLATFORM_TOOLS_ALLOWED_HOSTS).map_err(|err| err.to_string())?;
    install_platform_tools_core(
        &fetcher,
        data_root,
        license_accepted,
        UpdatePlatform::current_host(),
    )
    .map_err(|err| err.to_string())
}

/// Returns compile-time feature posture and pinned-key provisioning state for the UI.
#[tauri::command]
fn get_runtime_mode() -> RuntimeModeDto {
    RuntimeModeDto {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        dev_sim_enabled: cfg!(feature = "dev-sim"),
        dev_key_override_enabled: cfg!(feature = "dev-key-override"),
        real_flash_enabled: cfg!(feature = "test-flash"),
        release_keys_provisioned: !PRODUCTION_REGISTRY_PINNED_KEYS.is_empty(),
        update_keys_provisioned: !PRODUCTION_UPDATE_PINNED_KEYS.is_empty(),
        active_flash_in_progress: is_active_flash_in_progress(),
    }
}

#[cfg(any(test, feature = "dev-sim", feature = "test-flash"))]
fn step5_ledger_file_path(data_root: &Path) -> PathBuf {
    data_root.join("journals").join("step5_ledger.json")
}

#[cfg(feature = "test-flash")]
fn step5_session_journal_path(data_root: &Path) -> PathBuf {
    data_root.join("journals").join("step5_active.journal.json")
}

#[cfg(any(test, feature = "dev-sim", feature = "test-flash"))]
fn step5_progress_to_dto(ledger: &Step5ProgressLedger) -> Step5ProgressDto {
    let last_operation = ledger.last_operation.and_then(|op| {
        serde_json::to_value(op)
            .ok()
            .and_then(|val| val.as_str().map(str::to_string))
    });
    Step5ProgressDto {
        stock_restores_completed: ledger.stock_restores_completed,
        guided_installs_completed: ledger.guided_installs_completed,
        expert_installs_completed: ledger.expert_installs_completed,
        stock_streak_satisfied: ledger.stock_streak_satisfied(),
        expert_lane_unlocked: ledger.expert_lane_unlocked(),
        last_operation,
        last_journal_file: ledger.last_journal_file.clone(),
        last_interrupted_step: ledger.last_interrupted_step.clone(),
        last_interrupt_safe: ledger.last_interrupt_safe,
    }
}

#[cfg(any(test, feature = "dev-sim", feature = "test-flash"))]
fn load_step5_progress_in_dir(data_root: &Path) -> Result<Step5ProgressLedger, String> {
    let path = step5_ledger_file_path(data_root);
    Step5ProgressLedger::load_from_path(&path)
        .map_err(|err| redact_local_path_in_error(&err.to_string(), &path))
}

/// Returns read-only Step 5 milestone counts and safe-resume status.
#[tauri::command]
fn get_step5_progress(app: tauri::AppHandle) -> Result<Step5ProgressDto, String> {
    #[cfg(any(test, feature = "dev-sim", feature = "test-flash"))]
    {
        let data_root = resolve_app_data_root(&app)?;
        let ledger = load_step5_progress_in_dir(&data_root)?;
        Ok(step5_progress_to_dto(&ledger))
    }
    #[cfg(not(any(test, feature = "dev-sim", feature = "test-flash")))]
    {
        let _ = app;
        Ok(Step5ProgressDto::default())
    }
}

/// Runs ADB/fastboot work off the UI thread; sync Tauri commands execute on the main thread.
async fn run_blocking<T: Send + 'static>(
    job: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(job)
        .await
        .map_err(|err| format!("Device worker failed: {err}"))?
}

/// Checks whether managed Google `platform-tools` (`adb`, `fastboot`) is installed and licensed.
#[tauri::command]
async fn get_platform_tools_status(app: tauri::AppHandle) -> Result<PlatformToolsStatus, String> {
    let data_root = resolve_app_data_root(&app)?;
    run_blocking(move || get_platform_tools_status_in_dir(&data_root)).await
}

/// Downloads, SHA-256 verifies, and unpacks official Google `platform-tools` after SDK license consent.
#[tauri::command]
async fn install_platform_tools(
    app: tauri::AppHandle,
    license_accepted: bool,
) -> Result<PlatformToolsStatus, String> {
    let data_root = resolve_app_data_root(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        install_platform_tools_in_dir(&data_root, license_accepted)
    })
    .await
    .map_err(|err| format!("Platform tools installer worker failed: {err}"))?
}

/// Runs a read-only simulated device scan through `crates/sim` without touching real hardware.
#[cfg(any(test, feature = "dev-sim"))]
#[tauri::command]
fn run_sim_scan() -> Result<SimScanResponse, String> {
    let outcome = run_fake_scan(SimulatedPhone::default()).map_err(|err| err.to_string())?;

    Ok(SimScanResponse {
        codename: outcome.report.profile.codename,
        model: outcome.report.profile.model,
        verdict_kind: outcome.verdict.kind_label().to_string(),
        verdict_reason: outcome.verdict.reason().to_string(),
        evidence_count: outcome.verdict.evidence().len(),
        redacted: outcome.report.redacted,
        all_commands_read_only: outcome.all_commands_read_only,
        recorded_commands_count: outcome.recorded_commands_count,
    })
}

/// Generates a `WIFI:T:ADB` wireless pairing QR URI and SVG without echoing the raw passcode.
#[tauri::command]
fn generate_pairing_qr(
    service_name: String,
    passcode: String,
) -> Result<PairingQrResponse, String> {
    let payload = PairingQrPayload::new(service_name, passcode).map_err(|err| err.to_string())?;
    let qr_uri = payload.to_qr_uri();
    let qr_svg = render_qr_svg(&qr_uri).map_err(|err| err.to_string())?;

    Ok(PairingQrResponse {
        qr_uri,
        qr_svg,
        service_name: payload.service_name,
    })
}

/// Lists connected ADB devices and advertised mDNS endpoints in simulator or live read-only mode.
#[tauri::command]
async fn discover_scout_devices(
    app: tauri::AppHandle,
    use_simulator: bool,
) -> Result<ScoutDiscoveryResponse, String> {
    let data_root = app.path().app_local_data_dir().ok();
    run_blocking(move || discover_scout_devices_with_root(use_simulator, data_root.as_deref()))
        .await
}

fn discover_scout_devices_with_root(
    use_simulator: bool,
    data_root: Option<&Path>,
) -> Result<ScoutDiscoveryResponse, String> {
    if use_simulator {
        #[cfg(any(test, feature = "dev-sim"))]
        {
            let transport = SimTransport::default();
            return run_discovery(&transport, true);
        }
        #[cfg(not(any(test, feature = "dev-sim")))]
        {
            return Err(
                "Simulator mode is disabled in production builds (compile with --features dev-sim for simulation)."
                    .to_string(),
            );
        }
    }

    let transport = scout_transport_for_data_root(data_root)?;
    run_discovery(&transport, false)
}

fn run_discovery(
    transport: &dyn Transport,
    is_simulator: bool,
) -> Result<ScoutDiscoveryResponse, String> {
    let dedup = discover_devices_dedup(transport).map_err(|err| err.to_string())?;
    let merged_note = (dedup.merged_duplicates_count > 0).then(|| {
        format!(
            "Merged {} duplicate Wi-Fi entry(ies) by hardware serial; preferring USB cable.",
            dedup.merged_duplicates_count
        )
    });
    match discover_mdns_services(transport) {
        Ok(mdns_services) => {
            let base_note = if is_simulator {
                Some(
                    "Simulator mode: queried SimTransport::default() (no real hardware accessed)."
                        .to_string(),
                )
            } else if mdns_services.is_empty() && dedup.devices.is_empty() {
                Some("No USB devices or wireless ADB mDNS services detected yet.".to_string())
            } else {
                None
            };
            let combined_note = match (merged_note, base_note) {
                (Some(a), Some(b)) => Some(format!("{a} {b}")),
                (Some(a), None) => Some(a),
                (None, b) => b,
            };
            Ok(ScoutDiscoveryResponse {
                devices: dedup.devices,
                mdns_services,
                m_dns_error_or_note: combined_note,
                merged_duplicates_count: dedup.merged_duplicates_count,
            })
        }
        Err(err) => {
            let err_note = format!("mDNS discovery note: {err}");
            let combined_note = match merged_note {
                Some(a) => Some(format!("{a} {err_note}")),
                None => Some(err_note),
            };
            Ok(ScoutDiscoveryResponse {
                devices: dedup.devices,
                mdns_services: Vec::new(),
                m_dns_error_or_note: combined_note,
                merged_duplicates_count: dedup.merged_duplicates_count,
            })
        }
    }
}

/// Pairs with a wireless ADB endpoint using a 6-digit pairing code and connects via mDNS/endpoint.
#[tauri::command]
async fn pair_wireless_with_code(
    app: tauri::AppHandle,
    endpoint: String,
    pairing_code: String,
    connect_endpoint: Option<String>,
    use_simulator: bool,
) -> Result<PairingOutcome, String> {
    let data_root = app.path().app_local_data_dir().ok();
    run_blocking(move || {
        pair_wireless_with_code_with_root(
            endpoint,
            pairing_code,
            connect_endpoint,
            use_simulator,
            data_root.as_deref(),
        )
    })
    .await
}

fn pair_wireless_with_code_with_root(
    endpoint: String,
    pairing_code: String,
    connect_endpoint: Option<String>,
    use_simulator: bool,
    data_root: Option<&Path>,
) -> Result<PairingOutcome, String> {
    let normalized_connect = connect_endpoint
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    if use_simulator {
        #[cfg(any(test, feature = "dev-sim"))]
        {
            let transport = SimTransport::new(SimulatedPhone::default());
            return pair_and_connect_with_code(
                &transport,
                endpoint.trim(),
                pairing_code.trim(),
                normalized_connect,
            )
            .map_err(|err| err.to_string());
        }
        #[cfg(not(any(test, feature = "dev-sim")))]
        {
            return Err(
                "Simulator mode is disabled in production builds (compile with --features dev-sim for simulation)."
                    .to_string(),
            );
        }
    }

    let transport = scout_transport_for_data_root(data_root)?;
    pair_and_connect_with_code(
        &transport,
        endpoint.trim(),
        pairing_code.trim(),
        normalized_connect,
    )
    .map_err(|err| err.to_string())
}

/// Discovers a pairing service via mDNS matching `service_name` and pairs/connects wirelessly.
#[tauri::command]
async fn pair_wireless_from_qr(
    app: tauri::AppHandle,
    service_name: String,
    passcode: String,
    use_simulator: bool,
) -> Result<PairingOutcome, String> {
    let data_root = app.path().app_local_data_dir().ok();
    run_blocking(move || {
        pair_wireless_from_qr_with_root(service_name, passcode, use_simulator, data_root.as_deref())
    })
    .await
}

fn pair_wireless_from_qr_with_root(
    service_name: String,
    passcode: String,
    use_simulator: bool,
    data_root: Option<&Path>,
) -> Result<PairingOutcome, String> {
    let qr = PairingQrPayload::new(service_name, passcode).map_err(|err| err.to_string())?;

    if use_simulator {
        #[cfg(any(test, feature = "dev-sim"))]
        {
            let phone = SimulatedPhone {
                qr_service_name: qr.service_name.clone(),
                qr_passcode: qr.passcode.clone(),
                ..SimulatedPhone::default()
            };
            let transport = SimTransport::new(phone);
            return pair_from_qr_mdns(&transport, &qr).map_err(|err| err.to_string());
        }
        #[cfg(not(any(test, feature = "dev-sim")))]
        {
            return Err(
                "Simulator mode is disabled in production builds (compile with --features dev-sim for simulation)."
                    .to_string(),
            );
        }
    }

    let transport = scout_transport_for_data_root(data_root)?;
    pair_from_qr_mdns(&transport, &qr).map_err(|err| err.to_string())
}

/// Runs a read-only v0.1 Scout scan and returns the redacted report alongside JSON and Markdown.
#[tauri::command]
async fn run_scout_scan(
    app: tauri::AppHandle,
    target: Option<String>,
    transport_mode: Option<TransportMode>,
    pairing_method: Option<String>,
    use_simulator: bool,
) -> Result<ScoutScanResultDto, String> {
    let data_root = app.path().app_local_data_dir().ok();
    run_blocking(move || {
        run_scout_scan_with_root(
            target,
            transport_mode,
            pairing_method,
            use_simulator,
            data_root.as_deref(),
        )
    })
    .await
}

fn run_scout_scan_with_root(
    target: Option<String>,
    transport_mode: Option<TransportMode>,
    pairing_method: Option<String>,
    use_simulator: bool,
    data_root: Option<&Path>,
) -> Result<ScoutScanResultDto, String> {
    let normalized_target = target
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let normalized_method = pairing_method
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);

    if use_simulator {
        #[cfg(any(test, feature = "dev-sim"))]
        {
            let mode = transport_mode.unwrap_or(TransportMode::WirelessAdb);
            validate_android_scan_mode(mode)?;
            let report = if normalized_target.is_none() && normalized_method.is_none() {
                let outcome = run_fake_scout_scan(SimulatedPhone::default())
                    .map_err(|err| err.to_string())?;
                outcome.scout_report
            } else {
                let transport = CountingTransport::new(SimTransport::default());
                let probe_report =
                    scan_read_only_for(&transport, normalized_target.as_deref(), mode)
                        .map_err(format_scout_scan_error)?;
                build_scout_report(
                    probe_report,
                    false,
                    transport.count(),
                    transport.all_commands_read_only(),
                    normalized_method,
                    normalized_target.as_deref(),
                )
            };

            let json_export = report.to_pretty_json().map_err(|err| err.to_string())?;
            let markdown_export = report.to_markdown();
            let share_markdown_export = report.to_shareable_markdown();
            record_scan_metric_in_root(data_root, &report.profile.codename);
            return Ok(ScoutScanResultDto {
                report,
                json_export,
                markdown_export,
                share_markdown_export,
            });
        }
        #[cfg(not(any(test, feature = "dev-sim")))]
        {
            return Err(
                "Simulator mode is disabled in production builds (compile with --features dev-sim for simulation)."
                    .to_string(),
            );
        }
    }

    let transport = scout_transport_for_data_root(data_root)?;
    let dto = run_live_scout_scan_with_transport(
        transport,
        normalized_target,
        transport_mode,
        normalized_method,
    )?;
    record_scan_metric_in_root(data_root, &dto.report.profile.codename);
    Ok(dto)
}

fn validate_android_scan_mode(mode: TransportMode) -> Result<TransportMode, String> {
    match mode {
        TransportMode::UsbAdb | TransportMode::WirelessAdb => Ok(mode),
        TransportMode::Fastboot => Err(
            "Device is in Fastboot mode; use Inspect USB Bootloader (Read-Only) rather than Android ADB scan."
                .to_string(),
        ),
        TransportMode::Unknown => Err(
            "Refusing to scan device with Unknown ADB transport mode; wait for discovery to classify USB or Wi-Fi."
                .to_string(),
        ),
    }
}

fn ensure_discovered_state_scannable(device: &DiscoveredDevice) -> Result<(), String> {
    match &device.state {
        DeviceConnectionState::Device => Ok(()),
        DeviceConnectionState::Recovery => Err(
            "Device is in Recovery mode; showing mode only and refusing booted Android scan."
                .to_string(),
        ),
        DeviceConnectionState::Sideload => Err(
            "Device is in ADB Sideload mode; showing mode only and refusing booted Android scan."
                .to_string(),
        ),
        DeviceConnectionState::Bootloader => Err(
            "Device is in Bootloader mode; use Inspect USB Bootloader (Read-Only) instead."
                .to_string(),
        ),
        DeviceConnectionState::NoPermissions => Err(
            "Device reports Linux `no permissions`; configure udev/plugdev permissions, replug USB, and retry."
                .to_string(),
        ),
        DeviceConnectionState::Unauthorized => Err(
            "Device is unauthorized; unlock the phone and tap Allow on the USB debugging dialog."
                .to_string(),
        ),
        DeviceConnectionState::Authorizing => Err(
            "Device is still authorizing; wait or confirm the USB debugging dialog until state becomes Ready."
                .to_string(),
        ),
        DeviceConnectionState::Offline => Err(
            "Device is offline; replug the USB cable or toggle USB debugging off and back on."
                .to_string(),
        ),
        DeviceConnectionState::Unknown(raw) => Err(format!(
            "Device is in '{raw}' state and cannot be scanned as booted Android."
        )),
    }
}

fn format_scout_scan_error(err: ProbeError) -> String {
    match err {
        ProbeError::Transport(TransportError::Disconnected) => {
            "Device disconnected mid-scan; check the USB cable or connection and retry (no partial scan or verdict recorded)."
                .to_string()
        }
        other => other.to_string(),
    }
}

fn run_live_scout_scan_with_transport<T: Transport>(
    inner: T,
    target: Option<String>,
    passed_mode: Option<TransportMode>,
    pairing_method: Option<String>,
) -> Result<ScoutScanResultDto, String> {
    let target = target.ok_or_else(|| {
        "Select a ready USB or Wi-Fi device first so every read-only ADB command targets one device with -s."
            .to_string()
    })?;

    let transport = CountingTransport::new(inner);
    let discovered = discover_devices(&transport).map_err(format_scout_scan_error)?;
    let matched = discovered
        .iter()
        .find(|dev| dev.target == target)
        .ok_or_else(|| {
            "Selected device is no longer connected; reconnect and wait for polling before scanning (no partial scan or verdict recorded)."
                .to_string()
        })?;
    ensure_discovered_state_scannable(matched)?;

    let mode = validate_android_scan_mode(passed_mode.unwrap_or(matched.transport_mode))?;
    let probe_report =
        scan_read_only_for(&transport, Some(&target), mode).map_err(format_scout_scan_error)?;
    let report = build_scout_report(
        probe_report,
        true,
        transport.count(),
        transport.all_commands_read_only(),
        pairing_method,
        Some(&target),
    );
    let json_export = report.to_pretty_json().map_err(|err| err.to_string())?;
    let markdown_export = report.to_markdown();
    let share_markdown_export = report.to_shareable_markdown();

    Ok(ScoutScanResultDto {
        report,
        json_export,
        markdown_export,
        share_markdown_export,
    })
}

const MAX_IMPORTED_SCOUT_REPORT_BYTES: usize = 512 * 1024;

/// Imports an external or on-device `rompilot.scout.v1` JSON report (such as Android Scout /
/// CanIFlash output) fail-closed: validates schema, scrubs sensitive tokens/IPs/paths, forces
/// `hardware_verified = false`, and re-evaluates the compatibility verdict locally.
#[tauri::command]
fn import_scout_report(
    app: tauri::AppHandle,
    report_json: String,
) -> Result<ScoutScanResultDto, String> {
    let dto = import_scout_report_core(&report_json)?;
    let data_root = app.path().app_local_data_dir().ok();
    record_scan_metric_in_root(data_root.as_deref(), &dto.report.profile.codename);
    Ok(dto)
}

fn finalize_imported_scout_dto(
    probe_report: ProbeReport,
    commands_executed: usize,
    read_only_verified: bool,
    pairing_method: String,
    target_display: String,
    generated_by: String,
) -> Result<ScoutScanResultDto, String> {
    let mut report = build_scout_report(
        probe_report,
        false,
        commands_executed,
        read_only_verified,
        Some(pairing_method),
        Some(&target_display),
    );
    report.generated_by = generated_by;
    if target_display == "this phone (on-device scan)" {
        report.target_display = target_display;
    }

    let json_export = report.to_pretty_json().map_err(|err| err.to_string())?;
    let markdown_export = report.to_markdown();
    let share_markdown_export = report.to_shareable_markdown();

    Ok(ScoutScanResultDto {
        report,
        json_export,
        markdown_export,
        share_markdown_export,
    })
}

/// Parses and redacts an offline `adb shell getprop` text dump (`02_FIRST_REAL_PHONE.md`)
/// cleanly without touching hardware or calling external binaries.
#[tauri::command]
fn import_raw_getprop_dump(
    app: tauri::AppHandle,
    getprop_text: String,
) -> Result<ScoutScanResultDto, String> {
    let dto = import_raw_getprop_dump_core(&getprop_text)?;
    let data_root = app.path().app_local_data_dir().ok();
    record_scan_metric_in_root(data_root.as_deref(), &dto.report.profile.codename);
    Ok(dto)
}

fn import_raw_getprop_dump_core(getprop_text: &str) -> Result<ScoutScanResultDto, String> {
    let trimmed = getprop_text.trim();
    if trimmed.is_empty() {
        return Err("Paste or load a raw [key]: [value] property dump first.".to_string());
    }
    let mut probe_report =
        parse_getprop_dump_to_probe_report(trimmed).map_err(|err| err.to_string())?;
    probe_report.warnings.push(
        "Parsed from offline property fixture (hardware_verified=false): self-captured dump does not verify live connection or authorization."
            .to_string(),
    );
    finalize_imported_scout_dto(
        probe_report,
        1,
        true,
        "getprop_fixture".to_string(),
        "offline-getprop-fixture".to_string(),
        "Offline getprop Fixture".to_string(),
    )
}

fn extract_scout_report_json_payload(trimmed: &str) -> Result<&str, String> {
    if trimmed.starts_with('{') {
        return Ok(trimmed);
    }

    // CanIFlash's "Copy report" / "Share redacted report" wraps rompilot.scout.v1
    // after human summary prose inside a ```json ... ``` fenced block.
    let mut found: Option<&str> = None;
    let mut offset = 0usize;
    let mut block_start: Option<usize> = None;

    for line in trimmed.split_inclusive('\n') {
        let line_len = line.len();
        let line_trimmed = line.trim();
        if let Some(start) = block_start {
            if line_trimmed == "```" {
                let candidate = trimmed[start..offset].trim();
                if !candidate.starts_with('{') || !candidate.ends_with('}') {
                    return Err(
                        "Fenced ```json block must contain a complete Scout JSON object."
                            .to_string(),
                    );
                }
                if found.is_some() {
                    return Err(
                        "Refusing pasted report with multiple ```json blocks (ambiguous)."
                            .to_string(),
                    );
                }
                found = Some(candidate);
                block_start = None;
            }
        } else if line_trimmed.eq_ignore_ascii_case("```json") {
            block_start = Some(offset + line_len);
        }
        offset += line_len;
    }

    if block_start.is_some() {
        return Err("Unterminated ```json fence in pasted Scout report.".to_string());
    }

    found.ok_or_else(|| {
        "Invalid Scout report JSON: expected a JSON object or a single CanIFlash ```json block."
            .to_string()
    })
}

fn import_scout_report_core(report_json: &str) -> Result<ScoutScanResultDto, String> {
    let trimmed = report_json.trim();
    if trimmed.is_empty() {
        return Err("Paste or load a rompilot.scout.v1 JSON report first.".to_string());
    }
    if trimmed.len() > MAX_IMPORTED_SCOUT_REPORT_BYTES {
        return Err("Imported Scout report exceeds maximum allowed size of 512 KiB.".to_string());
    }

    let json_payload = extract_scout_report_json_payload(trimmed)?;
    let parsed: ScoutReport = serde_json::from_str(json_payload)
        .map_err(|err| format!("Invalid Scout report JSON: {err}"))?;
    if parsed.schema_version != SCOUT_SCHEMA_VERSION {
        return Err(format!(
            "Unsupported Scout report schema '{}'; expected '{SCOUT_SCHEMA_VERSION}'.",
            parsed.schema_version
        ));
    }

    let mut profile = parsed.profile;
    profile.codename = profile.codename.trim().to_string();
    profile.model = profile.model.trim().to_string();
    if profile.codename.is_empty() || profile.model.is_empty() {
        return Err(
            "Imported Scout report must include non-empty device codename and model.".to_string(),
        );
    }

    let mut warnings: Vec<String> = parsed
        .warnings
        .into_iter()
        .map(|w| scrub_diagnostic_text(&w, &[]))
        .collect();
    let import_notice = "Imported external/on-device Scout JSON (hardware_verified=false): self-reported state does not replace wired/Wi-Fi verification and never enables flashing.";
    if !warnings
        .iter()
        .any(|w| w.contains("hardware_verified=false"))
    {
        warnings.push(import_notice.to_string());
    }

    let source_label = if parsed.generated_by.trim().is_empty() {
        "external-json".to_string()
    } else {
        scrub_diagnostic_text(parsed.generated_by.trim(), &[])
    };
    let target_display = if parsed.target_display.trim() == "this phone (on-device scan)" {
        "this phone (on-device scan)".to_string()
    } else {
        "imported-report".to_string()
    };

    let probe_report = ProbeReport {
        profile,
        warnings,
        redacted: parsed.redacted,
    };

    finalize_imported_scout_dto(
        probe_report,
        parsed.commands_executed,
        parsed.read_only_verified,
        parsed
            .pairing_method
            .filter(|m| !m.trim().is_empty())
            .unwrap_or_else(|| "imported_android_scout".to_string()),
        target_display,
        format!("Imported ({source_label})"),
    )
}

fn build_scout_report(
    probe_report: ProbeReport,
    hardware_verified: bool,
    commands_count: usize,
    all_read_only: bool,
    pairing_method: Option<String>,
    target: Option<&str>,
) -> ScoutReport {
    let brand_policies = registry::bundled_brand_unlock_policies();
    let verdict =
        verdict::evaluate_with_brands(&probe_report.profile, &Registry::empty(), &brand_policies);
    let evidence: Vec<ScoutEvidenceItem> = verdict
        .evidence()
        .iter()
        .map(|item| ScoutEvidenceItem {
            source: item.source.clone(),
            key: item.key.clone(),
            value: item.value.clone(),
        })
        .collect();

    let read_only_verified = commands_count > 0 && all_read_only;
    let target_display = target.unwrap_or("[REDACTED]");

    ScoutReport::new(
        probe_report,
        hardware_verified,
        read_only_verified,
        commands_count,
        pairing_method,
        target_display,
        verdict.kind_label(),
        verdict.reason(),
        evidence,
    )
}

/// Verifies an optional signed registry bundle offline and evaluates a v0.2 Oracle verdict.
///
/// Any missing, invalid, or untrusted signature fails closed against [`Registry::empty()`].
const MAX_SIGNED_BUNDLE_BYTES: usize = 4 * 1024 * 1024;
const MAX_LOCAL_ARTIFACT_BYTES: u64 = 16 * 1024 * 1024 * 1024;

fn unix_secs_to_rfc3339_utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    let second = rem % 60;

    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    format!("{year:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}Z")
}

fn current_utc_rfc3339() -> Result<String, String> {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| {
            "System clock precedes Unix epoch; failing closed on registry expiry check.".to_string()
        })?
        .as_secs();
    Ok(unix_secs_to_rfc3339_utc(secs))
}

fn redact_local_path_in_error(msg: &str, path: &Path) -> String {
    let mut cleaned = msg.to_string();
    let label = path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("artifact");
    if let Some(full) = path.to_str().filter(|p| !p.is_empty()) {
        cleaned = cleaned.replace(full, label);
    }
    if let Some(parent) = path
        .parent()
        .and_then(|p| p.to_str())
        .filter(|p| !p.is_empty())
    {
        cleaned = cleaned.replace(parent, "[REDACTED_DIR]");
    }
    cleaned
}

enum RegistryBundleError {
    Clock(String),
    Validation(String),
}

fn resolve_signed_registry_bundle_with_policy(
    bundle_json: Option<&str>,
    verifying_key_hex: Option<&str>,
    override_policy: Option<&RegistryTrustPolicy>,
) -> Result<(Registry, Option<TrustTier>), RegistryBundleError> {
    let raw_bundle = bundle_json.map(str::trim).filter(|s| !s.is_empty());
    let raw_key = verifying_key_hex.map(str::trim).filter(|s| !s.is_empty());

    if let Some(bundle) = raw_bundle {
        if bundle.len() > MAX_SIGNED_BUNDLE_BYTES {
            return Err(RegistryBundleError::Validation(
                "Signed registry bundle exceeds maximum allowed size of 4 MiB.".to_string(),
            ));
        }
    }

    if raw_key.is_some() && !cfg!(feature = "dev-key-override") {
        return Err(RegistryBundleError::Validation(
            "User-supplied verifying keys are rejected in production builds; only compiled-in pinned keys are trusted (UntrustedKey)."
                .to_string(),
        ));
    }

    match raw_bundle {
        Some(bundle) => {
            let mut policy = match override_policy {
                Some(custom) => custom.clone(),
                None => {
                    let now_utc = current_utc_rfc3339().map_err(RegistryBundleError::Clock)?;
                    RegistryTrustPolicy::production_pinned(Some(now_utc))
                }
            };
            let supplied_key = if cfg!(feature = "dev-key-override") {
                policy.allow_unpinned_custom_key = raw_key.is_some();
                raw_key
            } else {
                None
            };
            Registry::from_signed_bundle_with_policy(bundle, supplied_key, &policy)
                .map(|(verified_registry, trust_tier)| (verified_registry, Some(trust_tier)))
                .map_err(|err| RegistryBundleError::Validation(err.to_string()))
        }
        None => {
            if raw_key.is_some() {
                return Err(RegistryBundleError::Validation(
                    "Signed registry bundle JSON is required alongside verifying key override."
                        .to_string(),
                ));
            }
            Ok((Registry::empty(), None))
        }
    }
}

/// Merges signed registry brand unlock policies ahead of bundled fallback policies,
/// deduplicating case-insensitively by `BrandUnlockPolicy::brand`.
fn merge_brand_policies(verified_registry: &Registry) -> Vec<BrandUnlockPolicy> {
    let mut merged = Vec::new();
    let mut seen_brands = BTreeSet::new();

    if verified_registry.signature_status() == SignatureStatus::Verified
        && verified_registry.trust_tier() != Some(TrustTier::CustomKeyUnpinned)
    {
        for policy in verified_registry.brand_policies() {
            let key = policy.brand.trim().to_ascii_lowercase();
            if seen_brands.insert(key) {
                merged.push(policy.clone());
            }
        }
    }

    for policy in registry::bundled_brand_unlock_policies() {
        let key = policy.brand.trim().to_ascii_lowercase();
        if seen_brands.insert(key) {
            merged.push(policy);
        }
    }

    merged
}

fn evaluate_oracle_verdict_with_policy(
    profile: DeviceProfile,
    bundle_json: Option<String>,
    verifying_key_hex: Option<String>,
    override_policy: Option<&RegistryTrustPolicy>,
) -> Result<OracleEvaluationDto, String> {
    match resolve_signed_registry_bundle_with_policy(
        bundle_json.as_deref(),
        verifying_key_hex.as_deref(),
        override_policy,
    ) {
        Ok((verified_registry, trust_tier)) => {
            let loaded_recipes_count = if trust_tier.is_some() {
                verified_registry.recipes().len()
            } else {
                0
            };
            let brand_policies = merge_brand_policies(&verified_registry);
            let assessment = assess_with_brands(&profile, &verified_registry, &brand_policies);
            Ok(OracleEvaluationDto {
                assessment,
                signature_error: None,
                loaded_recipes_count,
                trust_tier,
            })
        }
        Err(RegistryBundleError::Clock(err)) => Err(err),
        Err(RegistryBundleError::Validation(msg)) => {
            let empty = Registry::empty();
            let brand_policies = merge_brand_policies(&empty);
            let assessment = assess_with_brands(&profile, &empty, &brand_policies);
            Ok(OracleEvaluationDto {
                assessment,
                signature_error: Some(msg),
                loaded_recipes_count: 0,
                trust_tier: None,
            })
        }
    }
}

#[tauri::command]
fn evaluate_oracle_verdict(
    profile: DeviceProfile,
    bundle_json: Option<String>,
    verifying_key_hex: Option<String>,
) -> Result<OracleEvaluationDto, String> {
    evaluate_oracle_verdict_with_policy(profile, bundle_json, verifying_key_hex, None)
}

fn preview_read_only_flash_plan_with_policy(
    profile: DeviceProfile,
    bundle_json: Option<String>,
    verifying_key_hex: Option<String>,
    stock_sha256: String,
    rom_sha256: String,
    erasure_consent_granted: bool,
    override_policy: Option<&RegistryTrustPolicy>,
) -> Result<ReadOnlyFlashPlanPreviewDto, String> {
    match resolve_signed_registry_bundle_with_policy(
        bundle_json.as_deref(),
        verifying_key_hex.as_deref(),
        override_policy,
    ) {
        Ok((verified_registry, trust_tier)) => {
            let loaded_recipes_count = if trust_tier.is_some() {
                verified_registry.recipes().len()
            } else {
                0
            };
            let brand_policies = merge_brand_policies(&verified_registry);
            let assessment = assess_with_brands(&profile, &verified_registry, &brand_policies);
            let artifact_trust = match trust_tier {
                Some(TrustTier::PinnedProductionKey) if assessment.registry_verified => {
                    TrustLevel::L3Verified
                }
                _ => TrustLevel::L1FitsUnknownOrigin,
            };

            let stock_hex = stock_sha256.trim().to_ascii_lowercase();
            let rom_hex = rom_sha256.trim().to_ascii_lowercase();
            let (plan, refusal_reason) = match build_verified_plan_for_trust(
                &profile,
                &assessment,
                &stock_hex,
                &rom_hex,
                artifact_trust,
                erasure_consent_granted,
            ) {
                Ok(plan) => (Some(plan), None),
                Err(err) => (None, Some(err.to_string())),
            };

            let (production_r4_eligible, production_r4_reason) = if let Some(recipe) =
                &assessment.matched_recipe
            {
                if trust_tier != Some(TrustTier::PinnedProductionKey)
                    || !assessment.registry_verified
                {
                    (
                            false,
                            Some(
                                "R4: production guided installs require a compiled-in pinned registry key."
                                    .to_string(),
                            ),
                        )
                } else {
                    match ensure_production_attested_recipe(recipe) {
                        Ok(()) => (true, None),
                        Err(err) => (false, Some(err.to_string())),
                    }
                }
            } else {
                (false, None)
            };

            Ok(ReadOnlyFlashPlanPreviewDto {
                assessment,
                signature_error: None,
                loaded_recipes_count,
                trust_tier,
                plan,
                refusal_reason,
                production_r4_eligible,
                production_r4_reason,
                read_only_rehearsal: true,
                device_writes_executed: 0,
            })
        }
        Err(RegistryBundleError::Clock(err)) => Err(err),
        Err(RegistryBundleError::Validation(msg)) => {
            let empty = Registry::empty();
            let brand_policies = merge_brand_policies(&empty);
            let assessment = assess_with_brands(&profile, &empty, &brand_policies);
            Ok(ReadOnlyFlashPlanPreviewDto {
                assessment,
                signature_error: Some(msg.clone()),
                loaded_recipes_count: 0,
                trust_tier: None,
                plan: None,
                refusal_reason: Some(msg),
                production_r4_eligible: false,
                production_r4_reason: None,
                read_only_rehearsal: true,
                device_writes_executed: 0,
            })
        }
    }
}

/// Zero-write v0.4 rehearsal planner preview using `crates/verdict` + `crates/planner`.
#[tauri::command]
fn preview_read_only_flash_plan(
    profile: DeviceProfile,
    bundle_json: Option<String>,
    verifying_key_hex: Option<String>,
    stock_sha256: String,
    rom_sha256: String,
    erasure_consent_granted: bool,
) -> Result<ReadOnlyFlashPlanPreviewDto, String> {
    preview_read_only_flash_plan_with_policy(
        profile,
        bundle_json,
        verifying_key_hex,
        stock_sha256,
        rom_sha256,
        erasure_consent_granted,
        None,
    )
}

/// Runs a synthetic v0.2 Oracle scenario in `crates/sim` with an ephemeral signed registry.
#[cfg(any(test, feature = "dev-sim"))]
#[tauri::command]
fn run_sim_oracle_scenario(scenario: SimOracleScenario) -> Result<SimOracleOutcome, String> {
    evaluate_sim_oracle_scenario(scenario).map_err(|err| err.to_string())
}

/// Runs a synthetic v0.3 Vault check (resumable download, corruption/truncation, archive safety, or backup/restore).
#[cfg(any(test, feature = "dev-sim"))]
#[tauri::command]
fn run_sim_vault_check(scenario: SimVaultScenario) -> Result<SimVaultOutcome, String> {
    run_sim_vault_core(scenario).map_err(|err| err.to_string())
}

/// Verifies a local ROM or stock artifact's SHA-256 over a regular, non-symlink file off the UI thread.
#[tauri::command]
async fn verify_local_artifact_sha256(
    file_path: String,
    expected_sha256: String,
) -> Result<ArtifactVerifyDto, String> {
    let trimmed_path = file_path.trim().to_string();
    let trimmed_sha = expected_sha256.trim().to_ascii_lowercase();
    if trimmed_path.is_empty() || trimmed_path.split(['/', '\\']).any(|seg| seg == "..") {
        return Err("Provide a clean file path without '..' traversal.".to_string());
    }

    tauri::async_runtime::spawn_blocking(move || {
        let path = Path::new(&trimmed_path);
        let file_label = path
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .unwrap_or("artifact")
            .to_string();

        let meta = match std::fs::symlink_metadata(path) {
            Ok(meta) => meta,
            Err(err) => {
                return ArtifactVerifyDto {
                    verified: false,
                    actual_sha256: None,
                    bytes: None,
                    message: format!(
                        "Artifact rejected (fail-closed): '{file_label}' could not be inspected ({}).",
                        err.kind()
                    ),
                    backup_limitation_notice: BACKUP_LIMITATION_NOTICE.to_string(),
                };
            }
        };

        if meta.file_type().is_symlink() || !meta.file_type().is_file() {
            return ArtifactVerifyDto {
                verified: false,
                actual_sha256: None,
                bytes: None,
                message: format!(
                    "Artifact rejected (fail-closed): '{file_label}' must be a regular non-symlink file."
                ),
                backup_limitation_notice: BACKUP_LIMITATION_NOTICE.to_string(),
            };
        }

        if meta.len() > MAX_LOCAL_ARTIFACT_BYTES {
            return ArtifactVerifyDto {
                verified: false,
                actual_sha256: None,
                bytes: None,
                message: format!(
                    "Artifact rejected (fail-closed): '{file_label}' exceeds the 16 GiB local verification cap."
                ),
                backup_limitation_notice: BACKUP_LIMITATION_NOTICE.to_string(),
            };
        }

        match open_verified_for_flash(path, &trimmed_sha, None) {
            Ok((_file, sha256, bytes)) => ArtifactVerifyDto {
                verified: true,
                actual_sha256: Some(sha256),
                bytes: Some(bytes),
                message: format!("SHA-256 verified ({bytes} bytes)."),
                backup_limitation_notice: BACKUP_LIMITATION_NOTICE.to_string(),
            },
            Err(err) => {
                let redacted = redact_local_path_in_error(&err.to_string(), path);
                ArtifactVerifyDto {
                    verified: false,
                    actual_sha256: None,
                    bytes: None,
                    message: format!("Artifact rejected (fail-closed): {redacted}"),
                    backup_limitation_notice: BACKUP_LIMITATION_NOTICE.to_string(),
                }
            }
        }
    })
    .await
    .map_err(|err| format!("Verification worker failed: {err}"))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PublicDevicePageDto {
    pub codename: String,
    pub markdown: String,
}

fn local_metrics_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(Mutex::default)
}

fn local_metrics_file_path(data_root: &Path) -> PathBuf {
    data_root.join("metrics").join("local_check_metrics.json")
}

fn load_local_metrics_in_dir(data_root: &Path) -> Result<LocalCheckMetrics, String> {
    let path = local_metrics_file_path(data_root);
    match LocalCheckMetrics::read_raw_file(&path)? {
        Some(raw) => serde_json::from_str::<LocalCheckMetrics>(&raw)
            .map(LocalCheckMetrics::normalize)
            .map_err(|err| err.to_string()),
        None => Ok(LocalCheckMetrics::default()),
    }
}

fn save_local_metrics_in_dir(
    data_root: &Path,
    metrics: &mut LocalCheckMetrics,
) -> Result<(), String> {
    let path = local_metrics_file_path(data_root);
    let normalized = metrics.clone().normalize();
    let json = serde_json::to_string_pretty(&normalized).map_err(|err| err.to_string())?;
    LocalCheckMetrics::write_raw_file_atomic(&path, &json)?;
    *metrics = normalized;
    Ok(())
}

fn record_scan_metric_in_root(data_root: Option<&Path>, codename: &str) {
    let Some(root) = data_root else {
        return;
    };
    let Ok(_guard) = local_metrics_lock().lock() else {
        return;
    };
    if let Ok(mut metrics) = load_local_metrics_in_dir(root) {
        metrics.record_scan(codename);
        let _ = save_local_metrics_in_dir(root, &mut metrics);
    }
}

fn record_drop_check_metric_in_root(data_root: Option<&Path>, report: &InspectionReport) {
    let Some(root) = data_root else {
        return;
    };
    let Ok(_guard) = local_metrics_lock().lock() else {
        return;
    };
    let tier = match report.trust_level {
        TrustLevel::L3Verified => CheckedTrustTier::L3Verified,
        TrustLevel::L2SourceMatched => CheckedTrustTier::L2SourceMatched,
        TrustLevel::L1FitsUnknownOrigin => CheckedTrustTier::L1FitsUnknownOrigin,
        TrustLevel::L0Refused => CheckedTrustTier::L0Refused,
    };
    let reason = (report.trust_level == TrustLevel::L0Refused).then_some(report.headline.as_str());
    if let Ok(mut metrics) = load_local_metrics_in_dir(root) {
        metrics.record_file_check(tier, reason);
        let _ = save_local_metrics_in_dir(root, &mut metrics);
    }
}

/// Renders a scrubbed public Markdown device readiness page per codename (`06_STARTUP_PLAN.md`).
#[tauri::command]
fn export_public_device_page(
    report: ScoutReport,
    official_sources_summary: Option<String>,
    latest_drop_check_summary: Option<String>,
) -> Result<PublicDevicePageDto, String> {
    let codename = report.profile.codename.trim().to_string();
    if codename.is_empty() {
        return Err(
            "Scanned device codename is required to build a public device page.".to_string(),
        );
    }
    let markdown = report.to_public_device_page_markdown(
        official_sources_summary.as_deref(),
        latest_drop_check_summary.as_deref(),
    );
    Ok(PublicDevicePageDto { codename, markdown })
}

/// Reads the strict local offline artifact check & scan counter ledger (`06_STARTUP_PLAN.md`).
#[tauri::command]
fn get_local_check_metrics(app: tauri::AppHandle) -> Result<LocalCheckMetrics, String> {
    let data_root = resolve_app_data_root(&app)?;
    let _guard = local_metrics_lock()
        .lock()
        .map_err(|_| "Local check metrics lock poisoned".to_string())?;
    load_local_metrics_in_dir(&data_root)
}

/// Clears all locally stored non-identifying artifact check & scan metrics cleanly.
#[tauri::command]
fn reset_local_check_metrics(app: tauri::AppHandle) -> Result<LocalCheckMetrics, String> {
    let data_root = resolve_app_data_root(&app)?;
    let _guard = local_metrics_lock()
        .lock()
        .map_err(|_| "Local check metrics lock poisoned".to_string())?;
    let mut metrics = LocalCheckMetrics::default();
    save_local_metrics_in_dir(&data_root, &mut metrics)?;
    Ok(metrics)
}

/// Inspects a user-dropped ROM/fastboot/legacy/image/add-on artifact purely read-only by first
/// streaming it into a private `0700` stage with single-pass SHA-256 (Step 3 / D-011).
#[tauri::command]
async fn inspect_local_artifact(
    app: tauri::AppHandle,
    file_path: String,
    profile: DeviceProfile,
    official_source_url: Option<String>,
    official_expected_sha256: Option<String>,
    paired_rom: Option<PairedRomContext>,
    bundle_json: Option<String>,
) -> Result<DropCheckResultDto, String> {
    let data_root = app.path().app_local_data_dir().ok();
    inspect_local_artifact_with_root(
        file_path,
        profile,
        official_source_url,
        official_expected_sha256,
        paired_rom,
        bundle_json,
        data_root,
    )
    .await
}

async fn inspect_local_artifact_with_root(
    file_path: String,
    profile: DeviceProfile,
    official_source_url: Option<String>,
    official_expected_sha256: Option<String>,
    paired_rom: Option<PairedRomContext>,
    bundle_json: Option<String>,
    data_root: Option<PathBuf>,
) -> Result<DropCheckResultDto, String> {
    let trimmed_path = file_path.trim().to_string();
    if trimmed_path.is_empty() || trimmed_path.split(['/', '\\']).any(|seg| seg == "..") {
        return Err("Provide a clean local file path without '..' traversal.".to_string());
    }

    let official_source_match = match (
        official_source_url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
        official_expected_sha256
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
    ) {
        (Some(url), Some(sha)) => Some(OfficialSourceHashMatch {
            project: "Official HTTPS Source".to_string(),
            version: "User-Supplied Hash".to_string(),
            source_url: url.to_string(),
            expected_sha256: sha.to_ascii_lowercase(),
        }),
        (None, None) => None,
        _ => {
            return Err(
                "Provide both the official https:// source URL and expected 64-char SHA-256 hash to check L2 Source-matched trust, or leave both blank."
                    .to_string(),
            );
        }
    };

    // Only pinned production registry bundles may elevate an artifact to L3Verified.
    let verified_registry = if let Some(bundle) = bundle_json
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if bundle.len() > MAX_SIGNED_BUNDLE_BYTES {
            return Err(
                "Signed registry bundle exceeds maximum allowed size of 4 MiB.".to_string(),
            );
        }
        let now_utc = current_utc_rfc3339()?;
        let policy = RegistryTrustPolicy::production_pinned(Some(now_utc));
        match Registry::from_signed_bundle_with_policy(bundle, None, &policy) {
            Ok((reg, TrustTier::PinnedProductionKey)) => Some(reg),
            _ => None,
        }
    } else {
        None
    };

    tauri::async_runtime::spawn_blocking(move || {
        let path = Path::new(&trimmed_path);
        let stage = stage_file_for_inspection(path, MAX_LOCAL_ARTIFACT_BYTES, "drop-check")
            .map_err(|err| redact_local_path_in_error(&err.to_string(), path))?;

        let registry_match = verified_registry.as_ref().and_then(|reg| {
            let recipe =
                reg.find_matching(&profile.codename, &profile.model, profile.sku.as_deref())?;
            let rom = recipe
                .roms
                .iter()
                .find(|entry| entry.sha256.eq_ignore_ascii_case(stage.sha256()))?;
            Some(VerifiedRegistryMatch {
                codename: recipe.codename.clone(),
                project: rom.project.clone(),
                version: rom.version.clone(),
                sha256: rom.sha256.clone(),
                key_id: reg.key_id().unwrap_or("pinned").to_string(),
                signature_verified: true,
            })
        });

        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .map(str::to_string);
        let label = redacted_file_label(path);
        let report = inspect_staged_file(
            stage.path(),
            &label,
            &InspectRequest {
                staged_sha256: stage.sha256().to_string(),
                staged_bytes: stage.bytes(),
                file_extension_hint: ext,
                profile,
                paired_rom,
                registry_match,
                official_source_match,
                limits: InspectLimits::default(),
            },
        )
        .map_err(|err| redact_local_path_in_error(&err.to_string(), path))?;

        let share_markdown_export = report.to_shareable_markdown();
        record_drop_check_metric_in_root(data_root.as_deref(), &report);
        Ok(DropCheckResultDto {
            report,
            share_markdown_export,
        })
    })
    .await
    .map_err(|err| format!("Drop-and-check inspection worker failed: {err}"))?
}

fn shared_source_cache() -> &'static Mutex<MetadataCache> {
    static CACHE: OnceLock<Mutex<MetadataCache>> = OnceLock::new();
    CACHE.get_or_init(Mutex::default)
}

/// Discovers ROM builds from official HTTPS feeds (LineageOS, crDroid, /e/OS) and returns
/// non-scraped web installer links for Pixel projects (Step 4 / 04_ROM_SOURCES.md).
#[tauri::command]
async fn search_official_rom_sources(
    codename: String,
    is_pixel_hint: bool,
) -> Result<AggregatedSearchReport, String> {
    let clean = sources::sanitize_codename(&codename).map_err(|err| err.to_string())?;
    tauri::async_runtime::spawn_blocking(move || {
        let client = ReqwestSourceHttpClient::new().map_err(|err| err.to_string())?;
        let now_secs = current_epoch_secs();
        let mut cache = shared_source_cache()
            .lock()
            .map_err(|_| "ROM source metadata cache lock poisoned".to_string())?;
        Ok(search_all_sources(
            &clean,
            is_pixel_hint,
            &client,
            &mut cache,
            now_secs,
        ))
    })
    .await
    .map_err(|err| format!("ROM source discovery worker failed: {err}"))?
}

/// Verifies an opt-in Telegram Path B signed `rompilot.json` maintainer manifest against revocable
/// pinned publisher keys (`PRODUCTION_PUBLISHER_PINNED_KEYS`), refusing `t.me/s/` scraping & unpinned keys.
#[tauri::command]
fn verify_telegram_publisher_manifest(
    manifest_json: String,
    expected_codename: Option<String>,
    verifying_key_hex: Option<String>,
) -> Result<VerifiedPublisherManifestDto, String> {
    let trimmed = manifest_json.trim();
    if trimmed.is_empty() {
        return Err("Signed Telegram Path B rompilot.json manifest is required.".to_string());
    }
    if trimmed.len() > MAX_SIGNED_BUNDLE_BYTES {
        return Err("Publisher manifest exceeds maximum allowed size of 4 MiB.".to_string());
    }
    let trimmed_key = verifying_key_hex
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if trimmed_key.is_some() && !cfg!(feature = "dev-key-override") {
        return Err(
            "User-supplied verifying keys are rejected in production builds; publisher manifests require a reviewed compiled-in pinned key (UntrustedPublisherKey)."
                .to_string(),
        );
    }

    let manifest = SignedPublisherManifest::from_json(trimmed).map_err(|err| err.to_string())?;
    let now_utc = current_utc_rfc3339()?;
    let mut policy = PublisherTrustPolicy::production_pinned(
        Some(now_utc),
        DEFAULT_SOURCE_DOWNLOAD_HOSTS
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        DEFAULT_SOURCE_DOWNLOAD_SUFFIXES
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
    );
    let supplied = if cfg!(feature = "dev-key-override") {
        policy.allow_unpinned_custom_key = trimmed_key.is_some();
        trimmed_key
    } else {
        None
    };

    let codename_ref = expected_codename
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let verified = manifest
        .verify_with_policy(supplied, &policy, codename_ref)
        .map_err(|err| err.to_string())?;

    Ok(VerifiedPublisherManifestDto {
        verified,
        discovery_notice:
            "Telegram Path B discovery only: Step 3 Inspector evaluates trust, and maintainer claims remain unverified."
                .to_string(),
    })
}

fn sanitize_download_leaf(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('\0')
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return Err(format!("Unsafe download filename '{raw}' rejected."));
    }
    Ok(trimmed.to_string())
}

fn download_verified_rom_with_fetcher_core(
    data_root: &Path,
    fetcher: &dyn DownloadFetcher,
    url: &str,
    filename: &str,
    expected_sha256: &str,
    expected_bytes: u64,
) -> Result<SourceDownloadResultDto, String> {
    if data_root.as_os_str().is_empty() || !data_root.is_absolute() {
        return Err("App data directory must be an absolute path.".to_string());
    }
    if expected_bytes == 0 || expected_bytes > MAX_LOCAL_ARTIFACT_BYTES {
        return Err(format!(
            "Artifact byte size ({expected_bytes}) outside allowed range."
        ));
    }

    let safe_leaf = sanitize_download_leaf(filename)?;
    let downloads_dir = data_root.join("downloads");
    if let Ok(meta) = std::fs::symlink_metadata(&downloads_dir) {
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err(
                "App downloads directory must be a real non-symlink directory.".to_string(),
            );
        }
    }
    std::fs::create_dir_all(&downloads_dir)
        .map_err(|err| format!("Failed creating downloads directory: {err}"))?;

    let canonical_downloads = std::fs::canonicalize(&downloads_dir)
        .map_err(|err| format!("Failed resolving downloads directory: {err}"))?;
    let dest = canonical_downloads.join(&safe_leaf);

    let spec = DownloadSpec::new_with_suffixes(
        url.trim(),
        DEFAULT_SOURCE_DOWNLOAD_HOSTS,
        DEFAULT_SOURCE_DOWNLOAD_SUFFIXES,
        expected_sha256.trim().to_ascii_lowercase(),
        expected_bytes,
    )
    .map_err(|err| err.to_string())?;

    let artifact = resumable_download_and_verify(fetcher, &spec, &dest)
        .map_err(|err| redact_local_path_in_error(&err.to_string(), &dest))?;

    Ok(SourceDownloadResultDto {
        verified_path: artifact.path.display().to_string(),
        sha256: artifact.sha256,
        bytes: artifact.bytes,
        resumed_from_bytes: artifact.resumed_from_bytes,
    })
}

/// Resumable HTTPS ROM download into `<app_local_data>/downloads/<filename>` rejecting
/// off-list redirects, HTTP downgrades, and tampered hashes (`04_ROM_SOURCES.md`).
#[tauri::command]
async fn download_verified_rom_artifact(
    app: tauri::AppHandle,
    url: String,
    filename: String,
    expected_sha256: String,
    expected_bytes: u64,
) -> Result<SourceDownloadResultDto, String> {
    let data_root = resolve_app_data_root(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let fetcher = ReqwestBlockingFetcher::new_with_redirects(
            DEFAULT_SOURCE_DOWNLOAD_HOSTS,
            DEFAULT_SOURCE_DOWNLOAD_SUFFIXES,
            MAX_SOURCE_REDIRECT_HOPS,
            8 * 1024 * 1024,
            true,
        )
        .map_err(|err| err.to_string())?;
        download_verified_rom_with_fetcher_core(
            &data_root,
            &fetcher,
            &url,
            &filename,
            &expected_sha256,
            expected_bytes,
        )
    })
    .await
    .map_err(|err| format!("ROM download worker failed: {err}"))?
}

/// Runs the offline `v0.8 Armor` security gate suite across all safety pillars.
#[cfg(any(test, feature = "dev-sim"))]
#[tauri::command]
fn run_sim_armor_suite() -> Result<SimArmorSuiteReport, String> {
    run_sim_armor_suite_core()
}

/// Builds an offline, privacy-scrubbed `v0.8 Armor` diagnostic bundle only when opt-in consent is granted.
#[tauri::command]
fn export_opt_in_diagnostics(request: DiagnosticsRequest) -> Result<OptInDiagnosticsDto, String> {
    let bundle = build_opt_in_diagnostics_bundle(&request).map_err(|err| err.to_string())?;
    let json = bundle.to_pretty_json();
    let markdown = bundle.to_markdown();
    Ok(OptInDiagnosticsDto {
        bundle,
        json,
        markdown,
    })
}

/// Runs the `v0.9 Public beta` 100-run simulator suite & opt-in success-rate ledger off the UI thread.
#[cfg(any(test, feature = "dev-sim"))]
#[tauri::command]
async fn run_sim_public_beta_suite(
    opt_in_installs: Option<u16>,
) -> Result<SimPublicBetaSuiteReport, String> {
    let target = opt_in_installs.unwrap_or(100);
    if target == 0 || target > 500 {
        return Err("opt_in_installs must be between 1 and 500.".to_string());
    }
    tauri::async_runtime::spawn_blocking(move || run_sim_public_beta_suite_core(target as usize))
        .await
        .map_err(|err| format!("Beta simulation worker failed: {err}"))?
}

/// Builds an offline, privacy-scrubbed `v0.9 Public beta` incident playbook draft only when opted in.
#[tauri::command]
fn generate_incident_triage_report(
    request: IncidentTriageRequest,
) -> Result<IncidentTriageReport, String> {
    build_incident_triage_report(&request).map_err(|err| err.to_string())
}

/// Verifies a signed registry bundle against the frozen `v1.0.0` compatibility contract (`major == 1`).
#[tauri::command]
fn check_registry_format_compatibility(
    bundle_json: String,
    verifying_key_hex: Option<String>,
) -> Result<RegistryCompatibilityReport, String> {
    let trimmed_bundle = bundle_json.trim();
    let trimmed_key = verifying_key_hex
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if trimmed_bundle.is_empty() {
        return Err("Signed registry bundle JSON is required.".to_string());
    }
    if trimmed_bundle.len() > MAX_SIGNED_BUNDLE_BYTES {
        return Err("Signed registry bundle exceeds maximum allowed size of 4 MiB.".to_string());
    }
    if trimmed_key.is_some() && !cfg!(feature = "dev-key-override") {
        return Err(
            "User-supplied verifying keys are rejected in production builds; compatibility checks require compiled-in pinned registry keys (UntrustedKey)."
                .to_string(),
        );
    }

    let now_utc = current_utc_rfc3339()?;
    let mut policy = RegistryTrustPolicy::production_pinned(Some(now_utc));
    let supplied = if cfg!(feature = "dev-key-override") {
        policy.allow_unpinned_custom_key = trimmed_key.is_some();
        trimmed_key
    } else {
        None
    };
    Registry::inspect_signed_bundle_compatibility(trimmed_bundle, supplied, &policy)
        .map_err(|err| err.to_string())
}

fn verify_signed_update_manifest_core_checked(
    manifest_json: &str,
    verifying_key_hex: Option<&str>,
    platform: Option<&str>,
) -> Result<VerifiedUpdatePlan, String> {
    ensure_no_active_flash_for_updater()?;
    if manifest_json.len() > MAX_UPDATE_MANIFEST_BYTES + 1024 {
        return Err("Signed update manifest exceeds maximum allowed size of 2 MiB.".to_string());
    }
    let trimmed_key = verifying_key_hex.map(str::trim).filter(|s| !s.is_empty());
    if trimmed_key.is_some_and(|k| k.len() > 256) {
        return Err("Verifying key hex exceeds maximum allowed length.".to_string());
    }
    if platform.is_some_and(|p| p.len() > 32) {
        return Err("Platform identifier exceeds maximum allowed length.".to_string());
    }

    let trimmed_manifest = manifest_json.trim();
    if trimmed_manifest.is_empty() {
        return Err("Signed update manifest JSON is required.".to_string());
    }
    if trimmed_manifest.len() > MAX_UPDATE_MANIFEST_BYTES {
        return Err("Signed update manifest exceeds maximum allowed size of 2 MiB.".to_string());
    }
    if trimmed_key.is_some() && !cfg!(feature = "dev-key-override") {
        return Err(
            "User-supplied verifying keys are rejected in production builds; update manifests verify only against compiled-in pinned release keys (UpdateUntrustedKey)."
                .to_string(),
        );
    }

    let target_platform = match platform.map(str::trim).filter(|s| !s.is_empty()) {
        Some(raw) => UpdatePlatform::parse(raw).map_err(|err| err.to_string())?,
        None => UpdatePlatform::current_host(),
    };
    let now_utc = current_utc_rfc3339()?;
    let mut policy = UpdateTrustPolicy::production_pinned(
        env!("CARGO_PKG_VERSION"),
        target_platform,
        Some(now_utc),
    );
    let supplied = if cfg!(feature = "dev-key-override") {
        policy.allow_unpinned_custom_key = trimmed_key.is_some();
        trimmed_key
    } else {
        None
    };
    verify_signed_update_manifest_core(trimmed_manifest, supplied, &policy)
        .map_err(|err| err.to_string())
}

/// Verifies a signed auto-update manifest offline (Ed25519 verify-before-parse, SemVer monotonicity, HTTPS allowlist).
///
/// Enforces compiled `env!("CARGO_PKG_VERSION")`, `allow_prerelease = false`, and the ADR 0013 active-flash lock.
#[tauri::command]
fn verify_signed_update_manifest(
    manifest_json: String,
    verifying_key_hex: Option<String>,
    platform: Option<String>,
) -> Result<VerifiedUpdatePlan, String> {
    verify_signed_update_manifest_core_checked(
        &manifest_json,
        verifying_key_hex.as_deref(),
        platform.as_deref(),
    )
}

fn fetch_signed_update_manifest_with_client(
    client: &dyn SourceHttpClient,
    manifest_url: &str,
    verifying_key_hex: Option<&str>,
    platform: Option<&str>,
) -> Result<FetchedUpdateManifestDto, String> {
    ensure_no_active_flash_for_updater()?;
    let trimmed_url = manifest_url.trim();
    if trimmed_url.is_empty() {
        return Err("Signed update manifest HTTPS URL is required.".to_string());
    }
    let response = client
        .get_allowed(
            trimmed_url,
            DEFAULT_ALLOWED_UPDATE_HOSTS,
            &[],
            MAX_SOURCE_REDIRECT_HOPS,
            MAX_UPDATE_MANIFEST_BYTES,
        )
        .map_err(|err| err.to_string())?;
    if !(200..300).contains(&response.status) {
        return Err(format!(
            "Update manifest HTTPS request returned HTTP status {}.",
            response.status
        ));
    }
    let manifest_json = String::from_utf8(response.body)
        .map_err(|_| "Fetched update manifest is not valid UTF-8 JSON.".to_string())?;
    let plan =
        verify_signed_update_manifest_core_checked(&manifest_json, verifying_key_hex, platform)?;
    Ok(FetchedUpdateManifestDto {
        manifest_json,
        plan,
    })
}

/// Fetches a bounded (`<= 2 MiB`) signed update manifest from an allowlisted HTTPS origin and verifies it fail-closed.
#[tauri::command]
async fn fetch_signed_update_manifest(
    manifest_url: String,
    verifying_key_hex: Option<String>,
    platform: Option<String>,
) -> Result<FetchedUpdateManifestDto, String> {
    ensure_no_active_flash_for_updater()?;
    run_blocking(move || {
        let client = ReqwestSourceHttpClient::new().map_err(|err| err.to_string())?;
        fetch_signed_update_manifest_with_client(
            &client,
            &manifest_url,
            verifying_key_hex.as_deref(),
            platform.as_deref(),
        )
    })
    .await
}

fn ensure_private_updates_dir(data_root: &Path) -> Result<PathBuf, String> {
    if let Ok(meta) = std::fs::symlink_metadata(data_root) {
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err("App data directory must be a real non-symlink directory.".to_string());
        }
    }
    std::fs::create_dir_all(data_root)
        .map_err(|err| format!("Failed creating app data directory: {err}"))?;

    let updates_dir = data_root.join("updates");
    if let Ok(meta) = std::fs::symlink_metadata(&updates_dir) {
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err("App updates directory must be a real non-symlink directory.".to_string());
        }
    }
    std::fs::create_dir_all(&updates_dir)
        .map_err(|err| format!("Failed creating updates directory: {err}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(&updates_dir, perms)
            .map_err(|err| format!("Failed setting updates directory permissions: {err}"))?;
    }
    std::fs::canonicalize(&updates_dir)
        .map_err(|err| format!("Failed resolving updates directory: {err}"))
}

fn stage_plan_with_fetcher(
    data_root: &Path,
    fetcher: &dyn DownloadFetcher,
    plan: &VerifiedUpdatePlan,
) -> Result<StagedUpdateInstallDto, String> {
    let updates_dir = ensure_private_updates_dir(data_root)?;
    let staged =
        stage_verified_update_download(fetcher, plan, DEFAULT_ALLOWED_UPDATE_HOSTS, &updates_dir)
            .map_err(|err| redact_local_path_in_error(&err.to_string(), &updates_dir))?;
    ensure_no_active_flash_for_updater()?;

    let dto = StagedUpdateInstallDto {
        app_version: staged.app_version.clone(),
        manifest_version: staged.manifest_version,
        key_id: staged.key_id.clone(),
        trust_tier: staged.trust_tier,
        filename: plan.artifact.filename.clone(),
        bytes: staged.stage.bytes(),
        staged_sha256: staged.stage.sha256().to_string(),
        resumed_from_bytes: staged.resumed_from_bytes,
        needs_user_confirmation: staged.needs_user_confirmation,
        staged_ready: true,
    };
    let mut guard = shared_staged_update_state()
        .lock()
        .map_err(|_| "Staged update state lock poisoned".to_string())?;
    *guard = Some(staged);
    Ok(dto)
}

fn stage_verified_app_update_with_fetcher(
    data_root: &Path,
    fetcher: &dyn DownloadFetcher,
    manifest_json: &str,
    verifying_key_hex: Option<&str>,
    platform: Option<&str>,
    user_confirmed_download: bool,
) -> Result<StagedUpdateInstallDto, String> {
    ensure_no_active_flash_for_updater()?;
    if !user_confirmed_download {
        return Err(
            "Explicit user download confirmation is required before staging an update installer."
                .to_string(),
        );
    }
    let plan =
        verify_signed_update_manifest_core_checked(manifest_json, verifying_key_hex, platform)?;
    stage_plan_with_fetcher(data_root, fetcher, &plan)
}

/// Re-verifies a signed update manifest, streams the OS installer into `<app_local_data>/updates`,
/// verifies SHA-256 + read-only staging, and retains the staged descriptor server-side.
#[tauri::command]
async fn stage_verified_app_update(
    app: tauri::AppHandle,
    manifest_json: String,
    verifying_key_hex: Option<String>,
    platform: Option<String>,
    user_confirmed_download: bool,
) -> Result<StagedUpdateInstallDto, String> {
    ensure_no_active_flash_for_updater()?;
    if !user_confirmed_download {
        return Err(
            "Explicit user download confirmation is required before staging an update installer."
                .to_string(),
        );
    }
    let data_root = resolve_app_data_root(&app)?;
    run_blocking(move || {
        let fetcher = ReqwestBlockingFetcher::new_with_redirects(
            DEFAULT_ALLOWED_UPDATE_HOSTS,
            &[],
            MAX_SOURCE_REDIRECT_HOPS,
            8 * 1024 * 1024,
            true,
        )
        .map_err(|err| err.to_string())?;
        stage_verified_app_update_with_fetcher(
            &data_root,
            &fetcher,
            &manifest_json,
            verifying_key_hex.as_deref(),
            platform.as_deref(),
            user_confirmed_download,
        )
    })
    .await
}

fn launch_staged_app_update_with_launcher<F>(
    user_confirmed_install: bool,
    launcher: F,
) -> Result<LaunchedUpdateDto, String>
where
    F: FnOnce(&Path, bool) -> Result<(), TransportError>,
{
    ensure_no_active_flash_for_updater()?;
    if !user_confirmed_install {
        return Err(
            "Explicit user confirmation is required before launching a staged update installer."
                .to_string(),
        );
    }

    let guard = shared_staged_update_state()
        .lock()
        .map_err(|_| "Staged update state lock poisoned".to_string())?;
    let staged = guard.as_ref().ok_or_else(|| {
        "No verified staged update installer is currently held in memory. Stage an update first."
            .to_string()
    })?;
    let expected_sha = staged.stage.sha256();
    let expected_bytes = staged.stage.bytes();
    open_verified_for_flash(staged.stage.path(), expected_sha, Some(expected_bytes))
        .map_err(|err| redact_local_path_in_error(&err.to_string(), staged.stage.path()))?;
    open_verified_for_flash(&staged.downloaded_path, expected_sha, Some(expected_bytes))
        .map_err(|err| redact_local_path_in_error(&err.to_string(), &staged.downloaded_path))?;

    ensure_no_active_flash_for_updater()?;
    launcher(&staged.downloaded_path, true)
        .map_err(|err| redact_local_path_in_error(&err.to_string(), &staged.downloaded_path))?;

    let filename = staged
        .downloaded_path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("installer")
        .to_string();
    Ok(LaunchedUpdateDto {
        app_version: staged.app_version.clone(),
        filename: filename.clone(),
        staged_sha256: expected_sha.to_string(),
        launched: true,
        message: format!("Launched verified OS installer handoff for {filename}."),
    })
}

/// Verifies integrity again and hands off the server-held staged installer to the OS opener after explicit consent.
#[tauri::command]
fn launch_staged_app_update(user_confirmed_install: bool) -> Result<LaunchedUpdateDto, String> {
    launch_staged_app_update_with_launcher(user_confirmed_install, launch_verified_update_installer)
}

#[derive(Debug, Default, Deserialize)]
struct RawStep5Progress {
    #[serde(default)]
    last_operation: Option<String>,
    #[serde(default)]
    last_journal_file: Option<String>,
    #[serde(default)]
    last_interrupted_step: Option<String>,
    #[serde(default)]
    last_interrupt_safe: bool,
}

#[derive(Debug, Default, Deserialize)]
struct RawJournalContext {
    #[serde(default)]
    operation_kind: String,
    #[serde(default)]
    codename: String,
    #[serde(default)]
    model: String,
    #[serde(default)]
    stock_version: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct RawJournalEntry {
    #[serde(default)]
    step_id: String,
    #[serde(default)]
    phase: String,
    #[serde(default)]
    detail: String,
}

#[derive(Debug, Default, Deserialize)]
struct RawExecutionJournal {
    #[serde(default)]
    context: Option<RawJournalContext>,
    #[serde(default)]
    entries: Vec<RawJournalEntry>,
}

fn read_bounded_non_symlink_text(path: &Path, max_bytes: usize) -> Result<Option<String>, String> {
    let meta = match std::fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => {
            return Err(redact_local_path_in_error(
                &format!("Failed inspecting incident context file: {err}"),
                path,
            ));
        }
    };
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(redact_local_path_in_error(
            "Incident context file must be a regular non-symlink file.",
            path,
        ));
    }
    if meta.len() > max_bytes as u64 {
        return Err(redact_local_path_in_error(
            "Incident context file exceeds bounded 2 MiB size limit.",
            path,
        ));
    }

    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc_o_nofollow());
    }
    let mut file = options
        .open(path)
        .map_err(|err| redact_local_path_in_error(&format!("Failed opening file: {err}"), path))?;
    let mut buf = Vec::with_capacity(meta.len().min(max_bytes as u64) as usize);
    (&mut file)
        .take((max_bytes + 1) as u64)
        .read_to_end(&mut buf)
        .map_err(|err| redact_local_path_in_error(&format!("Failed reading file: {err}"), path))?;
    if buf.len() > max_bytes {
        return Err(redact_local_path_in_error(
            "Incident context file exceeds bounded 2 MiB size limit.",
            path,
        ));
    }
    String::from_utf8(buf)
        .map(Some)
        .map_err(|_| redact_local_path_in_error("Incident context file is not UTF-8.", path))
}

#[cfg(unix)]
fn libc_o_nofollow() -> i32 {
    0o400000
}

fn is_safe_single_json_filename(name: &str) -> bool {
    let trimmed = name.trim();
    !trimmed.is_empty()
        && !trimmed.contains('/')
        && !trimmed.contains('\\')
        && !trimmed.contains("..")
        && trimmed.ends_with(".json")
}

fn find_latest_step5_progress_path(data_root: &Path) -> Option<PathBuf> {
    let candidates = [
        data_root.join("step5-progress.json"),
        data_root.join("journals").join("step5-progress.json"),
        data_root.join("journals").join("step5_ledger.json"),
    ];
    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    for candidate in candidates {
        let Ok(meta) = std::fs::symlink_metadata(&candidate) else {
            continue;
        };
        if meta.file_type().is_symlink() || !meta.file_type().is_file() {
            continue;
        }
        let mtime = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
        let replace = best
            .as_ref()
            .is_none_or(|(best_time, _)| mtime > *best_time);
        if replace {
            best = Some((mtime, candidate));
        }
    }
    best.map(|(_, p)| p)
}

fn find_latest_step5_journal_path(
    data_root: &Path,
    preferred_name: Option<&str>,
) -> Option<PathBuf> {
    if let Some(name) = preferred_name.filter(|n| is_safe_single_json_filename(n)) {
        for dir in [data_root.join("journals"), data_root.to_path_buf()] {
            let candidate = dir.join(name.trim());
            if let Ok(meta) = std::fs::symlink_metadata(&candidate) {
                if !meta.file_type().is_symlink() && meta.file_type().is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
    for dir in [data_root.join("journals"), data_root.to_path_buf()] {
        let Ok(dir_meta) = std::fs::symlink_metadata(&dir) else {
            continue;
        };
        if dir_meta.file_type().is_symlink() || !dir_meta.file_type().is_dir() {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !(file_name.starts_with("step5-") || file_name.starts_with("step5_"))
                || !file_name.ends_with(".journal.json")
            {
                continue;
            }
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                continue;
            }
            let mtime = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
            let replace = best.as_ref().is_none_or(|(best_time, best_path)| {
                mtime > *best_time || (mtime == *best_time && path < *best_path)
            });
            if replace {
                best = Some((mtime, path));
            }
        }
    }
    best.map(|(_, p)| p)
}

fn scrub_opt_field(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| scrub_diagnostic_text(s, &[]))
}

fn load_latest_step5_incident_context_in_dir(
    data_root: &Path,
) -> Result<LatestStep5IncidentContextDto, String> {
    let progress = match find_latest_step5_progress_path(data_root) {
        Some(path) => match read_bounded_non_symlink_text(&path, MAX_STEP5_JOURNAL_BYTES)? {
            Some(raw) => serde_json::from_str::<RawStep5Progress>(&raw).ok(),
            None => None,
        },
        None => None,
    };

    let preferred_journal = progress
        .as_ref()
        .and_then(|p| p.last_journal_file.as_deref());
    let journal_path = find_latest_step5_journal_path(data_root, preferred_journal);
    let (journal_file_label, journal) = match journal_path {
        Some(path) => {
            let label = path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| scrub_diagnostic_text(n, &[]));
            let parsed = match read_bounded_non_symlink_text(&path, MAX_STEP5_JOURNAL_BYTES)? {
                Some(raw) => serde_json::from_str::<RawExecutionJournal>(&raw).ok(),
                None => None,
            };
            (label, parsed)
        }
        None => (None, None),
    };

    if progress.is_none() && journal.is_none() {
        return Ok(LatestStep5IncidentContextDto::default());
    }

    let ctx = journal.as_ref().and_then(|j| j.context.as_ref());
    let codename = scrub_opt_field(ctx.map(|c| c.codename.as_str()));
    let model = scrub_opt_field(ctx.map(|c| c.model.as_str()));
    let previous_firmware_version = scrub_opt_field(ctx.and_then(|c| c.stock_version.as_deref()));
    let operation_kind = scrub_opt_field(
        ctx.map(|c| c.operation_kind.as_str())
            .filter(|s| !s.trim().is_empty())
            .or_else(|| progress.as_ref().and_then(|p| p.last_operation.as_deref())),
    );

    let entries_slice = journal
        .as_ref()
        .map(|j| {
            let total = j.entries.len();
            &j.entries[total.saturating_sub(40)..]
        })
        .unwrap_or(&[]);

    let journal_entries_redacted = entries_slice
        .iter()
        .map(|entry| {
            let step = scrub_diagnostic_text(entry.step_id.trim(), &[]);
            let phase = scrub_diagnostic_text(entry.phase.trim(), &[]);
            let detail = scrub_diagnostic_text(entry.detail.trim(), &[]);
            if detail.is_empty() {
                format!("[{step}] ({phase})")
            } else {
                format!("[{step}] ({phase}) {detail}")
            }
        })
        .collect::<Vec<_>>();

    let inferred_failing_step = entries_slice
        .iter()
        .rev()
        .find(|entry| {
            !entry.phase.eq_ignore_ascii_case("completed") && !entry.step_id.trim().is_empty()
        })
        .or_else(|| entries_slice.last())
        .map(|entry| entry.step_id.as_str());

    let failing_step = scrub_opt_field(
        progress
            .as_ref()
            .and_then(|p| p.last_interrupted_step.as_deref())
            .filter(|s| !s.trim().is_empty())
            .or(inferred_failing_step),
    );

    Ok(LatestStep5IncidentContextDto {
        found: true,
        codename,
        model,
        previous_firmware_version,
        operation_kind,
        failing_step,
        last_interrupt_safe: progress.as_ref().is_some_and(|p| p.last_interrupt_safe),
        journal_file_label,
        journal_entries_redacted,
    })
}

/// Reads and scrubs the latest local Step 5 progress ledger and execution journal for incident reporting.
#[tauri::command]
fn get_latest_step5_incident_context(
    app: tauri::AppHandle,
) -> Result<LatestStep5IncidentContextDto, String> {
    let data_root = resolve_app_data_root(&app)?;
    load_latest_step5_incident_context_in_dir(&data_root)
}

/// Runs the `v1.0 GA` simulator suite (registry 1.0.0 compat, signed updater, zero-brick beta gate) off the UI thread.
#[cfg(any(test, feature = "dev-sim"))]
#[tauri::command]
async fn run_sim_ga_readiness_suite() -> Result<SimGaReadinessReport, String> {
    tauri::async_runtime::spawn_blocking(run_sim_ga_readiness_suite_core)
        .await
        .map_err(|err| format!("GA readiness worker failed: {err}"))?
}

/// Builds and dry-run validates a synthetic v0.4 Rehearsal plan.
#[cfg(any(test, feature = "dev-sim"))]
#[tauri::command]
fn build_sim_rehearsal_plan(already_unlocked: bool) -> Result<SimRehearsalPlanDto, String> {
    build_sim_rehearsal_core(already_unlocked)
}

/// Runs a single simulated v0.4 Rehearsal (with optional fault injection and S12 consent gate).
#[cfg(any(test, feature = "dev-sim"))]
#[tauri::command]
fn run_sim_rehearsal_single(
    already_unlocked: bool,
    inject_step_id: Option<String>,
    inject_point: Option<InterruptPoint>,
    erasure_consent_granted: bool,
) -> Result<RehearsalFaultCaseResult, String> {
    run_single_sim_rehearsal(
        already_unlocked,
        inject_step_id,
        inject_point,
        erasure_consent_granted,
    )
}

/// Runs the exhaustive v0.4 Rehearsal matrix across every step and interruption/fault point.
#[cfg(any(test, feature = "dev-sim"))]
#[tauri::command]
fn run_sim_rehearsal_matrix() -> Result<SimRehearsalMatrixReport, String> {
    run_exhaustive_rehearsal_fault_matrix()
}

/// Inspects attached USB bootloader/fastboot devices strictly read-only for v0.5 Lifeline.
#[tauri::command]
async fn inspect_usb_fastboot_devices(
    app: tauri::AppHandle,
    use_simulator: bool,
) -> Result<UsbFastbootSnapshotDto, String> {
    let data_root = app.path().app_local_data_dir().ok();
    run_blocking(move || {
        inspect_usb_fastboot_devices_with_root(use_simulator, data_root.as_deref())
    })
    .await
}

fn inspect_usb_fastboot_devices_with_root(
    use_simulator: bool,
    data_root: Option<&Path>,
) -> Result<UsbFastbootSnapshotDto, String> {
    if use_simulator {
        #[cfg(any(test, feature = "dev-sim"))]
        {
            let sim_snapshot = inspect_sim_lifeline_fastboot().map_err(|err| err.to_string())?;
            return Ok(UsbFastbootSnapshotDto {
                devices: sim_snapshot.devices,
                probe: sim_snapshot.probe,
                note: sim_snapshot.note,
            });
        }
        #[cfg(not(any(test, feature = "dev-sim")))]
        {
            return Err(
                "Simulator mode is disabled in production builds (compile with --features dev-sim for simulation)."
                    .to_string(),
            );
        }
    }

    let transport = scout_transport_for_data_root(data_root)?;
    let devices = discover_fastboot_devices(&transport).map_err(|err| err.to_string())?;
    let probe = if let Some(first) = devices.first() {
        Some(
            probe_fastboot_read_only(&transport, Some(&first.target))
                .map_err(|err| err.to_string())?,
        )
    } else {
        None
    };

    let note = if devices.is_empty() {
        "No live USB bootloader device attached.".to_string()
    } else {
        format!(
            "Read-only fastboot probe completed on {} attached USB bootloader target(s).",
            devices.len()
        )
    };

    Ok(UsbFastbootSnapshotDto {
        devices,
        probe,
        note,
    })
}

/// Runs a single simulated v0.5 Lifeline stock-recovery workflow in `crates/sim`.
#[cfg(any(test, feature = "dev-sim"))]
#[tauri::command]
fn run_sim_lifeline_single(
    dry_run: bool,
    inject_usb_drop: bool,
    erasure_consent_granted: bool,
) -> Result<SimLifelineRunResult, String> {
    run_sim_lifeline_single_core(dry_run, inject_usb_drop, erasure_consent_granted)
}

/// Runs consecutive simulated v0.5 Lifeline stock-recovery runs alongside safety-gate checks.
#[cfg(any(test, feature = "dev-sim"))]
#[tauri::command]
fn run_sim_lifeline_suite(runs: usize) -> Result<SimLifelineSuiteReport, String> {
    run_sim_lifeline_suite_core(runs)
}

/// Runs a single simulated v0.6 First Flight guided unlock & LineageOS workflow in `crates/sim`.
#[cfg(any(test, feature = "dev-sim"))]
#[tauri::command]
fn run_sim_first_flight_single(
    dry_run: bool,
    start_locked: bool,
    inject_fault: SimFirstFlightFault,
    erasure_consent_granted: bool,
    unlock_confirmed_on_device: bool,
) -> Result<SimFirstFlightRunResult, String> {
    run_sim_first_flight_single_core(
        dry_run,
        start_locked,
        inject_fault,
        erasure_consent_granted,
        unlock_confirmed_on_device,
    )
}

/// Runs consecutive simulated v0.6 First Flight runs (20/20 clean + fault/rollback gates).
#[cfg(any(test, feature = "dev-sim"))]
#[tauri::command]
fn run_sim_first_flight_suite(installs: usize) -> Result<SimFirstFlightSuiteReport, String> {
    run_sim_first_flight_suite_core(installs)
}

/// Runs a simulated v0.7 Fleet per-family gate check (dry-run, carrier refusal, or fault injection).
#[cfg(any(test, feature = "dev-sim"))]
#[tauri::command]
fn run_sim_fleet_family(
    family: DeviceFamily,
    dry_run: bool,
    test_carrier_block: bool,
    inject_fault: SimFirstFlightFault,
) -> Result<SimFleetFamilyGateResult, String> {
    run_sim_fleet_family_core(family, dry_run, test_carrier_block, inject_fault)
}

/// Runs the full v0.7/Phase D Fleet simulator gate suite across Pixel, Motorola, OnePlus Global, and Xiaomi.
#[cfg(any(test, feature = "dev-sim"))]
#[tauri::command]
fn run_sim_fleet_suite() -> Result<SimFleetSuiteReport, String> {
    run_sim_fleet_suite_core()
}

#[cfg(feature = "test-flash")]
#[derive(Debug, Clone, Deserialize)]
pub struct Step5ExecutionRequest {
    pub operation: Step5Operation,
    pub expected_codename: String,
    pub expected_model: String,
    pub expected_sku: Option<String>,
    pub bundle_json: Option<String>,
    pub verifying_key_hex: Option<String>,
    pub android_profile: Option<DeviceProfile>,
    pub fastboot_probe: Option<FastbootProbeReport>,
    pub inspection_report: Option<InspectionReport>,
    pub stock_dir: String,
    pub rom_dir: Option<String>,
    pub rom_path: Option<String>,
    pub rom_project: Option<String>,
    pub rom_version: Option<String>,
    pub target_override: Option<String>,
    pub unlock_method: Option<BootloaderUnlockMethod>,
    #[serde(default)]
    pub erasure_consent_granted: bool,
    #[serde(default)]
    pub allow_adb_reboot_to_bootloader: bool,
    #[serde(default)]
    pub unlock_confirmed_on_device: bool,
    pub motorola_unlock_key: Option<String>,
    pub typed_expert_confirmation: Option<String>,
    #[serde(default)]
    pub requested_expert_partitions: Vec<String>,
    #[serde(default)]
    pub resume_existing_journal: bool,
}

#[cfg(feature = "test-flash")]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Step5DryRunResponseDto {
    pub plan: Step5DryRunPlanReport,
    pub progress: Step5ProgressDto,
    pub redacted_journal_json: String,
}

#[cfg(feature = "test-flash")]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Step5WriteExecutionDto {
    pub preflight: Step5PreflightReport,
    pub progress: Step5ProgressDto,
    pub outcome_status: String,
    pub outcome_json: String,
    pub redacted_journal_json: String,
    pub recovered_to_stock: bool,
    pub needs_unlock_guidance: bool,
}

#[cfg(any(test, feature = "test-flash"))]
fn step5_write_transport_for_data_root(
    data_root: Option<&Path>,
) -> Result<ProcessTransport, String> {
    if let Some(root) = data_root {
        if std::fs::symlink_metadata(root.join("platform-tools")).is_ok() {
            let status = check_platform_tools_status(root).map_err(|err| err.to_string())?;
            if !status.installed {
                return Err(
                    "Managed platform-tools failed verification. Refresh platform-tools from the app."
                        .to_string(),
                );
            }
            return Ok(ProcessTransport::with_lifeline_timeout()
                .with_platform_tools_dir(PathBuf::from(status.install_dir)));
        }
    }
    Ok(ProcessTransport::with_lifeline_timeout())
}

#[cfg(feature = "test-flash")]
fn build_step5_preflight_input(
    req: &Step5ExecutionRequest,
) -> Result<(Step5PreflightInput, PathBuf), String> {
    let codename = req.expected_codename.trim();
    let model = req.expected_model.trim();
    let stock_dir_raw = req.stock_dir.trim();
    if codename.is_empty() || model.is_empty() || stock_dir_raw.is_empty() {
        return Err("Expected codename, model, and stock directory are required.".to_string());
    }
    let stock_dir = PathBuf::from(stock_dir_raw);
    let rom_path = req
        .rom_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let input = Step5PreflightInput {
        operation: req.operation,
        expected_codename: codename.to_string(),
        expected_model: model.to_string(),
        expected_sku: req
            .expected_sku
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        android_profile: req.android_profile.clone(),
        fastboot_probe: req.fastboot_probe.clone(),
        inspection_report: req.inspection_report.clone(),
        stock_dir: stock_dir.clone(),
        rom_path,
        rom_project: req
            .rom_project
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        rom_version: req
            .rom_version
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        erasure_consent_granted: req.erasure_consent_granted,
        typed_expert_confirmation: req.typed_expert_confirmation.clone(),
        requested_expert_partitions: req.requested_expert_partitions.clone(),
    };
    Ok((input, stock_dir))
}

#[cfg(feature = "test-flash")]
fn resolve_step5_registry(
    req: &Step5ExecutionRequest,
    require_verified: bool,
) -> Result<Registry, String> {
    match resolve_signed_registry_bundle_with_policy(
        req.bundle_json.as_deref(),
        req.verifying_key_hex.as_deref(),
        None,
    ) {
        Ok((reg, trust_tier)) => {
            if require_verified && trust_tier.is_none() {
                return Err(
                    "Signed device registry bundle is required before Step 5 writes.".to_string(),
                );
            }
            Ok(reg)
        }
        Err(RegistryBundleError::Clock(err)) | Err(RegistryBundleError::Validation(err)) => {
            Err(err)
        }
    }
}

#[cfg(feature = "test-flash")]
fn collect_step5_sensitive_tokens(req: &Step5ExecutionRequest) -> Vec<String> {
    [
        req.target_override.as_deref(),
        req.motorola_unlock_key.as_deref(),
        Some(req.stock_dir.as_str()),
        req.rom_dir.as_deref(),
        req.rom_path.as_deref(),
    ]
    .into_iter()
    .flatten()
    .map(str::trim)
    .filter(|s| !s.is_empty())
    .map(str::to_string)
    .collect()
}

#[cfg(feature = "test-flash")]
#[allow(clippy::too_many_arguments)]
fn finalize_step5_write_outcome<T: Serialize>(
    data_root: &Path,
    ledger: &Step5ProgressLedger,
    journal: &ExecutionJournal,
    req: &Step5ExecutionRequest,
    preflight: Step5PreflightReport,
    outcome_status: &str,
    outcome: &T,
    recovered_to_stock: bool,
    needs_unlock_guidance: bool,
) -> Result<Step5WriteExecutionDto, String> {
    let sensitive_tokens = collect_step5_sensitive_tokens(req);
    let ledger_path = step5_ledger_file_path(data_root);
    ledger
        .save_atomic(&ledger_path)
        .map_err(|err| redact_local_path_in_error(&err.to_string(), &ledger_path))?;
    let raw_journal = serde_json::to_string_pretty(journal).map_err(|err| err.to_string())?;
    let raw_outcome = serde_json::to_string_pretty(outcome).map_err(|err| err.to_string())?;
    Ok(Step5WriteExecutionDto {
        preflight,
        progress: step5_progress_to_dto(ledger),
        outcome_status: outcome_status.to_string(),
        outcome_json: scrub_diagnostic_text(&raw_outcome, &sensitive_tokens),
        redacted_journal_json: scrub_diagnostic_text(&raw_journal, &sensitive_tokens),
        recovered_to_stock,
        needs_unlock_guidance,
    })
}

#[cfg(feature = "test-flash")]
fn load_optional_resumable_journal(
    data_root: &Path,
    resume_existing: bool,
    safe_steps: &[String],
) -> Result<(ExecutionJournal, PathBuf), String> {
    let journal_path = step5_session_journal_path(data_root);
    if !resume_existing {
        return Ok((ExecutionJournal::default(), journal_path));
    }
    let journal = ExecutionJournal::load_from_path(&journal_path)
        .map_err(|err| redact_local_path_in_error(&err.to_string(), &journal_path))?;
    let safe_refs: Vec<&str> = safe_steps.iter().map(String::as_str).collect();
    check_journal_resume_safety(&journal, &safe_refs)?;
    Ok((journal, journal_path))
}

#[cfg(feature = "test-flash")]
fn ensure_all_preflight_passed(preflight: &Step5PreflightReport) -> Result<(), String> {
    if preflight.all_passed {
        return Ok(());
    }
    let failed: Vec<&str> = preflight
        .checks
        .iter()
        .filter(|item| !item.passed)
        .map(|item| item.detail.as_str())
        .collect();
    Err(format!(
        "Step 5 execution blocked by preflight checks: {}",
        failed.join(" | ")
    ))
}

#[cfg(feature = "test-flash")]
fn run_step5_dry_run_preflight_with_registry(
    req: &Step5ExecutionRequest,
    registry: &Registry,
    data_root: &Path,
    host_env: &dyn HostEnvironmentProvider,
) -> Result<Step5DryRunResponseDto, String> {
    let (input, _) = build_step5_preflight_input(req)?;
    let unlock_method = req
        .unlock_method
        .or_else(|| {
            registry
                .find_matching(
                    &input.expected_codename,
                    &input.expected_model,
                    input.expected_sku.as_deref(),
                )
                .map(|r| r.unlock_method)
        })
        .unwrap_or_default();
    let plan = preview_step5_commands(
        registry,
        &input,
        req.target_override.as_deref(),
        unlock_method,
        host_env,
    )
    .map_err(|err| err.to_string())?;
    let ledger = load_step5_progress_in_dir(data_root)?;
    let sensitive_tokens = collect_step5_sensitive_tokens(req);
    let raw_journal =
        serde_json::to_string_pretty(&plan.dry_run_journal).map_err(|err| err.to_string())?;
    Ok(Step5DryRunResponseDto {
        plan,
        progress: step5_progress_to_dto(&ledger),
        redacted_journal_json: scrub_diagnostic_text(&raw_journal, &sensitive_tokens),
    })
}

#[cfg(feature = "test-flash")]
fn execute_step5_stock_recovery_with_registry(
    req: &Step5ExecutionRequest,
    registry: &Registry,
    data_root: &Path,
    host_env: &dyn HostEnvironmentProvider,
    transport: &dyn Transport,
) -> Result<Step5WriteExecutionDto, String> {
    let mut stock_req = req.clone();
    stock_req.operation = Step5Operation::RestoreToStock;
    let (input, stock_dir) = build_step5_preflight_input(&stock_req)?;
    let (preflight, _wake_guard) = evaluate_step5_preflight(registry, &input, host_env);
    ensure_all_preflight_passed(&preflight)?;
    let (journal, journal_path) = load_optional_resumable_journal(
        data_root,
        stock_req.resume_existing_journal,
        &preflight.safe_interrupt_steps,
    )?;

    let cfg = LifelineRestoreConfig {
        erasure_consent_granted: stock_req.erasure_consent_granted,
        dry_run: false,
        target: stock_req.target_override.clone(),
        allow_adb_reboot_to_bootloader: stock_req.allow_adb_reboot_to_bootloader,
    };
    let outcome = execute_lifeline_restore(
        transport,
        registry,
        &input.expected_codename,
        &input.expected_model,
        input.expected_sku.as_deref(),
        &stock_dir,
        &cfg,
        journal,
        Some(&journal_path),
    )
    .map_err(|err| redact_local_path_in_error(&err.to_string(), &stock_dir))?;

    let mut ledger = load_step5_progress_in_dir(data_root)?;
    ledger.last_operation = Some(Step5Operation::RestoreToStock);
    ledger.last_journal_file = Some("step5_active.journal.json".to_string());

    let (outcome_status, outcome_journal, recovered_to_stock) = match &outcome {
        LifelineOutcome::DryRunValidated { journal, .. } => ("dry_run", journal, false),
        LifelineOutcome::RestoredToStock { journal, .. } => {
            ledger.stock_restores_completed = ledger.stock_restores_completed.saturating_add(1);
            ledger.last_interrupted_step = None;
            ledger.last_interrupt_safe = true;
            ("completed", journal, true)
        }
        LifelineOutcome::Interrupted {
            step_id, journal, ..
        } => {
            ledger.last_interrupted_step = Some(step_id.clone());
            ledger.last_interrupt_safe =
                preflight.safe_interrupt_steps.iter().any(|s| s == step_id);
            ("interrupted", journal, false)
        }
        LifelineOutcome::Refused { journal, .. } => {
            ledger.last_interrupted_step = None;
            ledger.last_interrupt_safe = false;
            ("refused", journal, false)
        }
    };

    finalize_step5_write_outcome(
        data_root,
        &ledger,
        outcome_journal,
        &stock_req,
        preflight,
        outcome_status,
        &outcome,
        recovered_to_stock,
        false,
    )
}

#[cfg(feature = "test-flash")]
fn execute_step5_guided_with_registry(
    req: &Step5ExecutionRequest,
    registry: &Registry,
    data_root: &Path,
    host_env: &dyn HostEnvironmentProvider,
    transport: &dyn Transport,
) -> Result<Step5WriteExecutionDto, String> {
    let mut guided_req = req.clone();
    guided_req.operation = Step5Operation::GuidedInstall;
    let inspection = guided_req
        .inspection_report
        .as_ref()
        .ok_or_else(|| "Verified Step 3 inspection summary is required.".to_string())?;
    validate_guided_inspection_gate(inspection)?;

    let rom_dir_raw = guided_req
        .rom_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            "Verified ROM directory, project, and version are required for guided workflow."
                .to_string()
        })?;
    let rom_project = guided_req
        .rom_project
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            "Verified ROM directory, project, and version are required for guided workflow."
                .to_string()
        })?;
    let rom_version = guided_req
        .rom_version
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            "Verified ROM directory, project, and version are required for guided workflow."
                .to_string()
        })?;

    let (input, stock_dir) = build_step5_preflight_input(&guided_req)?;
    let (preflight, _wake_guard) = evaluate_step5_preflight(registry, &input, host_env);
    ensure_all_preflight_passed(&preflight)?;
    let (journal, journal_path) = load_optional_resumable_journal(
        data_root,
        guided_req.resume_existing_journal,
        &preflight.safe_interrupt_steps,
    )?;

    let rom_dir = PathBuf::from(rom_dir_raw);
    let cfg = FirstFlightConfig {
        project: rom_project.to_string(),
        version: rom_version.to_string(),
        erasure_consent_granted: guided_req.erasure_consent_granted,
        dry_run: false,
        target: guided_req.target_override.clone(),
        allow_adb_reboot_to_bootloader: guided_req.allow_adb_reboot_to_bootloader,
        unlock_confirmed_on_device: guided_req.unlock_confirmed_on_device,
        motorola_unlock_key: guided_req.motorola_unlock_key.clone(),
    };
    let outcome = execute_first_flight_install(
        transport,
        registry,
        &input.expected_codename,
        &input.expected_model,
        input.expected_sku.as_deref(),
        &stock_dir,
        &rom_dir,
        &cfg,
        journal,
        Some(&journal_path),
    )
    .map_err(|err| redact_local_path_in_error(&err.to_string(), &rom_dir))?;

    let mut ledger = load_step5_progress_in_dir(data_root)?;
    ledger.last_operation = Some(Step5Operation::GuidedInstall);
    ledger.last_journal_file = Some("step5_active.journal.json".to_string());

    let (outcome_status, outcome_journal, recovered_to_stock, needs_unlock_guidance) =
        match &outcome {
            FirstFlightOutcome::DryRunValidated { journal, .. } => {
                ("dry_run", journal, false, false)
            }
            FirstFlightOutcome::UnlockGuidanceRequired { journal, .. } => {
                ledger.last_interrupted_step = None;
                ledger.last_interrupt_safe = true;
                ("unlock_guidance_required", journal, false, true)
            }
            FirstFlightOutcome::Installed { journal, .. } => {
                ledger.guided_installs_completed =
                    ledger.guided_installs_completed.saturating_add(1);
                ledger.last_interrupted_step = None;
                ledger.last_interrupt_safe = true;
                ("completed", journal, false, false)
            }
            FirstFlightOutcome::Interrupted {
                step_id, journal, ..
            } => {
                ledger.last_interrupted_step = Some(step_id.clone());
                ledger.last_interrupt_safe =
                    preflight.safe_interrupt_steps.iter().any(|s| s == step_id);
                ("interrupted", journal, false, false)
            }
            FirstFlightOutcome::RecoveredToStock { journal, .. } => {
                ledger.last_interrupted_step = None;
                ledger.last_interrupt_safe = false;
                ("recovered_to_stock", journal, true, false)
            }
            FirstFlightOutcome::Refused { journal, .. } => {
                ledger.last_interrupted_step = None;
                ledger.last_interrupt_safe = false;
                ("refused", journal, false, false)
            }
        };

    finalize_step5_write_outcome(
        data_root,
        &ledger,
        outcome_journal,
        &guided_req,
        preflight,
        outcome_status,
        &outcome,
        recovered_to_stock,
        needs_unlock_guidance,
    )
}

#[cfg(feature = "test-flash")]
fn execute_step5_expert_with_registry(
    req: &Step5ExecutionRequest,
    registry: &Registry,
    data_root: &Path,
    host_env: &dyn HostEnvironmentProvider,
    transport: &dyn Transport,
) -> Result<Step5WriteExecutionDto, String> {
    let mut ledger = load_step5_progress_in_dir(data_root)?;
    if !ledger.expert_lane_unlocked() {
        return Err(
            "Expert Lane remains locked until 5 consecutive stock recoveries and at least 1 guided workflow succeed."
                .to_string(),
        );
    }

    let mut expert_req = req.clone();
    expert_req.operation = Step5Operation::ExpertLaneL1;
    let (input, stock_dir) = build_step5_preflight_input(&expert_req)?;
    let profile = expert_req
        .android_profile
        .as_ref()
        .ok_or_else(|| "Device profile metadata is required for expert workflow.".to_string())?;
    let inspection = expert_req
        .inspection_report
        .as_ref()
        .ok_or_else(|| "Verified Step 3 inspection summary is required.".to_string())?;
    let rom_path = input
        .rom_path
        .clone()
        .ok_or_else(|| "Local artifact path is required for expert workflow.".to_string())?;
    let recipe = registry
        .find_matching(
            &input.expected_codename,
            &input.expected_model,
            input.expected_sku.as_deref(),
        )
        .ok_or_else(|| {
            "Verified stock specification matching device identity is required.".to_string()
        })?;
    let stock_spec = recipe.stock_restore.as_ref().ok_or_else(|| {
        "Verified stock specification matching device identity is required.".to_string()
    })?;

    let (preflight, _wake_guard) = evaluate_step5_preflight(registry, &input, host_env);
    ensure_all_preflight_passed(&preflight)?;
    let (journal, journal_path) = load_optional_resumable_journal(
        data_root,
        expert_req.resume_existing_journal,
        &preflight.safe_interrupt_steps,
    )?;

    let cfg = ExpertLaneConfig {
        erasure_consent_granted: expert_req.erasure_consent_granted,
        typed_confirmation: expert_req
            .typed_expert_confirmation
            .clone()
            .unwrap_or_default(),
        target: expert_req.target_override.clone(),
        allow_adb_reboot_to_recovery: expert_req.allow_adb_reboot_to_bootloader,
        requested_partitions: expert_req.requested_expert_partitions.clone(),
    };
    let outcome = execute_expert_lane_install(
        transport,
        registry,
        profile,
        stock_spec,
        &stock_dir,
        &rom_path,
        inspection,
        &cfg,
        journal,
        Some(&journal_path),
    )
    .map_err(|err| redact_local_path_in_error(&err.to_string(), &rom_path))?;

    ledger.last_operation = Some(Step5Operation::ExpertLaneL1);
    ledger.last_journal_file = Some("step5_active.journal.json".to_string());

    let (outcome_status, outcome_journal, recovered_to_stock) = match &outcome {
        ExpertLaneOutcome::Installed { journal, .. } => {
            ledger.expert_installs_completed = ledger.expert_installs_completed.saturating_add(1);
            ledger.last_interrupted_step = None;
            ledger.last_interrupt_safe = true;
            ("completed", journal, false)
        }
        ExpertLaneOutcome::Interrupted {
            step_id, journal, ..
        } => {
            ledger.last_interrupted_step = Some(step_id.clone());
            ledger.last_interrupt_safe =
                preflight.safe_interrupt_steps.iter().any(|s| s == step_id);
            ("interrupted", journal, false)
        }
        ExpertLaneOutcome::RecoveredToStock { journal, .. } => {
            ledger.last_interrupted_step = None;
            ledger.last_interrupt_safe = false;
            ("recovered_to_stock", journal, true)
        }
        ExpertLaneOutcome::Refused { journal, .. } => {
            ledger.last_interrupted_step = None;
            ledger.last_interrupt_safe = false;
            ("refused", journal, false)
        }
    };

    finalize_step5_write_outcome(
        data_root,
        &ledger,
        outcome_journal,
        &expert_req,
        preflight,
        outcome_status,
        &outcome,
        recovered_to_stock,
        false,
    )
}

/// Evaluates all 8 Step 5 preflight checks and produces a zero-write command preview.
#[cfg(feature = "test-flash")]
#[tauri::command]
async fn run_step5_dry_run_preflight(
    app: tauri::AppHandle,
    request: Step5ExecutionRequest,
) -> Result<Step5DryRunResponseDto, String> {
    let data_root = resolve_app_data_root(&app)?;
    run_blocking(move || {
        let registry = resolve_step5_registry(&request, false)?;
        let host_env = SystemHostEnvironment;
        run_step5_dry_run_preflight_with_registry(&request, &registry, &data_root, &host_env)
    })
    .await
}

/// Executes Step 5 stock recovery after enforcing all 8 preflight checks (`--features test-flash`).
#[cfg(feature = "test-flash")]
#[tauri::command]
async fn run_step5_stock_recovery(
    app: tauri::AppHandle,
    request: Step5ExecutionRequest,
) -> Result<Step5WriteExecutionDto, String> {
    let data_root = resolve_app_data_root(&app)?;
    let flash_lock = ActiveFlashLockGuard::try_acquire()?;
    run_blocking(move || {
        let _flash_lock = flash_lock;
        let registry = resolve_step5_registry(&request, true)?;
        let transport = step5_write_transport_for_data_root(Some(&data_root))?;
        let host_env = SystemHostEnvironment;
        execute_step5_stock_recovery_with_registry(
            &request, &registry, &data_root, &host_env, &transport,
        )
    })
    .await
}

/// Executes Step 5 guided workflow (`L2`/`L3`) after enforcing all 8 preflight checks (`--features test-flash`).
#[cfg(feature = "test-flash")]
#[tauri::command]
async fn run_step5_guided_execution(
    app: tauri::AppHandle,
    request: Step5ExecutionRequest,
) -> Result<Step5WriteExecutionDto, String> {
    let data_root = resolve_app_data_root(&app)?;
    let flash_lock = ActiveFlashLockGuard::try_acquire()?;
    run_blocking(move || {
        let _flash_lock = flash_lock;
        let registry = resolve_step5_registry(&request, true)?;
        let transport = step5_write_transport_for_data_root(Some(&data_root))?;
        let host_env = SystemHostEnvironment;
        execute_step5_guided_with_registry(&request, &registry, &data_root, &host_env, &transport)
    })
    .await
}

/// Executes Step 5 Expert `L1` workflow strictly after 5/5 stock + 1 guided unlock (`--features test-flash`).
#[cfg(feature = "test-flash")]
#[tauri::command]
async fn run_step5_expert_execution(
    app: tauri::AppHandle,
    request: Step5ExecutionRequest,
) -> Result<Step5WriteExecutionDto, String> {
    let data_root = resolve_app_data_root(&app)?;
    let flash_lock = ActiveFlashLockGuard::try_acquire()?;
    run_blocking(move || {
        let _flash_lock = flash_lock;
        let registry = resolve_step5_registry(&request, true)?;
        let transport = step5_write_transport_for_data_root(Some(&data_root))?;
        let host_env = SystemHostEnvironment;
        execute_step5_expert_with_registry(&request, &registry, &data_root, &host_env, &transport)
    })
    .await
}

const ALLOWED_MEDIA_FOLDERS: [&str; 4] = ["DCIM", "Pictures", "Documents", "Download"];
const MAX_VAULT_MEDIA_FILE_BYTES: u64 = 2 * 1024 * 1024 * 1024;
static VAULT_STAGE_SEQ: AtomicU64 = AtomicU64::new(1);

/// Read-only transport wrapper enforcing `!spec.is_read_only()` refusal for Vault media pulls.
struct ReadOnlyBackupTransport<T = ProcessTransport> {
    inner: T,
}

impl<T> ReadOnlyBackupTransport<T> {
    fn new(inner: T) -> Self {
        Self { inner }
    }
}

impl<T: Transport> Transport for ReadOnlyBackupTransport<T> {
    fn execute(&self, spec: &CommandSpec) -> Result<CommandOutput, TransportError> {
        if !spec.is_read_only() {
            return Err(TransportError::WriteCommandBlocked(format!(
                "{} {:?} refused: read-only media transport blocks non-read-only operations",
                spec.program(),
                spec.action_kind()
            )));
        }
        if spec.action_kind() != TransportAction::AdbPull && spec.validate_scout_safe().is_err() {
            return Err(TransportError::WriteCommandBlocked(format!(
                "{} {:?} refused: unallowlisted operation on read-only media transport",
                spec.program(),
                spec.action_kind()
            )));
        }
        self.inner.execute(spec)
    }
}

fn backup_transport_for_data_root(
    data_root: Option<&Path>,
) -> Result<ReadOnlyBackupTransport<ProcessTransport>, String> {
    if let Some(root) = data_root {
        if std::fs::symlink_metadata(root.join("platform-tools")).is_ok() {
            let status = check_platform_tools_status(root).map_err(|err| err.to_string())?;
            if !status.installed {
                return Err(
                    "Managed platform-tools failed verification. Reinstall them from the app."
                        .to_string(),
                );
            }
            return Ok(ReadOnlyBackupTransport::new(
                ProcessTransport::with_lifeline_timeout()
                    .with_platform_tools_dir(PathBuf::from(status.install_dir)),
            ));
        }
    }
    Ok(ReadOnlyBackupTransport::new(
        ProcessTransport::with_lifeline_timeout(),
    ))
}

fn resolve_media_folders(folders: Option<Vec<String>>) -> Result<Vec<String>, String> {
    let Some(requested) = folders else {
        return Ok(ALLOWED_MEDIA_FOLDERS
            .iter()
            .map(|name| (*name).to_string())
            .collect());
    };
    if requested.is_empty() {
        return Err(
            "Select at least one allowed media folder (DCIM, Pictures, Documents, Download)."
                .to_string(),
        );
    }
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for raw in requested {
        let trimmed = raw.trim();
        let Some(&canonical) = ALLOWED_MEDIA_FOLDERS
            .iter()
            .find(|allowed| **allowed == trimmed)
        else {
            return Err(format!(
                "Unsupported media folder '{trimmed}'. Only DCIM, Pictures, Documents, and Download under /sdcard/ are allowed."
            ));
        };
        if seen.insert(canonical) {
            out.push(canonical.to_string());
        }
    }
    Ok(out)
}

fn validate_vault_root_dir(raw_path: &str, must_exist: bool) -> Result<PathBuf, String> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return Err("Provide a non-empty directory path without '..' traversal.".to_string());
    }
    if trimmed.starts_with('-')
        || trimmed.chars().any(|c| {
            c == '\0' || c.is_control() || matches!(c, ';' | '|' | '$' | '`' | '<' | '>' | '"')
        })
        || trimmed.split(['/', '\\']).any(|seg| seg == "..")
    {
        return Err(
            "Provide a clean directory path without '..' traversal or unsafe characters."
                .to_string(),
        );
    }
    let path = PathBuf::from(trimmed);
    if !path.is_absolute() {
        return Err("Provide an absolute directory path without '..' traversal.".to_string());
    }
    if path
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("Provide a clean directory path without '..' traversal.".to_string());
    }

    let mut probe = Some(path.as_path());
    while let Some(cur) = probe {
        let should_check = cur == path.as_path() || cur.components().count() > 2;
        if should_check {
            match std::fs::symlink_metadata(cur) {
                Ok(meta) => {
                    if meta.file_type().is_symlink() {
                        return Err(
                            "Directory path must not reference or traverse a symbolic link."
                                .to_string(),
                        );
                    }
                    if !meta.file_type().is_dir() {
                        return Err("Directory path component is not a directory.".to_string());
                    }
                }
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(err) => {
                    return Err(format!("Failed inspecting target directory path: {err}"));
                }
            }
        }
        probe = cur.parent();
    }

    if must_exist {
        let meta = std::fs::symlink_metadata(&path)
            .map_err(|_| "Target Vault directory does not exist.".to_string())?;
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err("Target Vault directory must be a real non-symlink directory.".to_string());
        }
    }

    if let Ok(files_meta) = std::fs::symlink_metadata(path.join("files")) {
        if files_meta.file_type().is_symlink() || !files_meta.file_type().is_dir() {
            return Err(
                "Vault files subdirectory must be a real non-symlink directory.".to_string(),
            );
        }
    }
    if let Ok(manifest_meta) = std::fs::symlink_metadata(path.join("manifest.json")) {
        if manifest_meta.file_type().is_symlink() || !manifest_meta.file_type().is_file() {
            return Err("Vault manifest.json must be a real non-symlink file.".to_string());
        }
    }

    Ok(path)
}

fn ensure_no_symlinks_under_dir(dir: &Path) -> Result<(), String> {
    let meta = match std::fs::symlink_metadata(dir) {
        Ok(meta) => meta,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(format!("Failed inspecting Vault directory tree: {err}")),
    };
    if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
        return Err("Vault directory tree contains an unexpected symlink or file.".to_string());
    }
    let entries = std::fs::read_dir(dir)
        .map_err(|err| format!("Failed reading Vault directory tree: {err}"))?;
    for entry in entries {
        let entry = entry.map_err(|err| format!("Failed enumerating Vault entry: {err}"))?;
        let entry_path = entry.path();
        let entry_meta = std::fs::symlink_metadata(&entry_path)
            .map_err(|err| format!("Failed inspecting Vault entry metadata: {err}"))?;
        if entry_meta.file_type().is_symlink() {
            return Err("Vault directory tree rejected a symbolic link.".to_string());
        }
        if entry_meta.file_type().is_dir() {
            ensure_no_symlinks_under_dir(&entry_path)?;
        } else if !entry_meta.file_type().is_file() {
            return Err("Vault directory tree contains a non-regular file.".to_string());
        }
    }
    Ok(())
}

struct TempStagingDirGuard {
    path: PathBuf,
}

impl TempStagingDirGuard {
    fn create_under(parent: &Path, prefix: &str) -> Result<Self, String> {
        let seq = VAULT_STAGE_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = parent.join(format!("{prefix}_{}_{}", std::process::id(), seq));
        std::fs::create_dir_all(&dir)
            .map_err(|err| format!("Failed creating Vault staging directory: {err}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
        }
        Ok(Self { path: dir })
    }
}

impl Drop for TempStagingDirGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

struct StagedMediaBackupSource {
    staging_root: PathBuf,
    relative_files: Vec<String>,
}

impl StagedMediaBackupSource {
    fn scan(staging_root: &Path) -> Result<Self, String> {
        let mut relative_files = Vec::new();
        Self::collect_recursive(staging_root, staging_root, &mut relative_files)?;
        relative_files.sort();
        Ok(Self {
            staging_root: staging_root.to_path_buf(),
            relative_files,
        })
    }

    fn collect_recursive(root: &Path, current: &Path, out: &mut Vec<String>) -> Result<(), String> {
        let meta = std::fs::symlink_metadata(current)
            .map_err(|err| format!("Failed inspecting staged media folder: {err}"))?;
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err("Staged media pull tree rejected a symlink or non-directory.".to_string());
        }
        let mut entries: Vec<PathBuf> = std::fs::read_dir(current)
            .map_err(|err| format!("Failed reading staged media folder: {err}"))?
            .map(|entry| {
                entry
                    .map(|item| item.path())
                    .map_err(|err| format!("Failed enumerating staged media entry: {err}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        entries.sort();

        for path in entries {
            let item_meta = std::fs::symlink_metadata(&path)
                .map_err(|err| format!("Failed inspecting staged media file: {err}"))?;
            if item_meta.file_type().is_symlink() {
                return Err("Staged media pull rejected a symbolic link.".to_string());
            }
            if item_meta.file_type().is_dir() {
                Self::collect_recursive(root, &path, out)?;
            } else if item_meta.file_type().is_file() {
                let rel = path
                    .strip_prefix(root)
                    .map_err(|_| "Staged media entry escaped staging root.".to_string())?;
                let rel_str = rel.to_string_lossy().replace('\\', "/");
                validate_archive_member_path(&rel_str, ArchiveEntryKind::RegularFile)
                    .map_err(|err| err.to_string())?;
                out.push(rel_str);
            } else {
                return Err("Staged media pull rejected a non-regular file.".to_string());
            }
        }
        Ok(())
    }
}

impl BackupSource for StagedMediaBackupSource {
    fn list_relative_files(&self) -> Result<Vec<String>, VaultError> {
        Ok(self.relative_files.clone())
    }

    fn read_file_bytes(&self, relative_path: &str) -> Result<Vec<u8>, VaultError> {
        let rel = validate_archive_member_path(relative_path, ArchiveEntryKind::RegularFile)?;
        let full = self.staging_root.join(rel);
        let (mut file, len) =
            open_regular_non_symlink_bounded(&full, Some(MAX_VAULT_MEDIA_FILE_BYTES))?;
        let mut buf = Vec::with_capacity(len as usize);
        file.read_to_end(&mut buf)?;
        Ok(buf)
    }
}

fn is_remote_folder_missing_stderr(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    let missing_marker =
        lower.contains("does not exist") || lower.contains("no such file or directory");
    let device_error = lower.contains("no devices")
        || lower.contains("unauthorized")
        || lower.contains("offline")
        || lower.contains("more than one device");
    missing_marker && !device_error
}

fn backup_device_media_with_transport(
    target_serial: Option<&str>,
    backup_root_dir: &str,
    folders: Option<Vec<String>>,
    transport: &dyn Transport,
) -> Result<VaultBackupResultDto, String> {
    let vault_root = validate_vault_root_dir(backup_root_dir, false)?;
    let folders_requested = resolve_media_folders(folders)?;
    let clean_target = target_serial.map(str::trim).filter(|s| !s.is_empty());

    let root_existed_before = vault_root.exists();
    std::fs::create_dir_all(&vault_root)
        .map_err(|err| format!("Failed creating target Vault directory: {err}"))?;
    let canonical_root = std::fs::canonicalize(&vault_root)
        .map_err(|err| format!("Failed resolving target Vault directory: {err}"))?;
    let staging = TempStagingDirGuard::create_under(&canonical_root, ".staging_media")?;

    let mut folders_absent_on_device = Vec::new();
    for folder in &folders_requested {
        let local_dest = staging.path.join(folder);
        let spec = build_media_pull_spec(clean_target, folder, &local_dest)
            .map_err(|err| redact_local_path_in_error(&err.to_string(), &canonical_root))?;
        match transport.execute(&spec) {
            Ok(_) => {}
            Err(TransportError::NonZeroExit { stderr, .. })
                if is_remote_folder_missing_stderr(&stderr) =>
            {
                folders_absent_on_device.push(folder.clone());
            }
            Err(err) => {
                if !root_existed_before {
                    drop(staging);
                    let _ = std::fs::remove_dir(&canonical_root);
                }
                return Err(format!(
                    "Read-only media pull failed for /sdcard/{folder}: {}",
                    redact_local_path_in_error(&err.to_string(), &canonical_root)
                ));
            }
        }
    }

    let source = StagedMediaBackupSource::scan(&staging.path)?;
    let files_dir = canonical_root.join("files");
    if let Ok(meta) = std::fs::symlink_metadata(&files_dir) {
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err(
                "Vault files subdirectory must be a real non-symlink directory.".to_string(),
            );
        }
        ensure_no_symlinks_under_dir(&files_dir)?;
        std::fs::remove_dir_all(&files_dir)
            .map_err(|err| format!("Failed refreshing Vault files directory: {err}"))?;
    }

    let manifest = create_verified_backup(&source, &canonical_root)
        .map_err(|err| redact_local_path_in_error(&err.to_string(), &canonical_root))?;
    let file_count = manifest.files.len();
    let total_bytes = manifest.files.iter().map(|entry| entry.bytes).sum();

    Ok(VaultBackupResultDto {
        manifest,
        file_count,
        total_bytes,
        folders_requested,
        folders_absent_on_device,
        limitation_notice: BACKUP_LIMITATION_NOTICE.to_string(),
        device_writes_executed: 0,
    })
}

/// Pulls shared media folders (`/sdcard/DCIM|Pictures|Documents|Download`) read-only via `adb pull`
/// and writes a SHA-256 verified Vault manifest locally (zero phone writes).
#[tauri::command]
async fn backup_device_media_to_vault(
    app: tauri::AppHandle,
    target_serial: Option<String>,
    backup_root_dir: String,
    folders: Option<Vec<String>>,
) -> Result<VaultBackupResultDto, String> {
    let data_root = resolve_app_data_root(&app)?;
    run_blocking(move || {
        let transport = backup_transport_for_data_root(Some(&data_root))?;
        backup_device_media_with_transport(
            target_serial.as_deref(),
            &backup_root_dir,
            folders,
            &transport,
        )
    })
    .await
}

fn verify_local_backup_manifest_core(
    backup_root_dir: &str,
) -> Result<VaultBackupVerifyDto, String> {
    let vault_root = validate_vault_root_dir(backup_root_dir, true)?;
    ensure_no_symlinks_under_dir(&vault_root.join("files"))?;

    match verify_backup_on_disk(&vault_root) {
        Ok(manifest) => {
            let file_count = manifest.files.len();
            let total_bytes = manifest.files.iter().map(|entry| entry.bytes).sum();
            Ok(VaultBackupVerifyDto {
                verified: true,
                manifest: Some(manifest),
                file_count,
                total_bytes,
                message: format!(
                    "Vault SHA-256 manifest verified ({file_count} file(s), {total_bytes} bytes)."
                ),
                limitation_notice: BACKUP_LIMITATION_NOTICE.to_string(),
            })
        }
        Err(err) => {
            let redacted = redact_local_path_in_error(&err.to_string(), &vault_root);
            Ok(VaultBackupVerifyDto {
                verified: false,
                manifest: None,
                file_count: 0,
                total_bytes: 0,
                message: format!("Vault verification failed (fail-closed): {redacted}"),
                limitation_notice: BACKUP_LIMITATION_NOTICE.to_string(),
            })
        }
    }
}

/// Verifies a local Vault `manifest.json` and every backed-up file's size and SHA-256 off-thread.
#[tauri::command]
async fn verify_local_backup_manifest(
    backup_root_dir: String,
) -> Result<VaultBackupVerifyDto, String> {
    run_blocking(move || verify_local_backup_manifest_core(&backup_root_dir)).await
}

#[cfg(any(test, feature = "test-flash"))]
struct AdbMediaRestoreTarget<'a> {
    transport: &'a dyn Transport,
    target_serial: Option<&'a str>,
    vault_root: &'a Path,
    readback_root: &'a Path,
    entries_by_rel: BTreeMap<String, (String, u64)>,
}

#[cfg(any(test, feature = "test-flash"))]
impl RestoreTarget for AdbMediaRestoreTarget<'_> {
    fn write_restored_file(&mut self, relative_path: &str, bytes: &[u8]) -> Result<(), VaultError> {
        let (expected_sha, expected_bytes) = self
            .entries_by_rel
            .get(relative_path)
            .ok_or_else(|| {
                VaultError::BackupVerificationFailed(format!(
                    "unlisted manifest path '{relative_path}'"
                ))
            })?
            .clone();
        if bytes.len() as u64 != expected_bytes {
            return Err(VaultError::TruncatedFile {
                expected: expected_bytes,
                actual: bytes.len() as u64,
            });
        }
        let rel = validate_archive_member_path(relative_path, ArchiveEntryKind::RegularFile)?;
        let local_source = self.vault_root.join("files").join(rel);
        let spec = build_verified_media_restore_spec(
            self.target_serial,
            &local_source,
            &expected_sha,
            expected_bytes,
            relative_path,
        )?;
        self.transport.execute(&spec)?;
        Ok(())
    }

    fn read_restored_file(&self, relative_path: &str) -> Result<Vec<u8>, VaultError> {
        let (_, expected_bytes) = self
            .entries_by_rel
            .get(relative_path)
            .ok_or_else(|| {
                VaultError::BackupVerificationFailed(format!(
                    "unlisted readback path '{relative_path}'"
                ))
            })?
            .clone();
        let rel = validate_archive_member_path(relative_path, ArchiveEntryKind::RegularFile)?;
        let readback_path = self.readback_root.join(rel);
        if let Some(parent) = readback_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        if std::fs::symlink_metadata(&readback_path).is_ok() {
            let _ = std::fs::remove_file(&readback_path);
        }
        let spec = build_media_pull_spec(self.target_serial, relative_path, &readback_path)?;
        self.transport.execute(&spec)?;

        let (mut file, actual_len) =
            open_regular_non_symlink_bounded(&readback_path, Some(expected_bytes))?;
        let mut buf = Vec::with_capacity(actual_len as usize);
        file.read_to_end(&mut buf)?;
        let _ = std::fs::remove_file(&readback_path);
        Ok(buf)
    }
}

#[cfg(any(test, feature = "test-flash"))]
fn restore_device_media_with_transport(
    target_serial: Option<&str>,
    backup_root_dir: &str,
    transport: &dyn Transport,
) -> Result<VaultRestoreResultDto, String> {
    let vault_root = validate_vault_root_dir(backup_root_dir, true)?;
    ensure_no_symlinks_under_dir(&vault_root.join("files"))?;
    let canonical_root = std::fs::canonicalize(&vault_root)
        .map_err(|err| format!("Failed resolving Vault directory: {err}"))?;
    let clean_target = target_serial.map(str::trim).filter(|s| !s.is_empty());

    let manifest = verify_backup_on_disk(&canonical_root)
        .map_err(|err| redact_local_path_in_error(&err.to_string(), &canonical_root))?;
    let mut entries_by_rel = BTreeMap::new();
    for entry in &manifest.files {
        entries_by_rel.insert(
            entry.relative_path.clone(),
            (entry.sha256.clone(), entry.bytes),
        );
    }

    let readback_guard = TempStagingDirGuard::create_under(&canonical_root, ".readback_verify")?;
    let mut target_adapter = AdbMediaRestoreTarget {
        transport,
        target_serial: clean_target,
        vault_root: &canonical_root,
        readback_root: &readback_guard.path,
        entries_by_rel,
    };

    let restored_files_count = restore_and_verify_backup(&canonical_root, &mut target_adapter)
        .map_err(|err| redact_local_path_in_error(&err.to_string(), &canonical_root))?;

    Ok(VaultRestoreResultDto {
        restored_files_count,
        limitation_notice: BACKUP_LIMITATION_NOTICE.to_string(),
        note: format!(
            "Verified SHA-256 readback on /sdcard/ for {restored_files_count} shared media file(s). App data, settings, accounts, and keystore secrets are excluded."
        ),
    })
}

/// Transfers SHA-256-verified Vault media back to `/sdcard/` and verifies readback (`test-flash` only).
#[cfg(any(test, feature = "test-flash"))]
#[cfg_attr(all(test, not(feature = "test-flash")), allow(dead_code))]
#[tauri::command]
async fn restore_device_media_from_vault(
    app: tauri::AppHandle,
    target_serial: Option<String>,
    backup_root_dir: String,
) -> Result<VaultRestoreResultDto, String> {
    let data_root = resolve_app_data_root(&app)?;
    let flash_lock = ActiveFlashLockGuard::try_acquire()?;
    run_blocking(move || {
        let _flash_lock = flash_lock;
        let transport = step5_write_transport_for_data_root(Some(&data_root))?;
        restore_device_media_with_transport(target_serial.as_deref(), &backup_root_dir, &transport)
    })
    .await
}

#[cfg(all(any(test, feature = "dev-sim"), not(feature = "test-flash")))]
fn configure_invoke_handler(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    builder.invoke_handler(tauri::generate_handler![
        get_runtime_mode,
        get_step5_progress,
        get_latest_step5_incident_context,
        get_platform_tools_status,
        install_platform_tools,
        run_sim_scan,
        generate_pairing_qr,
        discover_scout_devices,
        pair_wireless_with_code,
        pair_wireless_from_qr,
        run_scout_scan,
        import_scout_report,
        import_raw_getprop_dump,
        evaluate_oracle_verdict,
        preview_read_only_flash_plan,
        run_sim_oracle_scenario,
        run_sim_vault_check,
        verify_local_artifact_sha256,
        backup_device_media_to_vault,
        verify_local_backup_manifest,
        inspect_local_artifact,
        search_official_rom_sources,
        verify_telegram_publisher_manifest,
        download_verified_rom_artifact,
        build_sim_rehearsal_plan,
        run_sim_rehearsal_single,
        run_sim_rehearsal_matrix,
        inspect_usb_fastboot_devices,
        run_sim_lifeline_single,
        run_sim_lifeline_suite,
        run_sim_first_flight_single,
        run_sim_first_flight_suite,
        run_sim_fleet_family,
        run_sim_fleet_suite,
        run_sim_armor_suite,
        export_opt_in_diagnostics,
        export_public_device_page,
        get_local_check_metrics,
        reset_local_check_metrics,
        run_sim_public_beta_suite,
        generate_incident_triage_report,
        check_registry_format_compatibility,
        verify_signed_update_manifest,
        fetch_signed_update_manifest,
        stage_verified_app_update,
        launch_staged_app_update,
        run_sim_ga_readiness_suite,
    ])
}

#[cfg(all(any(test, feature = "dev-sim"), feature = "test-flash"))]
fn configure_invoke_handler(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    builder.invoke_handler(tauri::generate_handler![
        get_runtime_mode,
        get_step5_progress,
        get_latest_step5_incident_context,
        get_platform_tools_status,
        install_platform_tools,
        run_sim_scan,
        generate_pairing_qr,
        discover_scout_devices,
        pair_wireless_with_code,
        pair_wireless_from_qr,
        run_scout_scan,
        import_scout_report,
        import_raw_getprop_dump,
        evaluate_oracle_verdict,
        preview_read_only_flash_plan,
        run_sim_oracle_scenario,
        run_sim_vault_check,
        verify_local_artifact_sha256,
        backup_device_media_to_vault,
        verify_local_backup_manifest,
        restore_device_media_from_vault,
        inspect_local_artifact,
        search_official_rom_sources,
        verify_telegram_publisher_manifest,
        download_verified_rom_artifact,
        build_sim_rehearsal_plan,
        run_sim_rehearsal_single,
        run_sim_rehearsal_matrix,
        inspect_usb_fastboot_devices,
        run_sim_lifeline_single,
        run_sim_lifeline_suite,
        run_sim_first_flight_single,
        run_sim_first_flight_suite,
        run_sim_fleet_family,
        run_sim_fleet_suite,
        run_sim_armor_suite,
        export_opt_in_diagnostics,
        export_public_device_page,
        get_local_check_metrics,
        reset_local_check_metrics,
        run_sim_public_beta_suite,
        generate_incident_triage_report,
        check_registry_format_compatibility,
        verify_signed_update_manifest,
        fetch_signed_update_manifest,
        stage_verified_app_update,
        launch_staged_app_update,
        run_sim_ga_readiness_suite,
        run_step5_dry_run_preflight,
        run_step5_stock_recovery,
        run_step5_guided_execution,
        run_step5_expert_execution,
    ])
}

#[cfg(all(not(any(test, feature = "dev-sim")), feature = "test-flash"))]
fn configure_invoke_handler(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    builder.invoke_handler(tauri::generate_handler![
        get_runtime_mode,
        get_step5_progress,
        get_latest_step5_incident_context,
        get_platform_tools_status,
        install_platform_tools,
        generate_pairing_qr,
        discover_scout_devices,
        pair_wireless_with_code,
        pair_wireless_from_qr,
        run_scout_scan,
        import_scout_report,
        import_raw_getprop_dump,
        evaluate_oracle_verdict,
        preview_read_only_flash_plan,
        verify_local_artifact_sha256,
        backup_device_media_to_vault,
        verify_local_backup_manifest,
        restore_device_media_from_vault,
        inspect_local_artifact,
        search_official_rom_sources,
        verify_telegram_publisher_manifest,
        download_verified_rom_artifact,
        inspect_usb_fastboot_devices,
        export_opt_in_diagnostics,
        export_public_device_page,
        get_local_check_metrics,
        reset_local_check_metrics,
        generate_incident_triage_report,
        check_registry_format_compatibility,
        verify_signed_update_manifest,
        fetch_signed_update_manifest,
        stage_verified_app_update,
        launch_staged_app_update,
        run_step5_dry_run_preflight,
        run_step5_stock_recovery,
        run_step5_guided_execution,
        run_step5_expert_execution,
    ])
}

#[cfg(all(not(any(test, feature = "dev-sim")), not(feature = "test-flash")))]
fn configure_invoke_handler(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    builder.invoke_handler(tauri::generate_handler![
        get_runtime_mode,
        get_step5_progress,
        get_latest_step5_incident_context,
        get_platform_tools_status,
        install_platform_tools,
        generate_pairing_qr,
        discover_scout_devices,
        pair_wireless_with_code,
        pair_wireless_from_qr,
        run_scout_scan,
        import_scout_report,
        import_raw_getprop_dump,
        evaluate_oracle_verdict,
        preview_read_only_flash_plan,
        verify_local_artifact_sha256,
        backup_device_media_to_vault,
        verify_local_backup_manifest,
        inspect_local_artifact,
        search_official_rom_sources,
        verify_telegram_publisher_manifest,
        download_verified_rom_artifact,
        inspect_usb_fastboot_devices,
        export_opt_in_diagnostics,
        export_public_device_page,
        get_local_check_metrics,
        reset_local_check_metrics,
        generate_incident_triage_report,
        check_registry_format_compatibility,
        verify_signed_update_manifest,
        fetch_signed_update_manifest,
        stage_verified_app_update,
        launch_staged_app_update,
    ])
}

/// Launches the RomPilot Tauri 2 desktop application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if let Err(err) =
        configure_invoke_handler(tauri::Builder::default()).run(tauri::generate_context!())
    {
        panic!("error while running RomPilot desktop shell: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::{
        build_sim_rehearsal_plan, discover_scout_devices_with_root, evaluate_oracle_verdict,
        generate_pairing_qr, get_platform_tools_status_in_dir, get_runtime_mode,
        inspect_usb_fastboot_devices_with_root, pair_wireless_from_qr_with_root,
        pair_wireless_with_code_with_root, run_scout_scan_with_root, run_sim_first_flight_single,
        run_sim_first_flight_suite, run_sim_fleet_family, run_sim_fleet_suite,
        run_sim_lifeline_single, run_sim_lifeline_suite, run_sim_oracle_scenario,
        run_sim_rehearsal_matrix, run_sim_rehearsal_single, run_sim_scan, run_sim_vault_check,
        verify_local_artifact_sha256,
    };
    #[allow(unused_imports)]
    use executor::InterruptPoint;
    use probe::TransportMode;
    use registry::{BootloaderUnlockMethod, DeviceFamily};
    use sim::{SimFirstFlightFault, SimOracleScenario, SimVaultScenario, SimulatedPhone};
    use transport::{CommandOutput, CommandSpec, Transport, TransportError};

    #[test]
    fn sim_scan_returns_fail_closed_redacted_read_only_response() {
        let response = match run_sim_scan() {
            Ok(response) => response,
            Err(err) => panic!("run_sim_scan failed unexpectedly: {err}"),
        };

        assert_eq!(response.verdict_kind, "UnknownDevice");
        assert!(response.redacted);
        assert!(response.all_commands_read_only);
        assert!(!response.codename.is_empty());
        assert!(!response.model.is_empty());
        assert!(!response.verdict_reason.is_empty());
        assert!(response.evidence_count > 0);
        assert!(response.recorded_commands_count > 0);
    }

    fn test_pairing_token(seed: u32) -> String {
        format!("TOK{seed:06}")
    }

    #[test]
    fn generate_pairing_qr_renders_svg_and_omits_password_from_top_level_fields() {
        let token = test_pairing_token(9988);
        let qr = generate_pairing_qr("rompilot-test123".to_string(), token.clone())
            .expect("valid QR credentials should generate SVG");

        assert_eq!(qr.service_name, "rompilot-test123");
        assert_eq!(
            qr.qr_uri,
            format!("WIFI:T:ADB;S:rompilot-test123;P:{token};;")
        );
        assert!(qr.qr_svg.starts_with("<svg "));
        assert!(qr.qr_svg.ends_with("</svg>"));

        let serialized = serde_json::to_string(&qr).expect("PairingQrResponse serializes");
        assert!(serialized.contains("\"qr_uri\""));
        assert!(serialized.contains("\"qr_svg\""));
        assert!(!serialized.contains("\"password\""));
        assert!(!serialized.contains("\"passcode\""));

        let bad = generate_pairing_qr("bad;svc".to_string(), token);
        assert!(bad.is_err());
    }

    #[test]
    fn simulator_discovery_returns_mdns_service_and_simulator_note() {
        let discovery = discover_scout_devices_with_root(true, None)
            .expect("simulator discovery should always succeed");
        assert!(discovery.devices.is_empty());
        assert_eq!(discovery.mdns_services.len(), 1);
        assert_eq!(
            discovery.mdns_services[0].instance_name,
            SimulatedPhone::default().qr_service_name
        );
        assert!(discovery.m_dns_error_or_note.is_some());
    }

    #[test]
    fn simulator_pairing_via_qr_and_code_succeeds_and_refuses_wrong_code() {
        let phone = SimulatedPhone::default();

        let dynamic_token = test_pairing_token(42123);
        let qr_outcome = pair_wireless_from_qr_with_root(
            "rompilot-dyn999".to_string(),
            dynamic_token,
            true,
            None,
        )
        .expect("simulator QR pairing should succeed");
        assert_eq!(qr_outcome.method, "qr_mdns");
        assert_eq!(qr_outcome.paired_endpoint, phone.pairing_endpoint);
        assert_eq!(
            qr_outcome.connected_endpoint.as_deref(),
            Some(phone.connect_endpoint.as_str())
        );

        let code_outcome = pair_wireless_with_code_with_root(
            phone.pairing_endpoint.clone(),
            phone.pairing_code.clone(),
            None,
            true,
            None,
        )
        .expect("simulator code pairing should succeed");
        assert_eq!(code_outcome.method, "pairing_code");
        assert_eq!(
            code_outcome.connected_endpoint.as_deref(),
            Some(phone.connect_endpoint.as_str())
        );

        let wrong_code = pair_wireless_with_code_with_root(
            phone.pairing_endpoint,
            "000000".to_string(),
            None,
            true,
            None,
        );
        assert!(wrong_code.is_err());
    }

    #[test]
    fn simulator_scout_scan_produces_redacted_json_and_markdown_exports() {
        let raw_serial = SimulatedPhone::default().fake_serial;

        let default_scan = run_scout_scan_with_root(None, None, None, true, None)
            .expect("default simulator scout scan should succeed");
        assert!(!default_scan.report.hardware_verified);
        assert!(default_scan.report.read_only_verified);
        assert!(default_scan.report.redacted);
        assert_eq!(default_scan.report.verdict_kind, "UnknownDevice");
        assert!(default_scan.report.commands_executed > 0);
        assert!(!default_scan.json_export.contains(&raw_serial));
        assert!(!default_scan.markdown_export.contains(&raw_serial));
        assert!(default_scan.json_export.contains("\"rompilot.scout.v1\""));
        assert!(default_scan
            .markdown_export
            .contains("# RomPilot Scout Report"));

        let targeted_scan = run_scout_scan_with_root(
            Some(SimulatedPhone::default().connect_endpoint),
            Some(TransportMode::WirelessAdb),
            Some("qr_mdns".to_string()),
            true,
            None,
        )
        .expect("targeted simulator scout scan should succeed");
        assert!(!targeted_scan.report.hardware_verified);
        assert!(targeted_scan.report.read_only_verified);
        assert_eq!(
            targeted_scan.report.pairing_method.as_deref(),
            Some("qr_mdns")
        );
        assert_eq!(
            targeted_scan.report.target_display,
            SimulatedPhone::default().connect_endpoint
        );
        assert!(!targeted_scan.json_export.contains(&raw_serial));
        assert!(!targeted_scan.markdown_export.contains(&raw_serial));
        assert!(!targeted_scan.share_markdown_export.contains(&raw_serial));
        assert!(!targeted_scan
            .share_markdown_export
            .contains(&SimulatedPhone::default().connect_endpoint));

        let unknown_target = run_scout_scan_with_root(
            Some("10.0.0.99:5555".to_string()),
            Some(TransportMode::WirelessAdb),
            None,
            true,
            None,
        );
        assert!(unknown_target.is_err());
    }

    #[test]
    fn oracle_verdict_verifies_signed_bundle_and_fails_closed_on_tampering() {
        let supported = run_sim_oracle_scenario(SimOracleScenario::Supported)
            .expect("simulator oracle supported scenario should succeed");
        assert_eq!(supported.assessment.verdict_kind, "Supported");
        assert!(supported.assessment.registry_verified);

        let evaluated = evaluate_oracle_verdict(
            supported.profile.clone(),
            Some(supported.bundle_json.clone()),
            Some(supported.verifying_key_hex.clone()),
        )
        .expect("evaluate_oracle_verdict returns dto");

        #[cfg(not(feature = "dev-key-override"))]
        {
            assert_eq!(evaluated.assessment.verdict_kind, "UnknownDevice");
            assert!(!evaluated.assessment.registry_verified);
            assert!(evaluated.signature_error.is_some());
            assert_eq!(evaluated.loaded_recipes_count, 0);
        }

        #[cfg(feature = "dev-key-override")]
        {
            // Even when dev-key-override is compiled in, unpinned custom keys yield Unverified (never Supported).
            assert_eq!(evaluated.assessment.verdict_kind, "Unverified");
            assert!(!evaluated.assessment.registry_verified);
            assert!(evaluated.signature_error.is_none());
            assert_eq!(evaluated.loaded_recipes_count, 3);
        }

        // Without custom key in production (pinned keys unprovisioned), unknown bundle still fails closed.
        let unpinned_rejected = evaluate_oracle_verdict(
            supported.profile.clone(),
            Some(supported.bundle_json.clone()),
            None,
        )
        .expect("unpinned bundle returns fail-closed dto");
        assert_eq!(unpinned_rejected.assessment.verdict_kind, "UnknownDevice");
        assert!(!unpinned_rejected.assessment.registry_verified);
        assert!(unpinned_rejected.signature_error.is_some());
        assert_eq!(unpinned_rejected.loaded_recipes_count, 0);

        let tampered_bundle = supported.bundle_json.replace("SimOS", "TamperedOS");
        let rejected = evaluate_oracle_verdict(
            supported.profile.clone(),
            Some(tampered_bundle),
            Some(supported.verifying_key_hex),
        )
        .expect("tampered bundle returns fail-closed dto");
        assert_eq!(rejected.assessment.verdict_kind, "UnknownDevice");
        assert!(!rejected.assessment.registry_verified);
        assert!(rejected.signature_error.is_some());
        assert_eq!(rejected.loaded_recipes_count, 0);

        let unverified = evaluate_oracle_verdict(supported.profile, None, None)
            .expect("empty registry returns fail-closed dto");
        assert_eq!(unverified.assessment.verdict_kind, "UnknownDevice");
        assert!(!unverified.assessment.registry_verified);
    }

    #[test]
    fn vault_sim_checks_and_local_sha256_verification_fail_closed() {
        let vault_outcome = run_sim_vault_check(SimVaultScenario::BackupAndRestoreVerified)
            .expect("sim vault check succeeds");
        assert!(vault_outcome.passed);
        assert!(!vault_outcome.includes_app_data);
        assert!(vault_outcome.limitation_notice.contains("NOT backed up"));

        let dir = std::env::temp_dir().join(format!("rompilot-tauri-vault-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let file_path = dir.join("artifact.bin");
        let bytes = b"rompilot-verified-image";
        std::fs::write(&file_path, bytes).expect("write test artifact");
        let good_sha = vault::Sha256::digest_hex(bytes);

        let ok = tauri::async_runtime::block_on(verify_local_artifact_sha256(
            file_path.to_string_lossy().to_string(),
            good_sha.clone(),
        ))
        .expect("verify returns dto");
        assert!(ok.verified);
        assert_eq!(ok.bytes, Some(bytes.len() as u64));

        let bad = tauri::async_runtime::block_on(verify_local_artifact_sha256(
            file_path.to_string_lossy().to_string(),
            "0".repeat(64),
        ))
        .expect("mismatch returns fail-closed dto");
        assert!(!bad.verified);

        #[cfg(unix)]
        {
            let link_path = file_path.with_file_name("symlink-payload.img");
            let _ = std::fs::remove_file(&link_path);
            std::os::unix::fs::symlink(&file_path, &link_path).expect("create symlink");
            let symlink_res = tauri::async_runtime::block_on(verify_local_artifact_sha256(
                link_path.to_string_lossy().to_string(),
                good_sha,
            ))
            .expect("symlink check returns fail-closed dto");
            assert!(!symlink_res.verified);
            assert!(symlink_res.message.contains("regular non-symlink"));
            let _ = std::fs::remove_file(&link_path);
        }

        assert!(tauri::async_runtime::block_on(verify_local_artifact_sha256(
            "../escape.bin".to_string(),
            "0".repeat(64),
        ))
        .is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn drop_check_inspects_private_staged_ota_and_edited_rom_drops_to_l1() {
        use super::{inspect_local_artifact_with_root, load_local_metrics_in_dir};
        use std::io::Write;
        use std::path::PathBuf;
        use zip::write::SimpleFileOptions;

        let dir =
            std::env::temp_dir().join(format!("rompilot-tauri-drop-check-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create drop check dir");

        let make_zip = |name: &str, device: &str, payload: &[u8]| -> (PathBuf, String) {
            let mut cur = std::io::Cursor::new(Vec::new());
            {
                let mut w = zip::ZipWriter::new(&mut cur);
                w.start_file(
                    "META-INF/com/android/metadata",
                    SimpleFileOptions::default(),
                )
                .expect("meta");
                writeln!(
                    w,
                    "pre-device={device}\npost-build=test\npost-security-patch-level=2026-06-01"
                )
                .expect("write meta");
                w.start_file("payload.bin", SimpleFileOptions::default())
                    .expect("payload");
                w.write_all(payload).expect("write payload");
                w.finish().expect("finish zip");
            }
            let bytes = cur.into_inner();
            let sha = vault::Sha256::digest_hex(&bytes);
            let p = dir.join(name);
            std::fs::write(&p, &bytes).expect("write zip");
            (p, sha)
        };

        let profile = probe::DeviceProfile {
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
            properties: std::collections::BTreeMap::new(),
        };

        let (good_path, good_sha) =
            make_zip("private_user_rom.zip", "bluejay", b"OFFICIAL_PAYLOAD");
        let l2 = tauri::async_runtime::block_on(inspect_local_artifact_with_root(
            good_path.to_string_lossy().to_string(),
            profile.clone(),
            Some("https://download.lineageos.org/api/v2/bluejay".to_string()),
            Some(good_sha.clone()),
            None,
            None,
            Some(dir.clone()),
        ))
        .expect("L2 drop-check succeeds");
        assert_eq!(l2.report.trust_level, inspect::TrustLevel::L2SourceMatched);
        assert!(l2.report.may_flash_guided);
        assert!(!l2.share_markdown_export.contains("private_user_rom"));
        assert!(l2.share_markdown_export.contains("<FILE>.zip"));

        // Edited payload with matching metadata + original L2 hash drops cleanly to L1!
        let (edited_path, _) = make_zip("edited_rom.zip", "bluejay", b"EDITED_PAYLOAD!");
        let l1 = tauri::async_runtime::block_on(inspect_local_artifact_with_root(
            edited_path.to_string_lossy().to_string(),
            profile.clone(),
            Some("https://download.lineageos.org/api/v2/bluejay".to_string()),
            Some(good_sha),
            None,
            None,
            Some(dir.clone()),
        ))
        .expect("edited drop-check returns L1");
        assert_eq!(
            l1.report.trust_level,
            inspect::TrustLevel::L1FitsUnknownOrigin
        );
        assert!(!l1.report.may_flash_guided);

        // Wrong device refuses cleanly as L0.
        let (wrong_path, wrong_sha) = make_zip("wrong_oriole.zip", "oriole", b"ORIOLE_PAYLOAD");
        let l0 = tauri::async_runtime::block_on(inspect_local_artifact_with_root(
            wrong_path.to_string_lossy().to_string(),
            profile.clone(),
            Some("https://download.lineageos.org/wrong".to_string()),
            Some(wrong_sha),
            None,
            None,
            Some(dir.clone()),
        ))
        .expect("wrong device returns L0 report");
        assert_eq!(l0.report.trust_level, inspect::TrustLevel::L0Refused);

        let metrics = load_local_metrics_in_dir(&dir).expect("metrics loaded");
        assert_eq!(metrics.files_checked_total, 3);
        assert_eq!(metrics.l2_count, 1);
        assert_eq!(metrics.l1_count, 1);
        assert_eq!(metrics.l0_refused_count, 1);

        #[cfg(unix)]
        {
            let sym = dir.join("sym_drop.zip");
            std::os::unix::fs::symlink(&good_path, &sym).expect("symlink");
            let err = tauri::async_runtime::block_on(inspect_local_artifact_with_root(
                sym.to_string_lossy().to_string(),
                profile,
                None,
                None,
                None,
                None,
                Some(dir.clone()),
            ))
            .expect_err("symlink drop must fail cleanly");
            assert!(!err.contains(&dir.to_string_lossy().to_string()));
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rehearsal_commands_validate_dry_run_consent_and_full_fault_matrix() {
        let plan_dto = build_sim_rehearsal_plan(false).expect("locked rehearsal plan builds");
        assert_eq!(plan_dto.plan.steps.len(), 5);
        assert_eq!(plan_dto.dry_run_journal.entries.len(), 10);

        let denied = run_sim_rehearsal_single(false, None, None, false)
            .expect("missing consent returns explicit ConsentRequired outcome");
        assert_eq!(denied.final_status, "ConsentRequired");
        assert!(denied.passed);

        let interrupted = run_sim_rehearsal_single(
            false,
            Some("flash-verified-rom".to_string()),
            Some(InterruptPoint::BeforeApply),
            true,
        )
        .expect("interrupted flash step resumes cleanly");
        assert_eq!(interrupted.final_status, "Completed");
        assert!(interrupted.passed);

        let matrix = run_sim_rehearsal_matrix().expect("rehearsal matrix succeeds");
        assert!(matrix.all_passed);
        assert!(matrix.consent_gate_verified);
        assert_eq!(matrix.total_cases, 20);
    }

    #[test]
    fn lifeline_commands_probe_usb_validate_dry_run_consent_and_five_runs() {
        let fb = inspect_usb_fastboot_devices_with_root(true, None)
            .expect("sim fastboot inspect succeeds");
        assert_eq!(fb.devices.len(), 1);
        assert_eq!(fb.devices[0].display_target, "[REDACTED]");
        assert_eq!(
            fb.probe.as_ref().map(|p| p.codename.as_str()),
            Some("bluejay")
        );

        let dry = run_sim_lifeline_single(true, false, false).expect("lifeline dry-run succeeds");
        assert_eq!(dry.outcome_status, "DryRunValidated");
        assert!(dry.passed);

        let no_consent =
            run_sim_lifeline_single(false, false, false).expect("consent denial returns dto");
        assert_eq!(no_consent.outcome_status, "ConsentRequired");
        assert!(no_consent.passed);

        let resumed = run_sim_lifeline_single(false, true, true).expect("usb drop resumes");
        assert_eq!(resumed.outcome_status, "ResumedAndRestored");
        assert!(resumed.passed);

        let suite = run_sim_lifeline_suite(5).expect("5 consecutive lifeline runs succeed");
        assert!(suite.all_passed);
        assert_eq!(suite.consecutive_passed, 5);
    }

    #[test]
    fn first_flight_commands_verify_dry_run_consent_guidance_rollback_and_twenty_runs() {
        let dry = run_sim_first_flight_single(true, true, SimFirstFlightFault::None, false, false)
            .expect("first flight dry-run succeeds");
        assert_eq!(dry.outcome_status, "DryRunValidated");
        assert!(dry.passed);

        let no_consent =
            run_sim_first_flight_single(false, true, SimFirstFlightFault::None, false, true)
                .expect("consent gate returns ConsentRequired");
        assert_eq!(no_consent.outcome_status, "ConsentRequired");
        assert!(no_consent.passed);

        let oem_guide = run_sim_first_flight_single(
            false,
            true,
            SimFirstFlightFault::OemUnlockDisabled,
            true,
            true,
        )
        .expect("OEM toggle returns guidance");
        assert_eq!(oem_guide.outcome_status, "UnlockGuidanceRequired");
        assert!(oem_guide.passed);

        let rollback = run_sim_first_flight_single(
            false,
            true,
            SimFirstFlightFault::BootVerifyFailsRecoverToStock,
            true,
            true,
        )
        .expect("boot failure rolls back to stock");
        assert_eq!(rollback.outcome_status, "RecoveredToStock");
        assert!(rollback.recovered_to_stock);
        assert!(rollback.passed);

        let suite =
            run_sim_first_flight_suite(20).expect("20 consecutive first flight runs succeed");
        assert!(suite.all_passed);
        assert_eq!(suite.consecutive_passed, 20);
        assert_eq!(suite.unrecovered_failures, 0);
    }

    #[test]
    fn fleet_commands_run_all_four_families_and_per_family_gates_without_hardware_attestation() {
        let suite = run_sim_fleet_suite().expect("fleet simulator suite should succeed");
        assert_eq!(suite.families.len(), 4);
        assert!(suite.all_families_passed);
        assert!(!suite.physical_attestation_complete);
        assert_eq!(suite.families[0].family, DeviceFamily::Pixel);
        assert_eq!(suite.families[1].family, DeviceFamily::Motorola);
        assert_eq!(suite.families[2].family, DeviceFamily::OnePlusGlobal);
        assert_eq!(
            suite.families[2].unlock_method,
            BootloaderUnlockMethod::FastbootOemUnlock
        );
        assert_eq!(suite.families[3].family, DeviceFamily::Xiaomi);
        assert_eq!(
            suite.families[3].unlock_method,
            BootloaderUnlockMethod::XiaomiCommunityApproval
        );
        for res in &suite.families {
            assert!(res.all_gates_passed);
            assert!(res.experimental);
            assert!(!res.hardware_attested);
            assert_eq!(res.tested_units, 0);
        }

        let moto_dry = run_sim_fleet_family(
            DeviceFamily::Motorola,
            true,
            false,
            SimFirstFlightFault::None,
        )
        .expect("motorola dry-run gate should succeed");
        assert_eq!(moto_dry.family, DeviceFamily::Motorola);
        assert_eq!(
            moto_dry.unlock_method,
            BootloaderUnlockMethod::MotorolaOemUnlockKey
        );
        assert!(moto_dry.lifeline_dry_run_verified);
        assert!(moto_dry.first_flight_dry_run_verified);
        assert!(moto_dry.all_gates_passed);
        assert!(!moto_dry.hardware_attested);
        assert!(moto_dry.experimental);

        let moto_carrier = run_sim_fleet_family(
            DeviceFamily::Motorola,
            false,
            true,
            SimFirstFlightFault::None,
        )
        .expect("motorola carrier-block check should succeed");
        assert!(moto_carrier.carrier_refusal_verified);
        assert!(moto_carrier.anti_rollback_refusal_verified);
        assert!(moto_carrier.all_gates_passed);

        let op_full = run_sim_fleet_family(
            DeviceFamily::OnePlusGlobal,
            false,
            false,
            SimFirstFlightFault::None,
        )
        .expect("oneplus global full family gate should succeed");
        assert_eq!(op_full.family, DeviceFamily::OnePlusGlobal);
        assert_eq!(
            op_full.unlock_method,
            BootloaderUnlockMethod::FastbootOemUnlock
        );
        assert_eq!(op_full.lifeline_consecutive_restores, 5);
        assert!(op_full.first_flight_clean_install_verified);
        assert!(op_full.first_flight_rollback_verified);
        assert_eq!(op_full.unrecovered_failures, 0);
        assert!(op_full.all_gates_passed);
        assert!(!op_full.hardware_attested);
        assert!(op_full.experimental);

        let op_carrier = run_sim_fleet_family(
            DeviceFamily::OnePlusGlobal,
            false,
            true,
            SimFirstFlightFault::None,
        )
        .expect("oneplus global carrier-block check should succeed");
        assert!(op_carrier.carrier_refusal_verified);
        assert!(op_carrier.anti_rollback_refusal_verified);
        assert!(op_carrier.all_gates_passed);

        let xi_full = run_sim_fleet_family(
            DeviceFamily::Xiaomi,
            false,
            false,
            SimFirstFlightFault::None,
        )
        .expect("xiaomi full family gate should succeed");
        assert_eq!(xi_full.family, DeviceFamily::Xiaomi);
        assert_eq!(
            xi_full.unlock_method,
            BootloaderUnlockMethod::XiaomiCommunityApproval
        );
        assert!(xi_full.unlock_guidance_verified);
        assert!(xi_full.first_flight_clean_install_verified);
        assert!(xi_full.first_flight_rollback_verified);
        assert_eq!(xi_full.unrecovered_failures, 0);
        assert!(xi_full.all_gates_passed);
        assert!(!xi_full.hardware_attested);
        assert!(xi_full.experimental);
    }

    #[test]
    fn armor_and_opt_in_diagnostics_commands_enforce_consent_and_gates() {
        let armor = super::run_sim_armor_suite().expect("armor suite passes");
        assert!(armor.all_passed);
        assert_eq!(armor.checks.len(), 5);
        assert_eq!(armor.internal_open_p0_p1_count, 0);
        assert!(!armor.external_audit_completed);

        let mut req = probe::DiagnosticsRequest {
            consent: probe::DiagnosticsConsent {
                opt_in_consented: false,
            },
            app_version: "0.0.1".to_string(),
            platform_label: "linux".to_string(),
            device_family: "pixel".to_string(),
            codename: "sim-armor".to_string(),
            verdict_kind: "Supported".to_string(),
            posture: probe::DiagnosticsSecurityPosture::default(),
            journal_entries: vec![probe::DiagnosticJournalEntry {
                step_id: "preflight".to_string(),
                phase: "dry_run_validated".to_string(),
                detail: "Tested /home/alice/ROMs/SERIAL7788.img".to_string(),
            }],
            warnings: Vec::new(),
            sensitive_tokens: vec!["SERIAL7788".to_string()],
        };
        assert!(super::export_opt_in_diagnostics(req.clone()).is_err());

        req.consent.opt_in_consented = true;
        let exported =
            super::export_opt_in_diagnostics(req).expect("consented export succeeds offline");
        assert!(exported.bundle.offline_only);
        assert!(!exported.bundle.auto_upload);
        assert!(!exported.json.contains("alice"));
        assert!(!exported.json.contains("SERIAL7788"));
        assert!(!exported.markdown.contains("SERIAL7788"));
    }

    #[test]
    fn oracle_verdict_enforces_expiry_timestamp_and_reports_trust_tier() {
        assert_eq!(super::unix_secs_to_rfc3339_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(
            super::unix_secs_to_rfc3339_utc(1_709_208_000),
            "2024-02-29T12:00:00Z"
        );

        let sim_outcome = sim::evaluate_sim_oracle_scenario(sim::SimOracleScenario::Supported)
            .expect("sim scenario");
        let parsed: registry::SignedRegistryBundle =
            serde_json::from_str(&sim_outcome.bundle_json).expect("parse sim bundle");
        let recipes: Vec<registry::DeviceRecipe> =
            serde_json::from_str(&parsed.recipes_json).expect("parse recipes");
        let signer = registry::EphemeralSigningKey::from_seed([0x5au8; 32]);
        let key_hex = signer.verifying_key().to_hex();

        let future_bundle = registry::SignedRegistryBundle::sign_with_metadata(
            "test-expiring-key",
            "2026-12-14T00:00:00Z",
            2,
            Some("2099-01-01T00:00:00Z".to_string()),
            &recipes,
            &signer,
        )
        .expect("sign future bundle")
        .to_pretty_json()
        .expect("serialize future bundle");

        let future_dto = evaluate_oracle_verdict(
            sim_outcome.profile.clone(),
            Some(future_bundle),
            Some(key_hex.clone()),
        )
        .expect("evaluate future bundle");

        #[cfg(not(feature = "dev-key-override"))]
        {
            assert!(future_dto.signature_error.is_some());
            assert!(future_dto.trust_tier.is_none());
            assert_eq!(future_dto.loaded_recipes_count, 0);
            assert_eq!(future_dto.assessment.verdict_kind, "UnknownDevice");
        }

        #[cfg(feature = "dev-key-override")]
        {
            assert!(future_dto.signature_error.is_none());
            assert_eq!(
                future_dto.trust_tier,
                Some(registry::TrustTier::CustomKeyUnpinned)
            );
            assert_eq!(future_dto.assessment.verdict_kind, "Unverified");
            assert!(future_dto.loaded_recipes_count > 0);
        }

        let expired_bundle = registry::SignedRegistryBundle::sign_with_metadata(
            "test-expiring-key",
            "2019-01-01T00:00:00Z",
            2,
            Some("2020-01-01T00:00:00Z".to_string()),
            &recipes,
            &signer,
        )
        .expect("sign expired bundle")
        .to_pretty_json()
        .expect("serialize expired bundle");

        let expired_dto =
            evaluate_oracle_verdict(sim_outcome.profile, Some(expired_bundle), Some(key_hex))
                .expect("evaluate returns fail-closed dto on expiry");
        assert_eq!(expired_dto.loaded_recipes_count, 0);
        assert!(expired_dto.trust_tier.is_none());
        #[cfg(feature = "dev-key-override")]
        assert!(expired_dto
            .signature_error
            .as_deref()
            .is_some_and(|msg| msg.contains("expired")));
        #[cfg(not(feature = "dev-key-override"))]
        assert!(expired_dto.signature_error.is_some());
    }

    #[test]
    fn public_beta_suite_and_incident_triage_commands_enforce_consent_and_honesty() {
        assert!(tauri::async_runtime::block_on(super::run_sim_public_beta_suite(Some(0))).is_err());
        assert!(
            tauri::async_runtime::block_on(super::run_sim_public_beta_suite(Some(501))).is_err()
        );

        let report = tauri::async_runtime::block_on(super::run_sim_public_beta_suite(None))
            .expect("default 100-run public beta suite passes");
        assert!(report.all_passed);
        assert_eq!(report.opt_in_requested, 100);
        assert_eq!(report.ledger_report.opt_in_records, 100);
        assert_eq!(report.ledger_report.unrecovered_failures, 0);
        assert_eq!(report.published_real_beta_count, 0);
        assert_eq!(report.hardware_tested_units, 0);

        let mut triage_req = probe::IncidentTriageRequest {
            opt_in_consented: false,
            severity: probe::IncidentSeverity::P0,
            app_version: "0.0.1".to_string(),
            host_os: "linux".to_string(),
            device_family: "pixel".to_string(),
            codename: "sim-pixel".to_string(),
            bootloader_unlocked: Some(true),
            failing_step: "verify_boot".to_string(),
            symptom: "Loop on /home/qa/IMG_999.img via 192.168.1.99:5555".to_string(),
            sensitive_tokens: vec!["IMG_999".to_string()],
            ..Default::default()
        };
        assert!(super::generate_incident_triage_report(triage_req.clone()).is_err());

        triage_req.opt_in_consented = true;
        let triage =
            super::generate_incident_triage_report(triage_req).expect("consented triage succeeds");
        assert!(triage.freeze_recipe_recommended);
        assert!(triage.never_relock_bootloader_rule.contains("S7"));
        assert!(!triage.markdown.contains("qa"));
        assert!(!triage.markdown.contains("IMG_999"));
        assert!(!triage.json.contains("192.168.1.99"));
    }

    fn updater_test_mutex() -> &'static std::sync::Mutex<()> {
        static TEST_MUTEX: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
        TEST_MUTEX.get_or_init(|| std::sync::Mutex::new(()))
    }

    #[test]
    fn ga_readiness_and_signed_updater_and_registry_compat_commands_fail_closed() {
        let _guard = updater_test_mutex().lock().expect("updater test mutex");
        let report = tauri::async_runtime::block_on(super::run_sim_ga_readiness_suite())
            .expect("GA readiness simulator passes");
        assert!(report.simulator_ga_passed);
        assert!(report.registry_v1_compat_verified);
        assert!(report.signed_updater_verified);
        assert!(report.updater_adversarial_gates_verified);
        assert!(report.beta_zero_brick_gate_enforced);
        assert_eq!(report.hardware_tested_units, 0);
        assert!(!report.external_audit_completed);
        assert!(!report.production_ga_ready);

        let sim_oracle = sim::evaluate_sim_oracle_scenario(sim::SimOracleScenario::Supported)
            .expect("sim scenario");
        let parsed: registry::SignedRegistryBundle =
            serde_json::from_str(&sim_oracle.bundle_json).expect("parse bundle");
        let mut recipes: Vec<registry::DeviceRecipe> =
            serde_json::from_str(&parsed.recipes_json).expect("parse recipes");
        recipes[0].format_version = Some("1.0.0".to_string());
        let signer = registry::EphemeralSigningKey::from_seed([0x6au8; 32]);
        let key_hex = signer.verifying_key().to_hex();
        let v1_bundle = registry::SignedRegistryBundle::sign_with(
            "ipc-ga-reg-key",
            "2026-12-15T00:00:00Z",
            &recipes,
            &signer,
        )
        .expect("sign v1 bundle")
        .to_pretty_json()
        .expect("serialize");
        let compat_res =
            super::check_registry_format_compatibility(v1_bundle, Some(key_hex.clone()));
        #[cfg(not(feature = "dev-key-override"))]
        assert!(compat_res.is_err());
        #[cfg(feature = "dev-key-override")]
        {
            let compat = compat_res.expect("v1 bundle compatibility passes under dev override");
            assert_eq!(compat.versioned_recipes_count, 1);
            assert!(compat.backwards_compatible);
        }

        assert!(super::check_registry_format_compatibility("{}".to_string(), None).is_err());

        let installer = b"GA_INSTALLER_TEST_PAYLOAD";
        let digest = vault::Sha256::digest_hex(installer);
        let payload = vault::UpdatePayload {
            release_notes_url: Some(
                "https://github.com/virtual-atharvv/RomPilot/releases/tag/v1.0.0".to_string(),
            ),
            summary: "GA release".to_string(),
            artifacts: vec![vault::UpdateArtifactEntry {
                platform: vault::UpdatePlatform::Linux,
                filename: "RomPilot_1.0.0_amd64.AppImage".to_string(),
                url: "https://github.com/virtual-atharvv/RomPilot/releases/download/v1.0.0/RomPilot_1.0.0_amd64.AppImage".to_string(),
                sha256: digest,
                bytes: installer.len() as u64,
            }],
        };
        let upd_manifest = vault::SignedUpdateManifest::sign_with(
            "ipc-ga-upd-key",
            "2026-12-15T00:00:00Z",
            Some("2099-01-01T00:00:00Z".to_string()),
            1,
            vault::UpdateChannel::Stable,
            "1.0.0",
            &payload,
            vault::DEFAULT_ALLOWED_UPDATE_HOSTS,
            &signer,
        )
        .expect("update manifest signs")
        .to_pretty_json()
        .expect("serialize");
        let plan_res = super::verify_signed_update_manifest(
            upd_manifest,
            Some(key_hex.clone()),
            Some("linux".to_string()),
        );
        #[cfg(not(feature = "dev-key-override"))]
        assert!(plan_res.is_err());
        #[cfg(feature = "dev-key-override")]
        {
            let plan = plan_res.expect("valid upgrade verifies under dev override");
            assert_eq!(plan.app_version, "1.0.0");
            assert!(plan.needs_user_confirmation);
        }

        // Downgrade/equal version relative to compiled CARGO_PKG_VERSION fails closed via IPC too.
        let same_ver = vault::SignedUpdateManifest::sign_with(
            "ipc-ga-upd-key",
            "2026-12-15T00:00:00Z",
            Some("2099-01-01T00:00:00Z".to_string()),
            2,
            vault::UpdateChannel::Stable,
            env!("CARGO_PKG_VERSION"),
            &payload,
            vault::DEFAULT_ALLOWED_UPDATE_HOSTS,
            &signer,
        )
        .expect("same-ver signs")
        .to_pretty_json()
        .expect("serialize");
        assert!(super::verify_signed_update_manifest(
            same_ver,
            Some(key_hex.clone()),
            Some("linux".to_string()),
        )
        .is_err());

        // Beta prerelease cannot bypass Stable channel via IPC.
        let beta_ver = vault::SignedUpdateManifest::sign_with(
            "ipc-ga-upd-key",
            "2026-12-15T00:00:00Z",
            Some("2099-01-01T00:00:00Z".to_string()),
            3,
            vault::UpdateChannel::Beta,
            "1.1.0-beta.1",
            &payload,
            vault::DEFAULT_ALLOWED_UPDATE_HOSTS,
            &signer,
        )
        .expect("beta-ver signs")
        .to_pretty_json()
        .expect("serialize");
        assert!(super::verify_signed_update_manifest(
            beta_ver,
            Some(key_hex),
            Some("linux".to_string())
        )
        .is_err());
    }

    #[test]
    fn broken_managed_platform_tools_never_fall_back_to_path() {
        let root = std::env::temp_dir().join(format!("rp-broken-tools-{}", std::process::id()));
        std::fs::create_dir_all(root.join("platform-tools")).expect("create");
        let transport = super::scout_transport_for_data_root(Some(&root));
        std::fs::remove_dir_all(&root).ok();
        assert!(transport.is_err(), "silently fell back to PATH");
    }

    #[test]
    fn runtime_mode_and_platform_tools_status_fail_closed() {
        let mode = get_runtime_mode();
        assert_eq!(mode.app_version, env!("CARGO_PKG_VERSION"));
        assert_eq!(mode.real_flash_enabled, cfg!(feature = "test-flash"));
        assert!(!mode.release_keys_provisioned);
        assert!(!mode.update_keys_provisioned);

        let dir =
            std::env::temp_dir().join(format!("rompilot-desktop-pt-status-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        let status = get_platform_tools_status_in_dir(&dir).expect("status check succeeds");
        assert!(!status.installed);
        assert!(!status.license_accepted);
        assert_eq!(status.revision, vault::PLATFORM_TOOLS_REVISION);
        assert_eq!(status.license_terms_url, vault::ANDROID_SDK_TERMS_URL);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(not(feature = "test-flash"))]
    #[test]
    fn default_build_disables_all_writes_and_omits_step5_commands() {
        let mode = get_runtime_mode();
        assert!(
            !mode.real_flash_enabled,
            "default/nightly desktop builds must report real_flash_enabled == false"
        );

        let cargo_toml = include_str!("../Cargo.toml").replace("\r\n", "\n");
        assert!(cargo_toml.contains("default = []"));
        assert!(cargo_toml.contains("executor = { workspace = true, optional = true }"));
        assert!(cargo_toml.contains("test-flash = [\"dep:executor\"]"));

        let desktop_lib = include_str!("lib.rs").replace("\r\n", "\n");
        let marker = "#[cfg(all(not(any(test, feature = \"dev-sim\")), not(feature = \"test-flash\")))]\nfn configure_invoke_handler";
        let start = desktop_lib
            .find(marker)
            .expect("default configure_invoke_handler block must exist");
        let after_start = &desktop_lib[start..];
        let end = after_start
            .find("\n/// Launches")
            .expect("configure_invoke_handler block terminates before run()");
        let default_handler_block = &after_start[..end];
        for forbidden_cmd in [
            "run_step5_dry_run_preflight",
            "run_step5_stock_recovery",
            "run_step5_guided_execution",
            "run_step5_expert_execution",
            "restore_device_media_from_vault",
        ] {
            assert!(
                !default_handler_block.contains(forbidden_cmd),
                "default invoke_handler must omit {forbidden_cmd}"
            );
        }

        let dev_sim_no_flash_marker = "#[cfg(all(any(test, feature = \"dev-sim\"), not(feature = \"test-flash\")))]\nfn configure_invoke_handler";
        let dev_start = desktop_lib
            .find(dev_sim_no_flash_marker)
            .expect("dev-sim without test-flash configure_invoke_handler block must exist");
        let dev_after = &desktop_lib[dev_start..];
        let dev_end = dev_after
            .find("\n#[cfg(all(any(test, feature = \"dev-sim\"), feature = \"test-flash\"))]")
            .expect("dev-sim block ends before test-flash block");
        assert!(
            !dev_after[..dev_end].contains("restore_device_media_from_vault"),
            "dev-sim not(test-flash) invoke_handler must omit restore_device_media_from_vault"
        );
    }

    struct UsbDiscoveryAndScanMock {
        adb_devices_stdout: String,
        disconnect_on_battery: bool,
        commands: std::sync::Arc<std::sync::Mutex<Vec<CommandSpec>>>,
    }

    impl Transport for UsbDiscoveryAndScanMock {
        fn execute(&self, spec: &CommandSpec) -> Result<CommandOutput, TransportError> {
            spec.validate_scout_safe()?;
            self.commands.lock().expect("lock").push(spec.clone());
            let refs: Vec<&str> = spec.args().iter().map(String::as_str).collect();
            match (spec.program(), refs.as_slice()) {
                (transport::TransportProgram::Adb, ["devices", "-l"]) => Ok(CommandOutput {
                    status_code: 0,
                    stdout: self.adb_devices_stdout.clone(),
                    stderr: String::new(),
                }),
                (transport::TransportProgram::Adb, ["mdns", "services"]) => Ok(CommandOutput {
                    status_code: 0,
                    stdout: "List of mdns services\n".to_string(),
                    stderr: String::new(),
                }),
                (transport::TransportProgram::Adb, ["-s", _, "shell", "getprop", key]) => {
                    let out = match *key {
                        "ro.product.device" => "flame\n",
                        "ro.product.model" => "Pixel 4\n",
                        "ro.serialno" => "USBOLD123\n",
                        "ro.boot.flash.locked" => "1\n",
                        "ro.build.ab_update" => "true\n",
                        _ => "",
                    };
                    Ok(CommandOutput {
                        status_code: 0,
                        stdout: out.to_string(),
                        stderr: String::new(),
                    })
                }
                (
                    transport::TransportProgram::Adb,
                    ["-s", target, "shell", "dumpsys", "battery"],
                ) => {
                    if self.disconnect_on_battery {
                        Err(TransportError::NonZeroExit {
                            program: "adb".to_string(),
                            code: 1,
                            stderr: format!("adb: device '{target}' not found"),
                        })
                    } else {
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: "level: 78\n".to_string(),
                            stderr: String::new(),
                        })
                    }
                }
                _ => Err(TransportError::Disconnected),
            }
        }
    }

    impl Clone for UsbDiscoveryAndScanMock {
        fn clone(&self) -> Self {
            Self {
                adb_devices_stdout: self.adb_devices_stdout.clone(),
                disconnect_on_battery: self.disconnect_on_battery,
                commands: std::sync::Arc::clone(&self.commands),
            }
        }
    }

    #[test]
    fn live_usb_discovery_merges_wifi_duplicate_requires_target_s_and_refuses_recovery_or_disconnect(
    ) {
        let merged_mock = UsbDiscoveryAndScanMock {
            adb_devices_stdout: concat!(
                "List of devices attached\n",
                "192.168.1.40:41234\tdevice product:flame model:Pixel_4 device:flame transport_id:2\n",
                "USBOLD123\tdevice usb:1-2 product:flame model:Pixel_4 device:flame transport_id:1\n",
                "REC999\trecovery usb:1-3 transport_id:3\n",
                "SIDE999\tsideload usb:1-4 transport_id:4\n",
                "NOPERM999\tno permissions (user in plugdev group?) usb:1-5\n",
            )
            .to_string(),
            disconnect_on_battery: false,
            commands: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        };

        let discovery = super::run_discovery(&merged_mock, false).expect("discovery runs");
        assert_eq!(discovery.merged_duplicates_count, 1);
        assert_eq!(discovery.devices.len(), 4);
        assert_eq!(discovery.devices[0].transport_mode, TransportMode::UsbAdb);
        assert!(!discovery.devices[0].is_wireless);

        // Missing target must fail before issuing bare getprop without -s.
        assert!(
            super::run_live_scout_scan_with_transport(merged_mock.clone(), None, None, None)
                .is_err()
        );

        // Recovery / sideload / no permissions must be refused cleanly without scanning as Android.
        for bad_target in ["REC999", "SIDE999", "NOPERM999"] {
            assert!(
                super::run_live_scout_scan_with_transport(
                    merged_mock.clone(),
                    Some(bad_target.to_string()),
                    None,
                    None,
                )
                .is_err(),
                "{bad_target} must not be scanned as booted Android"
            );
        }

        // USB scan passes transport_mode through cleanly and targets -s USBOLD123 on all queries.
        let usb_scan = super::run_live_scout_scan_with_transport(
            merged_mock.clone(),
            Some("USBOLD123".to_string()),
            Some(TransportMode::UsbAdb),
            None,
        )
        .expect("USB scan succeeds");
        assert_eq!(
            usb_scan.report.profile.transport_mode,
            TransportMode::UsbAdb
        );
        assert_eq!(usb_scan.report.target_display, "[REDACTED]");
        assert!(!usb_scan.json_export.contains("USBOLD123"));
        assert!(!usb_scan.markdown_export.contains("USBOLD123"));

        let cmds = merged_mock.commands.lock().expect("lock");
        let targeted_cmds: Vec<_> = cmds
            .iter()
            .filter(|c| {
                matches!(
                    c.action_kind(),
                    transport::TransportAction::AdbGetprop
                        | transport::TransportAction::AdbDumpsysBattery
                )
            })
            .collect();
        assert!(!targeted_cmds.is_empty());
        assert!(
            targeted_cmds
                .iter()
                .all(|c| c.args().first().map(String::as_str) == Some("-s")),
            "all getprop/dumpsys queries must pass -s <target>"
        );

        // Unplugging mid-scan returns explicit error with zero partial report and scrubbed serial.
        let unplugged_mock = UsbDiscoveryAndScanMock {
            adb_devices_stdout:
                "List of devices attached\nUSBOLD123\tdevice usb:1-2 product:flame model:Pixel_4 device:flame\n"
                    .to_string(),
            disconnect_on_battery: true,
            commands: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        };
        let err = super::run_live_scout_scan_with_transport(
            unplugged_mock,
            Some("USBOLD123".to_string()),
            Some(TransportMode::UsbAdb),
            None,
        )
        .expect_err("mid-scan USB disconnect must fail cleanly");
        assert!(err.contains("disconnected mid-scan"));
        assert!(!err.contains("USBOLD123"));
    }

    #[test]
    #[ignore = "Requires a physical authorized Android device attached via USB/Wi-Fi"]
    fn physical_usb_scout_readonly_smoke() {
        let transport = transport::ProcessTransport::scout_readonly();
        let discovery = super::run_discovery(&transport, false)
            .expect("live adb/mdns discovery should succeed");
        let ready = discovery
            .devices
            .iter()
            .find(|d| d.state == probe::DeviceConnectionState::Device)
            .expect("at least one authorized Android device in ready state should be attached");

        let scan = super::run_live_scout_scan_with_transport(
            transport,
            Some(ready.target.clone()),
            Some(ready.transport_mode),
            None,
        )
        .expect("read-only live scout scan should succeed");

        assert!(scan.report.hardware_verified);
        assert!(scan.report.read_only_verified);
        assert!(scan.report.redacted);
        assert!(scan.report.commands_executed > 0);
        assert!(!scan.report.profile.codename.is_empty());
        assert!(!scan.share_markdown_export.contains(&ready.target));
        assert!(
            scan.report
                .warnings
                .iter()
                .all(|w| !w.contains(&ready.target)),
            "warnings must not expose raw device target"
        );
        if ready.transport_mode == TransportMode::UsbAdb {
            assert!(!scan.json_export.contains(&ready.target));
            assert!(!scan.markdown_export.contains(&ready.target));
        }

        println!(
            "LIVE_SMOKE_OK codename={} model={} sku={:?} android={:?} patch={:?} unlocked={:?} battery={:?} ab_slots={:?} transport={:?} merged_dups={} mdns_services={} mdns_note={:?} commands_executed={} hardware_verified={} read_only_verified={} redacted={} target_display_redacted={} warnings={:?}",
            scan.report.profile.codename,
            scan.report.profile.model,
            scan.report.profile.sku,
            scan.report.profile.android_version,
            scan.report.profile.security_patch,
            scan.report.profile.bootloader_unlocked,
            scan.report.profile.battery_percent,
            scan.report.profile.ab_slots,
            scan.report.profile.transport_mode,
            discovery.merged_duplicates_count,
            discovery.mdns_services.len(),
            discovery.m_dns_error_or_note,
            scan.report.commands_executed,
            scan.report.hardware_verified,
            scan.report.read_only_verified,
            scan.report.redacted,
            scan.report.target_display == "[REDACTED]",
            scan.report.warnings,
        );
    }

    #[test]
    fn rom_sources_telegram_path_b_and_resumable_download_enforce_security_contracts() {
        use super::{
            download_verified_rom_with_fetcher_core, search_official_rom_sources,
            verify_telegram_publisher_manifest,
        };
        use vault::{DownloadChunk, DownloadFetcher, VaultError};

        assert!(tauri::async_runtime::block_on(search_official_rom_sources(
            "../evil".to_string(),
            false
        ))
        .is_err());

        // Telegram Path B: rejects unpinned / t.me/s/ / custom key without dev-key-override.
        let sample_manifest = serde_json::json!({
            "schema_version": "rompilot.publisher.v1",
            "key_id": "unpinned-k1",
            "publisher_id": "alice",
            "channel_handle": "@alice_roms",
            "manifest_version": 1,
            "issued_at": "2026-12-15T00:00:00Z",
            "expires_at": "2026-12-30T00:00:00Z",
            "payload_json": "{\"codename\":\"bluejay\",\"project\":\"Lineage\",\"version\":\"24.0\",\"download_url\":\"https://download.lineageos.org/x.zip\",\"sha256\":\"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\",\"bytes\":100,\"published_at\":\"2026-12-15T00:00:00Z\"}",
            "signature_hex": "00".repeat(64)
        })
        .to_string();

        assert!(verify_telegram_publisher_manifest(
            sample_manifest.clone(),
            Some("bluejay".to_string()),
            None,
        )
        .is_err());

        #[cfg(not(feature = "dev-key-override"))]
        assert!(verify_telegram_publisher_manifest(
            sample_manifest,
            Some("bluejay".to_string()),
            Some("11".repeat(32)),
        )
        .is_err());

        // Resumable ROM download rejects tampered bytes and off-list URLs cleanly.
        struct MemFetcher(Vec<u8>);
        impl DownloadFetcher for MemFetcher {
            fn fetch_range(&self, _url: &str, offset: u64) -> Result<DownloadChunk, VaultError> {
                let start = usize::try_from(offset).unwrap_or(self.0.len());
                Ok(DownloadChunk {
                    bytes: self.0.get(start..).unwrap_or(&[]).to_vec(),
                    eof: true,
                })
            }
        }

        let dir =
            std::env::temp_dir().join(format!("rompilot-tauri-sources-dl-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create dl temp dir");

        let payload = b"OFFICIAL_ROM_DOWNLOAD_PAYLOAD".to_vec();
        let good_sha = vault::Sha256::digest_hex(&payload);
        let ok = download_verified_rom_with_fetcher_core(
            &dir,
            &MemFetcher(payload.clone()),
            "https://download.lineageos.org/full/bluejay/rom.zip",
            "rom.zip",
            &good_sha,
            payload.len() as u64,
        )
        .expect("verified download succeeds");
        assert_eq!(ok.sha256, good_sha);
        assert!(std::path::Path::new(&ok.verified_path).exists());

        let tampered_err = download_verified_rom_with_fetcher_core(
            &dir,
            &MemFetcher(b"TAMPERED_ROM_DOWNLOAD_PAYLOAD".to_vec()),
            "https://download.lineageos.org/full/bluejay/rom.zip",
            "bad.zip",
            &good_sha,
            payload.len() as u64,
        )
        .expect_err("tampered download must be refused");
        assert!(tampered_err.contains("mismatch") || tampered_err.contains("SHA-256"));
        assert!(!dir.join("downloads/bad.zip").exists());

        assert!(download_verified_rom_with_fetcher_core(
            &dir,
            &MemFetcher(payload.clone()),
            "https://evil.example.org/rom.zip",
            "rom.zip",
            &good_sha,
            payload.len() as u64,
        )
        .is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn import_scout_report_validates_scrubs_and_forces_unverified_posture() {
        use super::import_scout_report_core;

        let android_scout_fixture =
            include_str!("../../../../crates/probe/tests/fixtures/android-scout.json");
        let imported =
            import_scout_report_core(android_scout_fixture).expect("CanIFlash fixture imports");
        assert_eq!(imported.report.schema_version, "rompilot.scout.v1");
        assert_eq!(imported.report.profile.codename, "beryllium");
        assert_eq!(imported.report.profile.model, "POCO F1");
        assert!(!imported.report.hardware_verified);
        // android-scout.json reports ro.product.manufacturer=Xiaomi, so bundled brand unlock
        // policies re-evaluate its posture to NeedsPrerequisite (never Supported).
        assert_eq!(imported.report.verdict_kind, "NeedsPrerequisite");
        assert!(imported
            .report
            .verdict_reason
            .to_ascii_lowercase()
            .contains("xiaomi"));
        assert!(imported
            .report
            .generated_by
            .contains("RomPilot Android Scout"));

        // Spoofed verdict, hardware_verified=true, raw serials, IPs, and home paths must fail closed & scrub.
        let spoofed = serde_json::json!({
            "schema_version": "rompilot.scout.v1",
            "generated_by": "SpoofedGenerator",
            "hardware_verified": true,
            "read_only_verified": true,
            "commands_executed": 3,
            "pairing_method": null,
            "target_display": "192.168.1.99:5555",
            "profile": {
                "codename": "bluejay",
                "model": "Pixel 6a",
                "sku": null,
                "android_version": "16",
                "security_patch": "2026-11-05",
                "bootloader_unlocked": true,
                "battery_percent": 90,
                "ab_slots": true,
                "anti_rollback_index": null,
                "transport_mode": "Unknown",
                "properties": {
                    "ro.serialno": "SECRET_SERIAL_999",
                    "ro.build.fingerprint": "google/SECRET_SERIAL_999/test"
                }
            },
            "warnings": ["Leak /home/alice/roms and 192.168.1.99:5555"],
            "redacted": false,
            "verdict_kind": "Supported",
            "verdict_reason": "Caller claimed Supported",
            "evidence": []
        })
        .to_string();

        let clean = import_scout_report_core(&spoofed).expect("scrubbed import succeeds");
        assert!(!clean.report.hardware_verified);
        assert_eq!(clean.report.verdict_kind, "UnknownDevice");
        assert!(!clean.json_export.contains("SECRET_SERIAL_999"));
        assert!(!clean.share_markdown_export.contains("192.168.1.99"));
        assert!(!clean.share_markdown_export.contains("/home/alice"));
        assert!(clean.share_markdown_export.contains("<HOME>"));
        assert!(clean.share_markdown_export.contains("[IP_REDACTED]"));

        assert!(import_scout_report_core("").is_err());
        assert!(import_scout_report_core("{bad json").is_err());
        let oversized = " ".repeat(513 * 1024);
        assert!(import_scout_report_core(&oversized).is_err());
        let wrong_schema = serde_json::json!({
            "schema_version": "other.v2",
            "generated_by": "X",
            "hardware_verified": false,
            "read_only_verified": true,
            "commands_executed": 1,
            "pairing_method": null,
            "target_display": "x",
            "profile": {
                "codename": "bluejay",
                "model": "Pixel 6a",
                "sku": null,
                "android_version": null,
                "security_patch": null,
                "bootloader_unlocked": null,
                "battery_percent": null,
                "ab_slots": null,
                "anti_rollback_index": null,
                "transport_mode": "Unknown",
                "properties": {}
            },
            "warnings": [],
            "redacted": true,
            "verdict_kind": "UnknownDevice",
            "verdict_reason": "x",
            "evidence": []
        })
        .to_string();
        assert!(import_scout_report_core(&wrong_schema).is_err());

        // CanIFlash Copy/Share output wraps the JSON payload in human prose + ```json ... ``` fence.
        let fenced_share = format!(
            "POCO F1 has LineageOS 22.2.\n[NeedsPrerequisite]\n\n```json\n{}\n```\n",
            android_scout_fixture.trim()
        );
        let from_share = import_scout_report_core(&fenced_share)
            .expect("CanIFlash shared prose + ```json fence imports cleanly");
        assert_eq!(from_share.report.profile.codename, "beryllium");
        assert!(!from_share.report.hardware_verified);
        assert_eq!(from_share.report.verdict_kind, "NeedsPrerequisite");

        let unterminated = format!("Summary\n```json\n{}", android_scout_fixture.trim());
        assert!(import_scout_report_core(&unterminated).is_err());

        let duplicate_blocks = format!(
            "Summary\n```json\n{0}\n```\n```json\n{0}\n```\n",
            android_scout_fixture.trim()
        );
        assert!(import_scout_report_core(&duplicate_blocks).is_err());
    }

    #[cfg(feature = "test-flash")]
    #[test]
    fn step5_dry_run_preflight_streak_and_expert_lane_workflows_enforced() {
        use super::{
            execute_step5_expert_with_registry, execute_step5_guided_with_registry,
            execute_step5_stock_recovery_with_registry, load_step5_progress_in_dir,
            run_step5_dry_run_preflight_with_registry, step5_session_journal_path,
            Step5ExecutionRequest,
        };
        use executor::{ExecutionJournal, JournalEntry, Step5Operation, StepPhase};
        use inspect::{
            ArtifactKind, InspectRow, InspectionReport, TrustLevel, L1_EXPERT_WARNING,
            MALWARE_DISCLAIMER,
        };
        use probe::{DeviceProfile, FastbootProbeReport, TransportMode};
        use registry::{
            BootloaderUnlockMethod, DeviceFamily, DeviceRecipe, EphemeralSigningKey,
            HardwareAttestation, RecipeActionKind, Registry, RomEntry, SignedRegistryBundle,
            StockPartitionImage, StockRestoreSpec, UnlockPolicy, VariantConstraints,
        };
        use std::cell::RefCell;
        use std::collections::BTreeMap;
        use transport::{
            CommandOutput, CommandSpec, HostWakeStatus, MockHostEnvironment, Transport,
            TransportAction, TransportError, STEP5_DISK_HEADROOM_BYTES,
        };
        use vault::Sha256;

        #[derive(Clone, Copy, PartialEq, Eq)]
        enum MockDevState {
            Fastboot,
            RecoverySideload,
            Booted,
            BootedStock,
        }

        struct ScriptedStep5Transport {
            mode: RefCell<MockDevState>,
            adb_fail_boot: bool,
        }

        impl Transport for ScriptedStep5Transport {
            fn execute(&self, spec: &CommandSpec) -> Result<CommandOutput, TransportError> {
                let cur = *self.mode.borrow();
                match spec.action_kind() {
                    TransportAction::AdbDevices => {
                        let line = match cur {
                            MockDevState::RecoverySideload => "STEP5DEV\tsideload usb:1\n",
                            MockDevState::Booted | MockDevState::BootedStock => {
                                "STEP5DEV\tdevice usb:1 product:bluejay model:Pixel_6a device:bluejay\n"
                            }
                            MockDevState::Fastboot => "",
                        };
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: format!("List of devices attached\n{line}"),
                            stderr: String::new(),
                        })
                    }
                    TransportAction::FastbootDevices => Ok(CommandOutput {
                        status_code: 0,
                        stdout: if cur == MockDevState::Fastboot {
                            "STEP5DEV\tfastboot\n".to_string()
                        } else {
                            String::new()
                        },
                        stderr: String::new(),
                    }),
                    TransportAction::FastbootGetvar => {
                        if cur != MockDevState::Fastboot {
                            return Err(TransportError::Disconnected);
                        }
                        let var = spec.fastboot_var_name().unwrap_or("");
                        let val = match var {
                            "product" => Some("bluejay"),
                            "unlocked" => Some("yes"),
                            "current-slot" => Some("a"),
                            "anti" => Some("1"),
                            "hw-revision" => Some("GX7AS"),
                            "is-userspace" => Some("no"),
                            _ => None,
                        };
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: String::new(),
                            stderr: val.map(|v| format!("{var}: {v}\n")).unwrap_or_default(),
                        })
                    }
                    TransportAction::AdbRebootBootloader
                    | TransportAction::FastbootRebootBootloader => {
                        *self.mode.borrow_mut() = MockDevState::Fastboot;
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: String::new(),
                            stderr: String::new(),
                        })
                    }
                    TransportAction::FastbootRebootRecovery => {
                        *self.mode.borrow_mut() = MockDevState::RecoverySideload;
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: String::new(),
                            stderr: String::new(),
                        })
                    }
                    TransportAction::FastbootReboot => {
                        *self.mode.borrow_mut() = MockDevState::BootedStock;
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: String::new(),
                            stderr: String::new(),
                        })
                    }
                    TransportAction::AdbReboot => {
                        if self.adb_fail_boot {
                            *self.mode.borrow_mut() = MockDevState::Fastboot;
                            return Err(TransportError::Disconnected);
                        }
                        *self.mode.borrow_mut() = MockDevState::Booted;
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: String::new(),
                            stderr: String::new(),
                        })
                    }
                    TransportAction::AdbGetprop => {
                        if self.adb_fail_boot && cur == MockDevState::Booted {
                            return Err(TransportError::Disconnected);
                        }
                        let key = spec.args().last().map(String::as_str).unwrap_or("");
                        let val = match key {
                            "ro.product.device" => "bluejay",
                            "ro.product.model" => "Pixel 6a",
                            "ro.boot.hardware.sku" => "GX7AS",
                            "ro.boot.flash.locked" => "0",
                            "sys.boot_completed" => {
                                if cur == MockDevState::Booted && self.adb_fail_boot {
                                    "0"
                                } else {
                                    "1"
                                }
                            }
                            _ => "",
                        };
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: if val.is_empty() {
                                String::new()
                            } else {
                                format!("{val}\n")
                            },
                            stderr: String::new(),
                        })
                    }
                    TransportAction::AdbDumpsysBattery => Ok(CommandOutput {
                        status_code: 0,
                        stdout: "Current Battery Service state:\n  level: 88\n".to_string(),
                        stderr: String::new(),
                    }),
                    _ => Ok(CommandOutput {
                        status_code: 0,
                        stdout: String::new(),
                        stderr: String::new(),
                    }),
                }
            }
        }

        let dir = std::env::temp_dir().join(format!("rp-step5-ipc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let stock_dir = dir.join("stock");
        let data_root = dir.join("data");
        std::fs::create_dir_all(&stock_dir).expect("create stock");
        std::fs::create_dir_all(&data_root).expect("create data");

        let boot_bytes = b"VERIFIED_STOCK_BOOT_IMAGE".to_vec();
        let boot_sha = Sha256::digest_hex(&boot_bytes);
        std::fs::write(stock_dir.join("boot.img"), &boot_bytes).expect("write boot");

        let rom_bytes = b"STEP5_ROM_ARCHIVE_BYTES".to_vec();
        let rom_sha = Sha256::digest_hex(&rom_bytes);
        let rom_path = stock_dir.join("custom-step5.zip");
        std::fs::write(&rom_path, &rom_bytes).expect("write rom");

        let stock_spec = StockRestoreSpec {
            version: "STOCK-1.0".to_string(),
            min_anti_rollback: Some(2),
            archive_sha256: boot_sha.clone(),
            archive_bytes: boot_bytes.len() as u64,
            target_slot: Some("a".to_string()),
            partitions: vec![StockPartitionImage {
                partition: "boot".to_string(),
                image_filename: "boot.img".to_string(),
                sha256: boot_sha,
                bytes: boot_bytes.len() as u64,
                allow_critical_partition: false,
            }],
        };

        let recipe = DeviceRecipe {
            format_version: Some("1.0.0".to_string()),
            codename: "bluejay".to_string(),
            models: vec!["Pixel 6a".to_string()],
            skus: vec!["GX7AS".to_string()],
            roms: vec![RomEntry {
                project: "LineageOS".to_string(),
                version: "24.0".to_string(),
                sha256: rom_sha.clone(),
                min_anti_rollback: Some(1),
                archive_filename: Some("custom-step5.zip".to_string()),
                archive_bytes: Some(rom_bytes.len() as u64),
                boot_partitions: Vec::new(),
            }],
            actions: vec![
                RecipeActionKind::FlashPartition,
                RecipeActionKind::UnlockGuidance,
            ],
            unlock_policy: UnlockPolicy::Allowed,
            stock_restore: Some(stock_spec),
            family: DeviceFamily::Pixel,
            unlock_method: BootloaderUnlockMethod::FastbootFlashingUnlock,
            variant_constraints: VariantConstraints::default(),
            hardware_attestation: HardwareAttestation::default(),
        };

        let key = EphemeralSigningKey::from_seed([9u8; 32]);
        let bundle = SignedRegistryBundle::sign_with_metadata(
            "step5-ipc-k1",
            "2026-12-01T00:00:00Z",
            1,
            Some("2027-12-01T00:00:00Z".to_string()),
            &[recipe],
            &key,
        )
        .expect("signed bundle");
        let registry =
            Registry::from_signed_bundle(&bundle, &key.verifying_key()).expect("verified registry");

        let profile = DeviceProfile {
            codename: "bluejay".to_string(),
            model: "Pixel 6a".to_string(),
            sku: Some("GX7AS".to_string()),
            android_version: Some("16".to_string()),
            security_patch: Some("2026-11-05".to_string()),
            bootloader_unlocked: Some(true),
            battery_percent: Some(88),
            ab_slots: Some(true),
            anti_rollback_index: Some(1),
            transport_mode: TransportMode::UsbAdb,
            properties: BTreeMap::new(),
        };
        let fb_probe = FastbootProbeReport {
            codename: "bluejay".to_string(),
            sku: Some("GX7AS".to_string()),
            unlocked: true,
            current_slot: Some("a".to_string()),
            anti_rollback_index: Some(1),
            is_userspace: false,
            max_download_size: None,
            vars: BTreeMap::new(),
            redacted: true,
        };
        let l2_inspection = InspectionReport {
            trust_level: TrustLevel::L2SourceMatched,
            trust_label: "L2 Source-matched".to_string(),
            headline: "L2".to_string(),
            may_flash_guided: true,
            may_flash_expert_only: false,
            artifact_kind: ArtifactKind::OtaZip,
            staged_sha256: rom_sha.clone(),
            staged_bytes: rom_bytes.len() as u64,
            redacted_file_label: "<FILE>.zip".to_string(),
            device_row: InspectRow {
                label: "Device".into(),
                status: "Fit".into(),
                detail: "bluejay".into(),
            },
            firmware_row: InspectRow {
                label: "Firmware".into(),
                status: "Inspected".into(),
                detail: "ok".into(),
            },
            rollback_row: InspectRow {
                label: "Rollback".into(),
                status: "OK".into(),
                detail: "ok".into(),
            },
            origin_row: InspectRow {
                label: "Origin".into(),
                status: "Matched".into(),
                detail: "L2".into(),
            },
            not_checked_row: InspectRow {
                label: "Not Checked".into(),
                status: "Limits".into(),
                detail: "Partial".into(),
            },
            malware_notice: MALWARE_DISCLAIMER.to_string(),
            expert_warning: None,
            warnings: Vec::new(),
        };

        let host_env = MockHostEnvironment {
            available_bytes: Ok(STEP5_DISK_HEADROOM_BYTES + 2_000_000),
            wake_status: HostWakeStatus {
                sleep_guarded: true,
                mechanism: "mock-wake".to_string(),
                on_ac_power: Some(true),
                detail: "awake".to_string(),
            },
        };

        let base_req = Step5ExecutionRequest {
            operation: Step5Operation::RestoreToStock,
            expected_codename: "bluejay".to_string(),
            expected_model: "Pixel 6a".to_string(),
            expected_sku: Some("GX7AS".to_string()),
            bundle_json: None,
            verifying_key_hex: None,
            android_profile: Some(profile.clone()),
            fastboot_probe: Some(fb_probe.clone()),
            inspection_report: Some(l2_inspection.clone()),
            stock_dir: stock_dir.display().to_string(),
            rom_dir: Some(stock_dir.display().to_string()),
            rom_path: Some(rom_path.display().to_string()),
            rom_project: Some("LineageOS".to_string()),
            rom_version: Some("24.0".to_string()),
            target_override: Some("STEP5DEV".to_string()),
            unlock_method: Some(BootloaderUnlockMethod::FastbootFlashingUnlock),
            erasure_consent_granted: true,
            allow_adb_reboot_to_bootloader: true,
            unlock_confirmed_on_device: true,
            motorola_unlock_key: None,
            typed_expert_confirmation: None,
            requested_expert_partitions: Vec::new(),
            resume_existing_journal: false,
        };

        // 1. Dry-run preflight emits 0 writes & passes all 8 checks.
        let dry =
            run_step5_dry_run_preflight_with_registry(&base_req, &registry, &data_root, &host_env)
                .expect("dry-run preflight succeeds");
        assert!(dry.plan.zero_writes_executed);
        assert!(dry.plan.preflight.all_passed);
        assert_eq!(dry.plan.preflight.checks.len(), 8);
        assert!(!dry.plan.commands_planned.is_empty());
        assert!(dry
            .plan
            .commands_planned
            .iter()
            .all(|c| !c.reason.trim().is_empty()));

        // 2. Expert Lane refuses when 0/5 stock restores & 0 guided installs completed.
        let transport_ok = ScriptedStep5Transport {
            mode: RefCell::new(MockDevState::Booted),
            adb_fail_boot: false,
        };
        assert!(execute_step5_expert_with_registry(
            &base_req,
            &registry,
            &data_root,
            &host_env,
            &transport_ok
        )
        .is_err());

        // 3. Preflight blocks execution cleanly if S12 consent is false.
        let mut no_consent = base_req.clone();
        no_consent.erasure_consent_granted = false;
        assert!(execute_step5_stock_recovery_with_registry(
            &no_consent,
            &registry,
            &data_root,
            &host_env,
            &transport_ok
        )
        .is_err());

        // 4. Five consecutive stock recoveries unlock stock streak (still requires 1 guided install).
        for n in 1..=5u8 {
            *transport_ok.mode.borrow_mut() = MockDevState::Booted;
            let res = execute_step5_stock_recovery_with_registry(
                &base_req,
                &registry,
                &data_root,
                &host_env,
                &transport_ok,
            )
            .expect("stock recovery succeeds");
            assert_eq!(res.outcome_status, "completed");
            assert!(res.recovered_to_stock);
            assert_eq!(res.progress.stock_restores_completed, n);
            assert!(!res.progress.expert_lane_unlocked);
        }

        // 5. Guided workflow succeeds and unlocks Expert Lane.
        *transport_ok.mode.borrow_mut() = MockDevState::Fastboot;
        let guided_res = execute_step5_guided_with_registry(
            &base_req,
            &registry,
            &data_root,
            &host_env,
            &transport_ok,
        )
        .expect("guided run succeeds");
        assert_eq!(guided_res.outcome_status, "completed");
        assert_eq!(guided_res.progress.guided_installs_completed, 1);
        assert!(guided_res.progress.expert_lane_unlocked);

        // 6. Expert Lane L1 executes and falls back automatically to Lifeline stock when L1 boot fails.
        let mut l1_inspection = l2_inspection;
        l1_inspection.trust_level = TrustLevel::L1FitsUnknownOrigin;
        l1_inspection.trust_label = "L1 Fits, unknown origin".to_string();
        l1_inspection.may_flash_guided = false;
        l1_inspection.may_flash_expert_only = true;
        l1_inspection.expert_warning = Some(L1_EXPERT_WARNING.to_string());

        let mut expert_req = base_req.clone();
        expert_req.operation = Step5Operation::ExpertLaneL1;
        expert_req.inspection_report = Some(l1_inspection);
        expert_req.typed_expert_confirmation = Some("I ACCEPT UNVERIFIED ROM RISK".to_string());

        let transport_fail_boot = ScriptedStep5Transport {
            mode: RefCell::new(MockDevState::Fastboot),
            adb_fail_boot: true,
        };
        let expert_res = execute_step5_expert_with_registry(
            &expert_req,
            &registry,
            &data_root,
            &host_env,
            &transport_fail_boot,
        )
        .expect("expert lane recovers cleanly to stock");
        assert_eq!(expert_res.outcome_status, "recovered_to_stock");
        assert!(expert_res.recovered_to_stock);

        // 7. Unsafe journal resume refuses outside interrupt_safe steps.
        let unsafe_journal = ExecutionJournal {
            context: None,
            entries: vec![JournalEntry {
                step_id: "first-flight-sideload-rom".to_string(),
                phase: StepPhase::Failed,
                detail: "interrupted mid-write".to_string(),
            }],
        };
        unsafe_journal
            .save_atomic(&step5_session_journal_path(&data_root))
            .expect("save unsafe journal");
        let mut resume_req = base_req.clone();
        resume_req.resume_existing_journal = true;
        assert!(execute_step5_guided_with_registry(
            &resume_req,
            &registry,
            &data_root,
            &host_env,
            &transport_ok
        )
        .is_err());

        let ledger = load_step5_progress_in_dir(&data_root).expect("load ledger");
        assert_eq!(ledger.stock_restores_completed, 5);
        assert_eq!(ledger.guided_installs_completed, 1);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn public_device_page_and_local_check_metrics_scrub_and_reset_cleanly() {
        use super::{
            export_public_device_page, import_scout_report_core, load_local_metrics_in_dir,
            record_scan_metric_in_root, save_local_metrics_in_dir,
        };
        use probe::LocalCheckMetrics;

        let fixture = include_str!("../../../../crates/probe/tests/fixtures/android-scout.json");
        let imported = import_scout_report_core(fixture).expect("fixture imports");
        let page = export_public_device_page(
            imported.report,
            Some("LineageOS API lists 1 official build".to_string()),
            Some("L2 Source-matched".to_string()),
        )
        .expect("device page renders");
        assert_eq!(page.codename, "beryllium");
        assert!(page.markdown.contains("# POCO F1 (`beryllium`)"));
        assert!(page.markdown.contains("Publisher Badge Rule"));

        let dir = std::env::temp_dir().join(format!("rp-pub-metrics-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create dir");

        record_scan_metric_in_root(Some(&dir), "beryllium");
        record_scan_metric_in_root(Some(&dir), "bluejay");
        let loaded = load_local_metrics_in_dir(&dir).expect("load metrics");
        assert_eq!(loaded.scans_completed_total, 2);
        assert_eq!(loaded.distinct_codenames, vec!["beryllium", "bluejay"]);

        let mut reset = LocalCheckMetrics::default();
        save_local_metrics_in_dir(&dir, &mut reset).expect("reset metrics");
        let cleared = load_local_metrics_in_dir(&dir).expect("reload reset");
        assert_eq!(cleared.scans_completed_total, 0);
        assert!(cleared.distinct_codenames.is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn import_raw_getprop_dump_scrubs_secrets_and_fails_closed() {
        use super::import_raw_getprop_dump_core;

        let dump = "\
[ro.product.device]: [gta7lite]\n\
[ro.product.model]: [SM-T225]\n\
[ro.build.version.release]: [14]\n\
[ro.serialno]: [RAW_TAB_SERIAL_88]\n\
[ro.boot.flash.locked]: [0]\n\
[ro.build.fingerprint]: [samsung/gta7lite/RAW_TAB_SERIAL_88:14/test]\n";

        let dto = import_raw_getprop_dump_core(dump).expect("raw getprop dump imports cleanly");
        assert!(!dto.report.hardware_verified);
        assert_eq!(dto.report.profile.codename, "gta7lite");
        assert_eq!(dto.report.verdict_kind, "UnknownDevice");
        assert!(!dto.json_export.contains("RAW_TAB_SERIAL_88"));
        assert!(!dto.share_markdown_export.contains("RAW_TAB_SERIAL_88"));
        assert!(dto.report.redacted);

        assert!(import_raw_getprop_dump_core("").is_err());
        assert!(import_raw_getprop_dump_core("invalid lines").is_err());
    }

    struct MockManifestHttpClient {
        response: sources::HttpResponse,
        calls: std::sync::atomic::AtomicUsize,
    }

    impl sources::SourceHttpClient for MockManifestHttpClient {
        fn get_allowed(
            &self,
            url: &str,
            allowed_hosts: &[&str],
            allowed_host_suffixes: &[&str],
            _max_redirects: usize,
            max_bytes: usize,
        ) -> Result<sources::HttpResponse, sources::SourceError> {
            self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            vault::validate_https_allowlisted_url_with_suffixes(
                url,
                allowed_hosts,
                allowed_host_suffixes,
            )
            .map_err(|err| sources::SourceError::Http(err.to_string()))?;
            if self.response.body.len() > max_bytes {
                return Err(sources::SourceError::Http(format!(
                    "response exceeds {max_bytes} bytes"
                )));
            }
            Ok(self.response.clone())
        }
    }

    struct MockInstallerFetcher {
        bytes: Vec<u8>,
    }

    impl vault::DownloadFetcher for MockInstallerFetcher {
        fn fetch_range(
            &self,
            _url: &str,
            offset: u64,
        ) -> Result<vault::DownloadChunk, vault::VaultError> {
            let start = offset as usize;
            if start >= self.bytes.len() {
                return Ok(vault::DownloadChunk {
                    bytes: Vec::new(),
                    eof: true,
                });
            }
            Ok(vault::DownloadChunk {
                bytes: self.bytes[start..].to_vec(),
                eof: true,
            })
        }
    }

    #[test]
    fn active_flash_lock_blocks_updater_and_unconsented_or_tampered_launch_fails_closed() {
        let _test_guard = updater_test_mutex().lock().expect("updater test mutex");
        {
            let mut staged = super::shared_staged_update_state().lock().expect("lock");
            *staged = None;
        }

        let installer_bytes = b"VERIFIED_APPIMAGE_TEST_PAYLOAD";
        let digest = vault::Sha256::digest_hex(installer_bytes);
        let signer = registry::EphemeralSigningKey::from_seed([0x4du8; 32]);
        let key_hex = signer.verifying_key().to_hex();
        let payload = vault::UpdatePayload {
            release_notes_url: Some(
                "https://github.com/virtual-atharvv/RomPilot/releases/tag/v1.2.0".to_string(),
            ),
            summary: "Guarded update test".to_string(),
            artifacts: vec![vault::UpdateArtifactEntry {
                platform: vault::UpdatePlatform::current_host(),
                filename: "RomPilot_1.2.0_amd64.AppImage".to_string(),
                url: "https://github.com/virtual-atharvv/RomPilot/releases/download/v1.2.0/RomPilot_1.2.0_amd64.AppImage".to_string(),
                sha256: digest.clone(),
                bytes: installer_bytes.len() as u64,
            }],
        };
        let manifest_json = vault::SignedUpdateManifest::sign_with(
            "updater-lock-test-key",
            "2026-12-15T00:00:00Z",
            Some("2099-01-01T00:00:00Z".to_string()),
            10,
            vault::UpdateChannel::Stable,
            "1.2.0",
            &payload,
            vault::DEFAULT_ALLOWED_UPDATE_HOSTS,
            &signer,
        )
        .expect("manifest signs")
        .to_pretty_json()
        .expect("serialize");

        let root = std::env::temp_dir().join(format!("rp-updater-lock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("create root");

        let mock_http = MockManifestHttpClient {
            response: sources::HttpResponse {
                status: 200,
                headers: Default::default(),
                body: manifest_json.as_bytes().to_vec(),
            },
            calls: std::sync::atomic::AtomicUsize::new(0),
        };
        let fetcher = MockInstallerFetcher {
            bytes: installer_bytes.to_vec(),
        };

        // Non-allowlisted URL is rejected fail-closed even without active flash.
        assert!(super::fetch_signed_update_manifest_with_client(
            &mock_http,
            "https://evil.example/update.json",
            None,
            None,
        )
        .is_err());

        // Unconsented download staging must refuse immediately.
        assert!(super::stage_verified_app_update_with_fetcher(
            &root,
            &fetcher,
            &manifest_json,
            None,
            None,
            false,
        )
        .is_err());

        // Acquire active-flash lock cleanly and confirm ALL updater phases fail closed!
        {
            let _flash_lock =
                super::ActiveFlashLockGuard::try_acquire().expect("acquire flash lock");
            assert!(super::is_active_flash_in_progress());
            assert!(get_runtime_mode().active_flash_in_progress);
            // Concurrent lock attempt fails closed cleanly.
            assert!(super::ActiveFlashLockGuard::try_acquire().is_err());

            let verify_err = super::verify_signed_update_manifest(
                manifest_json.clone(),
                Some(key_hex.clone()),
                None,
            )
            .expect_err("verify blocked during active flash");
            assert!(verify_err.contains("ADR 0013"));

            let before_calls = mock_http.calls.load(std::sync::atomic::Ordering::SeqCst);
            let fetch_err = super::fetch_signed_update_manifest_with_client(
                &mock_http,
                "https://github.com/virtual-atharvv/RomPilot/releases/download/v1.2.0/manifest.json",
                None,
                None,
            )
            .expect_err("fetch blocked during active flash");
            assert!(fetch_err.contains("ADR 0013"));
            assert_eq!(
                mock_http.calls.load(std::sync::atomic::Ordering::SeqCst),
                before_calls
            );

            let stage_err = super::stage_verified_app_update_with_fetcher(
                &root,
                &fetcher,
                &manifest_json,
                Some(&key_hex),
                None,
                true,
            )
            .expect_err("stage blocked during active flash");
            assert!(stage_err.contains("ADR 0013"));

            let launch_err = super::launch_staged_app_update_with_launcher(true, |_, _| Ok(()))
                .expect_err("launch blocked during active flash");
            assert!(launch_err.contains("ADR 0013"));
        }
        assert!(!super::is_active_flash_in_progress());
        assert!(!get_runtime_mode().active_flash_in_progress);

        // Construct verified update plan to test server-held staging, consent enforcement, flash lock,
        // tamper detection, and OS installer handoff in all feature configurations; additionally exercise
        // full signature -> fetch -> stage when dev-key-override is enabled.
        let plan = vault::VerifiedUpdatePlan {
            schema_version: vault::UPDATE_MANIFEST_SCHEMA_VERSION.to_string(),
            key_id: "updater-lock-test-key".to_string(),
            trust_tier: registry::TrustTier::CustomKeyUnpinned,
            channel: vault::UpdateChannel::Stable,
            app_version: "1.2.0".to_string(),
            manifest_version: 10,
            issued_at: "2026-12-15T00:00:00Z".to_string(),
            expires_at: Some("2099-01-01T00:00:00Z".to_string()),
            release_notes_url: payload.release_notes_url.clone(),
            summary: payload.summary.clone(),
            artifact: payload.artifacts[0].clone(),
            needs_user_confirmation: true,
        };
        #[cfg(feature = "dev-key-override")]
        {
            let fetched = super::fetch_signed_update_manifest_with_client(
                &mock_http,
                "https://github.com/virtual-atharvv/RomPilot/releases/download/v1.2.0/manifest.json",
                Some(&key_hex),
                None,
            )
            .expect("dev-key-override fetch & verify succeeds");
            assert_eq!(fetched.plan.app_version, "1.2.0");
            let staged_via_manifest = super::stage_verified_app_update_with_fetcher(
                &root,
                &fetcher,
                &manifest_json,
                Some(&key_hex),
                None,
                true,
            )
            .expect("dev-key-override stage succeeds");
            assert!(staged_via_manifest.staged_ready);
        }
        let staged_dto =
            super::stage_plan_with_fetcher(&root, &fetcher, &plan).expect("stage update succeeds");
        assert!(staged_dto.staged_ready);
        assert!(staged_dto.needs_user_confirmation);
        assert_eq!(staged_dto.staged_sha256, digest);

        // 1. Unconsented launch fails closed and never calls launcher.
        let launcher_called = std::sync::atomic::AtomicBool::new(false);
        assert!(
            super::launch_staged_app_update_with_launcher(false, |_, _| {
                launcher_called.store(true, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            })
            .is_err()
        );
        assert!(!launcher_called.load(std::sync::atomic::Ordering::SeqCst));

        // 2. Active flash lock blocks even consented launch of staged update.
        {
            let _flash_lock =
                super::ActiveFlashLockGuard::try_acquire().expect("reacquire flash lock");
            let err = super::launch_staged_app_update_with_launcher(true, |_, _| {
                launcher_called.store(true, std::sync::atomic::Ordering::SeqCst);
                Ok(())
            })
            .expect_err("staged launch blocked while flashing");
            assert!(err.contains("ADR 0013"));
            assert!(!launcher_called.load(std::sync::atomic::Ordering::SeqCst));
        }

        // 3. Consented launch when idle invokes launcher with exact path and consent=true.
        let launched = super::launch_staged_app_update_with_launcher(true, |path, consent| {
            launcher_called.store(true, std::sync::atomic::Ordering::SeqCst);
            assert!(consent);
            assert_eq!(
                path.file_name().and_then(|n| n.to_str()),
                Some("RomPilot_1.2.0_amd64.AppImage")
            );
            Ok(())
        })
        .expect("consented launch succeeds");
        assert!(launcher_called.load(std::sync::atomic::Ordering::SeqCst));
        assert!(launched.launched);
        assert_eq!(launched.staged_sha256, digest);

        // 4. Tampering with downloaded artifact on disk before launch fails closed via SHA-256 recheck.
        let downloaded_copy = root.join("updates").join("RomPilot_1.2.0_amd64.AppImage");
        std::fs::write(&downloaded_copy, b"TAMPERED_PAYLOAD").expect("tamper copy");
        assert!(super::launch_staged_app_update_with_launcher(true, |_, _| Ok(())).is_err());

        {
            let mut staged = super::shared_staged_update_state().lock().expect("lock");
            *staged = None;
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn load_latest_step5_incident_context_scrubs_and_rejects_symlinks() {
        let root = std::env::temp_dir().join(format!("rp-incident-ctx-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let journals_dir = root.join("journals");
        std::fs::create_dir_all(&journals_dir).expect("create journals");

        // Empty directory returns found=false cleanly.
        let empty = super::load_latest_step5_incident_context_in_dir(&root).expect("empty ok");
        assert!(!empty.found);

        std::fs::write(
            root.join("step5-progress.json"),
            r#"{
              "last_operation": "guided_install",
              "last_journal_file": "step5-guided.journal.json",
              "last_interrupted_step": "flash_boot",
              "last_interrupt_safe": true
            }"#,
        )
        .expect("write progress");
        std::fs::write(
            journals_dir.join("step5-guided.journal.json"),
            r#"{
              "context": {
                "operation_kind": "guided_install",
                "codename": "bluejay",
                "model": "Pixel 6a",
                "stock_version": "TQ3A.230901.001"
              },
              "entries": [
                {
                  "step_id": "preflight",
                  "phase": "completed",
                  "detail": "Verified /home/elliot/secret/boot.img"
                },
                {
                  "step_id": "flash_boot",
                  "phase": "started",
                  "detail": "Timeout talking to 192.168.1.44:5555"
                }
              ]
            }"#,
        )
        .expect("write journal");

        let loaded = super::load_latest_step5_incident_context_in_dir(&root).expect("load context");
        assert!(loaded.found);
        assert_eq!(loaded.codename.as_deref(), Some("bluejay"));
        assert_eq!(loaded.model.as_deref(), Some("Pixel 6a"));
        assert_eq!(
            loaded.previous_firmware_version.as_deref(),
            Some("TQ3A.230901.001")
        );
        assert_eq!(loaded.failing_step.as_deref(), Some("flash_boot"));
        assert!(loaded.last_interrupt_safe);
        assert_eq!(
            loaded.journal_file_label.as_deref(),
            Some("step5-guided.journal.json")
        );
        assert_eq!(loaded.journal_entries_redacted.len(), 2);
        assert!(!loaded.journal_entries_redacted[0].contains("elliot"));
        assert!(!loaded.journal_entries_redacted[1].contains("192.168.1.44"));

        #[cfg(unix)]
        {
            std::fs::remove_file(journals_dir.join("step5-guided.journal.json")).expect("rm");
            std::os::unix::fs::symlink(
                root.join("step5-progress.json"),
                journals_dir.join("step5-guided.journal.json"),
            )
            .expect("create symlink");
            let sym_loaded =
                super::load_latest_step5_incident_context_in_dir(&root).expect("symlink skipped");
            assert!(sym_loaded.journal_entries_redacted.is_empty());
        }

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn desktop_scout_and_oracle_wire_bundled_brand_policies_fail_closed() {
        use super::build_scout_report;
        use probe::{DeviceProfile, ProbeReport};
        use registry::{Registry, RegistryTrustPolicy};
        use std::collections::BTreeMap;

        fn probe_for(
            codename: &str,
            model: &str,
            brand: &str,
            android_version: Option<&str>,
        ) -> ProbeReport {
            let mut properties = BTreeMap::new();
            properties.insert("ro.product.brand".to_string(), brand.to_string());
            properties.insert("ro.product.manufacturer".to_string(), brand.to_string());
            ProbeReport {
                profile: DeviceProfile {
                    codename: codename.to_string(),
                    model: model.to_string(),
                    sku: None,
                    android_version: android_version.map(str::to_string),
                    security_patch: Some("2026-01-05".to_string()),
                    bootloader_unlocked: Some(false),
                    battery_percent: Some(85),
                    ab_slots: Some(true),
                    anti_rollback_index: None,
                    transport_mode: TransportMode::UsbAdb,
                    properties,
                },
                warnings: Vec::new(),
                redacted: true,
            }
        }

        // 1. Samsung Android 16 -> UnlockBlocked (One UI 8+)
        let samsung_a16 = probe_for("a55x", "SM-A556E", "samsung", Some("16"));
        let scout_a16 = build_scout_report(samsung_a16.clone(), true, 12, true, None, None);
        assert_eq!(scout_a16.verdict_kind, "UnlockBlocked");
        assert!(scout_a16.verdict_reason.contains("One UI 8+"));
        let oracle_a16 = evaluate_oracle_verdict(samsung_a16.profile.clone(), None, None)
            .expect("oracle returns dto");
        assert_eq!(oracle_a16.assessment.verdict_kind, "UnlockBlocked");
        assert!(oracle_a16.assessment.why_summary.contains("One UI 8+"));
        assert!(!oracle_a16.assessment.hardware_attested);
        assert!(!oracle_a16.assessment.is_guided_flash_eligible());

        // Validation error fallback path also preserves bundled brand policies (and never Supported).
        let oracle_a16_fallback = evaluate_oracle_verdict(
            samsung_a16.profile,
            Some("{\"bad\":true}".to_string()),
            None,
        )
        .expect("invalid bundle falls back cleanly");
        assert_eq!(oracle_a16_fallback.assessment.verdict_kind, "UnlockBlocked");
        assert!(oracle_a16_fallback.signature_error.is_some());

        // 2. Samsung gta7lite / SM-T225 Android 14 -> UnknownDevice (no false One UI 8+ block)
        let gta7lite = probe_for("gta7lite", "SM-T225", "samsung", Some("14"));
        let scout_gta7 = build_scout_report(gta7lite.clone(), true, 12, true, None, None);
        assert_eq!(scout_gta7.verdict_kind, "UnknownDevice");
        assert!(!scout_gta7.verdict_reason.contains("One UI 8+"));
        let oracle_gta7 =
            evaluate_oracle_verdict(gta7lite.profile, None, None).expect("oracle returns dto");
        assert_eq!(oracle_gta7.assessment.verdict_kind, "UnknownDevice");
        assert!(oracle_gta7
            .assessment
            .verdict
            .evidence()
            .iter()
            .any(|item| item.source == "brand_policy" && item.key == "os_scope_note"));

        // 3. realme RMX5030 Android 16 -> NeedsPrerequisite
        let realme = probe_for("RMX5030", "realme NARZO 70 Turbo", "realme", Some("16"));
        let scout_realme = build_scout_report(realme.clone(), true, 12, true, None, None);
        assert_eq!(scout_realme.verdict_kind, "NeedsPrerequisite");
        let oracle_realme =
            evaluate_oracle_verdict(realme.profile, None, None).expect("oracle returns dto");
        assert_eq!(oracle_realme.assessment.verdict_kind, "NeedsPrerequisite");
        assert!(oracle_realme
            .assessment
            .prerequisites
            .iter()
            .any(|p| p.contains("In-Depth Test")));

        // 4. Xiaomi -> NeedsPrerequisite
        let xiaomi = probe_for("mondrian", "POCO F5 Pro", "Xiaomi", Some("15"));
        let scout_xiaomi = build_scout_report(xiaomi.clone(), true, 12, true, None, None);
        assert_eq!(scout_xiaomi.verdict_kind, "NeedsPrerequisite");
        let oracle_xiaomi =
            evaluate_oracle_verdict(xiaomi.profile, None, None).expect("oracle returns dto");
        assert_eq!(oracle_xiaomi.assessment.verdict_kind, "NeedsPrerequisite");
        assert_ne!(oracle_xiaomi.assessment.verdict_kind, "Supported");

        // 5. Huawei / vivo / ASUS -> UnlockBlocked
        for (codename, model, brand) in [
            ("vog-l29", "HUAWEI P30 Pro", "HUAWEI"),
            ("pd2227", "vivo X90", "vivo"),
            ("AI2401", "ASUS ROG Phone 8", "asus"),
        ] {
            let probe = probe_for(codename, model, brand, Some("15"));
            let scout = build_scout_report(probe.clone(), true, 12, true, None, None);
            assert_eq!(
                scout.verdict_kind, "UnlockBlocked",
                "expected UnlockBlocked for {brand}"
            );
            let oracle =
                evaluate_oracle_verdict(probe.profile, None, None).expect("oracle returns dto");
            assert_eq!(
                oracle.assessment.verdict_kind, "UnlockBlocked",
                "expected UnlockBlocked oracle verdict for {brand}"
            );
            assert_ne!(oracle.assessment.verdict_kind, "Supported");
            assert!(!oracle.assessment.is_guided_flash_eligible());
        }

        // 6. Verified registry path (assess_with_brands against a verified non-matching bundle)
        let sim_outcome = run_sim_oracle_scenario(SimOracleScenario::Supported)
            .expect("sim scenario builds valid signed bundle");
        let parsed_bundle: registry::SignedRegistryBundle =
            serde_json::from_str(&sim_outcome.bundle_json).expect("valid sim bundle json");
        let (verified_reg, _) = Registry::from_signed_bundle_with_policy(
            &sim_outcome.bundle_json,
            None,
            &RegistryTrustPolicy {
                pinned_keys: vec![registry::PinnedVerifyingKey {
                    key_id: parsed_bundle.key_id,
                    verifying_key_hex: sim_outcome.verifying_key_hex,
                }],
                ..RegistryTrustPolicy::default()
            },
        )
        .expect("verified test registry");
        let bundled = registry::bundled_brand_unlock_policies();
        let verified_path_xiaomi = super::assess_with_brands(
            &probe_for("mondrian", "POCO F5 Pro", "Xiaomi", Some("15")).profile,
            &verified_reg,
            &bundled,
        );
        assert_eq!(verified_path_xiaomi.verdict_kind, "NeedsPrerequisite");
        assert_ne!(verified_path_xiaomi.verdict_kind, "Supported");
        assert!(!verified_path_xiaomi.is_guided_flash_eligible());
        let verified_path_samsung_a16 = super::assess_with_brands(
            &probe_for("a55x", "SM-A556E", "samsung", Some("16")).profile,
            &verified_reg,
            &bundled,
        );
        assert_eq!(verified_path_samsung_a16.verdict_kind, "UnlockBlocked");
        assert_ne!(verified_path_samsung_a16.verdict_kind, "Supported");
        assert!(!verified_path_samsung_a16.is_guided_flash_eligible());
    }

    #[test]
    fn signed_bundle_brand_policy_overrides_bundled_fallback_in_oracle_and_plan_preview() {
        use probe::DeviceProfile;
        use registry::{
            BrandPolicyStatus, BrandProvenance, BrandUnlockPolicy, EphemeralSigningKey,
            PinnedVerifyingKey, Registry, RegistryTrustPolicy, SignedRegistryBundle, TrustTier,
        };
        use std::collections::BTreeMap;

        let bundled_count = registry::bundled_brand_unlock_policies().len();
        assert!(bundled_count >= 6);

        let custom_xiaomi = BrandUnlockPolicy {
            format_version: Some("1.0.0".to_string()),
            brand: "Xiaomi".to_string(),
            display_name: "Xiaomi (Signed Override)".to_string(),
            aliases: vec!["Redmi".to_string(), "POCO".to_string()],
            status: BrandPolicyStatus::NeverSupported,
            unlock_method: "vendor_blocked".to_string(),
            summary: "Signed bundle override: Xiaomi policy tightened to NeverSupported."
                .to_string(),
            os_scope: None,
            carrier_restrictions: Vec::new(),
            prerequisites: Vec::new(),
            notes: "Signed bundle precedence check".to_string(),
            provenance: vec![BrandProvenance {
                source_url: "https://trust.mi.com/unlock".to_string(),
                retrieved_at: "2026-12-20".to_string(),
                fact: Some("Signed bundle override".to_string()),
                retrieval_note: None,
            }],
        };
        let custom_fairphone = BrandUnlockPolicy {
            format_version: Some("1.0.0".to_string()),
            brand: "Fairphone".to_string(),
            display_name: "Fairphone".to_string(),
            aliases: Vec::new(),
            status: BrandPolicyStatus::RestrictedApproval,
            unlock_method: "oem_code_portal".to_string(),
            summary: "Signed bundle brand addition requiring portal unlock code.".to_string(),
            os_scope: None,
            carrier_restrictions: Vec::new(),
            prerequisites: vec!["Request Fairphone bootloader unlock code.".to_string()],
            notes: "Added via signed registry bundle".to_string(),
            provenance: vec![BrandProvenance {
                source_url: "https://support.fairphone.com/".to_string(),
                retrieved_at: "2026-12-20".to_string(),
                fact: Some("Fairphone unlock portal".to_string()),
                retrieval_note: None,
            }],
        };

        let signer = EphemeralSigningKey::from_seed([0x31u8; 32]);
        let bundle = SignedRegistryBundle::sign_with_metadata_and_brands(
            "brand-merge-k1",
            "2026-12-01T00:00:00Z",
            1,
            Some("2099-01-01T00:00:00Z".to_string()),
            &[],
            &[custom_xiaomi.clone(), custom_fairphone],
            &signer,
        )
        .expect("signed bundle with brand policies");
        let bundle_json = bundle.to_pretty_json().expect("bundle json");

        let pinned_policy = RegistryTrustPolicy {
            pinned_keys: vec![PinnedVerifyingKey {
                key_id: "brand-merge-k1".to_string(),
                verifying_key_hex: signer.verifying_key().to_hex(),
            }],
            current_time_utc: Some("2026-12-22T00:00:00Z".to_string()),
            ..RegistryTrustPolicy::default()
        };

        let (verified_reg, tier) =
            Registry::from_signed_bundle_with_policy(&bundle_json, None, &pinned_policy)
                .expect("pinned verification succeeds");
        assert_eq!(tier, TrustTier::PinnedProductionKey);

        let merged = super::merge_brand_policies(&verified_reg);
        assert_eq!(merged.len(), bundled_count + 1);
        assert_eq!(merged[0].brand, "Xiaomi");
        assert_eq!(merged[0].status, BrandPolicyStatus::NeverSupported);
        assert_eq!(merged[1].brand, "Fairphone");
        assert_eq!(
            merged
                .iter()
                .filter(|p| p.brand.eq_ignore_ascii_case("xiaomi"))
                .count(),
            1
        );

        let mut props = BTreeMap::new();
        props.insert("ro.product.brand".to_string(), "Xiaomi".to_string());
        props.insert("ro.product.manufacturer".to_string(), "Xiaomi".to_string());
        let xiaomi_profile = DeviceProfile {
            codename: "mondrian".to_string(),
            model: "POCO F5 Pro".to_string(),
            sku: None,
            android_version: Some("15".to_string()),
            security_patch: Some("2026-10-05".to_string()),
            bootloader_unlocked: Some(false),
            battery_percent: Some(85),
            ab_slots: Some(true),
            anti_rollback_index: None,
            transport_mode: TransportMode::UsbAdb,
            properties: props.clone(),
        };

        let dto = super::evaluate_oracle_verdict_with_policy(
            xiaomi_profile.clone(),
            Some(bundle_json.clone()),
            None,
            Some(&pinned_policy),
        )
        .expect("oracle evaluation succeeds");
        assert_eq!(dto.trust_tier, Some(TrustTier::PinnedProductionKey));
        assert_eq!(dto.assessment.verdict_kind, "UnlockBlocked");
        assert!(dto
            .assessment
            .why_summary
            .contains("Signed bundle override"));

        let mut fp_props = BTreeMap::new();
        fp_props.insert("ro.product.brand".to_string(), "Fairphone".to_string());
        let fairphone_profile = DeviceProfile {
            codename: "fp5".to_string(),
            model: "FP5".to_string(),
            sku: None,
            android_version: Some("15".to_string()),
            security_patch: Some("2026-10-05".to_string()),
            bootloader_unlocked: Some(false),
            battery_percent: Some(85),
            ab_slots: Some(true),
            anti_rollback_index: None,
            transport_mode: TransportMode::UsbAdb,
            properties: fp_props,
        };
        let fp_dto = super::evaluate_oracle_verdict_with_policy(
            fairphone_profile,
            Some(bundle_json.clone()),
            None,
            Some(&pinned_policy),
        )
        .expect("fairphone evaluation succeeds");
        assert_eq!(fp_dto.assessment.verdict_kind, "NeedsPrerequisite");
        assert!(fp_dto
            .assessment
            .prerequisites
            .iter()
            .any(|item| item.contains("Fairphone bootloader unlock code")));

        // Production policy (no pinned key) rejects the test key and falls back to bundled Xiaomi policy.
        let unpinned_prod = evaluate_oracle_verdict(xiaomi_profile, Some(bundle_json), None)
            .expect("unpinned bundle fails closed cleanly");
        assert!(unpinned_prod.signature_error.is_some());
        assert_eq!(unpinned_prod.assessment.verdict_kind, "NeedsPrerequisite");
    }

    #[test]
    fn preview_read_only_flash_plan_enforces_r4_s12_s3_and_zero_writes() {
        use probe::DeviceProfile;
        use registry::{
            BootloaderUnlockMethod, DeviceFamily, DeviceRecipe, EphemeralSigningKey,
            HardwareAttestation, PinnedVerifyingKey, RecipeActionKind, RegistryTrustPolicy,
            RomEntry, SignedRegistryBundle, StockPartitionImage, StockRestoreSpec, TrustTier,
            UnlockPolicy, VariantConstraints,
        };
        use std::collections::BTreeMap;

        let rom_sha = "a".repeat(64);
        let stock_sha = "b".repeat(64);

        let build_bundle_for = |att: HardwareAttestation| {
            let recipe = DeviceRecipe {
                format_version: Some("1.0.0".to_string()),
                codename: "bluejay".to_string(),
                models: vec!["Pixel 6a".to_string()],
                skus: vec!["GX7AS".to_string()],
                roms: vec![RomEntry {
                    project: "LineageOS".to_string(),
                    version: "24.0".to_string(),
                    sha256: rom_sha.clone(),
                    min_anti_rollback: Some(1),
                    archive_filename: Some("lineage-24.0-bluejay.zip".to_string()),
                    archive_bytes: Some(1024),
                    boot_partitions: Vec::new(),
                }],
                actions: vec![
                    RecipeActionKind::UnlockGuidance,
                    RecipeActionKind::FlashPartition,
                    RecipeActionKind::VerifyBoot,
                ],
                unlock_policy: UnlockPolicy::Allowed,
                stock_restore: Some(StockRestoreSpec {
                    version: "STOCK-1.0".to_string(),
                    min_anti_rollback: Some(1),
                    archive_sha256: stock_sha.clone(),
                    archive_bytes: 2048,
                    target_slot: Some("a".to_string()),
                    partitions: vec![StockPartitionImage {
                        partition: "boot".to_string(),
                        image_filename: "boot.img".to_string(),
                        sha256: stock_sha.clone(),
                        bytes: 2048,
                        allow_critical_partition: false,
                    }],
                }),
                family: DeviceFamily::Pixel,
                unlock_method: BootloaderUnlockMethod::FastbootFlashingUnlock,
                variant_constraints: VariantConstraints::default(),
                hardware_attestation: att,
            };
            let signer = EphemeralSigningKey::from_seed([0x44u8; 32]);
            let bundle = SignedRegistryBundle::sign_with_metadata(
                "rehearsal-k1",
                "2026-12-01T00:00:00Z",
                1,
                Some("2099-01-01T00:00:00Z".to_string()),
                &[recipe],
                &signer,
            )
            .expect("sign rehearsal bundle")
            .to_pretty_json()
            .expect("serialize bundle");
            let policy = RegistryTrustPolicy {
                pinned_keys: vec![PinnedVerifyingKey {
                    key_id: "rehearsal-k1".to_string(),
                    verifying_key_hex: signer.verifying_key().to_hex(),
                }],
                current_time_utc: Some("2026-12-22T00:00:00Z".to_string()),
                ..RegistryTrustPolicy::default()
            };
            (bundle, signer.verifying_key().to_hex(), policy)
        };

        let profile = DeviceProfile {
            codename: "bluejay".to_string(),
            model: "Pixel 6a".to_string(),
            sku: Some("GX7AS".to_string()),
            android_version: Some("16".to_string()),
            security_patch: Some("2026-11-05".to_string()),
            bootloader_unlocked: Some(true),
            battery_percent: Some(85),
            ab_slots: Some(true),
            anti_rollback_index: Some(2),
            transport_mode: TransportMode::UsbAdb,
            properties: BTreeMap::new(),
        };

        // 1. Tier B (experimental/unattested): rehearsal works with S12 consent, R4 flags production_r4_eligible=false.
        let (tier_b_bundle, tier_b_key, tier_b_policy) =
            build_bundle_for(HardwareAttestation::default());

        let locked_profile = DeviceProfile {
            bootloader_unlocked: Some(false),
            ..profile.clone()
        };
        let locked_refusal = super::preview_read_only_flash_plan_with_policy(
            locked_profile,
            Some(tier_b_bundle.clone()),
            None,
            stock_sha.clone(),
            rom_sha.clone(),
            true,
            Some(&tier_b_policy),
        )
        .expect("locked bootloader fails closed cleanly");
        assert!(locked_refusal.plan.is_none());
        assert_eq!(locked_refusal.assessment.verdict_kind, "NeedsPrerequisite");
        assert_eq!(locked_refusal.device_writes_executed, 0);

        let no_consent = super::preview_read_only_flash_plan_with_policy(
            profile.clone(),
            Some(tier_b_bundle.clone()),
            None,
            stock_sha.clone(),
            rom_sha.clone(),
            false,
            Some(&tier_b_policy),
        )
        .expect("rehearsal preview succeeds");
        assert!(no_consent.plan.is_none());
        assert!(no_consent
            .refusal_reason
            .as_deref()
            .is_some_and(|msg| msg.contains("S12") || msg.contains("consent")));
        assert!(!no_consent.production_r4_eligible);
        assert!(no_consent
            .production_r4_reason
            .as_deref()
            .is_some_and(|msg| msg.contains("R4")));
        assert!(no_consent.read_only_rehearsal);
        assert_eq!(no_consent.device_writes_executed, 0);

        let wrong_rom_sha = super::preview_read_only_flash_plan_with_policy(
            profile.clone(),
            Some(tier_b_bundle.clone()),
            None,
            stock_sha.clone(),
            "c".repeat(64),
            true,
            Some(&tier_b_policy),
        )
        .expect("wrong rom sha fails closed cleanly");
        assert!(wrong_rom_sha.plan.is_none());
        assert!(wrong_rom_sha
            .refusal_reason
            .as_deref()
            .is_some_and(|msg| msg.contains("not listed")));
        assert_eq!(wrong_rom_sha.device_writes_executed, 0);

        let low_battery_profile = DeviceProfile {
            battery_percent: Some(40),
            ..profile.clone()
        };
        let low_battery = super::preview_read_only_flash_plan_with_policy(
            low_battery_profile,
            Some(tier_b_bundle.clone()),
            None,
            stock_sha.clone(),
            rom_sha.clone(),
            true,
            Some(&tier_b_policy),
        )
        .expect("low battery fails closed cleanly");
        assert!(low_battery.plan.is_none());
        assert_eq!(low_battery.assessment.verdict_kind, "NeedsPrerequisite");
        assert_eq!(low_battery.device_writes_executed, 0);

        let tier_b_ok = super::preview_read_only_flash_plan_with_policy(
            profile.clone(),
            Some(tier_b_bundle.clone()),
            None,
            stock_sha.clone(),
            rom_sha.clone(),
            true,
            Some(&tier_b_policy),
        )
        .expect("tier b rehearsal succeeds");
        assert_eq!(tier_b_ok.trust_tier, Some(TrustTier::PinnedProductionKey));
        assert!(tier_b_ok.plan.is_some());
        assert_eq!(tier_b_ok.plan.as_ref().map(|p| p.steps.len()), Some(4));
        assert!(tier_b_ok.refusal_reason.is_none());
        assert!(!tier_b_ok.production_r4_eligible);
        assert!(tier_b_ok
            .production_r4_reason
            .as_deref()
            .is_some_and(|msg| msg.contains("R4")));
        assert!(tier_b_ok.read_only_rehearsal);
        assert_eq!(tier_b_ok.device_writes_executed, 0);

        // 2. Tier A attested recipe passes both rehearsal AND R4 production eligibility.
        let (tier_a_bundle, _tier_a_key, tier_a_policy) = build_bundle_for(HardwareAttestation {
            experimental: false,
            hardware_attested: true,
            tested_units: 2,
            notes: "2 physical units verified".to_string(),
        });
        let tier_a_ok = super::preview_read_only_flash_plan_with_policy(
            profile.clone(),
            Some(tier_a_bundle),
            None,
            stock_sha.clone(),
            rom_sha.clone(),
            true,
            Some(&tier_a_policy),
        )
        .expect("tier a rehearsal succeeds");
        assert!(tier_a_ok.plan.is_some());
        assert!(tier_a_ok.production_r4_eligible);
        assert!(tier_a_ok.production_r4_reason.is_none());
        assert_eq!(tier_a_ok.device_writes_executed, 0);

        // 3. Unpinned / custom key / untrusted bundle never builds a plan (S3 / R1 fail-closed).
        let prod_rejected = super::preview_read_only_flash_plan(
            profile,
            Some(tier_b_bundle),
            Some(tier_b_key),
            stock_sha,
            rom_sha,
            true,
        )
        .expect("untrusted bundle returns refused preview dto");
        assert!(prod_rejected.plan.is_none());
        assert!(prod_rejected.refusal_reason.is_some());
        assert!(!prod_rejected.production_r4_eligible);
        assert_eq!(prod_rejected.device_writes_executed, 0);
    }

    #[test]
    fn vault_media_backup_verify_and_test_flash_restore_roundtrip_and_tamper_rejection() {
        use std::collections::BTreeMap;
        use std::sync::{Arc, Mutex};
        use transport::TransportProgram;
        use vault::{Sha256, BACKUP_LIMITATION_NOTICE};

        // 1. ReadOnlyBackupTransport refuses every non-read-only command before executing.
        let ro_transport = super::ReadOnlyBackupTransport::new(UsbDiscoveryAndScanMock {
            adb_devices_stdout: String::new(),
            disconnect_on_battery: false,
            commands: Arc::new(Mutex::new(Vec::new())),
        });
        let push_spec =
            CommandSpec::adb_push(None, "/tmp/photo.jpg", "/sdcard/DCIM/photo.jpg").expect("push");
        assert!(matches!(
            ro_transport.execute(&push_spec),
            Err(TransportError::WriteCommandBlocked(_))
        ));
        let flash_spec =
            CommandSpec::fastboot_flash_image(None, "boot", "/tmp/boot.img", false).expect("flash");
        assert!(matches!(
            ro_transport.execute(&flash_spec),
            Err(TransportError::WriteCommandBlocked(_))
        ));

        // 2. Folder validation & deduplication fail closed on unknown or empty lists.
        assert_eq!(
            super::resolve_media_folders(None).expect("default folders"),
            vec![
                "DCIM".to_string(),
                "Pictures".to_string(),
                "Documents".to_string(),
                "Download".to_string(),
            ]
        );
        assert_eq!(
            super::resolve_media_folders(Some(vec![
                "DCIM".to_string(),
                "DCIM".to_string(),
                "Download".to_string(),
            ]))
            .expect("dedup folders"),
            vec!["DCIM".to_string(), "Download".to_string()]
        );
        assert!(super::resolve_media_folders(Some(Vec::new())).is_err());
        assert!(super::resolve_media_folders(Some(vec!["Android".to_string()])).is_err());
        assert!(super::resolve_media_folders(Some(vec!["../etc".to_string()])).is_err());

        // 3. Path validation rejects empty, relative, traversal, and symlink escape.
        let base_dir = std::env::temp_dir().join(format!("rp-vault-live-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base_dir);
        std::fs::create_dir_all(&base_dir).expect("create base temp dir");
        assert!(super::validate_vault_root_dir("", false).is_err());
        assert!(super::validate_vault_root_dir("relative/backup", false).is_err());
        assert!(super::validate_vault_root_dir("/tmp/../escape", false).is_err());

        #[cfg(unix)]
        {
            let real_dir = base_dir.join("real_target");
            let sym_dir = base_dir.join("sym_escape");
            std::fs::create_dir_all(&real_dir).expect("real dir");
            std::os::unix::fs::symlink(&real_dir, &sym_dir).expect("symlink");
            assert!(
                super::validate_vault_root_dir(sym_dir.to_str().expect("utf8"), false).is_err()
            );
            assert!(super::validate_vault_root_dir(
                sym_dir.join("nested").to_str().expect("utf8"),
                false
            )
            .is_err());
        }

        // 4. Mock phone storage supporting adb pull & adb push + readback verification.
        struct MockPhoneMediaTransport {
            phone_files: Mutex<BTreeMap<String, Vec<u8>>>,
            absent_folders: Vec<String>,
            commands_log: Mutex<Vec<CommandSpec>>,
            corrupt_readback_rel: Mutex<Option<String>>,
        }

        impl Transport for MockPhoneMediaTransport {
            fn execute(&self, spec: &CommandSpec) -> Result<CommandOutput, TransportError> {
                self.commands_log.lock().expect("lock").push(spec.clone());
                let refs: Vec<&str> = spec.args().iter().map(String::as_str).collect();
                let (action_slice, offset) = if refs.first().copied() == Some("-s") {
                    (&refs[2..], 2usize)
                } else {
                    (refs.as_slice(), 0usize)
                };
                match (spec.program(), action_slice) {
                    (TransportProgram::Adb, ["pull", remote, local]) => {
                        let _ = offset;
                        assert!(spec.is_read_only());
                        let rel = remote.strip_prefix("/sdcard/").expect("under /sdcard/");
                        if self.absent_folders.iter().any(|f| f == rel) {
                            return Err(TransportError::NonZeroExit {
                                program: "adb".to_string(),
                                code: 1,
                                stderr: format!(
                                    "adb: error: remote object '{remote}' does not exist"
                                ),
                            });
                        }
                        let store = self.phone_files.lock().expect("lock");
                        if let Some(exact_bytes) = store.get(rel) {
                            let local_path = std::path::Path::new(local);
                            if let Some(parent) = local_path.parent() {
                                std::fs::create_dir_all(parent).expect("create pull parent");
                            }
                            let mut to_write = exact_bytes.clone();
                            if self.corrupt_readback_rel.lock().expect("lock").as_deref()
                                == Some(rel)
                            {
                                to_write[0] ^= 0xff;
                            }
                            std::fs::write(local_path, to_write).expect("write pulled file");
                            return Ok(CommandOutput {
                                status_code: 0,
                                stdout: "1 file pulled.".to_string(),
                                stderr: String::new(),
                            });
                        }
                        let prefix = format!("{rel}/");
                        let local_root = std::path::Path::new(local);
                        std::fs::create_dir_all(local_root).expect("create folder dir");
                        for (file_rel, bytes) in store.iter() {
                            if let Some(sub) = file_rel.strip_prefix(&prefix) {
                                let dest = local_root.join(sub);
                                if let Some(parent) = dest.parent() {
                                    std::fs::create_dir_all(parent).expect("parent");
                                }
                                std::fs::write(dest, bytes).expect("write file");
                            }
                        }
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: "pulled".to_string(),
                            stderr: String::new(),
                        })
                    }
                    (TransportProgram::Adb, ["push", local, remote]) => {
                        assert!(!spec.is_read_only());
                        let rel = remote
                            .strip_prefix("/sdcard/")
                            .expect("under /sdcard/")
                            .to_string();
                        let bytes = std::fs::read(local).expect("read pushed file");
                        self.phone_files.lock().expect("lock").insert(rel, bytes);
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: "1 file pushed.".to_string(),
                            stderr: String::new(),
                        })
                    }
                    _ => Err(TransportError::WriteCommandBlocked(
                        "unexpected mock command".to_string(),
                    )),
                }
            }
        }

        let mut initial_phone_files = BTreeMap::new();
        let photo_bytes = b"JPEG_MEDIA_BYTES_001".to_vec();
        let pdf_bytes = b"DOWNLOAD_PDF_BYTES_002".to_vec();
        initial_phone_files.insert("DCIM/Camera/IMG_001.jpg".to_string(), photo_bytes.clone());
        initial_phone_files.insert("Download/notes.pdf".to_string(), pdf_bytes.clone());

        let mock_phone = MockPhoneMediaTransport {
            phone_files: Mutex::new(initial_phone_files),
            absent_folders: vec!["Pictures".to_string()],
            commands_log: Mutex::new(Vec::new()),
            corrupt_readback_rel: Mutex::new(None),
        };
        let vault_dir = base_dir.join("vault_backup");
        let vault_dir_str = vault_dir.to_str().expect("utf8 path").to_string();

        // Wrap mock in ReadOnlyBackupTransport to prove backup executes ONLY read-only pulls!
        let ro_wrapped = super::ReadOnlyBackupTransport::new(mock_phone);
        let backup_res = super::backup_device_media_with_transport(
            Some("USBVAULT01"),
            &vault_dir_str,
            None,
            &ro_wrapped,
        )
        .expect("read-only media backup succeeds");
        assert_eq!(backup_res.device_writes_executed, 0);
        assert_eq!(backup_res.file_count, 2);
        assert_eq!(
            backup_res.total_bytes,
            (photo_bytes.len() + pdf_bytes.len()) as u64
        );
        assert!(!backup_res.manifest.includes_app_data);
        assert_eq!(backup_res.limitation_notice, BACKUP_LIMITATION_NOTICE);
        assert_eq!(
            backup_res.folders_absent_on_device,
            vec!["Pictures".to_string()]
        );
        assert!(ro_wrapped
            .inner
            .commands_log
            .lock()
            .expect("lock")
            .iter()
            .all(CommandSpec::is_read_only));

        // 5. Local manifest verification passes, and tampering rejects fail-closed.
        let verified =
            super::verify_local_backup_manifest_core(&vault_dir_str).expect("verify returns dto");
        assert!(verified.verified);
        assert_eq!(verified.file_count, 2);

        // Simulate wipe of phone before restore, then test-flash restore + readback verification.
        ro_wrapped.inner.phone_files.lock().expect("lock").clear();
        let restored = super::restore_device_media_with_transport(
            Some("USBVAULT01"),
            &vault_dir_str,
            &ro_wrapped.inner,
        )
        .expect("test-flash restore succeeds with readback verification");
        assert_eq!(restored.restored_files_count, 2);
        assert_eq!(restored.limitation_notice, BACKUP_LIMITATION_NOTICE);
        assert_eq!(
            ro_wrapped
                .inner
                .phone_files
                .lock()
                .expect("lock")
                .get("DCIM/Camera/IMG_001.jpg"),
            Some(&photo_bytes)
        );

        // Corrupted readback fails closed!
        *ro_wrapped.inner.corrupt_readback_rel.lock().expect("lock") =
            Some("DCIM/Camera/IMG_001.jpg".to_string());
        assert!(super::restore_device_media_with_transport(
            Some("USBVAULT01"),
            &vault_dir_str,
            &ro_wrapped.inner
        )
        .is_err());
        *ro_wrapped.inner.corrupt_readback_rel.lock().expect("lock") = None;

        // Tamper local backed-up file -> both verify_local_backup_manifest and restore fail closed!
        let backed_up_file = vault_dir.join("files/DCIM/Camera/IMG_001.jpg");
        std::fs::write(&backed_up_file, b"TAMPERED_BYTES_00001").expect("tamper file");
        let tampered_verify = super::verify_local_backup_manifest_core(&vault_dir_str)
            .expect("tamper returns fail-closed verify dto");
        assert!(!tampered_verify.verified);
        assert_ne!(
            Sha256::digest_hex(b"TAMPERED_BYTES_00001"),
            Sha256::digest_hex(&photo_bytes)
        );
        assert!(super::restore_device_media_with_transport(
            Some("USBVAULT01"),
            &vault_dir_str,
            &ro_wrapped.inner
        )
        .is_err());

        let _ = std::fs::remove_dir_all(&base_dir);
    }
}
