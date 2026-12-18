import { type FormEvent, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { CheckCircleIcon, CopyIcon, ShieldCheckIcon } from '../components/Icons';
import { formatI18n, t, type UiLocale } from '../i18n';
import {
  buildOfflinePreviewOracle,
  buildOfflinePreviewPublicDevicePage,
  copyTextToClipboard,
  exportTextFile,
  formatBytesDisplay,
  formatUnlockPolicy,
  hasTauriRuntime,
  shortDigest,
  toErrorMessage,
  VAULT_BACKUP_LIMITATION_NOTICE,
  verdictBannerClass,
} from '../preview';
import type {
  ArtifactVerifyDto,
  FetchedUpdateManifestDto,
  InspectionReport,
  LaunchedUpdateDto,
  OracleEvaluationDto,
  OracleViewState,
  PublicDevicePageDto,
  RegistryCompatibilityReport,
  RuntimeModeDto,
  ScoutScanViewState,
  StagedUpdateInstallDto,
  VerifiedUpdatePlan,
} from '../types';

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

  const [artifactPathInput, setArtifactPathInput] = useState('');
  const [artifactShaInput, setArtifactShaInput] = useState('');
  const [artifactVerifyResult, setArtifactVerifyResult] = useState<ArtifactVerifyDto | null>(null);
  const [vaultError, setVaultError] = useState<string | null>(null);
  const [isVaultBusy, setIsVaultBusy] = useState(false);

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
  const [publicPage, setPublicPage] = useState<PublicDevicePageDto | null>(null);
  const [publicPageStatus, setPublicPageStatus] = useState<string | null>(null);
  const [isExportingPage, setIsExportingPage] = useState(false);

  if (prevResetCounter !== resetCounter) {
    setPrevResetCounter(resetCounter);
    setOracleError(null);
    setCopyStatus(null);
    setPublicPage(null);
    setPublicPageStatus(null);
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
        backup_limitation_notice: VAULT_BACKUP_LIMITATION_NOTICE,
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
        <p className="panel-hint">
          Verifies an offline Ed25519-signed registry bundle exclusively against compiled-in pinned
          production public keys (invariants S1, S2, S3, S11). Unpinned keys are rejected in
          production builds; dev-key overrides can never yield <code>Supported</code>.
        </p>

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
              Dev-Override Verifying Key (yields Unverified, never Supported)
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

          {oracleView && (
            <>
              {oracleView.dto.signature_error && (
                <p className="notice notice-error" role="alert">
                  Signature check failed closed (no downgrade to unsigned):{' '}
                  {oracleView.dto.signature_error}
                </p>
              )}

              <div className={verdictBannerClass(oracleView.dto.assessment.verdict_kind)}>
                <div className="pills-row" style={{ marginTop: 0 }}>
                  <span className="pill">Verdict: {oracleView.dto.assessment.verdict_kind}</span>
                  <span className={oracleView.dto.assessment.registry_verified ? 'pill pill-safe' : 'pill pill-danger'}>
                    Registry Signature:{' '}
                    {oracleView.dto.assessment.registry_verified
                      ? `Verified${oracleView.dto.assessment.registry_key_id ? ` (${oracleView.dto.assessment.registry_key_id})` : ''}`
                      : 'Unverified (Fail-Closed)'}
                  </span>
                  {oracleView.dto.trust_tier && (
                    <span className="pill">
                      Trust Tier:{' '}
                      {oracleView.dto.trust_tier === 'PinnedProductionKey'
                        ? 'Pinned Production Key'
                        : 'Custom Key (Unpinned)'}
                    </span>
                  )}
                </div>
                <h3 className="verdict-headline">{oracleView.dto.assessment.headline}</h3>
                <p className="verdict-why">
                  <strong>Why:</strong> {oracleView.dto.assessment.why_summary}
                </p>
              </div>

              {oracleView.dto.assessment.prerequisites.length > 0 && (
                <div className="subblock">
                  <h3>Prerequisites Required ({oracleView.dto.assessment.prerequisites.length})</h3>
                  <ul className="evidence-list">
                    {oracleView.dto.assessment.prerequisites.map((item, idx) => (
                      <li key={`${idx}-${item}`}>{item}</li>
                    ))}
                  </ul>
                </div>
              )}

              {oracleView.dto.assessment.matched_recipe && (
                <div className="subblock">
                  <h3>Matched Verified Recipe</h3>
                  <dl className="scan-grid">
                    <div className="scan-field">
                      <dt>Codename</dt>
                      <dd>{oracleView.dto.assessment.matched_recipe.codename}</dd>
                    </div>
                    <div className="scan-field">
                      <dt>Models</dt>
                      <dd>{oracleView.dto.assessment.matched_recipe.models.join(', ')}</dd>
                    </div>
                    <div className="scan-field">
                      <dt>SKUs</dt>
                      <dd>
                        {oracleView.dto.assessment.matched_recipe.skus.length > 0
                          ? oracleView.dto.assessment.matched_recipe.skus.join(', ')
                          : 'Any'}
                      </dd>
                    </div>
                    <div className="scan-field">
                      <dt>Unlock Policy</dt>
                      <dd>
                        {formatUnlockPolicy(oracleView.dto.assessment.matched_recipe.unlock_policy)}
                      </dd>
                    </div>
                    <div className="scan-field">
                      <dt>Typed Actions (S11)</dt>
                      <dd>{oracleView.dto.assessment.matched_recipe.actions.join(', ')}</dd>
                    </div>
                  </dl>
                </div>
              )}

              <div className="oracle-grid" style={{ marginTop: '1rem' }}>
                <div className="pairing-panel">
                  <h3>Next Steps</h3>
                  <ul className="evidence-list">
                    {oracleView.dto.assessment.next_steps.map((step, idx) => (
                      <li key={`${idx}-${step}`}>{step}</li>
                    ))}
                  </ul>
                </div>
                <div className="pairing-panel">
                  <h3>Safety Guarantees</h3>
                  <ul className="evidence-list">
                    {oracleView.dto.assessment.safety_notes.map((note, idx) => (
                      <li key={`${idx}-${note}`}>{note}</li>
                    ))}
                  </ul>
                </div>
              </div>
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
          )}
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
          <p className="panel-hint">
            Builds a redacted per-codename Markdown summary page (`06_STARTUP_PLAN.md`) showing
            identity, brand unlock posture, and trust disclaimers without leaking identifiers.
          </p>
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
      </section>

      <section className="card" aria-labelledby="vault-heading">
        <h2 id="vault-heading">
          <CheckCircleIcon size={17} />
          <span>{t(locale, 'vaultHeading')}</span>
        </h2>
        <p className="notice notice-preview">{VAULT_BACKUP_LIMITATION_NOTICE}</p>

        <div className="oracle-grid" style={{ marginTop: '0.85rem' }}>
          <div className="pairing-panel">
            <h3>{t(locale, 'vaultVerifySectionHeading')}</h3>
            <p className="panel-hint">
              Streams and hashes an explicit non-symlink file handle on disk (audited <code>sha2</code>
              ).
            </p>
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
      </section>
    </>
  );
}
