use crate::first_flight::{
    find_usb_adb_device, find_usb_adb_target, is_first_flight_step_interrupt_safe,
    validate_expert_lane_prerequisites, FamilyInstallAdapter,
};
use crate::lifeline::{
    execute_lifeline_restore, LifelineOutcome, LifelineRestoreConfig, LIFELINE_MIN_BATTERY_PERCENT,
};
use crate::{
    format_vault_error_without_host_paths, record_phase, sync_parent_dir, temp_journal_path,
    ExecutionJournal, ExecutorError, JournalContext, StepPhase,
};
use inspect::{InspectionReport, TrustLevel, L1_EXPERT_WARNING};
use planner::EXPERT_LANE_CONFIRMATION_PHRASE;
use probe::{
    redact_target, scan_read_only_for, DeviceConnectionState, DeviceProfile, FastbootProbeReport,
    TransportMode,
};
use registry::{BootloaderUnlockMethod, Registry, SignatureStatus, StockRestoreSpec, UnlockPolicy};
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use transport::{
    check_host_disk_space, CommandSpec, HostDiskCheck, HostEnvironmentProvider, HostWakeGuard,
    HostWakeStatus, Transport, TransportAction, TransportError, TransportProgram,
};
use vault::{open_verified_for_flash, stage_verified_file_for_flash};

/// Required consecutive physical restores before Expert Lane unlocks per `docs/archive/next/05_REAL_FLASH.md`.
pub const STEP5_REQUIRED_STOCK_RESTORES: u8 = 5;
const MAX_PROGRESS_LEDGER_BYTES: u64 = 1024 * 1024;

/// Supported Step 5 execution workflows (`docs/archive/next/05_REAL_FLASH.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step5Operation {
    RestoreToStock,
    GuidedInstall,
    ExpertLaneL1,
}

/// Single boolean check inside [`Step5PreflightReport`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step5PreflightCheckItem {
    pub id: String,
    pub label: String,
    pub passed: bool,
    pub detail: String,
}

/// Complete 8-item preflight verdict matching `docs/archive/next/05_REAL_FLASH.md`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step5PreflightReport {
    pub operation: Step5Operation,
    pub all_passed: bool,
    pub checks: Vec<Step5PreflightCheckItem>,
    pub host_disk: HostDiskCheck,
    pub host_wake: HostWakeStatus,
    pub safe_interrupt_steps: Vec<String>,
}

/// Explicit inputs evaluated server-side before Step 5 dry-run or live execution.
#[derive(Debug, Clone)]
pub struct Step5PreflightInput {
    pub operation: Step5Operation,
    pub expected_codename: String,
    pub expected_model: String,
    pub expected_sku: Option<String>,
    pub android_profile: Option<DeviceProfile>,
    pub fastboot_probe: Option<FastbootProbeReport>,
    pub inspection_report: Option<InspectionReport>,
    pub stock_dir: PathBuf,
    pub rom_path: Option<PathBuf>,
    pub rom_project: Option<String>,
    pub rom_version: Option<String>,
    pub erasure_consent_granted: bool,
    pub typed_expert_confirmation: Option<String>,
    pub requested_expert_partitions: Vec<String>,
}

/// Single planned device command emitted cleanly by [`preview_step5_commands`] without executing writes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step5DryRunCommandPreview {
    pub step_id: String,
    pub interrupt_safe: bool,
    pub destructive: bool,
    pub program: String,
    pub redacted_args: Vec<String>,
    pub reason: String,
}

/// Full zero-write dry-run preview covering preflight + ordered commands + validation journal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step5DryRunPlanReport {
    pub preflight: Step5PreflightReport,
    pub commands_planned: Vec<Step5DryRunCommandPreview>,
    pub zero_writes_executed: bool,
    pub dry_run_journal: ExecutionJournal,
}

/// Persisted progress tracker for Step 5 physical milestones (`5/5` restores, `20/20` installs, safe interrupts).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Step5ProgressLedger {
    pub stock_restores_completed: u8,
    pub guided_installs_completed: u8,
    pub expert_installs_completed: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_operation: Option<Step5Operation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_journal_file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_interrupted_step: Option<String>,
    #[serde(default)]
    pub last_interrupt_safe: bool,
}

impl Step5ProgressLedger {
    pub fn stock_streak_satisfied(&self) -> bool {
        self.stock_restores_completed >= STEP5_REQUIRED_STOCK_RESTORES
    }

    pub fn expert_lane_unlocked(&self) -> bool {
        self.stock_streak_satisfied() && self.guided_installs_completed >= 1
    }

    pub fn save_atomic(&self, path: &Path) -> Result<(), ExecutorError> {
        match fs::symlink_metadata(path) {
            Ok(meta) => {
                if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                    return Err(ExecutorError::UnsafeJournalFile(path.display().to_string()));
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(ExecutorError::JournalIo(err)),
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp_path = temp_journal_path(path);
        let json = serde_json::to_string_pretty(self)?;
        let write_result: Result<(), ExecutorError> = (|| {
            let mut opts = OpenOptions::new();
            opts.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                opts.mode(0o600);
            }
            let mut file = opts.open(&tmp_path)?;
            file.write_all(json.as_bytes())?;
            file.sync_all()?;
            Ok(())
        })();
        if let Err(err) = write_result {
            let _ = fs::remove_file(&tmp_path);
            return Err(err);
        }
        fs::rename(&tmp_path, path)?;
        sync_parent_dir(path);
        Ok(())
    }

    pub fn load_from_path(path: &Path) -> Result<Self, ExecutorError> {
        match fs::symlink_metadata(path) {
            Ok(link_meta) => {
                if link_meta.file_type().is_symlink() || !link_meta.file_type().is_file() {
                    return Err(ExecutorError::UnsafeJournalFile(path.display().to_string()));
                }
                let file = File::open(path)?;
                let open_meta = file.metadata()?;
                if !open_meta.file_type().is_file() || open_meta.len() > MAX_PROGRESS_LEDGER_BYTES {
                    return Err(ExecutorError::UnsafeJournalFile(path.display().to_string()));
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    if link_meta.dev() != open_meta.dev() || link_meta.ino() != open_meta.ino() {
                        return Err(ExecutorError::UnsafeJournalFile(path.display().to_string()));
                    }
                }
                let mut raw = String::new();
                file.take(MAX_PROGRESS_LEDGER_BYTES + 1)
                    .read_to_string(&mut raw)?;
                if raw.len() as u64 > MAX_PROGRESS_LEDGER_BYTES {
                    return Err(ExecutorError::UnsafeJournalFile(path.display().to_string()));
                }
                Ok(serde_json::from_str(&raw)?)
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(err) => Err(ExecutorError::JournalIo(err)),
        }
    }
}

/// Evaluates all 8 Step 5 preflight conditions cleanly (`docs/archive/next/05_REAL_FLASH.md`).
pub fn evaluate_step5_preflight(
    registry: &Registry,
    input: &Step5PreflightInput,
    host_env: &dyn HostEnvironmentProvider,
) -> (Step5PreflightReport, Option<HostWakeGuard>) {
    let mut checks = Vec::with_capacity(8);

    let verified_recipe = if registry.signature_status() == SignatureStatus::Verified {
        registry.find_matching(
            &input.expected_codename,
            &input.expected_model,
            input.expected_sku.as_deref(),
        )
    } else {
        None
    };

    // 1. Identity matches in Android and Fastboot (S1, S2).
    let identity_item = evaluate_identity_check(input);
    checks.push(identity_item);

    // 2. Battery >= 60% (S5).
    let battery_item = evaluate_battery_check(input.android_profile.as_ref());
    checks.push(battery_item);

    // 3. Anti-rollback known and checked against recipe (S6).
    let arb_item = evaluate_arb_check(input, verified_recipe);
    checks.push(arb_item);

    // 4. Stock restore image(s) verified on disk via SHA-256 (S4).
    let (stock_ok, stock_bytes, stock_detail) = verify_stock_images_preflight(
        &input.stock_dir,
        verified_recipe.and_then(|r| r.stock_restore.as_ref()),
    );
    checks.push(Step5PreflightCheckItem {
        id: "stock_restore_verified".to_string(),
        label: "Verified Stock Restore on Disk (S4)".to_string(),
        passed: stock_ok,
        detail: stock_detail,
    });

    // 5. ROM L2/L3 (or guarded Expert L1) check (S3, D-011).
    let (rom_item, rom_bytes) = evaluate_rom_trust_preflight(
        input,
        verified_recipe.and_then(|r| r.stock_restore.as_ref()),
    );
    checks.push(rom_item);

    // 6. Host will not sleep.
    let (host_wake, wake_guard) = host_env.acquire_sleep_inhibitor();
    checks.push(Step5PreflightCheckItem {
        id: "host_sleep_guard".to_string(),
        label: "Host Will Not Sleep".to_string(),
        passed: host_wake.sleep_guarded,
        detail: host_wake.detail.clone(),
    });

    // 7. Host disk space sufficient for stock + ROM images + staging headroom.
    let total_needed_bytes = stock_bytes.saturating_add(rom_bytes);
    let host_disk = check_host_disk_space(
        host_env,
        &input.stock_dir,
        "stock/staging dir",
        total_needed_bytes,
    );
    checks.push(Step5PreflightCheckItem {
        id: "host_disk_space".to_string(),
        label: "Host Disk Space".to_string(),
        passed: host_disk.sufficient,
        detail: host_disk.detail.clone(),
    });

    // 8. S12 consent recorded.
    checks.push(Step5PreflightCheckItem {
        id: "consent_recorded".to_string(),
        label: "S12 Erasure Consent".to_string(),
        passed: input.erasure_consent_granted,
        detail: if input.erasure_consent_granted {
            "Plain-language data erasure consent recorded.".to_string()
        } else {
            "Explicit S12 data erasure consent has not been granted yet.".to_string()
        },
    });

    let all_passed = checks.iter().all(|c| c.passed);
    let report = Step5PreflightReport {
        operation: input.operation,
        all_passed,
        checks,
        host_disk,
        host_wake,
        safe_interrupt_steps: safe_interrupt_steps_for(input.operation),
    };
    (report, wake_guard)
}

fn safe_interrupt_steps_for(operation: Step5Operation) -> Vec<String> {
    match operation {
        Step5Operation::RestoreToStock => vec![
            "lifeline-verify-stock".to_string(),
            "lifeline-fastboot-preflight".to_string(),
            "lifeline-reboot-system".to_string(),
            "lifeline-verify-boot".to_string(),
        ],
        Step5Operation::GuidedInstall => [
            "first-flight-verify-stock",
            "first-flight-verify-rom",
            "first-flight-verify-rom-boots",
            "first-flight-reboot-system",
            "first-flight-verify-boot",
        ]
        .into_iter()
        .filter(|id| is_first_flight_step_interrupt_safe(id))
        .map(str::to_string)
        .collect(),
        Step5Operation::ExpertLaneL1 => vec![
            "expert-verify-stock".to_string(),
            "expert-verify-rom-stage".to_string(),
            "expert-reboot-system".to_string(),
            "expert-verify-boot".to_string(),
        ],
    }
}

fn evaluate_identity_check(input: &Step5PreflightInput) -> Step5PreflightCheckItem {
    let Some(android) = &input.android_profile else {
        return Step5PreflightCheckItem {
            id: "identity_match".to_string(),
            label: "Android & Fastboot Identity Match (S2)".to_string(),
            passed: false,
            detail: "USB Android scan profile missing; scan connected USB Android state first."
                .to_string(),
        };
    };
    let Some(fb) = &input.fastboot_probe else {
        return Step5PreflightCheckItem {
            id: "identity_match".to_string(),
            label: "Android & Fastboot Identity Match (S2)".to_string(),
            passed: false,
            detail: "USB fastboot probe missing; inspect bootloader fastboot state over USB."
                .to_string(),
        };
    };
    let android_ok = android.codename.trim() == input.expected_codename.trim()
        && android.model.trim() == input.expected_model.trim()
        && input
            .expected_sku
            .as_deref()
            .is_none_or(|sku| android.sku.as_deref() == Some(sku));
    let fb_ok = fb.codename.trim() == input.expected_codename.trim()
        && !fb.is_userspace
        && input
            .expected_sku
            .as_deref()
            .is_none_or(|sku| fb.sku.as_deref() == Some(sku));

    if android_ok && fb_ok {
        Step5PreflightCheckItem {
            id: "identity_match".to_string(),
            label: "Android & Fastboot Identity Match (S2)".to_string(),
            passed: true,
            detail: format!(
                "Android ('{}' / '{}') and Fastboot ('{}') match cleanly.",
                android.codename, android.model, fb.codename
            ),
        }
    } else {
        Step5PreflightCheckItem {
            id: "identity_match".to_string(),
            label: "Android & Fastboot Identity Match (S2)".to_string(),
            passed: false,
            detail: format!(
                "Identity mismatch or fastbootd mode (android='{}', fastboot='{}', userspace={}).",
                android.codename, fb.codename, fb.is_userspace
            ),
        }
    }
}

fn evaluate_battery_check(android: Option<&DeviceProfile>) -> Step5PreflightCheckItem {
    match android.and_then(|p| p.battery_percent) {
        Some(pct) if pct >= LIFELINE_MIN_BATTERY_PERCENT => Step5PreflightCheckItem {
            id: "battery_level".to_string(),
            label: "Battery >= 60% (S5)".to_string(),
            passed: true,
            detail: format!("Battery at {pct}% (>= {LIFELINE_MIN_BATTERY_PERCENT}%)."),
        },
        Some(pct) => Step5PreflightCheckItem {
            id: "battery_level".to_string(),
            label: "Battery >= 60% (S5)".to_string(),
            passed: false,
            detail: format!("Battery is {pct}%; charge to >= {LIFELINE_MIN_BATTERY_PERCENT}%."),
        },
        None => Step5PreflightCheckItem {
            id: "battery_level".to_string(),
            label: "Battery >= 60% (S5)".to_string(),
            passed: false,
            detail: "Battery percentage unknown; capture USB ADB scan while battery is >= 60%."
                .to_string(),
        },
    }
}

fn evaluate_arb_check(
    input: &Step5PreflightInput,
    recipe: Option<&registry::DeviceRecipe>,
) -> Step5PreflightCheckItem {
    let Some(fb) = &input.fastboot_probe else {
        return Step5PreflightCheckItem {
            id: "anti_rollback_known".to_string(),
            label: "Anti-Rollback Known (S6)".to_string(),
            passed: false,
            detail: "Fastboot probe unavailable; anti-rollback index unknown.".to_string(),
        };
    };
    let Some(dev_arb) = fb.anti_rollback_index else {
        return Step5PreflightCheckItem {
            id: "anti_rollback_known".to_string(),
            label: "Anti-Rollback Known (S6)".to_string(),
            passed: false,
            detail: "Device did not report fastboot anti-rollback index; failing closed (S1, S6)."
                .to_string(),
        };
    };
    if let Some(stock_arb) = recipe
        .and_then(|r| r.stock_restore.as_ref())
        .and_then(|s| s.min_anti_rollback)
    {
        if dev_arb > stock_arb {
            return Step5PreflightCheckItem {
                id: "anti_rollback_known".to_string(),
                label: "Anti-Rollback Known (S6)".to_string(),
                passed: false,
                detail: format!(
                    "Device ARB ({dev_arb}) exceeds verified stock restore ceiling ({stock_arb}); S4/S6 blocked."
                ),
            };
        }
    }
    if input.operation == Step5Operation::GuidedInstall {
        if let Some(rom_min) = recipe
            .and_then(|r| {
                r.roms.iter().find(|entry| {
                    input.rom_project.as_deref() == Some(entry.project.as_str())
                        && input.rom_version.as_deref() == Some(entry.version.as_str())
                })
            })
            .and_then(|entry| entry.min_anti_rollback)
        {
            if dev_arb < rom_min {
                return Step5PreflightCheckItem {
                    id: "anti_rollback_known".to_string(),
                    label: "Anti-Rollback Known (S6)".to_string(),
                    passed: false,
                    detail: format!(
                        "Device ARB ({dev_arb}) is below selected ROM floor ({rom_min}) (S6)."
                    ),
                };
            }
        }
    }
    Step5PreflightCheckItem {
        id: "anti_rollback_known".to_string(),
        label: "Anti-Rollback Known (S6)".to_string(),
        passed: true,
        detail: format!("Verified fastboot anti-rollback index = {dev_arb}."),
    }
}

fn verify_stock_images_preflight(
    stock_dir: &Path,
    stock_spec: Option<&StockRestoreSpec>,
) -> (bool, u64, String) {
    let Some(spec) = stock_spec else {
        return (
            false,
            0,
            "No signed recipe with verified stock_restore specification (S1, S4).".to_string(),
        );
    };
    if let Err(err) = spec.validate() {
        return (false, 0, format!("Invalid stock_restore spec: {err}"));
    }
    let mut total_bytes = 0u64;
    for part in &spec.partitions {
        let p = stock_dir.join(&part.image_filename);
        if let Err(err) = open_verified_for_flash(&p, &part.sha256, Some(part.bytes)) {
            return (
                false,
                total_bytes,
                format!(
                    "Stock partition '{}' check failed: {}",
                    part.partition,
                    format_vault_error_without_host_paths(&err)
                ),
            );
        }
        total_bytes = total_bytes.saturating_add(part.bytes);
    }
    (
        true,
        total_bytes,
        format!(
            "All {} stock partition image(s) verified by SHA-256 on disk.",
            spec.partitions.len()
        ),
    )
}

fn evaluate_rom_trust_preflight(
    input: &Step5PreflightInput,
    stock_spec: Option<&StockRestoreSpec>,
) -> (Step5PreflightCheckItem, u64) {
    match input.operation {
        Step5Operation::RestoreToStock => (
            Step5PreflightCheckItem {
                id: "rom_trust_gate".to_string(),
                label: "Artifact Trust Gate (S3, D-011)".to_string(),
                passed: stock_spec.is_some(),
                detail: if stock_spec.is_some() {
                    "Stock restore mode requires signed stock_restore bundle (custom ROM not used)."
                        .to_string()
                } else {
                    "Verified signed stock_restore spec missing.".to_string()
                },
            },
            0,
        ),
        Step5Operation::GuidedInstall => match &input.inspection_report {
            Some(rep)
                if matches!(
                    rep.trust_level,
                    TrustLevel::L3Verified | TrustLevel::L2SourceMatched
                ) && rep.may_flash_guided =>
            {
                (
                    Step5PreflightCheckItem {
                        id: "rom_trust_gate".to_string(),
                        label: "Artifact Trust Gate (S3, D-011)".to_string(),
                        passed: true,
                        detail: format!("Guided lane authorized: {}.", rep.trust_label),
                    },
                    rep.staged_bytes,
                )
            }
            Some(rep) => (
                Step5PreflightCheckItem {
                    id: "rom_trust_gate".to_string(),
                    label: "Artifact Trust Gate (S3, D-011)".to_string(),
                    passed: false,
                    detail: format!(
                        "Artifact '{}' cannot enter guided install (requires L2 or L3).",
                        rep.trust_label
                    ),
                },
                rep.staged_bytes,
            ),
            None => (
                Step5PreflightCheckItem {
                    id: "rom_trust_gate".to_string(),
                    label: "Artifact Trust Gate (S3, D-011)".to_string(),
                    passed: false,
                    detail: "Run Step 3 Drop & Check to verify L2/L3 trust before guided install."
                        .to_string(),
                },
                0,
            ),
        },
        Step5Operation::ExpertLaneL1 => {
            let Some(rep) = &input.inspection_report else {
                return (
                    Step5PreflightCheckItem {
                        id: "rom_trust_gate".to_string(),
                        label: "Expert Lane Trust Gate (L1, D-011)".to_string(),
                        passed: false,
                        detail: "Run Step 3 Drop & Check on the L1 artifact first.".to_string(),
                    },
                    0,
                );
            };
            let Some(profile) = &input.android_profile else {
                return (
                    Step5PreflightCheckItem {
                        id: "rom_trust_gate".to_string(),
                        label: "Expert Lane Trust Gate (L1, D-011)".to_string(),
                        passed: false,
                        detail: "Device profile required to check bootloader unlock state."
                            .to_string(),
                    },
                    rep.staged_bytes,
                );
            };
            let Some(spec) = stock_spec else {
                return (
                    Step5PreflightCheckItem {
                        id: "rom_trust_gate".to_string(),
                        label: "Expert Lane Trust Gate (L1, D-011)".to_string(),
                        passed: false,
                        detail:
                            "Verified stock restore specification required for Expert lane (S4)."
                                .to_string(),
                    },
                    rep.staged_bytes,
                );
            };
            let typed = input
                .typed_expert_confirmation
                .as_deref()
                .unwrap_or_default();
            match validate_expert_lane_prerequisites(
                profile,
                &input.stock_dir,
                spec,
                rep,
                typed,
                &input.requested_expert_partitions,
            ) {
                Ok(()) => (
                    Step5PreflightCheckItem {
                        id: "rom_trust_gate".to_string(),
                        label: "Expert Lane Trust Gate (L1, D-011)".to_string(),
                        passed: true,
                        detail: format!(
                            "Expert lane L1 prerequisites verified: {L1_EXPERT_WARNING}"
                        ),
                    },
                    rep.staged_bytes,
                ),
                Err(reason) => (
                    Step5PreflightCheckItem {
                        id: "rom_trust_gate".to_string(),
                        label: "Expert Lane Trust Gate (L1, D-011)".to_string(),
                        passed: false,
                        detail: reason,
                    },
                    rep.staged_bytes,
                ),
            }
        }
    }
}

/// Rejects resuming an interrupted run if failure occurred outside recipe `interrupt_safe` points.
pub fn check_journal_resume_safety(
    journal: &ExecutionJournal,
    safe_steps: &[&str],
) -> Result<(), String> {
    let Some(last) = journal.entries.last() else {
        return Ok(());
    };
    if last.phase == StepPhase::DryRunValidated {
        return Err("Dry-run validation journals are never resumable (P0-3).".to_string());
    }
    if last.phase == StepPhase::Recovered {
        return Err("Prior run already recovered to stock; start a clean session.".to_string());
    }
    if matches!(
        last.phase,
        StepPhase::PreLogged | StepPhase::Applied | StepPhase::Failed
    ) && !safe_steps.contains(&last.step_id.as_str())
    {
        return Err(format!(
            "Step '{}' was interrupted or failed in a non-interrupt-safe write phase ({:?}); run Lifeline stock restore instead.",
            last.step_id, last.phase
        ));
    }
    Ok(())
}

/// Generates a zero-write Step 5 command-plan preview (`05_REAL_FLASH.md` Build Order #2).
///
/// Uses [`DryRunRecordingTransport`] strictly for command specification formatting so no write,
/// unlock, erase, sideload, or reboot command is ever executed on any device.
pub fn preview_step5_commands(
    registry: &Registry,
    input: &Step5PreflightInput,
    target_override: Option<&str>,
    unlock_method: BootloaderUnlockMethod,
    host_env: &dyn HostEnvironmentProvider,
) -> Result<Step5DryRunPlanReport, ExecutorError> {
    let (preflight, wake_guard) = evaluate_step5_preflight(registry, input, host_env);
    drop(wake_guard);

    let verified_recipe = (registry.signature_status() == SignatureStatus::Verified)
        .then(|| {
            registry.find_matching(
                &input.expected_codename,
                &input.expected_model,
                input.expected_sku.as_deref(),
            )
        })
        .flatten();

    let target = target_override
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("DRYRUN_TARGET");

    let mut commands = Vec::new();
    let mut journal_entries = Vec::new();

    match input.operation {
        Step5Operation::RestoreToStock => {
            if let Some(stock) = verified_recipe.and_then(|r| r.stock_restore.as_ref()) {
                for part in &stock.partitions {
                    let img_path = input.stock_dir.join(&part.image_filename);
                    let path_str = img_path.to_str().unwrap_or("stock.img");
                    let spec = if part.partition == "vbmeta"
                        || part.partition.starts_with("vbmeta_")
                    {
                        CommandSpec::fastboot_flash_vbmeta(
                            Some(target),
                            &part.partition,
                            path_str,
                            false,
                            false,
                            part.allow_critical_partition,
                        )
                    } else {
                        CommandSpec::fastboot_flash_image(
                            Some(target),
                            &part.partition,
                            path_str,
                            part.allow_critical_partition,
                        )
                    }
                    .map_err(|err| ExecutorError::DestructiveStepRequiresDryRun(err.to_string()))?;
                    push_preview_cmd(
                        &mut commands,
                        &mut journal_entries,
                        format!("lifeline-flash-{}", part.partition),
                        false,
                        &spec,
                    );
                }
                if let Some(slot) = &stock.target_slot {
                    let spec =
                        CommandSpec::fastboot_set_active(Some(target), slot).map_err(|err| {
                            ExecutorError::DestructiveStepRequiresDryRun(err.to_string())
                        })?;
                    push_preview_cmd(
                        &mut commands,
                        &mut journal_entries,
                        "lifeline-set-active-slot".to_string(),
                        false,
                        &spec,
                    );
                }
                let reboot = CommandSpec::fastboot_reboot(Some(target))
                    .map_err(|err| ExecutorError::DestructiveStepRequiresDryRun(err.to_string()))?;
                push_preview_cmd(
                    &mut commands,
                    &mut journal_entries,
                    "lifeline-reboot-system".to_string(),
                    true,
                    &reboot,
                );
            }
        }
        Step5Operation::GuidedInstall => {
            if let Some(recipe) = verified_recipe {
                let adapter = FamilyInstallAdapter {
                    family: recipe.family,
                    unlock_method,
                };
                let needs_unlock = input
                    .fastboot_probe
                    .as_ref()
                    .map(|p| !p.unlocked)
                    .unwrap_or(true);
                if needs_unlock && !matches!(recipe.unlock_policy, UnlockPolicy::Blocked { .. }) {
                    let unlock_spec_opt = match unlock_method {
                        BootloaderUnlockMethod::FastbootFlashingUnlock
                            if matches!(recipe.unlock_policy, UnlockPolicy::Allowed) =>
                        {
                            Some(CommandSpec::fastboot_flashing_unlock(Some(target)))
                        }
                        BootloaderUnlockMethod::FastbootOemUnlock => {
                            Some(CommandSpec::fastboot_oem_unlock_flagless(Some(target)))
                        }
                        BootloaderUnlockMethod::MotorolaOemUnlockKey => Some(
                            CommandSpec::fastboot_oem_unlock(Some(target), "MOTO000000000000"),
                        ),
                        BootloaderUnlockMethod::XiaomiCommunityApproval
                        | BootloaderUnlockMethod::FastbootFlashingUnlock => None,
                    };
                    if let Some(unlock_res) = unlock_spec_opt {
                        let unlock_spec = unlock_res.map_err(|err| {
                            ExecutorError::DestructiveStepRequiresDryRun(err.to_string())
                        })?;
                        let unlock_step = "first-flight-unlock";
                        push_preview_cmd(
                            &mut commands,
                            &mut journal_entries,
                            unlock_step.to_string(),
                            is_first_flight_step_interrupt_safe(unlock_step),
                            &unlock_spec,
                        );
                    } else if unlock_method == BootloaderUnlockMethod::XiaomiCommunityApproval {
                        journal_entries.push(crate::JournalEntry {
                            step_id: "first-flight-unlock".to_string(),
                            phase: StepPhase::DryRunValidated,
                            detail: "External prerequisite: Xiaomi Community Global approval + official PC Mi Unlock Tool required before flashing (S10; zero automated unlock command planned).".to_string(),
                        });
                    }
                }
                if let Some(rom) = recipe.roms.iter().find(|r| {
                    input.rom_project.as_deref() == Some(r.project.as_str())
                        && input.rom_version.as_deref() == Some(r.version.as_str())
                }) {
                    for boot in &rom.boot_partitions {
                        let p = preview_rom_boot_path(input, &boot.image_filename);
                        let spec = adapter
                            .build_boot_partition_flash_spec(
                                target,
                                &boot.partition,
                                p.to_str().unwrap_or("boot.img"),
                                boot.allow_critical_partition,
                            )
                            .map_err(|err| {
                                ExecutorError::DestructiveStepRequiresDryRun(err.to_string())
                            })?;
                        let step_id = format!("first-flight-flash-{}", boot.partition);
                        let safe = is_first_flight_step_interrupt_safe(&step_id);
                        push_preview_cmd(&mut commands, &mut journal_entries, step_id, safe, &spec);
                    }
                    let rec =
                        CommandSpec::fastboot_reboot_recovery(Some(target)).map_err(|err| {
                            ExecutorError::DestructiveStepRequiresDryRun(err.to_string())
                        })?;
                    let rec_step = "first-flight-reboot-recovery";
                    push_preview_cmd(
                        &mut commands,
                        &mut journal_entries,
                        rec_step.to_string(),
                        is_first_flight_step_interrupt_safe(rec_step),
                        &rec,
                    );
                    let archive = rom.archive_filename.as_deref().unwrap_or("rom.zip");
                    let sideload =
                        CommandSpec::adb_sideload(Some(target), archive).map_err(|err| {
                            ExecutorError::DestructiveStepRequiresDryRun(err.to_string())
                        })?;
                    let sideload_step = "first-flight-sideload-rom";
                    push_preview_cmd(
                        &mut commands,
                        &mut journal_entries,
                        sideload_step.to_string(),
                        is_first_flight_step_interrupt_safe(sideload_step),
                        &sideload,
                    );
                    let reboot = CommandSpec::adb_reboot(Some(target)).map_err(|err| {
                        ExecutorError::DestructiveStepRequiresDryRun(err.to_string())
                    })?;
                    let reboot_step = "first-flight-reboot-system";
                    push_preview_cmd(
                        &mut commands,
                        &mut journal_entries,
                        reboot_step.to_string(),
                        is_first_flight_step_interrupt_safe(reboot_step),
                        &reboot,
                    );
                }
            }
        }
        Step5Operation::ExpertLaneL1 => {
            if let Some(rom_path) = &input.rom_path {
                let rec = CommandSpec::fastboot_reboot_recovery(Some(target))
                    .map_err(|err| ExecutorError::DestructiveStepRequiresDryRun(err.to_string()))?;
                push_preview_cmd(
                    &mut commands,
                    &mut journal_entries,
                    "expert-reboot-recovery".to_string(),
                    false,
                    &rec,
                );
                let rom_str = rom_path.to_str().unwrap_or("expert-rom.zip");
                let sideload = CommandSpec::adb_sideload(Some(target), rom_str)
                    .map_err(|err| ExecutorError::DestructiveStepRequiresDryRun(err.to_string()))?;
                push_preview_cmd(
                    &mut commands,
                    &mut journal_entries,
                    "expert-sideload-l1".to_string(),
                    false,
                    &sideload,
                );
                let reboot = CommandSpec::adb_reboot(Some(target))
                    .map_err(|err| ExecutorError::DestructiveStepRequiresDryRun(err.to_string()))?;
                push_preview_cmd(
                    &mut commands,
                    &mut journal_entries,
                    "expert-reboot-system".to_string(),
                    true,
                    &reboot,
                );
            }
        }
    }

    Ok(Step5DryRunPlanReport {
        preflight,
        commands_planned: commands,
        zero_writes_executed: true,
        dry_run_journal: ExecutionJournal {
            context: Some(JournalContext {
                operation_kind: format!("dry_run_{:?}", input.operation),
                codename: input.expected_codename.clone(),
                model: input.expected_model.clone(),
                sku: input.expected_sku.clone(),
                target_fingerprint: None,
                stock_version: verified_recipe
                    .and_then(|r| r.stock_restore.as_ref())
                    .map(|s| s.version.clone()),
                rom_sha256: input
                    .inspection_report
                    .as_ref()
                    .map(|r| r.staged_sha256.clone()),
            }),
            entries: journal_entries,
        },
    })
}

/// Resolves a ROM auxiliary boot-partition preview path from `input.rom_path` (its directory or
/// parent directory) rather than `input.stock_dir`, falling back to the relative filename when
/// `rom_path` is absent (matching `adb sideload` archive preview naming without misleading paths).
fn preview_rom_boot_path(input: &Step5PreflightInput, image_filename: &str) -> PathBuf {
    if let Some(rom_path) = input.rom_path.as_deref() {
        if rom_path.is_dir() {
            return rom_path.join(image_filename);
        }
        if let Some(parent) = rom_path.parent().filter(|p| !p.as_os_str().is_empty()) {
            return parent.join(image_filename);
        }
    }
    PathBuf::from(image_filename)
}

fn find_usb_fastboot_device(
    transport: &dyn Transport,
    requested_target: Option<&str>,
) -> Result<probe::FastbootDevice, String> {
    let fb_devs = probe::discover_fastboot_devices(transport)
        .map_err(|err| format!("USB fastboot scan failed: {err}"))?;

    if let Some(serial) = requested_target {
        return fb_devs
            .into_iter()
            .find(|d| d.target == serial)
            .ok_or_else(|| {
                format!(
                    "Target USB fastboot device '{}' not found for Expert lane.",
                    redact_target(serial)
                )
            });
    }

    if fb_devs.len() > 1 {
        return Err(format!(
            "Multiple USB fastboot devices ({}) attached; connect only the target device.",
            fb_devs.len()
        ));
    }

    fb_devs
        .into_iter()
        .next()
        .ok_or_else(|| "No USB fastboot or sideload device attached for Expert lane.".to_string())
}

fn push_preview_cmd(
    out: &mut Vec<Step5DryRunCommandPreview>,
    journal_entries: &mut Vec<crate::JournalEntry>,
    step_id: String,
    interrupt_safe: bool,
    spec: &CommandSpec,
) {
    let program = match spec.program() {
        TransportProgram::Adb => "adb".to_string(),
        TransportProgram::Fastboot => "fastboot".to_string(),
    };
    let redacted_args = spec.redacted_display_args();
    let action_label = match spec.action_kind() {
        TransportAction::FastbootFlashPartition => "fastboot-flash",
        TransportAction::FastbootFlashVbmeta => "fastboot-flash-vbmeta",
        TransportAction::FastbootLogicalPartition => "fastboot-logical-partition",
        TransportAction::FastbootFlashingUnlock => "fastboot-unlock",
        TransportAction::FastbootOemUnlock => "fastboot-oem-unlock",
        TransportAction::AdbSideload => "adb-sideload",
        TransportAction::FastbootSetActive => "fastboot-set-active",
        TransportAction::FastbootRebootFastboot => "reboot-fastbootd",
        TransportAction::FastbootRebootRecovery => "reboot-recovery",
        TransportAction::AdbReboot | TransportAction::FastbootReboot => "reboot",
        _ => "transport-step",
    };
    let interrupt_clause = if interrupt_safe {
        "Interrupting at this step is safe; you can reconnect USB and resume after re-checking device state."
    } else {
        "Do NOT unplug the USB cable or power off your phone during this step (interrupt_safe=false; use Lifeline stock recovery if interrupted)."
    };
    let partition_label = spec
        .fastboot_flash_args()
        .map(|(_, part, _)| part)
        .unwrap_or("target");
    let reason = match spec.action_kind() {
        TransportAction::FastbootFlashPartition => format!(
            "Writes the SHA-256 verified '{partition_label}' partition image over USB fastboot after enforcing S3 digest checks and S8 critical-partition protections. {interrupt_clause}"
        ),
        TransportAction::FastbootFlashVbmeta => format!(
            "Writes the SHA-256 verified '{partition_label}' Android Verified Boot metadata partition over USB fastboot under S3/S8/S11 guards. {interrupt_clause}"
        ),
        TransportAction::FastbootLogicalPartition => format!(
            "Applies a typed dynamic-partition operation in userspace fastbootd while unconditionally blocking S8 critical partitions. {interrupt_clause}"
        ),
        TransportAction::FastbootFlashingUnlock => format!(
            "Unlocks the bootloader via fastboot flashing unlock after on-device confirmation and S12 erasure consent (S7: RomPilot never automatically relocks). {interrupt_clause}"
        ),
        TransportAction::FastbootOemUnlock => format!(
            "Unlocks the bootloader via fastboot oem unlock after prerequisite vendor approval/key and S12 erasure consent (S7: RomPilot never automatically relocks). {interrupt_clause}"
        ),
        TransportAction::FastbootSetActive => {
            let slot = spec.fastboot_slot_arg().unwrap_or("target");
            format!(
                "Switches the active A/B boot slot to '{slot}' before rebooting so the restored system boots from the verified slot (S7: bootloader remains unlocked). {interrupt_clause}"
            )
        }
        TransportAction::FastbootRebootFastboot => format!(
            "Reboots the phone from bootloader mode into userspace fastbootd for dynamic partition operations (S11 typed command). {interrupt_clause}"
        ),
        TransportAction::FastbootRebootRecovery => format!(
            "Reboots from bootloader mode into recovery sideload mode over USB so the verified ROM archive can be installed (S11 typed command). {interrupt_clause}"
        ),
        TransportAction::AdbSideload => format!(
            "Transfers and installs the SHA-256 verified ROM archive over USB ADB sideload (S3 digest re-checked right before transfer; S11 typed command). {interrupt_clause}"
        ),
        TransportAction::AdbReboot | TransportAction::FastbootReboot => format!(
            "Reboots the phone cleanly into Android so RomPilot can verify boot completion over read-only USB ADB (S7: bootloader remains unlocked). {interrupt_clause}"
        ),
        _ => format!(
            "Executes a typed, non-shell device transport command guarded by S11 argument validation. {interrupt_clause}"
        ),
    };
    journal_entries.push(crate::JournalEntry {
        step_id: step_id.clone(),
        phase: StepPhase::DryRunValidated,
        detail: format!(
            "Planned dry-run {action_label}: {program} {}",
            redacted_args.join(" ")
        ),
    });
    out.push(Step5DryRunCommandPreview {
        step_id,
        interrupt_safe,
        destructive: !spec.is_read_only(),
        program,
        redacted_args,
        reason,
    });
}

/// Configuration for guarded Expert lane `L1` execution (`03_DROP_AND_CHECK.md` & `05_REAL_FLASH.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpertLaneConfig {
    pub erasure_consent_granted: bool,
    pub typed_confirmation: String,
    pub target: Option<String>,
    pub allow_adb_reboot_to_recovery: bool,
    pub requested_partitions: Vec<String>,
}

/// Outcome of [`execute_expert_lane_install`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ExpertLaneOutcome {
    Installed {
        codename: String,
        redacted_target: String,
        staged_sha256: String,
        journal: ExecutionJournal,
    },
    Interrupted {
        step_id: String,
        phase: StepPhase,
        reason: String,
        journal: ExecutionJournal,
    },
    RecoveredToStock {
        codename: String,
        stock_version: String,
        failure_reason: String,
        journal: ExecutionJournal,
    },
    Refused {
        reason: String,
        journal: ExecutionJournal,
    },
}

/// Executes an `L1 Fits, unknown origin` install strictly under Expert lane invariants:
/// unlocked bootloader required, verified stock restore on disk (`S4`), typed confirmation phrase,
/// zero bootloader/modem/persist/EFS writes (`S8`), `0700` single-pass TOCTOU staging, and
/// automatic Lifeline stock recovery fallback on boot/verify failure.
#[allow(clippy::too_many_arguments)]
pub fn execute_expert_lane_install(
    transport: &dyn Transport,
    registry: &Registry,
    profile: &DeviceProfile,
    stock_spec: &StockRestoreSpec,
    stock_dir: &Path,
    rom_path: &Path,
    inspection: &InspectionReport,
    config: &ExpertLaneConfig,
    mut journal: ExecutionJournal,
    journal_path: Option<&Path>,
) -> Result<ExpertLaneOutcome, ExecutorError> {
    if let Err(reason) = validate_expert_lane_prerequisites(
        profile,
        stock_dir,
        stock_spec,
        inspection,
        &config.typed_confirmation,
        &config.requested_partitions,
    ) {
        return refuse_expert(&mut journal, "expert-prerequisites", reason, journal_path);
    }

    if !config.erasure_consent_granted {
        return Err(ExecutorError::ConsentRequired);
    }

    let expected_ctx = JournalContext {
        operation_kind: "expert_lane_l1".to_string(),
        codename: profile.codename.clone(),
        model: profile.model.clone(),
        sku: profile.sku.clone(),
        target_fingerprint: config.target.as_deref().map(redact_target),
        stock_version: Some(stock_spec.version.clone()),
        rom_sha256: Some(inspection.staged_sha256.clone()),
    };
    if let Err(reason) = journal.bind_or_verify_context(expected_ctx) {
        return refuse_expert(&mut journal, "expert-journal-context", reason, journal_path);
    }

    record_phase(
        &mut journal,
        "expert-verify-stock",
        StepPhase::PostVerified,
        format!(
            "Verified stock '{}' on disk before L1 Expert lane (S4).",
            stock_spec.version
        ),
        journal_path,
    )?;

    let recovery_target = match find_usb_adb_device(
        transport,
        config.target.as_deref(),
        &[
            DeviceConnectionState::Sideload,
            DeviceConnectionState::Recovery,
        ],
    ) {
        Ok(dev) => dev.target,
        Err(_) => {
            if !config.allow_adb_reboot_to_recovery {
                return refuse_expert(
                    &mut journal,
                    "expert-sideload-ready",
                    "Device is not in USB recovery/sideload mode.".to_string(),
                    journal_path,
                );
            }
            let fb_dev = match find_usb_fastboot_device(transport, config.target.as_deref()) {
                Ok(dev) => dev,
                Err(reason) => {
                    return refuse_expert(
                        &mut journal,
                        "expert-sideload-ready",
                        reason,
                        journal_path,
                    );
                }
            };
            let fb_probe = probe::probe_fastboot_read_only(transport, Some(&fb_dev.target))
                .map_err(|err| ExecutorError::DestructiveStepRequiresDryRun(err.to_string()))?;
            if fb_probe.codename != profile.codename || !fb_probe.unlocked {
                return refuse_expert(
                    &mut journal,
                    "expert-fastboot-check",
                    "Fastboot device identity mismatch or locked bootloader (S2, D-011)."
                        .to_string(),
                    journal_path,
                );
            }
            let rec = CommandSpec::fastboot_reboot_recovery(Some(&fb_dev.target))
                .map_err(|err| ExecutorError::DestructiveStepRequiresDryRun(err.to_string()))?;
            transport
                .execute(&rec)
                .map_err(|err| ExecutorError::DestructiveStepRequiresDryRun(err.to_string()))?;
            match find_usb_adb_device(
                transport,
                config.target.as_deref(),
                &[
                    DeviceConnectionState::Sideload,
                    DeviceConnectionState::Recovery,
                ],
            ) {
                Ok(dev) => dev.target,
                Err(reason) => {
                    return refuse_expert(
                        &mut journal,
                        "expert-sideload-ready",
                        reason,
                        journal_path,
                    );
                }
            }
        }
    };

    let sideload_step = "expert-sideload-l1";
    if journal.latest_phase(sideload_step) != Some(StepPhase::PostVerified) {
        record_phase(
            &mut journal,
            "expert-verify-rom-stage",
            StepPhase::PreLogged,
            format!("Staging L1 artifact {} bytes", inspection.staged_bytes),
            journal_path,
        )?;
        let staged = match stage_verified_file_for_flash(
            rom_path,
            &inspection.staged_sha256,
            Some(inspection.staged_bytes),
            "exp-l1",
        ) {
            Ok(stage) => stage,
            Err(err) => {
                return refuse_expert(
                    &mut journal,
                    "expert-verify-rom-stage",
                    format!(
                        "Pre-sideload L1 digest mismatch: {}",
                        format_vault_error_without_host_paths(&err)
                    ),
                    journal_path,
                );
            }
        };
        record_phase(
            &mut journal,
            "expert-verify-rom-stage",
            StepPhase::PostVerified,
            "Staged L1 archive matches Step 3 SHA-256 cleanly".to_string(),
            journal_path,
        )?;
        let Some(staged_str) = staged.path().to_str() else {
            return refuse_expert(
                &mut journal,
                sideload_step,
                "Staged L1 path is not valid UTF-8.".to_string(),
                journal_path,
            );
        };
        let sideload_spec = CommandSpec::adb_sideload(Some(&recovery_target), staged_str)
            .map_err(|err| ExecutorError::DestructiveStepRequiresDryRun(err.to_string()))?;
        record_phase(
            &mut journal,
            sideload_step,
            StepPhase::PreLogged,
            format!("{EXPERT_LANE_CONFIRMATION_PHRASE}: sideloading L1 ZIP"),
            journal_path,
        )?;
        match transport.execute(&sideload_spec) {
            Ok(_) => {}
            Err(err @ (TransportError::Disconnected | TransportError::Timeout)) => {
                drop(staged);
                return Ok(ExpertLaneOutcome::Interrupted {
                    step_id: sideload_step.to_string(),
                    phase: StepPhase::PreLogged,
                    reason: format!("USB connection interrupted during L1 sideload: {err}"),
                    journal,
                });
            }
            Err(err) => {
                drop(staged);
                return recover_expert_to_stock(
                    transport,
                    registry,
                    profile,
                    stock_spec,
                    stock_dir,
                    config.target.clone(),
                    &mut journal,
                    sideload_step,
                    format!("Expert L1 sideload failed: {err}"),
                    journal_path,
                );
            }
        }
        drop(staged);
        record_phase(
            &mut journal,
            sideload_step,
            StepPhase::PostVerified,
            "L1 archive sideload completed".to_string(),
            journal_path,
        )?;
    }

    let reboot_spec = CommandSpec::adb_reboot(Some(&recovery_target))
        .map_err(|err| ExecutorError::DestructiveStepRequiresDryRun(err.to_string()))?;
    if let Err(err) = transport.execute(&reboot_spec) {
        return recover_expert_to_stock(
            transport,
            registry,
            profile,
            stock_spec,
            stock_dir,
            config.target.clone(),
            &mut journal,
            "expert-reboot-system",
            format!("Expert L1 post-sideload reboot failed: {err}"),
            journal_path,
        );
    }

    let verify_step = "expert-verify-boot";
    let booted_target = match find_usb_adb_target(
        transport,
        config.target.as_deref(),
        &[DeviceConnectionState::Device],
    ) {
        Ok(t) => t,
        Err(reason) => {
            return recover_expert_to_stock(
                transport,
                registry,
                profile,
                stock_spec,
                stock_dir,
                config.target.clone(),
                &mut journal,
                verify_step,
                format!("Device failed booting after Expert L1 install: {reason}"),
                journal_path,
            );
        }
    };
    let probe = match scan_read_only_for(transport, Some(&booted_target), TransportMode::UsbAdb) {
        Ok(r) => r,
        Err(err) => {
            return recover_expert_to_stock(
                transport,
                registry,
                profile,
                stock_spec,
                stock_dir,
                config.target.clone(),
                &mut journal,
                verify_step,
                format!("Boot verification probe failed after Expert L1: {err}"),
                journal_path,
            );
        }
    };
    if probe.profile.codename != profile.codename {
        return recover_expert_to_stock(
            transport,
            registry,
            profile,
            stock_spec,
            stock_dir,
            config.target.clone(),
            &mut journal,
            verify_step,
            format!(
                "Booted codename '{}' mismatched expected '{}'",
                probe.profile.codename, profile.codename
            ),
            journal_path,
        );
    }

    let boot_completed_spec =
        CommandSpec::adb_getprop_for(Some(&booted_target), "sys.boot_completed")
            .map_err(|err| ExecutorError::DestructiveStepRequiresDryRun(err.to_string()))?;
    match transport.execute(&boot_completed_spec) {
        Ok(out) if out.stdout.trim() == "1" => {}
        Ok(out) => {
            return recover_expert_to_stock(
                transport,
                registry,
                profile,
                stock_spec,
                stock_dir,
                config.target.clone(),
                &mut journal,
                verify_step,
                format!(
                    "Expert L1 booted device reported sys.boot_completed='{}' (expected '1')",
                    out.stdout.trim()
                ),
                journal_path,
            );
        }
        Err(err) => {
            return recover_expert_to_stock(
                transport,
                registry,
                profile,
                stock_spec,
                stock_dir,
                config.target.clone(),
                &mut journal,
                verify_step,
                format!("Failed reading sys.boot_completed after Expert L1 boot: {err}"),
                journal_path,
            );
        }
    }

    record_phase(
        &mut journal,
        verify_step,
        StepPhase::PostVerified,
        format!("Expert L1 ROM booted on {}", redact_target(&booted_target)),
        journal_path,
    )?;

    Ok(ExpertLaneOutcome::Installed {
        codename: profile.codename.clone(),
        redacted_target: redact_target(&booted_target),
        staged_sha256: inspection.staged_sha256.clone(),
        journal,
    })
}

#[allow(clippy::too_many_arguments)]
fn recover_expert_to_stock(
    transport: &dyn Transport,
    registry: &Registry,
    profile: &DeviceProfile,
    stock_spec: &StockRestoreSpec,
    stock_dir: &Path,
    target: Option<String>,
    journal: &mut ExecutionJournal,
    failed_step_id: &str,
    failure_reason: String,
    journal_path: Option<&Path>,
) -> Result<ExpertLaneOutcome, ExecutorError> {
    record_phase(
        journal,
        failed_step_id,
        StepPhase::Failed,
        failure_reason.clone(),
        journal_path,
    )?;
    let cfg = LifelineRestoreConfig {
        erasure_consent_granted: true,
        dry_run: false,
        target,
        allow_adb_reboot_to_bootloader: true,
    };
    match execute_lifeline_restore(
        transport,
        registry,
        &profile.codename,
        &profile.model,
        profile.sku.as_deref(),
        stock_dir,
        &cfg,
        ExecutionJournal::default(),
        None,
    )? {
        LifelineOutcome::RestoredToStock {
            journal: stock_log, ..
        } => {
            journal.entries.extend(stock_log.entries);
            record_phase(
                journal,
                failed_step_id,
                StepPhase::Recovered,
                format!(
                    "Lifeline restored stock '{}' after L1 failure",
                    stock_spec.version
                ),
                journal_path,
            )?;
            Ok(ExpertLaneOutcome::RecoveredToStock {
                codename: profile.codename.clone(),
                stock_version: stock_spec.version.clone(),
                failure_reason,
                journal: journal.clone(),
            })
        }
        other => refuse_expert(
            journal,
            failed_step_id,
            format!("{failure_reason}; stock recovery returned {other:?}"),
            journal_path,
        ),
    }
}

fn refuse_expert(
    journal: &mut ExecutionJournal,
    step_id: &str,
    reason: String,
    journal_path: Option<&Path>,
) -> Result<ExpertLaneOutcome, ExecutorError> {
    record_phase(
        journal,
        step_id,
        StepPhase::Failed,
        reason.clone(),
        journal_path,
    )?;
    Ok(ExpertLaneOutcome::Refused {
        reason,
        journal: journal.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::{
        check_journal_resume_safety, evaluate_step5_preflight, execute_expert_lane_install,
        preview_step5_commands, ExpertLaneConfig, ExpertLaneOutcome, Step5Operation,
        Step5PreflightInput, Step5ProgressLedger,
    };
    use crate::{ExecutionJournal, JournalEntry, StepPhase};
    use inspect::{
        ArtifactKind, InspectRow, InspectionReport, TrustLevel, L1_EXPERT_WARNING,
        MALWARE_DISCLAIMER,
    };
    use planner::EXPERT_LANE_CONFIRMATION_PHRASE;
    use probe::{DeviceProfile, FastbootProbeReport, TransportMode};
    use registry::{
        BootloaderUnlockMethod, DeviceFamily, DeviceRecipe, EphemeralSigningKey,
        HardwareAttestation, RecipeActionKind, Registry, RomEntry, SignedRegistryBundle,
        StockPartitionImage, StockRestoreSpec, UnlockPolicy, VariantConstraints,
    };
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};
    use transport::{
        CommandOutput, CommandSpec, HostWakeStatus, MockHostEnvironment, Transport, TransportError,
        STEP5_DISK_HEADROOM_BYTES,
    };
    use vault::Sha256;

    fn tmp_dir(label: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("rompilot-step5-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn signed_fixture(
        dir: &Path,
    ) -> (
        Registry,
        StockRestoreSpec,
        DeviceProfile,
        FastbootProbeReport,
        PathBuf,
        String,
    ) {
        let boot_bytes = b"VERIFIED_STOCK_BOOT_IMAGE".to_vec();
        let boot_sha = Sha256::digest_hex(&boot_bytes);
        fs::write(dir.join("boot.img"), &boot_bytes).expect("write stock boot");

        let rom_bytes = b"L1_EXPERT_OR_L2_ROM".to_vec();
        let rom_sha = Sha256::digest_hex(&rom_bytes);
        let rom_path = dir.join("custom-l1.zip");
        fs::write(&rom_path, &rom_bytes).expect("write rom");

        let stock_spec = StockRestoreSpec {
            version: "STOCK-1.0".to_string(),
            min_anti_rollback: Some(2),
            archive_sha256: boot_sha.clone(),
            archive_bytes: boot_bytes.len() as u64,
            target_slot: Some("a".to_string()),
            partitions: vec![StockPartitionImage {
                partition: "boot".to_string(),
                image_filename: "boot.img".to_string(),
                sha256: boot_sha.clone(),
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
                archive_filename: Some("custom-l1.zip".to_string()),
                archive_bytes: Some(rom_bytes.len() as u64),
                boot_partitions: Vec::new(),
            }],
            actions: vec![
                RecipeActionKind::FlashPartition,
                RecipeActionKind::UnlockGuidance,
            ],
            unlock_policy: UnlockPolicy::Allowed,
            stock_restore: Some(stock_spec.clone()),
            family: DeviceFamily::Pixel,
            unlock_method: BootloaderUnlockMethod::FastbootFlashingUnlock,
            variant_constraints: VariantConstraints::default(),
            hardware_attestation: HardwareAttestation::default(),
        };

        let key = EphemeralSigningKey::from_seed([7u8; 32]);
        let bundle = SignedRegistryBundle::sign_with_metadata(
            "step5-k1",
            "2026-12-01T00:00:00Z",
            1,
            Some("2027-12-01T00:00:00Z".to_string()),
            &[recipe],
            &key,
        )
        .expect("signed bundle");
        let registry =
            Registry::from_signed_bundle(&bundle, &key.verifying_key()).expect("verify bundle");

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
        (registry, stock_spec, profile, fb_probe, rom_path, rom_sha)
    }

    fn l1_report(sha: &str, bytes: u64) -> InspectionReport {
        InspectionReport {
            trust_level: TrustLevel::L1FitsUnknownOrigin,
            trust_label: "L1 Fits, unknown origin".to_string(),
            headline: "L1".to_string(),
            may_flash_guided: false,
            may_flash_expert_only: true,
            artifact_kind: ArtifactKind::OtaZip,
            staged_sha256: sha.to_string(),
            staged_bytes: bytes,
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
                status: "Unknown".into(),
                detail: "L1".into(),
            },
            not_checked_row: InspectRow {
                label: "Not Checked".into(),
                status: "Limits".into(),
                detail: "Malware".into(),
            },
            malware_notice: MALWARE_DISCLAIMER.to_string(),
            expert_warning: Some(L1_EXPERT_WARNING.to_string()),
            warnings: Vec::new(),
        }
    }

    #[test]
    fn step5_preflight_checks_all_eight_gates_and_preview_emits_zero_writes() {
        let dir = tmp_dir("preflight");
        let (registry, _stock, mut profile, fb, rom_path, rom_sha) = signed_fixture(&dir);
        let rom_len = fs::metadata(&rom_path).expect("rom meta").len();

        let good_host = MockHostEnvironment {
            available_bytes: Ok(STEP5_DISK_HEADROOM_BYTES + 1_000_000),
            wake_status: HostWakeStatus {
                sleep_guarded: true,
                mechanism: "mock-wake".to_string(),
                on_ac_power: Some(true),
                detail: "awake".to_string(),
            },
        };
        let mut l2 = l1_report(&rom_sha, rom_len);
        l2.trust_level = TrustLevel::L2SourceMatched;
        l2.trust_label = "L2 Source-matched".to_string();
        l2.may_flash_guided = true;
        l2.may_flash_expert_only = false;

        let input = Step5PreflightInput {
            operation: Step5Operation::GuidedInstall,
            expected_codename: "bluejay".to_string(),
            expected_model: "Pixel 6a".to_string(),
            expected_sku: Some("GX7AS".to_string()),
            android_profile: Some(profile.clone()),
            fastboot_probe: Some(fb.clone()),
            inspection_report: Some(l2.clone()),
            stock_dir: dir.clone(),
            rom_path: Some(rom_path.clone()),
            rom_project: Some("LineageOS".to_string()),
            rom_version: Some("24.0".to_string()),
            erasure_consent_granted: true,
            typed_expert_confirmation: None,
            requested_expert_partitions: Vec::new(),
        };

        let (report, guard) = evaluate_step5_preflight(&registry, &input, &good_host);
        assert!(guard.is_some());
        assert_eq!(report.checks.len(), 8);
        assert!(
            report.all_passed,
            "expected all 8 checks to pass: {report:?}"
        );

        let preview = preview_step5_commands(
            &registry,
            &input,
            Some("USB99"),
            BootloaderUnlockMethod::FastbootFlashingUnlock,
            &good_host,
        )
        .expect("dry-run command preview succeeds");
        assert!(preview.zero_writes_executed);
        assert_eq!(preview.commands_planned.len(), 3);
        assert!(preview
            .commands_planned
            .iter()
            .all(|c| !c.reason.trim().is_empty()));
        assert!(!preview.commands_planned[0].interrupt_safe);
        assert!(!preview.commands_planned[1].interrupt_safe);
        assert!(preview.commands_planned[2].interrupt_safe);
        assert!(preview
            .preflight
            .safe_interrupt_steps
            .contains(&"first-flight-reboot-system".to_string()));
        assert!(!preview
            .preflight
            .safe_interrupt_steps
            .contains(&"first-flight-sideload-rom".to_string()));
        assert!(preview
            .commands_planned
            .iter()
            .any(|c| c.program == "adb" && c.redacted_args.contains(&"sideload".to_string())));

        // Flagless OnePlus Global preview includes `fastboot oem unlock` (no key) + plain-English reason.
        let mut locked_fb = fb.clone();
        locked_fb.unlocked = false;
        let op_input = Step5PreflightInput {
            fastboot_probe: Some(locked_fb.clone()),
            ..input.clone()
        };
        let op_preview = preview_step5_commands(
            &registry,
            &op_input,
            Some("USB99"),
            BootloaderUnlockMethod::FastbootOemUnlock,
            &good_host,
        )
        .expect("OnePlus Global preview succeeds");
        assert!(op_preview.commands_planned.iter().any(|c| c.redacted_args
            == vec!["-s", "<TARGET>", "oem", "unlock"]
            && c.reason.contains("S7")
            && !c.interrupt_safe));

        // Xiaomi Community approval preview emits zero synthetic unlock write commands (S10).
        let xi_preview = preview_step5_commands(
            &registry,
            &op_input,
            Some("USB99"),
            BootloaderUnlockMethod::XiaomiCommunityApproval,
            &good_host,
        )
        .expect("Xiaomi preview succeeds");
        assert!(!xi_preview
            .commands_planned
            .iter()
            .any(|c| c.step_id == "first-flight-unlock"));

        // Battery < 60% fails preflight cleanly.
        profile.battery_percent = Some(59);
        let low_bat_input = Step5PreflightInput {
            android_profile: Some(profile),
            ..input
        };
        let (low_report, _) = evaluate_step5_preflight(&registry, &low_bat_input, &good_host);
        assert!(!low_report.all_passed);
        assert!(low_report
            .checks
            .iter()
            .any(|c| c.id == "battery_level" && !c.passed));

        // Interrupt safety refuses non-safe mid-write phase resume.
        let unsafe_journal = ExecutionJournal {
            context: None,
            entries: vec![JournalEntry {
                step_id: "first-flight-sideload-rom".to_string(),
                phase: StepPhase::Failed,
                detail: "cable pulled".to_string(),
            }],
        };
        assert!(
            check_journal_resume_safety(&unsafe_journal, &["first-flight-verify-rom"]).is_err()
        );

        // Progress ledger persists 5-restore streak cleanly.
        let mut ledger = Step5ProgressLedger {
            stock_restores_completed: 5,
            guided_installs_completed: 1,
            ..Step5ProgressLedger::default()
        };
        assert!(ledger.expert_lane_unlocked());
        let ledger_path = dir.join("progress.json");
        ledger.save_atomic(&ledger_path).expect("save ledger");
        ledger = Step5ProgressLedger::load_from_path(&ledger_path).expect("load ledger");
        assert_eq!(ledger.stock_restores_completed, 5);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn expert_lane_enforces_l1_guards_and_recovers_to_stock_on_boot_fail() {
        use std::cell::RefCell;
        use transport::TransportAction;

        #[derive(Clone, Copy, PartialEq, Eq)]
        enum ExpertMode {
            Fastboot,
            RecoverySideload,
            Booted,
        }

        struct ScriptedExpertTransport {
            mode: RefCell<ExpertMode>,
            adb_fail_boot: bool,
        }
        impl Transport for ScriptedExpertTransport {
            fn execute(&self, spec: &CommandSpec) -> Result<CommandOutput, TransportError> {
                let cur = *self.mode.borrow();
                match spec.action_kind() {
                    TransportAction::AdbDevices => {
                        let line = match cur {
                            ExpertMode::RecoverySideload => "EXP1\tsideload usb:1\n",
                            ExpertMode::Booted => {
                                "EXP1\tdevice usb:1 product:bluejay model:Pixel_6a device:bluejay\n"
                            }
                            ExpertMode::Fastboot => "",
                        };
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: format!("List of devices attached\n{line}"),
                            stderr: String::new(),
                        })
                    }
                    TransportAction::FastbootDevices => Ok(CommandOutput {
                        status_code: 0,
                        stdout: if cur == ExpertMode::Fastboot {
                            "EXP1\tfastboot\n".to_string()
                        } else {
                            String::new()
                        },
                        stderr: String::new(),
                    }),
                    TransportAction::FastbootGetvar => {
                        if cur != ExpertMode::Fastboot {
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
                    TransportAction::FastbootRebootRecovery => {
                        *self.mode.borrow_mut() = ExpertMode::RecoverySideload;
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: String::new(),
                            stderr: String::new(),
                        })
                    }
                    TransportAction::AdbReboot => {
                        if self.adb_fail_boot {
                            *self.mode.borrow_mut() = ExpertMode::Fastboot;
                            return Err(TransportError::Disconnected);
                        }
                        *self.mode.borrow_mut() = ExpertMode::Booted;
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: String::new(),
                            stderr: String::new(),
                        })
                    }
                    TransportAction::AdbGetprop => {
                        if self.adb_fail_boot && cur == ExpertMode::Booted {
                            return Err(TransportError::Disconnected);
                        }
                        let key = spec.args().last().map(String::as_str).unwrap_or("");
                        let val = match key {
                            "ro.product.device" => "bluejay",
                            "ro.product.model" => "Pixel 6a",
                            "ro.boot.hardware.sku" => "GX7AS",
                            "ro.boot.flash.locked" => "0",
                            "sys.boot_completed" => {
                                if self.adb_fail_boot {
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

        let dir = tmp_dir("expert");
        let (registry, stock, profile, _fb, rom_path, rom_sha) = signed_fixture(&dir);
        let rom_len = fs::metadata(&rom_path).expect("rom meta").len();
        let report = l1_report(&rom_sha, rom_len);

        // Wrong typed phrase refuses fail-closed before touching transport.
        let bad_cfg = ExpertLaneConfig {
            erasure_consent_granted: true,
            typed_confirmation: "WRONG PHRASE".to_string(),
            target: Some("EXP1".to_string()),
            allow_adb_reboot_to_recovery: true,
            requested_partitions: Vec::new(),
        };
        let t_ok = ScriptedExpertTransport {
            mode: RefCell::new(ExpertMode::Fastboot),
            adb_fail_boot: false,
        };
        let refused = execute_expert_lane_install(
            &t_ok,
            &registry,
            &profile,
            &stock,
            &dir,
            &rom_path,
            &report,
            &bad_cfg,
            ExecutionJournal::default(),
            None,
        )
        .expect("refuses cleanly");
        assert!(matches!(refused, ExpertLaneOutcome::Refused { .. }));

        // Valid phrase sideloads and verifies boot cleanly.
        let ok_cfg = ExpertLaneConfig {
            typed_confirmation: EXPERT_LANE_CONFIRMATION_PHRASE.to_string(),
            ..bad_cfg.clone()
        };
        let ok = execute_expert_lane_install(
            &t_ok,
            &registry,
            &profile,
            &stock,
            &dir,
            &rom_path,
            &report,
            &ok_cfg,
            ExecutionJournal::default(),
            None,
        )
        .expect("expert lane succeeds");
        assert!(matches!(ok, ExpertLaneOutcome::Installed { .. }));

        // Boot failure rolls back cleanly via Lifeline stock restore.
        let t_fail = ScriptedExpertTransport {
            mode: RefCell::new(ExpertMode::Fastboot),
            adb_fail_boot: true,
        };
        let rolled = execute_expert_lane_install(
            &t_fail,
            &registry,
            &profile,
            &stock,
            &dir,
            &rom_path,
            &report,
            &ok_cfg,
            ExecutionJournal::default(),
            None,
        )
        .expect("rollback runs");
        assert!(matches!(rolled, ExpertLaneOutcome::RecoveredToStock { .. }));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn expert_lane_enforces_fastboot_target_selection_and_preview_uses_rom_dir() {
        use std::cell::RefCell;
        use transport::TransportAction;

        struct MultiFastbootTransport {
            mode: RefCell<&'static str>,
            target_used: RefCell<Option<String>>,
        }

        impl Transport for MultiFastbootTransport {
            fn execute(&self, spec: &CommandSpec) -> Result<CommandOutput, TransportError> {
                let mode = *self.mode.borrow();
                match spec.action_kind() {
                    TransportAction::AdbDevices => {
                        let line = match mode {
                            "sideload" => "EXP2\tsideload usb:2\n",
                            "booted" => {
                                "EXP2\tdevice usb:2 product:bluejay model:Pixel_6a device:bluejay\n"
                            }
                            _ => "",
                        };
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: format!("List of devices attached\n{line}"),
                            stderr: String::new(),
                        })
                    }
                    TransportAction::FastbootDevices => Ok(CommandOutput {
                        status_code: 0,
                        stdout: if mode == "fastboot" {
                            "EXP1\tfastboot\nEXP2\tfastboot\n".to_string()
                        } else {
                            String::new()
                        },
                        stderr: String::new(),
                    }),
                    TransportAction::FastbootGetvar => {
                        let target = spec
                            .args()
                            .windows(2)
                            .find(|w| w[0] == "-s")
                            .map(|w| w[1].clone());
                        *self.target_used.borrow_mut() = target.clone();
                        let var = spec.fastboot_var_name().unwrap_or("");
                        let val = match (target.as_deref(), var) {
                            (Some("EXP1"), "product") => Some("other_device"),
                            (Some("EXP2"), "product") => Some("bluejay"),
                            (_, "unlocked") => Some("yes"),
                            (_, "current-slot") => Some("a"),
                            (_, "anti") => Some("1"),
                            (_, "hw-revision") => Some("GX7AS"),
                            (_, "is-userspace") => Some("no"),
                            _ => None,
                        };
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: String::new(),
                            stderr: val.map(|v| format!("{var}: {v}\n")).unwrap_or_default(),
                        })
                    }
                    TransportAction::FastbootRebootRecovery => {
                        assert_eq!(
                            spec.args()
                                .windows(2)
                                .find(|w| w[0] == "-s")
                                .map(|w| w[1].as_str()),
                            Some("EXP2")
                        );
                        *self.mode.borrow_mut() = "sideload";
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: String::new(),
                            stderr: String::new(),
                        })
                    }
                    TransportAction::AdbReboot => {
                        *self.mode.borrow_mut() = "booted";
                        Ok(CommandOutput {
                            status_code: 0,
                            stdout: String::new(),
                            stderr: String::new(),
                        })
                    }
                    TransportAction::AdbGetprop => {
                        let key = spec.args().last().map(String::as_str).unwrap_or("");
                        let val = match key {
                            "ro.product.device" => "bluejay",
                            "ro.product.model" => "Pixel 6a",
                            "ro.boot.hardware.sku" => "GX7AS",
                            "ro.boot.flash.locked" => "0",
                            "sys.boot_completed" => "1",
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

        let dir = tmp_dir("expert-multi-fb");
        let (registry, stock, profile, fb, rom_path, rom_sha) = signed_fixture(&dir);
        let rom_len = fs::metadata(&rom_path).expect("rom meta").len();
        let report = l1_report(&rom_sha, rom_len);

        // Multiple fastboot devices without config.target MUST refuse cleanly.
        let ambig_cfg = ExpertLaneConfig {
            erasure_consent_granted: true,
            typed_confirmation: EXPERT_LANE_CONFIRMATION_PHRASE.to_string(),
            target: None,
            allow_adb_reboot_to_recovery: true,
            requested_partitions: Vec::new(),
        };
        let t_ambig = MultiFastbootTransport {
            mode: RefCell::new("fastboot"),
            target_used: RefCell::new(None),
        };
        let ambig_res = execute_expert_lane_install(
            &t_ambig,
            &registry,
            &profile,
            &stock,
            &dir,
            &rom_path,
            &report,
            &ambig_cfg,
            ExecutionJournal::default(),
            None,
        )
        .expect("multiple fastboot devices refuse cleanly");
        assert!(matches!(
            ambig_res,
            ExpertLaneOutcome::Refused { ref reason, .. } if reason.contains("Multiple USB fastboot devices")
        ));
        assert!(t_ambig.target_used.borrow().is_none());

        // Missing explicit config.target MUST fail closed without falling back to EXP1.
        let missing_cfg = ExpertLaneConfig {
            target: Some("EXP99".to_string()),
            ..ambig_cfg.clone()
        };
        let missing_res = execute_expert_lane_install(
            &t_ambig,
            &registry,
            &profile,
            &stock,
            &dir,
            &rom_path,
            &report,
            &missing_cfg,
            ExecutionJournal::default(),
            None,
        )
        .expect("missing fastboot target refuses cleanly");
        assert!(matches!(
            missing_res,
            ExpertLaneOutcome::Refused { ref reason, .. } if reason.contains("not found")
        ));
        assert!(t_ambig.target_used.borrow().is_none());

        // Explicit config.target = Some("EXP2") selects EXP2 rather than blindly grabbing EXP1.
        let exp2_cfg = ExpertLaneConfig {
            target: Some("EXP2".to_string()),
            ..ambig_cfg
        };
        let t_exp2 = MultiFastbootTransport {
            mode: RefCell::new("fastboot"),
            target_used: RefCell::new(None),
        };
        let ok_res = execute_expert_lane_install(
            &t_exp2,
            &registry,
            &profile,
            &stock,
            &dir,
            &rom_path,
            &report,
            &exp2_cfg,
            ExecutionJournal::default(),
            None,
        )
        .expect("explicit target succeeds");
        assert!(matches!(ok_res, ExpertLaneOutcome::Installed { .. }));
        assert_eq!(t_exp2.target_used.borrow().as_deref(), Some("EXP2"));

        // Verify preview_step5_commands resolves rom.boot_partitions using rom_path directory rather
        // than misleadingly joining onto stock_dir.
        let stock_only_dir = dir.join("stock_only");
        let rom_only_dir = dir.join("rom_only");
        fs::create_dir_all(&stock_only_dir).expect("stock_only dir");
        fs::create_dir_all(&rom_only_dir).expect("rom_only dir");
        let rom_zip_in_rom_dir = rom_only_dir.join("custom.zip");
        fs::write(&rom_zip_in_rom_dir, b"ROM_BYTES").expect("rom zip");
        let boot_bytes = b"ROM_BOOT_IMG".to_vec();
        let boot_sha = Sha256::digest_hex(&boot_bytes);

        let mut boot_recipe = registry
            .find_matching("bluejay", "Pixel 6a", Some("GX7AS"))
            .expect("recipe")
            .clone();
        boot_recipe.roms[0].boot_partitions = vec![StockPartitionImage {
            partition: "boot".to_string(),
            image_filename: "rom_boot.img".to_string(),
            sha256: boot_sha,
            bytes: boot_bytes.len() as u64,
            allow_critical_partition: false,
        }];
        let key = EphemeralSigningKey::from_seed([8u8; 32]);
        let bundle = SignedRegistryBundle::sign_with_metadata(
            "step5-boot-k1",
            "2026-12-01T00:00:00Z",
            1,
            Some("2027-12-01T00:00:00Z".to_string()),
            &[boot_recipe],
            &key,
        )
        .expect("signed bundle");
        let boot_reg =
            Registry::from_signed_bundle(&bundle, &key.verifying_key()).expect("verify bundle");
        let boot_input = Step5PreflightInput {
            operation: Step5Operation::GuidedInstall,
            expected_codename: "bluejay".to_string(),
            expected_model: "Pixel 6a".to_string(),
            expected_sku: Some("GX7AS".to_string()),
            android_profile: Some(profile),
            fastboot_probe: Some(fb),
            inspection_report: None,
            stock_dir: stock_only_dir.clone(),
            rom_path: Some(rom_zip_in_rom_dir),
            rom_project: Some("LineageOS".to_string()),
            rom_version: Some("24.0".to_string()),
            erasure_consent_granted: true,
            typed_expert_confirmation: None,
            requested_expert_partitions: Vec::new(),
        };
        assert_eq!(
            super::preview_rom_boot_path(&boot_input, "rom_boot.img"),
            rom_only_dir.join("rom_boot.img")
        );
        let no_rom_input = Step5PreflightInput {
            rom_path: None,
            ..boot_input.clone()
        };
        assert_eq!(
            super::preview_rom_boot_path(&no_rom_input, "rom_boot.img"),
            PathBuf::from("rom_boot.img")
        );
        let good_host = MockHostEnvironment {
            available_bytes: Ok(STEP5_DISK_HEADROOM_BYTES + 1_000_000),
            wake_status: HostWakeStatus {
                sleep_guarded: true,
                mechanism: "mock-wake".to_string(),
                on_ac_power: Some(true),
                detail: "awake".to_string(),
            },
        };
        let preview = preview_step5_commands(
            &boot_reg,
            &boot_input,
            Some("USB99"),
            BootloaderUnlockMethod::FastbootFlashingUnlock,
            &good_host,
        )
        .expect("boot partition preview succeeds");
        assert!(preview.commands_planned.iter().any(|c| {
            c.step_id == "first-flight-flash-boot"
                && c.redacted_args
                    .contains(&"<STAGED:rom_boot.img>".to_string())
        }));

        let _ = fs::remove_dir_all(&dir);
    }
}
