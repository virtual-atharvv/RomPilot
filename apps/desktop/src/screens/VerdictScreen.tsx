import { type FormEvent, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { CheckCircleIcon, CopyIcon, ShieldCheckIcon } from '../components/Icons';
import { formatI18n, t, type UiLocale } from '../i18n';
import {
  buildOfflinePreviewFlashPlan,
  buildOfflinePreviewOracle,
  buildOfflinePreviewPublicDevicePage,
  buildOfflinePreviewVaultBackup,
  buildOfflinePreviewVaultVerify,
  copyTextToClipboard,
  exportTextFile,
  formatBytesDisplay,
  formatUnlockPolicy,
  hasTauriRuntime,
  shortDigest,
  toErrorMessage,
  verdictBannerClass,
} from '../preview';
import type {
  ArtifactVerifyDto,
  BootloaderUnlockMethod,
  DeviceFamily,
  FetchedUpdateManifestDto,
  InspectionReport,
  LaunchedUpdateDto,
  OracleEvaluationDto,
  OracleViewState,
  PublicDevicePageDto,
  ReadOnlyFlashPlanPreviewDto,
  RegistryCompatibilityReport,
  RuntimeModeDto,
  ScoutScanViewState,
  StagedUpdateInstallDto,
  VaultBackupResultDto,
  VaultBackupVerifyDto,
  VaultRestoreResultDto,
  VerifiedUpdatePlan,
} from '../types';

const ALLOWED_VAULT_FOLDERS = ['DCIM', 'Pictures', 'Documents', 'Download'] as const;

export interface VerdictScreenProps {
  locale: UiLocale;
  runtimeInfo: RuntimeModeDto;
  scanResult: ScoutScanViewState | null;
  resetCounter: number;
  bundleJsonInput: string;
  verifyingKeyInput: string;
  oracleView: OracleViewState | null;
  latestInspection?: { report: InspectionReport; filePath?: string } | null;
  onBundleJsonChange: (value: string) => void;
  onVerifyingKeyChange: (value: string) => void;
  onOracleViewChange: (view: OracleViewState | null) => void;
  onOpenStep5?: () => void;
}

function extractVerdictEvidence(
  verdict: Record<string, unknown> | undefined,
): Array<{ source: string; key: string; value: string }> {
  if (!verdict || typeof verdict !== 'object') {
    return [];
  }
  const collectFromList = (list: unknown): Array<{ source: string; key: string; value: string }> => {
    if (!Array.isArray(list)) {
      return [];
    }
    return list
      .filter((item): item is Record<string, unknown> => Boolean(item) && typeof item === 'object')
      .map((item) => ({
        source: String(item.source ?? ''),
        key: String(item.key ?? ''),
        value: String(item.value ?? ''),
      }))
      .filter((item) => item.source.length > 0 || item.key.length > 0 || item.value.length > 0);
  };

  if ('evidence' in verdict) {
    return collectFromList(verdict.evidence);
  }
  for (const variantPayload of Object.values(verdict)) {
    if (variantPayload && typeof variantPayload === 'object' && 'evidence' in variantPayload) {
      return collectFromList((variantPayload as Record<string, unknown>).evidence);
    }
  }
  return [];
}

function formatDeviceFamilyLabel(locale: UiLocale, family?: DeviceFamily): string {
  switch (family) {
    case 'pixel':
      return t(locale, 'familyPixelLabel');
    case 'motorola':
      return t(locale, 'familyMotorolaLabel');
    case 'one_plus_global':
      return t(locale, 'familyOnePlusGlobalLabel');
    case 'xiaomi':
      return t(locale, 'familyXiaomiLabel');
    default:
      return t(locale, 'unavailableLabel');
  }
}

function formatUnlockMethodLabel(locale: UiLocale, method?: BootloaderUnlockMethod): string {
  switch (method) {
    case 'fastboot_flashing_unlock':
      return t(locale, 'step5UnlockMethodStandard');
    case 'fastboot_oem_unlock':
      return t(locale, 'step5UnlockMethodOem');
    case 'motorola_oem_unlock_key':
      return t(locale, 'step5UnlockMethodMotorola');
    case 'xiaomi_community_approval':
      return t(locale, 'step5UnlockMethodXiaomi');
    default:
      return t(locale, 'unavailableLabel');
  }
}

export function VerdictScreen({
  locale,
  runtimeInfo,
  scanResult,
  resetCounter,
  bundleJsonInput,
  verifyingKeyInput,
  oracleView,
  latestInspection = null,
  onBundleJsonChange,
  onVerifyingKeyChange,
  onOracleViewChange,
  onOpenStep5,
}: VerdictScreenProps) {
  const [prevResetCounter, setPrevResetCounter] = useState(resetCounter);
  const [oracleError, setOracleError] = useState<string | null>(null);
  const [isOracleBusy, setIsOracleBusy] = useState(false);

  const [rehearsalStockShaInput, setRehearsalStockShaInput] = useState('');
  const [rehearsalRomShaInput, setRehearsalRomShaInput] = useState('');
  const [rehearsalConsent, setRehearsalConsent] = useState(false);
  const [selectedRomIdx, setSelectedRomIdx] = useState(0);
  const [planPreview, setPlanPreview] = useState<ReadOnlyFlashPlanPreviewDto | null>(null);
  const [planPreviewError, setPlanPreviewError] = useState<string | null>(null);
  const [isRehearsingPlan, setIsRehearsingPlan] = useState(false);

  const [artifactPathInput, setArtifactPathInput] = useState('');
  const [artifactShaInput, setArtifactShaInput] = useState('');
  const [artifactVerifyResult, setArtifactVerifyResult] = useState<ArtifactVerifyDto | null>(null);
  const [vaultError, setVaultError] = useState<string | null>(null);
  const [isVaultBusy, setIsVaultBusy] = useState(false);

  const [backupRootInput, setBackupRootInput] = useState('');
  const [backupTargetInput, setBackupTargetInput] = useState('');
  const [selectedBackupFolders, setSelectedBackupFolders] = useState<string[]>([
    ...ALLOWED_VAULT_FOLDERS,
  ]);
  const [vaultBackupResult, setVaultBackupResult] = useState<VaultBackupResultDto | null>(null);
  const [vaultVerifyResult, setVaultVerifyResult] = useState<VaultBackupVerifyDto | null>(null);
  const [vaultRestoreResult, setVaultRestoreResult] = useState<VaultRestoreResultDto | null>(null);
  const [confirmVaultRestore, setConfirmVaultRestore] = useState(false);
  const [vaultMediaError, setVaultMediaError] = useState<string | null>(null);
  const [isVaultMediaBusy, setIsVaultMediaBusy] = useState(false);

  const [gaManifestUrlInput, setGaManifestUrlInput] = useState('');
  const [gaManifestInput, setGaManifestInput] = useState('');
  const [gaKeyInput, setGaKeyInput] = useState('');
  const [gaUpdatePlan, setGaUpdatePlan] = useState<VerifiedUpdatePlan | null>(null);
  const [gaRegistryCompat, setGaRegistryCompat] = useState<RegistryCompatibilityReport | null>(null);
  const [gaVerifierError, setGaVerifierError] = useState<string | null>(null);
  const [isGaVerifying, setIsGaVerifying] = useState(false);
  const [confirmDownloadUpdate, setConfirmDownloadUpdate] = useState(false);
  const [stagedUpdate, setStagedUpdate] = useState<StagedUpdateInstallDto | null>(null);
  const [isStagingUpdate, setIsStagingUpdate] = useState(false);
  const [confirmLaunchUpdate, setConfirmLaunchUpdate] = useState(false);
  const [launchedUpdate, setLaunchedUpdate] = useState<LaunchedUpdateDto | null>(null);
  const [isLaunchingUpdate, setIsLaunchingUpdate] = useState(false);
  const [liveFlashLock, setLiveFlashLock] = useState<boolean | null>(null);
  const [copyStatus, setCopyStatus] = useState<string | null>(null);
  const [oracleCopyStatus, setOracleCopyStatus] = useState<string | null>(null);
  const [publicPage, setPublicPage] = useState<PublicDevicePageDto | null>(null);
  const [publicPageStatus, setPublicPageStatus] = useState<string | null>(null);
  const [isExportingPage, setIsExportingPage] = useState(false);

  if (prevResetCounter !== resetCounter) {
    setPrevResetCounter(resetCounter);
    setOracleError(null);
    setCopyStatus(null);
    setOracleCopyStatus(null);
    setPublicPage(null);
    setPublicPageStatus(null);
    setPlanPreview(null);
    setPlanPreviewError(null);
    setRehearsalConsent(false);
    setVaultBackupResult(null);
    setVaultVerifyResult(null);
    setVaultRestoreResult(null);
    setConfirmVaultRestore(false);
    setVaultMediaError(null);
  }

  async function handleExportPublicDevicePage() {
    if (!scanResult) {
      setPublicPageStatus('Scan or import a phone report in Step 1 first.');
      return;
    }
    setIsExportingPage(true);
    setPublicPageStatus(null);
    const dropSummary = latestInspection
      ? `${latestInspection.report.trust_label} (${latestInspection.report.redacted_file_label})`
      : null;
    const sourcesSummary = oracleView?.dto.assessment.matched_recipe
      ? `Matched recipe lists ${oracleView.dto.assessment.matched_recipe.roms.length} verified build(s) for ${oracleView.dto.assessment.matched_recipe.codename}.`
      : null;

    if (!hasTauriRuntime()) {
      setPublicPage(
        buildOfflinePreviewPublicDevicePage(scanResult.data.report, sourcesSummary, dropSummary),
      );
      setIsExportingPage(false);
      return;
    }
    try {
      const dto = await invoke<PublicDevicePageDto>('export_public_device_page', {
        report: scanResult.data.report,
        officialSourcesSummary: sourcesSummary,
        latestDropCheckSummary: dropSummary,
      });
      setPublicPage(dto);
    } catch (error: unknown) {
      setPublicPageStatus(`Public device page generation failed: ${toErrorMessage(error)}`);
    } finally {
      setIsExportingPage(false);
    }
  }

  async function handleEvaluateSignedRegistry() {
    if (!scanResult) {
      setOracleError('Run a Scout device scan first.');
      return;
    }
    setIsOracleBusy(true);
    setOracleError(null);
    if (!hasTauriRuntime()) {
      const preview = buildOfflinePreviewOracle('unverified_registry');
      onOracleViewChange({
        source: 'browser-preview',
        scenarioLabel: null,
        dto: {
          assessment: preview.assessment,
          signature_error: bundleJsonInput.trim()
            ? 'Ed25519 signature verification requires the Tauri desktop runtime.'
            : null,
          loaded_recipes_count: 0,
        },
      });
      setIsOracleBusy(false);
      return;
    }
    try {
      const dto = await invoke<OracleEvaluationDto>('evaluate_oracle_verdict', {
        profile: scanResult.data.report.profile,
        bundleJson: bundleJsonInput.trim() || null,
        verifyingKeyHex: verifyingKeyInput.trim() || null,
      });
      onOracleViewChange({
        source: scanResult.source,
        scenarioLabel: null,
        dto,
      });
    } catch (error: unknown) {
      setOracleError(`Oracle evaluation failed: ${toErrorMessage(error)}`);
    } finally {
      setIsOracleBusy(false);
    }
  }

  async function handleRehearseFlashPlan() {
    if (!scanResult) {
      setPlanPreviewError('Run a Scout device scan first.');
      return;
    }
    setIsRehearsingPlan(true);
    setPlanPreviewError(null);
    if (!hasTauriRuntime()) {
      setPlanPreview(
        buildOfflinePreviewFlashPlan(
          scanResult.data.report.profile,
          rehearsalStockShaInput,
          rehearsalRomShaInput,
          rehearsalConsent,
        ),
      );
      setIsRehearsingPlan(false);
      return;
    }
    try {
      const dto = await invoke<ReadOnlyFlashPlanPreviewDto>('preview_read_only_flash_plan', {
        profile: scanResult.data.report.profile,
        bundleJson: bundleJsonInput.trim() || null,
        verifyingKeyHex: verifyingKeyInput.trim() || null,
        stockSha256: rehearsalStockShaInput.trim(),
        romSha256: rehearsalRomShaInput.trim(),
        erasureConsentGranted: rehearsalConsent,
      });
      setPlanPreview(dto);
    } catch (error: unknown) {
      setPlanPreview(null);
      setPlanPreviewError(`Zero-write plan rehearsal failed: ${toErrorMessage(error)}`);
    } finally {
      setIsRehearsingPlan(false);
    }
  }

  function handleToggleBackupFolder(folder: string, checked: boolean) {
    setSelectedBackupFolders((prev) => {
      if (checked) {
        return ALLOWED_VAULT_FOLDERS.filter((item) => item === folder || prev.includes(item));
      }
      return prev.filter((item) => item !== folder);
    });
  }

  async function handleBackupDeviceMedia() {
    setVaultMediaError(null);
    setVaultVerifyResult(null);
    setVaultRestoreResult(null);
    const trimmedRoot = backupRootInput.trim();
    if (!trimmedRoot) {
      setVaultMediaError('Provide a clean absolute backup root directory.');
      return;
    }
    if (selectedBackupFolders.length === 0) {
      setVaultMediaError('Select at least one allowed /sdcard/ media folder.');
      return;
    }
    setIsVaultMediaBusy(true);
    if (!hasTauriRuntime()) {
      setVaultBackupResult(buildOfflinePreviewVaultBackup(selectedBackupFolders));
      setIsVaultMediaBusy(false);
      return;
    }
    try {
      const dto = await invoke<VaultBackupResultDto>('backup_device_media_to_vault', {
        targetSerial: backupTargetInput.trim() || null,
        backupRootDir: trimmedRoot,
        folders: selectedBackupFolders,
      });
      setVaultBackupResult(dto);
    } catch (error: unknown) {
      setVaultBackupResult(null);
      setVaultMediaError(`Media backup failed (0 device writes): ${toErrorMessage(error)}`);
    } finally {
      setIsVaultMediaBusy(false);
    }
  }

  async function handleVerifyBackupManifest() {
    setVaultMediaError(null);
    const trimmedRoot = backupRootInput.trim();
    if (!trimmedRoot) {
      setVaultMediaError('Provide the local backup root directory containing manifest.json.');
      return;
    }
    setIsVaultMediaBusy(true);
    if (!hasTauriRuntime()) {
      setVaultVerifyResult(buildOfflinePreviewVaultVerify());
      setIsVaultMediaBusy(false);
      return;
    }
    try {
      const dto = await invoke<VaultBackupVerifyDto>('verify_local_backup_manifest', {
        backupRootDir: trimmedRoot,
      });
      setVaultVerifyResult(dto);
    } catch (error: unknown) {
      setVaultVerifyResult(null);
      setVaultMediaError(`Backup manifest verification failed: ${toErrorMessage(error)}`);
    } finally {
      setIsVaultMediaBusy(false);
    }
  }

  async function handleRestoreDeviceMedia() {
    if (!runtimeInfo.real_flash_enabled) {
      setVaultMediaError(t(locale, 'vaultRestoreDisabledR2Notice'));
      return;
    }
    if (!confirmVaultRestore) {
      setVaultMediaError('Explicit confirmation checkbox is required before pushing media to /sdcard/.');
      return;
    }
    const trimmedRoot = backupRootInput.trim();
    if (!trimmedRoot) {
      setVaultMediaError('Provide the verified local backup root directory.');
      return;
    }
    setVaultMediaError(null);
    setVaultRestoreResult(null);
    if (!hasTauriRuntime()) {
      setVaultMediaError('Device media restore requires the Tauri test-flash desktop runtime.');
      return;
    }
    setIsVaultMediaBusy(true);
    try {
      const dto = await invoke<VaultRestoreResultDto>('restore_device_media_from_vault', {
        targetSerial: backupTargetInput.trim() || null,
        backupRootDir: trimmedRoot,
      });
      setVaultRestoreResult(dto);
    } catch (error: unknown) {
      setVaultRestoreResult(null);
      setVaultMediaError(`Verified media restore refused/failed: ${toErrorMessage(error)}`);
    } finally {
      setIsVaultMediaBusy(false);
    }
  }

  async function handleVerifyLocalArtifact(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const trimmedPath = artifactPathInput.trim();
    const trimmedSha = artifactShaInput.trim();
    if (!trimmedPath || !trimmedSha) {
      setVaultError('Provide both a local file path and expected 64-character SHA-256 hex digest.');
      return;
    }
    setIsVaultBusy(true);
    setVaultError(null);
    setCopyStatus(null);
    if (!hasTauriRuntime()) {
      setArtifactVerifyResult({
        verified: false,
        actual_sha256: null,
        bytes: null,
        message: 'Local file SHA-256 verification requires the Tauri desktop runtime.',
        backup_limitation_notice: t(locale, 'vaultBackupNotice'),
      });
      setIsVaultBusy(false);
      return;
    }
    try {
      const dto = await invoke<ArtifactVerifyDto>('verify_local_artifact_sha256', {
        filePath: trimmedPath,
        expectedSha256: trimmedSha,
      });
      setArtifactVerifyResult(dto);
    } catch (error: unknown) {
      setArtifactVerifyResult(null);
      setVaultError(`Artifact verification failed: ${toErrorMessage(error)}`);
    } finally {
      setIsVaultBusy(false);
    }
  }

  const updaterFlashBlocked = Boolean(liveFlashLock ?? runtimeInfo.active_flash_in_progress);

  async function checkUpdaterFlashBlocked(): Promise<boolean> {
    if (runtimeInfo.active_flash_in_progress) {
      setLiveFlashLock(true);
      return true;
    }
    if (!hasTauriRuntime()) {
      return false;
    }
    try {
      const mode = await invoke<RuntimeModeDto>('get_runtime_mode');
      if (mode && typeof mode.active_flash_in_progress === 'boolean') {
        setLiveFlashLock(mode.active_flash_in_progress);
        return mode.active_flash_in_progress;
      }
    } catch {
      // Fall back to runtimeInfo prop when get_runtime_mode is unavailable in mocks.
    }
    return false;
  }

  async function handleFetchUpdateManifestUrl() {
    setGaVerifierError(null);
    setGaUpdatePlan(null);
    setGaRegistryCompat(null);
    setStagedUpdate(null);
    setLaunchedUpdate(null);
    setConfirmDownloadUpdate(false);
    setConfirmLaunchUpdate(false);
    const manifestUrl = gaManifestUrlInput.trim();
    const keyHex = gaKeyInput.trim() || null;
    if (!manifestUrl) {
      setGaVerifierError('Allowlisted HTTPS update manifest URL is required.');
      return;
    }
    if (!hasTauriRuntime()) {
      setGaVerifierError(
        'Allowlisted HTTPS update manifest fetch & Ed25519 verification requires the Tauri desktop runtime.',
      );
      return;
    }
    if (await checkUpdaterFlashBlocked()) {
      setGaVerifierError(t(locale, 'updaterActiveFlashBlockedNotice'));
      return;
    }
    setIsGaVerifying(true);
    try {
      const fetched = await invoke<FetchedUpdateManifestDto>('fetch_signed_update_manifest', {
        manifestUrl,
        verifyingKeyHex: keyHex,
      });
      setGaManifestInput(fetched.manifest_json);
      setGaUpdatePlan(fetched.plan);
    } catch (error: unknown) {
      setGaVerifierError(`Update URL fetch refused (fail-closed): ${toErrorMessage(error)}`);
    } finally {
      setIsGaVerifying(false);
    }
  }

  async function handleVerifyUpdateManifest() {
    setGaVerifierError(null);
    setGaUpdatePlan(null);
    setGaRegistryCompat(null);
    setStagedUpdate(null);
    setLaunchedUpdate(null);
    setConfirmDownloadUpdate(false);
    setConfirmLaunchUpdate(false);
    const manifestJson = gaManifestInput.trim();
    const keyHex = gaKeyInput.trim() || null;
    if (!manifestJson) {
      setGaVerifierError('Signed update manifest JSON is required.');
      return;
    }
    if (!hasTauriRuntime()) {
      setGaVerifierError(
        'Ed25519 update signature & SemVer verification requires the Tauri desktop runtime.',
      );
      return;
    }
    if (await checkUpdaterFlashBlocked()) {
      setGaVerifierError(t(locale, 'updaterActiveFlashBlockedNotice'));
      return;
    }
    setIsGaVerifying(true);
    try {
      const plan = await invoke<VerifiedUpdatePlan>('verify_signed_update_manifest', {
        manifestJson,
        verifyingKeyHex: keyHex,
      });
      setGaUpdatePlan(plan);
    } catch (error: unknown) {
      setGaVerifierError(`Update manifest refused (fail-closed): ${toErrorMessage(error)}`);
    } finally {
      setIsGaVerifying(false);
    }
  }

  async function handleStageVerifiedUpdate() {
    setGaVerifierError(null);
    setStagedUpdate(null);
    setLaunchedUpdate(null);
    setConfirmLaunchUpdate(false);
    const manifestJson = gaManifestInput.trim();
    const keyHex = gaKeyInput.trim() || null;
    if (!manifestJson || !gaUpdatePlan) {
      setGaVerifierError('Verify a signed update manifest first before staging the installer.');
      return;
    }
    if (!confirmDownloadUpdate) {
      setGaVerifierError('Explicit user download confirmation is required before staging.');
      return;
    }
    if (!hasTauriRuntime()) {
      setGaVerifierError('Staging verified update installers requires the Tauri desktop runtime.');
      return;
    }
    if (await checkUpdaterFlashBlocked()) {
      setGaVerifierError(t(locale, 'updaterActiveFlashBlockedNotice'));
      return;
    }
    setIsStagingUpdate(true);
    try {
      const staged = await invoke<StagedUpdateInstallDto>('stage_verified_app_update', {
        manifestJson,
        verifyingKeyHex: keyHex,
        userConfirmedDownload: confirmDownloadUpdate,
      });
      setStagedUpdate(staged);
    } catch (error: unknown) {
      setGaVerifierError(`Update download/stage refused (fail-closed): ${toErrorMessage(error)}`);
    } finally {
      setIsStagingUpdate(false);
    }
  }

  async function handleLaunchStagedUpdate() {
    setGaVerifierError(null);
    setLaunchedUpdate(null);
    if (!stagedUpdate) {
      setGaVerifierError('Stage and SHA-256 verify an update installer first.');
      return;
    }
    if (!confirmLaunchUpdate) {
      setGaVerifierError('Explicit user confirmation is required before launching the installer.');
      return;
    }
    if (!hasTauriRuntime()) {
      setGaVerifierError('OS installer handoff requires the Tauri desktop runtime.');
      return;
    }
    if (await checkUpdaterFlashBlocked()) {
      setGaVerifierError(t(locale, 'updaterActiveFlashBlockedNotice'));
      return;
    }
    setIsLaunchingUpdate(true);
    try {
      const launched = await invoke<LaunchedUpdateDto>('launch_staged_app_update', {
        userConfirmedInstall: confirmLaunchUpdate,
      });
      setLaunchedUpdate(launched);
    } catch (error: unknown) {
      setGaVerifierError(`Installer launch refused (fail-closed): ${toErrorMessage(error)}`);
    } finally {
      setIsLaunchingUpdate(false);
    }
  }

  async function handleCheckRegistryCompat() {
    setGaVerifierError(null);
    setGaRegistryCompat(null);
    setGaUpdatePlan(null);
    const bundleJson = gaManifestInput.trim();
    const keyHex = gaKeyInput.trim() || null;
    if (!bundleJson) {
      setGaVerifierError('Signed registry bundle JSON is required.');
      return;
    }
    if (!hasTauriRuntime()) {
      setGaVerifierError(
        'Registry 1.0.0 compatibility verification requires the Tauri desktop runtime.',
      );
      return;
    }
    setIsGaVerifying(true);
    try {
      const compat = await invoke<RegistryCompatibilityReport>(
        'check_registry_format_compatibility',
        {
          bundleJson,
          verifyingKeyHex: keyHex,
        },
      );
      setGaRegistryCompat(compat);
    } catch (error: unknown) {
      setGaVerifierError(`Registry bundle refused (fail-closed): ${toErrorMessage(error)}`);
    } finally {
      setIsGaVerifying(false);
    }
  }

  return (
    <>
      <section className="card" aria-labelledby="oracle-heading">
        <h2 id="oracle-heading">
          <ShieldCheckIcon size={17} />
          <span>{t(locale, 'oracleHeading')}</span>
        </h2>
        <p className="panel-hint">{t(locale, 'oracleDescription')}</p>

        <div className="pairing-panel">
          <h3>{t(locale, 'oracleSectionSubheading')}</h3>
          <label className="field-label" htmlFor="oracle-bundle-json">
            {t(locale, 'oracleBundleJsonLabel')}
            <textarea
              id="oracle-bundle-json"
              className="textarea-input"
              value={bundleJsonInput}
              onChange={(e) => onBundleJsonChange(e.target.value)}
              placeholder='{"schema_version":"rompilot.registry.v1",...}'
            />
          </label>
          {runtimeInfo.dev_key_override_enabled && (
            <label
              className="field-label"
              htmlFor="oracle-verifying-key"
              style={{ marginTop: '0.65rem' }}
            >
              {t(locale, 'oracleDevKeyLabel')}
              <input
                id="oracle-verifying-key"
                type="text"
                className="text-input"
                value={verifyingKeyInput}
                onChange={(e) => onVerifyingKeyChange(e.target.value)}
                placeholder="64-character hex public verifying key (debug dev-key-override only)"
              />
            </label>
          )}
          <div className="actions-row" style={{ marginTop: '0.65rem' }}>
            <button
              type="button"
              className="primary-button"
              onClick={() => void handleEvaluateSignedRegistry()}
              disabled={isOracleBusy || !scanResult}
            >
              <CheckCircleIcon size={15} />
              <span>
                {isOracleBusy ? t(locale, 'oracleVerifyingButton') : t(locale, 'oracleVerifyButton')}
              </span>
            </button>
          </div>
        </div>

        <div aria-live="polite">
          {oracleError && (
            <p className="notice notice-error" role="alert">
              {oracleError}
            </p>
          )}

          {oracleView &&
            (() => {
              const assessment = oracleView.dto.assessment;
              const matchedRecipe = assessment.matched_recipe;
              const isTierA = Boolean(assessment.hardware_attested) && assessment.experimental === false;
              const evidenceItems = extractVerdictEvidence(assessment.verdict);
              const resolvedFamily = assessment.device_family ?? matchedRecipe?.family;
              const resolvedUnlockMethod = assessment.unlock_method ?? matchedRecipe?.unlock_method;
              return (
                <>
                  {oracleView.dto.signature_error && (
                    <p className="notice notice-error" role="alert">
                      {t(locale, 'oracleSignatureErrorPrefix')} {oracleView.dto.signature_error}
                    </p>
                  )}

                  <div className={verdictBannerClass(assessment.verdict_kind)}>
                    <div className="pills-row" style={{ marginTop: 0 }}>
                      <span className="pill">
                        {formatI18n(locale, 'oracleVerdictPill', {
                          kind: assessment.verdict_kind,
                        })}
                      </span>
                      <span
                        className={
                          assessment.registry_verified ? 'pill pill-safe' : 'pill pill-danger'
                        }
                      >
                        {t(locale, 'oracleRegistrySignatureLabel')}{' '}
                        {assessment.registry_verified
                          ? `${t(locale, 'oracleRegistryVerifiedLabel')}${assessment.registry_key_id ? ` (${assessment.registry_key_id})` : ''}`
                          : t(locale, 'oracleRegistryUnverifiedLabel')}
                      </span>
                      {oracleView.dto.trust_tier && (
                        <span className="pill">
                          {t(locale, 'oracleTrustTierLabel')}{' '}
                          {oracleView.dto.trust_tier === 'PinnedProductionKey'
                            ? t(locale, 'oracleTrustTierPinned')
                            : t(locale, 'oracleTrustTierUnpinned')}
                        </span>
                      )}
                      {matchedRecipe && (
                        <span className={isTierA ? 'pill pill-safe' : 'pill pill-warn'}>
                          {isTierA ? t(locale, 'oracleTierABadge') : t(locale, 'oracleTierBBadge')}
                        </span>
                      )}
                    </div>
                    <h3 className="verdict-headline">{assessment.headline}</h3>
                    <p className="verdict-why">
                      <strong>{t(locale, 'oracleWhyLabel')}</strong> {assessment.why_summary}
                    </p>
                  </div>

                  {assessment.prerequisites.length > 0 && (
                    <div className="subblock">
                      <h3>
                        {formatI18n(locale, 'oraclePrerequisitesHeading', {
                          count: assessment.prerequisites.length,
                        })}
                      </h3>
                      <ul className="evidence-list">
                        {assessment.prerequisites.map((item, idx) => (
                          <li key={`${idx}-${item}`}>{item}</li>
                        ))}
                      </ul>
                    </div>
                  )}

                  {matchedRecipe && (
                    <div className="subblock">
                      <h3>{t(locale, 'oracleMatchedRecipeHeading')}</h3>
                      <dl className="scan-grid">
                        <div className="scan-field">
                          <dt>{t(locale, 'oracleCodenameLabel')}</dt>
                          <dd>{matchedRecipe.codename}</dd>
                        </div>
                        <div className="scan-field">
                          <dt>{t(locale, 'oracleModelsLabel')}</dt>
                          <dd>{matchedRecipe.models.join(', ')}</dd>
                        </div>
                        <div className="scan-field">
                          <dt>{t(locale, 'oracleSkusLabel')}</dt>
                          <dd>
                            {matchedRecipe.skus.length > 0
                              ? matchedRecipe.skus.join(', ')
                              : t(locale, 'oracleAnySkuLabel')}
                          </dd>
                        </div>
                        <div className="scan-field">
                          <dt>{t(locale, 'oracleDeviceFamilyLabel')}</dt>
                          <dd>{formatDeviceFamilyLabel(locale, resolvedFamily)}</dd>
                        </div>
                        <div className="scan-field">
                          <dt>{t(locale, 'oracleUnlockMethodLabel')}</dt>
                          <dd>{formatUnlockMethodLabel(locale, resolvedUnlockMethod)}</dd>
                        </div>
                        <div className="scan-field">
                          <dt>{t(locale, 'oracleUnlockPolicyLabel')}</dt>
                          <dd>{formatUnlockPolicy(matchedRecipe.unlock_policy)}</dd>
                        </div>
                        <div className="scan-field">
                          <dt>{t(locale, 'oracleTypedActionsLabel')}</dt>
                          <dd>{matchedRecipe.actions.join(', ')}</dd>
                        </div>
                      </dl>

                      {matchedRecipe.roms.length > 0 && (
                        <div style={{ marginTop: '0.75rem' }}>
                          <h3>
                            {formatI18n(locale, 'oracleMatchedRomsHeading', {
                              count: matchedRecipe.roms.length,
                            })}
                          </h3>
                          <ul className="build-card-list">
                            {matchedRecipe.roms.map((rom, idx) => (
                              <li
                                className="build-card"
                                key={`${rom.project}-${rom.version}-${rom.sha256}-${idx}`}
                              >
                                <div className="section-header-row" style={{ marginBottom: 0 }}>
                                  <strong>
                                    {rom.project} {rom.version}
                                  </strong>
                                  <span className="pill">
                                    {rom.min_anti_rollback !== null
                                      ? formatI18n(locale, 'oracleRomMinArbLabel', {
                                          arb: rom.min_anti_rollback,
                                        })
                                      : t(locale, 'oracleRomNoArbLabel')}
                                  </span>
                                </div>
                                <div className="build-sha-row">
                                  <span>SHA-256:</span>
                                  <code title={rom.sha256}>{shortDigest(rom.sha256)}</code>
                                  <button
                                    type="button"
                                    className="secondary-button button-sm"
                                    onClick={() =>
                                      void copyTextToClipboard(
                                        rom.sha256,
                                        `${rom.project} ${rom.version} SHA-256`,
                                        setOracleCopyStatus,
                                      )
                                    }
                                  >
                                    <CopyIcon size={12} />
                                    <span>{t(locale, 'copyLabel')}</span>
                                  </button>
                                </div>
                              </li>
                            ))}
                          </ul>
                          {oracleCopyStatus && (
                            <p className="panel-hint" style={{ marginBottom: 0 }}>
                              {oracleCopyStatus}
                            </p>
                          )}
                        </div>
                      )}
                    </div>
                  )}

                  {evidenceItems.length > 0 && (
                    <div className="subblock">
                      <h3>
                        {formatI18n(locale, 'oracleEvidenceHeading', {
                          count: evidenceItems.length,
                        })}
                      </h3>
                      <ul className="evidence-list">
                        {evidenceItems.map((item, idx) => (
                          <li key={`${item.source}-${item.key}-${idx}`}>
                            <code>
                              {item.source}.{item.key}
                            </code>{' '}
                            = <span>{item.value}</span>
                          </li>
                        ))}
                      </ul>
                    </div>
                  )}

                  <div className="oracle-grid" style={{ marginTop: '1rem' }}>
                    <div className="pairing-panel">
                      <h3>{t(locale, 'oracleNextStepsHeading')}</h3>
                      <ul className="evidence-list">
                        {assessment.next_steps.map((step, idx) => (
                          <li key={`${idx}-${step}`}>{step}</li>
                        ))}
                      </ul>
                    </div>
                    <div className="pairing-panel">
                      <h3>{t(locale, 'oracleSafetyNotesHeading')}</h3>
                      <ul className="evidence-list">
                        {assessment.safety_notes.map((note, idx) => (
                          <li key={`${idx}-${note}`}>{note}</li>
                        ))}
                      </ul>
                    </div>
                  </div>

                  {onOpenStep5 && (
                    <p
                      className={isTierA ? 'notice notice-live' : 'notice notice-preview'}
                      style={{ marginTop: '0.85rem' }}
                    >
                      {isTierA
                        ? t(locale, 'oracleStep5R4TierANotice')
                        : t(locale, 'oracleStep5R4TierBNotice')}
                    </p>
                  )}

                  <div className="actions-row" style={{ marginTop: '0.85rem' }}>
                    <button
                      type="button"
                      className="secondary-button"
                      disabled={!scanResult || isExportingPage}
                      onClick={() => void handleExportPublicDevicePage()}
                    >
                      {t(locale, 'publicPageExportButton')}
                    </button>
                    {onOpenStep5 && (
                      <button type="button" className="secondary-button" onClick={onOpenStep5}>
                        {t(locale, 'step5OpenPreflightCta')}
                      </button>
                    )}
                  </div>
                </>
              );
            })()}
        </div>

        <div className="subblock panel-block">
          <div className="section-header-row">
            <h3>{t(locale, 'publicPageHeading')}</h3>
            <button
              type="button"
              className="secondary-button button-sm"
              disabled={!scanResult || isExportingPage}
              onClick={() => void handleExportPublicDevicePage()}
            >
              {t(locale, 'publicPageExportButton')}
            </button>
          </div>
          <p className="panel-hint">{t(locale, 'publicPageDescription')}</p>
          {publicPageStatus && <p className="panel-hint">{publicPageStatus}</p>}
          {publicPage && (
            <div style={{ marginTop: '0.65rem' }}>
              <div className="actions-row">
                <button
                  type="button"
                  className="secondary-button button-sm"
                  onClick={() =>
                    void copyTextToClipboard(
                      publicPage.markdown,
                      `${publicPage.codename} device page`,
                      setPublicPageStatus,
                    )
                  }
                >
                  <CopyIcon size={12} />
                  <span>{t(locale, 'copyLabel')}</span>
                </button>
                <button
                  type="button"
                  className="primary-button button-sm"
                  onClick={() =>
                    exportTextFile(
                      `rompilot-device-${publicPage.codename}.md`,
                      publicPage.markdown,
                      'text/markdown;charset=utf-8',
                      setPublicPageStatus,
                    )
                  }
                >
                  {t(locale, 'publicPageDownloadButton')}
                </button>
              </div>
              <pre className="export-preview">{publicPage.markdown}</pre>
            </div>
          )}
        </div>

        <div className="subblock panel-block">
          <div className="section-header-row">
            <h3>{t(locale, 'planRehearsalHeading')}</h3>
            <span className="pill pill-safe">
              {formatI18n(locale, 'planRehearsalZeroWritesPill', {
                count: planPreview?.device_writes_executed ?? 0,
              })}
            </span>
          </div>
          <p className="panel-hint">{t(locale, 'planRehearsalDescription')}</p>

          {(() => {
            const matchedRoms = oracleView?.dto.assessment.matched_recipe?.roms ?? [];
            const activeRom = matchedRoms[selectedRomIdx] ?? matchedRoms[0] ?? null;
            return (
              <div className="pairing-form" style={{ marginTop: '0.65rem' }}>
                <label className="field-label" htmlFor="rehearsal-stock-sha">
                  {t(locale, 'planRehearsalStockShaLabel')}
                  <input
                    id="rehearsal-stock-sha"
                    type="text"
                    className="text-input"
                    value={rehearsalStockShaInput}
                    onChange={(e) => setRehearsalStockShaInput(e.target.value)}
                    placeholder="64 lowercase hex characters"
                  />
                </label>

                <label className="field-label" htmlFor="rehearsal-rom-sha">
                  {t(locale, 'planRehearsalRomShaLabel')}
                  <input
                    id="rehearsal-rom-sha"
                    type="text"
                    className="text-input"
                    value={rehearsalRomShaInput}
                    onChange={(e) => setRehearsalRomShaInput(e.target.value)}
                    placeholder="64 lowercase hex characters"
                  />
                </label>

                {matchedRoms.length > 0 && activeRom && (
                  <div className="actions-row">
                    {matchedRoms.length > 1 && (
                      <select
                        aria-label="Matched ROM"
                        className="text-input"
                        value={String(selectedRomIdx)}
                        onChange={(e) => setSelectedRomIdx(Number(e.target.value))}
                      >
                        {matchedRoms.map((rom, idx) => (
                          <option key={`${rom.project}-${rom.version}-${idx}`} value={idx}>
                            {rom.project} {rom.version}
                          </option>
                        ))}
                      </select>
                    )}
                    <button
                      type="button"
                      className="secondary-button button-sm"
                      onClick={() => setRehearsalRomShaInput(activeRom.sha256)}
                    >
                      {t(locale, 'planRehearsalUseMatchedRomButton')}
                    </button>
                  </div>
                )}

                <label
                  className="notice notice-preview"
                  htmlFor="rehearsal-erasure-consent"
                  style={{
                    display: 'flex',
                    gap: '0.55rem',
                    alignItems: 'center',
                    cursor: 'pointer',
                  }}
                >
                  <input
                    id="rehearsal-erasure-consent"
                    type="checkbox"
                    checked={rehearsalConsent}
                    onChange={(e) => setRehearsalConsent(e.target.checked)}
                  />
                  <span>{t(locale, 'planRehearsalConsentLabel')}</span>
                </label>

                <div className="actions-row">
                  <button
                    type="button"
                    className="primary-button"
                    disabled={isRehearsingPlan || !scanResult}
                    onClick={() => void handleRehearseFlashPlan()}
                  >
                    {isRehearsingPlan
                      ? t(locale, 'planRehearsalRunningButton')
                      : t(locale, 'planRehearsalRunButton')}
                  </button>
                </div>
              </div>
            );
          })()}

          <div aria-live="polite" style={{ marginTop: '0.75rem' }}>
            {planPreviewError && (
              <p className="notice notice-error" role="alert">
                {planPreviewError}
              </p>
            )}

            {planPreview && (
              <div>
                <div className="pills-row">
                  <span className="pill pill-safe">
                    {formatI18n(locale, 'planRehearsalZeroWritesPill', {
                      count: planPreview.device_writes_executed,
                    })}
                  </span>
                  <span className="pill">
                    {formatI18n(locale, 'oracleVerdictPill', {
                      kind: planPreview.assessment.verdict_kind,
                    })}
                  </span>
                  <span
                    className={
                      planPreview.production_r4_eligible ? 'pill pill-safe' : 'pill pill-warn'
                    }
                  >
                    {planPreview.production_r4_eligible
                      ? t(locale, 'oracleTierABadge')
                      : t(locale, 'oracleTierBBadge')}
                  </span>
                  {planPreview.trust_tier && (
                    <span className="pill">
                      {t(locale, 'oracleTrustTierLabel')}{' '}
                      {planPreview.trust_tier === 'PinnedProductionKey'
                        ? t(locale, 'oracleTrustTierPinned')
                        : t(locale, 'oracleTrustTierUnpinned')}
                    </span>
                  )}
                </div>

                {planPreview.production_r4_reason && (
                  <p className="notice notice-preview" style={{ marginTop: '0.55rem' }}>
                    {planPreview.production_r4_reason}
                  </p>
                )}

                {planPreview.signature_error && (
                  <p className="notice notice-error" role="alert" style={{ marginTop: '0.55rem' }}>
                    {t(locale, 'oracleSignatureErrorPrefix')} {planPreview.signature_error}
                  </p>
                )}

                {planPreview.refusal_reason && (
                  <p className="notice notice-error" role="alert" style={{ marginTop: '0.55rem' }}>
                    {t(locale, 'planRehearsalRefusedPrefix')} {planPreview.refusal_reason}
                  </p>
                )}

                {planPreview.plan && (
                  <div style={{ marginTop: '0.75rem' }}>
                    <h4>
                      {formatI18n(locale, 'planRehearsalStepsHeading', {
                        count: planPreview.plan.steps.length,
                        codename: planPreview.plan.codename,
                      })}
                    </h4>
                    <ol className="evidence-list">
                      {planPreview.plan.steps.map((step, idx) => (
                        <li key={step.id} style={{ marginBottom: '0.55rem' }}>
                          <div className="pills-row" style={{ marginTop: 0 }}>
                            <strong>
                              {idx + 1}. {step.id} ({step.action})
                            </strong>
                            <span className={step.destructive ? 'pill pill-warn' : 'pill pill-safe'}>
                              {step.destructive
                                ? t(locale, 'planRehearsalDestructivePill')
                                : t(locale, 'planRehearsalNonDestructivePill')}
                            </span>
                            <span className={step.interrupt_safe ? 'pill pill-safe' : 'pill'}>
                              {step.interrupt_safe
                                ? t(locale, 'step5InterruptSafePill')
                                : t(locale, 'step5NonInterruptSafePill')}
                            </span>
                            {step.needs_user && (
                              <span className="pill">{t(locale, 'planRehearsalUserActionPill')}</span>
                            )}
                          </div>
                          <div className="panel-hint" style={{ marginTop: '0.25rem' }}>
                            <div>Pre: {step.preconditions.join('; ')}</div>
                            <div>Post: {step.postcondition}</div>
                            <div>On failure: {step.on_failure}</div>
                          </div>
                        </li>
                      ))}
                    </ol>
                  </div>
                )}
              </div>
            )}
          </div>
        </div>
      </section>

      <section className="card" aria-labelledby="vault-heading">
        <h2 id="vault-heading">
          <CheckCircleIcon size={17} />
          <span>{t(locale, 'vaultHeading')}</span>
        </h2>
        <p className="notice notice-preview">{t(locale, 'vaultBackupNotice')}</p>

        <div className="oracle-grid" style={{ marginTop: '0.85rem' }}>
          <div className="pairing-panel">
            <h3>{t(locale, 'vaultVerifySectionHeading')}</h3>
            <p className="panel-hint">{t(locale, 'vaultVerifyDescription')}</p>
            <form className="pairing-form" onSubmit={(e) => void handleVerifyLocalArtifact(e)}>
              <label className="field-label" htmlFor="vault-file-path">
                {t(locale, 'vaultFilePathLabel')}
                <input
                  id="vault-file-path"
                  type="text"
                  className="text-input"
                  value={artifactPathInput}
                  onChange={(e) => setArtifactPathInput(e.target.value)}
                  placeholder="/path/to/rom-or-stock-image.zip"
                />
              </label>
              <label className="field-label" htmlFor="vault-expected-sha">
                {t(locale, 'vaultExpectedShaLabel')}
                <input
                  id="vault-expected-sha"
                  type="text"
                  className="text-input"
                  value={artifactShaInput}
                  onChange={(e) => setArtifactShaInput(e.target.value)}
                  placeholder="64 lowercase hex characters"
                />
              </label>
              <div className="actions-row">
                <button type="submit" className="primary-button" disabled={isVaultBusy}>
                  {t(locale, 'vaultVerifyButton')}
                </button>
              </div>
            </form>
            {vaultError && (
              <p className="notice notice-error" role="alert" style={{ marginTop: '0.65rem' }}>
                {vaultError}
              </p>
            )}
            {artifactVerifyResult && (
              <div
                className={
                  artifactVerifyResult.verified ? 'notice notice-live' : 'notice notice-error'
                }
                role={artifactVerifyResult.verified ? undefined : 'alert'}
                style={{ marginTop: '0.65rem' }}
              >
                <p style={{ margin: 0 }}>{artifactVerifyResult.message}</p>
                {artifactVerifyResult.actual_sha256 && (
                  <div className="build-sha-row" style={{ marginTop: '0.4rem' }}>
                    <code className="hash-code">{artifactVerifyResult.actual_sha256}</code>
                    <button
                      type="button"
                      className="secondary-button button-sm"
                      onClick={() =>
                        void copyTextToClipboard(
                          artifactVerifyResult.actual_sha256 ?? '',
                          'Verified SHA-256',
                          setCopyStatus,
                        )
                      }
                    >
                      <CopyIcon size={12} />
                      <span>{t(locale, 'copyLabel')}</span>
                    </button>
                  </div>
                )}
              </div>
            )}
            {copyStatus && <p className="panel-hint" style={{ marginBottom: 0 }}>{copyStatus}</p>}
          </div>

          <div className="pairing-panel">
            <h3>{t(locale, 'gaUpdaterHeading')}</h3>
            {updaterFlashBlocked && (
              <p className="notice notice-error" role="alert" style={{ marginBottom: '0.65rem' }}>
                {t(locale, 'updaterActiveFlashBlockedNotice')}
              </p>
            )}
            <label className="field-label" htmlFor="ga-manifest-url-input">
              {t(locale, 'updaterHttpsUrlLabel')}
              <input
                id="ga-manifest-url-input"
                type="url"
                className="text-input"
                value={gaManifestUrlInput}
                onChange={(e) => setGaManifestUrlInput(e.target.value)}
                placeholder="https://github.com/virtual-atharvv/RomPilot/releases/download/..."
              />
            </label>
            <div className="actions-row" style={{ marginTop: '0.45rem', marginBottom: '0.65rem' }}>
              <button
                type="button"
                className="secondary-button button-sm"
                disabled={isGaVerifying || updaterFlashBlocked}
                onClick={() => void handleFetchUpdateManifestUrl()}
              >
                {isGaVerifying
                  ? t(locale, 'updaterFetchingUrlButton')
                  : t(locale, 'updaterFetchUrlButton')}
              </button>
            </div>
            <label className="field-label" htmlFor="ga-manifest-input">
              {t(locale, 'gaUpdaterManifestLabel')}
              <textarea
                id="ga-manifest-input"
                className="textarea-input"
                rows={4}
                value={gaManifestInput}
                onChange={(e) => setGaManifestInput(e.target.value)}
                placeholder='{"schema_version":"rompilot.update.v1",...}'
              />
            </label>
            {runtimeInfo.dev_key_override_enabled && (
              <label
                className="field-label"
                htmlFor="ga-key-input"
                style={{ marginTop: '0.5rem' }}
              >
                {t(locale, 'gaUpdaterKeyLabel')}
                <input
                  id="ga-key-input"
                  type="text"
                  className="text-input"
                  value={gaKeyInput}
                  onChange={(e) => setGaKeyInput(e.target.value)}
                  placeholder="64 lowercase hex characters"
                />
              </label>
            )}
            <div className="actions-row" style={{ marginTop: '0.65rem' }}>
              <button
                type="button"
                className="secondary-button"
                disabled={isGaVerifying || updaterFlashBlocked}
                onClick={() => void handleVerifyUpdateManifest()}
              >
                {isGaVerifying
                  ? t(locale, 'gaUpdaterCheckingButton')
                  : t(locale, 'gaUpdaterCheckButton')}
              </button>
              <button
                type="button"
                className="secondary-button"
                disabled={isGaVerifying}
                onClick={() => void handleCheckRegistryCompat()}
              >
                {isGaVerifying
                  ? t(locale, 'gaRegistryCheckingButton')
                  : t(locale, 'gaRegistryCheckButton')}
              </button>
            </div>
            {gaVerifierError && (
              <p className="notice notice-error" role="alert" style={{ marginTop: '0.65rem' }}>
                {gaVerifierError}
              </p>
            )}
            {gaUpdatePlan && (
              <div style={{ marginTop: '0.7rem' }}>
                <p className="notice notice-tauri">
                  {formatI18n(locale, 'updaterPlanVerifiedNotice', {
                    version: gaUpdatePlan.app_version,
                    channel: gaUpdatePlan.channel,
                    keyId: gaUpdatePlan.key_id,
                    trustTier: gaUpdatePlan.trust_tier,
                    filename: gaUpdatePlan.artifact.filename,
                    size: formatBytesDisplay(gaUpdatePlan.artifact.bytes),
                    confirmState: gaUpdatePlan.needs_user_confirmation ? 'required' : 'granted',
                  })}
                </p>
                <label
                  className="notice notice-preview"
                  style={{
                    display: 'flex',
                    gap: '0.55rem',
                    alignItems: 'center',
                    cursor: 'pointer',
                    marginTop: '0.55rem',
                  }}
                >
                  <input
                    type="checkbox"
                    checked={confirmDownloadUpdate}
                    disabled={updaterFlashBlocked || isStagingUpdate}
                    onChange={(e) => setConfirmDownloadUpdate(e.target.checked)}
                  />
                  <span>
                    {formatI18n(locale, 'updaterConfirmDownloadLabel', {
                      filename: gaUpdatePlan.artifact.filename,
                      version: gaUpdatePlan.app_version,
                    })}
                  </span>
                </label>
                <div className="actions-row" style={{ marginTop: '0.55rem' }}>
                  <button
                    type="button"
                    className="primary-button button-sm"
                    disabled={!confirmDownloadUpdate || isStagingUpdate || updaterFlashBlocked}
                    onClick={() => void handleStageVerifiedUpdate()}
                  >
                    {isStagingUpdate
                      ? t(locale, 'updaterStagingButton')
                      : t(locale, 'updaterStageButton')}
                  </button>
                </div>
              </div>
            )}
            {stagedUpdate && (
              <div style={{ marginTop: '0.7rem' }}>
                <p className="notice notice-live">
                  {formatI18n(locale, 'updaterStagedReadyNotice', {
                    filename: stagedUpdate.filename,
                    version: stagedUpdate.app_version,
                    size: formatBytesDisplay(stagedUpdate.bytes),
                    sha256: shortDigest(stagedUpdate.staged_sha256),
                    resumed: stagedUpdate.resumed_from_bytes,
                  })}
                </p>
                <label
                  className="notice notice-preview"
                  style={{
                    display: 'flex',
                    gap: '0.55rem',
                    alignItems: 'center',
                    cursor: 'pointer',
                    marginTop: '0.55rem',
                  }}
                >
                  <input
                    type="checkbox"
                    checked={confirmLaunchUpdate}
                    disabled={updaterFlashBlocked || isLaunchingUpdate}
                    onChange={(e) => setConfirmLaunchUpdate(e.target.checked)}
                  />
                  <span>
                    {formatI18n(locale, 'updaterConfirmInstallLabel', {
                      filename: stagedUpdate.filename,
                    })}
                  </span>
                </label>
                <div className="actions-row" style={{ marginTop: '0.55rem' }}>
                  <button
                    type="button"
                    className="primary-button button-sm"
                    disabled={!confirmLaunchUpdate || isLaunchingUpdate || updaterFlashBlocked}
                    onClick={() => void handleLaunchStagedUpdate()}
                  >
                    {isLaunchingUpdate
                      ? t(locale, 'updaterLaunchingButton')
                      : t(locale, 'updaterLaunchButton')}
                  </button>
                </div>
              </div>
            )}
            {launchedUpdate && (
              <p className="notice notice-live" style={{ marginTop: '0.65rem' }}>
                {launchedUpdate.message}
              </p>
            )}
            {gaRegistryCompat && (
              <div style={{ marginTop: '0.7rem' }}>
                <p className="notice notice-tauri">{gaRegistryCompat.summary}</p>
              </div>
            )}
          </div>
        </div>

        <div className="subblock panel-block" style={{ marginTop: '1rem' }}>
          <h3>{t(locale, 'vaultMediaHeading')}</h3>
          <p className="panel-hint">{t(locale, 'vaultMediaDescription')}</p>

          <div className="pairing-form" style={{ marginTop: '0.65rem' }}>
            <label className="field-label" htmlFor="vault-backup-root">
              {t(locale, 'vaultBackupRootLabel')}
              <input
                id="vault-backup-root"
                type="text"
                className="text-input"
                value={backupRootInput}
                onChange={(e) => setBackupRootInput(e.target.value)}
                placeholder="/home/user/RomPilotBackups/device-01"
              />
            </label>

            <label className="field-label" htmlFor="vault-backup-target">
              {t(locale, 'vaultTargetSerialLabel')}
              <input
                id="vault-backup-target"
                type="text"
                className="text-input"
                value={backupTargetInput}
                onChange={(e) => setBackupTargetInput(e.target.value)}
                placeholder="Optional USB/Wi-Fi ADB target"
              />
            </label>

            <div role="group" aria-label={t(locale, 'vaultFoldersGroupLabel')}>
              <span className="field-label">{t(locale, 'vaultFoldersGroupLabel')}</span>
              <div className="pills-row" style={{ marginTop: '0.35rem' }}>
                {ALLOWED_VAULT_FOLDERS.map((folder) => {
                  const checked = selectedBackupFolders.includes(folder);
                  return (
                    <label key={folder} className="dev-toggle-chip">
                      <input
                        type="checkbox"
                        checked={checked}
                        onChange={(e) => handleToggleBackupFolder(folder, e.target.checked)}
                      />
                      <span>/sdcard/{folder}</span>
                    </label>
                  );
                })}
              </div>
            </div>

            <div className="actions-row" style={{ marginTop: '0.5rem' }}>
              <button
                type="button"
                className="primary-button"
                disabled={isVaultMediaBusy}
                onClick={() => void handleBackupDeviceMedia()}
              >
                {isVaultMediaBusy
                  ? t(locale, 'vaultBackupRunningButton')
                  : t(locale, 'vaultBackupRunButton')}
              </button>
              <button
                type="button"
                className="secondary-button"
                disabled={isVaultMediaBusy}
                onClick={() => void handleVerifyBackupManifest()}
              >
                {t(locale, 'vaultVerifyManifestButton')}
              </button>
            </div>
          </div>

          <div aria-live="polite" style={{ marginTop: '0.7rem' }}>
            {vaultMediaError && (
              <p className="notice notice-error" role="alert">
                {vaultMediaError}
              </p>
            )}

            {vaultBackupResult && (
              <div className="notice notice-live" style={{ marginTop: '0.55rem' }}>
                <p style={{ margin: 0 }}>
                  {formatI18n(locale, 'vaultBackupResultSummary', {
                    files: vaultBackupResult.file_count,
                    size: formatBytesDisplay(vaultBackupResult.total_bytes),
                    writes: vaultBackupResult.device_writes_executed,
                  })}
                </p>
                {vaultBackupResult.folders_absent_on_device.length > 0 && (
                  <p className="panel-hint" style={{ marginTop: '0.35rem', marginBottom: 0 }}>
                    {formatI18n(locale, 'vaultBackupAbsentFoldersNotice', {
                      folders: vaultBackupResult.folders_absent_on_device.join(', '),
                    })}
                  </p>
                )}
                {vaultBackupResult.manifest.files.length > 0 && (
                  <ul className="evidence-list" style={{ marginTop: '0.45rem' }}>
                    {vaultBackupResult.manifest.files.map((entry) => (
                      <li key={entry.relative_path}>
                        <code>{entry.redacted_label}</code> · {formatBytesDisplay(entry.bytes)} ·{' '}
                        <code>{shortDigest(entry.sha256)}</code>
                      </li>
                    ))}
                  </ul>
                )}
              </div>
            )}

            {vaultVerifyResult && (
              <div
                className={vaultVerifyResult.verified ? 'notice notice-live' : 'notice notice-error'}
                role={vaultVerifyResult.verified ? undefined : 'alert'}
                style={{ marginTop: '0.55rem' }}
              >
                <p style={{ margin: 0 }}>{vaultVerifyResult.message}</p>
              </div>
            )}
          </div>

          <div className="subblock" style={{ marginTop: '0.85rem' }}>
            <h4>{t(locale, 'vaultRestoreSectionHeading')}</h4>
            {!runtimeInfo.real_flash_enabled ? (
              <>
                <p className="notice notice-preview">{t(locale, 'vaultRestoreDisabledR2Notice')}</p>
                <div className="actions-row" style={{ marginTop: '0.45rem' }}>
                  <button type="button" className="secondary-button" disabled>
                    {t(locale, 'vaultRestoreButton')}
                  </button>
                </div>
              </>
            ) : (
              <>
                <label
                  className="notice notice-preview"
                  htmlFor="vault-restore-confirm"
                  style={{
                    display: 'flex',
                    gap: '0.55rem',
                    alignItems: 'center',
                    cursor: 'pointer',
                  }}
                >
                  <input
                    id="vault-restore-confirm"
                    type="checkbox"
                    checked={confirmVaultRestore}
                    disabled={isVaultMediaBusy}
                    onChange={(e) => setConfirmVaultRestore(e.target.checked)}
                  />
                  <span>{t(locale, 'vaultRestoreConfirmLabel')}</span>
                </label>
                <div className="actions-row" style={{ marginTop: '0.55rem' }}>
                  <button
                    type="button"
                    className="primary-button"
                    disabled={
                      !confirmVaultRestore || isVaultMediaBusy || !backupRootInput.trim()
                    }
                    onClick={() => void handleRestoreDeviceMedia()}
                  >
                    {isVaultMediaBusy
                      ? t(locale, 'vaultRestoreRunningButton')
                      : t(locale, 'vaultRestoreButton')}
                  </button>
                </div>
              </>
            )}

            {vaultRestoreResult && (
              <p className="notice notice-live" style={{ marginTop: '0.6rem' }}>
                {formatI18n(locale, 'vaultRestoreSuccessNotice', {
                  count: vaultRestoreResult.restored_files_count,
                  note: vaultRestoreResult.note,
                })}
              </p>
            )}
          </div>
        </div>
      </section>
    </>
  );
}
