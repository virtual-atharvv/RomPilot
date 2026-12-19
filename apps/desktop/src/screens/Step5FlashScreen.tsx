import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { AlertTriangleIcon, CheckCircleIcon, CopyIcon, ShieldCheckIcon, TerminalIcon } from '../components/Icons';
import { t, type UiLocale } from '../i18n';
import {
  copyTextToClipboard,
  defaultPreviewStep5Progress,
  exportTextFile,
  formatBytesDisplay,
  hasTauriRuntime,
  toErrorMessage,
} from '../preview';
import type {
  BootloaderUnlockMethod,
  FastbootProbeReport,
  InspectionReport,
  RuntimeModeDto,
  ScoutScanViewState,
  Step5DryRunResponseDto,
  Step5ExecutionRequest,
  Step5Operation,
  Step5PreflightReport,
  Step5ProgressDto,
  Step5WriteExecutionDto,
  UsbFastbootSnapshotDto,
} from '../types';

export interface Step5FlashScreenProps {
  locale: UiLocale;
  runtimeInfo: RuntimeModeDto;
  scanResult: ScoutScanViewState | null;
  bundleJsonInput: string;
  verifyingKeyInput: string;
  latestInspection: { report: InspectionReport; filePath?: string } | null;
  resetCounter: number;
}

const EXPERT_CONFIRM_PHRASE = 'I ACCEPT UNVERIFIED ROM RISK';

function buildSecondPersonRecoveryGuideMarkdown(
  codename: string,
  model: string,
  locale: UiLocale,
): string {
  const cleanCodename = codename.trim() || '<CODENAME>';
  const cleanModel = model.trim() || '<MODEL>';
  const heading =
    locale === 'hi'
      ? `# RomPilot आपातकालीन स्टॉक रिकवरी गाइड (${cleanModel} / \`${cleanCodename}\`)`
      : `# RomPilot Emergency Stock Recovery Guide (${cleanModel} / \`${cleanCodename}\`)`;
  return [
    heading,
    '',
    'This plain-language guide is written so a second person can recover an attached phone to verified stock firmware safely (`docs/next/05_REAL_FLASH.md`, `S4`, `S7`, `S9`).',
    '',
    '## Hard Safety Rules',
    '- **NEVER relock the bootloader** while custom or broken firmware is present (`S7`). Relocking with modified firmware permanently bricks verified-boot phones.',
    '- Use a direct USB data cable (no unpowered USB hubs) and ensure battery is **at least 60%** (`S5`).',
    '- Always use the exact matching **codename** (`' + cleanCodename + '`) and verified stock image directory (`S4`).',
    '',
    '## Step-by-Step Recovery Procedure',
    '1. **Power Off & Enter Bootloader (`Fastboot`):** Hold Power + Volume Down (or follow the phone maker shortcut) until the Fastboot / Bootloader screen appears. Do *not* use Wi-Fi.',
    '2. **Verify USB Identity:** Click **Probe Attached USB Fastboot State** in Step 5 (`6. Device Flash`) and confirm codename `' + cleanCodename + '` matches the phone label.',
    '3. **Verify Stock Directory (`S4`) & Consent (`S12`):** Select the verified stock image folder on disk, confirm data erasure checkbox (`S12`), and run **8-Check Dry-Run Preflight (Zero Writes)** first.',
    '4. **Confirm All 8 Checks Pass:** Verify `All 8 Checks Passed` (battery >= 60%, anti-rollback safe `S6`, disk space >= 512 MiB headroom, host sleep inhibitor active).',
    '5. **Execute Stock Recovery (`Lifeline`):** Click **Execute Stock Recovery (Lifeline)**. Do not unplug the USB cable or close the laptop lid.',
    '6. **If USB Disconnects Mid-Run:** Check the **Interrupted** banner. If interrupted at an `interrupt-safe` step, tick **Resume last interrupted session journal** and re-run; if interrupted mid-write, leave the phone in Fastboot and start a fresh Lifeline Stock Recovery from Step 2.',
    '7. **Confirm Boot & Re-lock Reminder:** Wait for the phone to boot into stock Android Setup, then turn off USB debugging when finished.',
    '',
    '---',
    'हिन्दी संक्षेप: (1) कभी भी बूटलोडर दोबारा लॉक न करें (S7)। (2) सीधे USB डेटा केबल का उपयोग करें और बैटरी >= 60% सुनिश्चित करें। (3) सही कोडनेम व सत्यापित स्टॉक फ़ोल्डर (S4) चुनकर पहले 8-चरणीय ड्राई-रन प्रीफ़्लाइट चलाएँ, फिर स्टॉक रिकवरी (Lifeline) पूरा करें।',
  ].join('\n');
}

export function Step5FlashScreen({
  locale,
  runtimeInfo,
  scanResult,
  bundleJsonInput,
  verifyingKeyInput,
  latestInspection,
  resetCounter,
}: Step5FlashScreenProps) {
  const scannedProfile = scanResult?.data.report.profile ?? null;
  const [prevResetCounter, setPrevResetCounter] = useState(resetCounter);
  const [prevCodename, setPrevCodename] = useState(scannedProfile?.codename ?? '');
  const [prevInspectionSha, setPrevInspectionSha] = useState(latestInspection?.report.staged_sha256 ?? '');

  const [operation, setOperation] = useState<Step5Operation>('restore_to_stock');
  const [progress, setProgress] = useState<Step5ProgressDto>(defaultPreviewStep5Progress);
  const [fastbootProbe, setFastbootProbe] = useState<FastbootProbeReport | null>(null);
  const [fastbootNote, setFastbootNote] = useState<string | null>(null);

  const [expectedCodename, setExpectedCodename] = useState(scannedProfile?.codename ?? '');
  const [expectedModel, setExpectedModel] = useState(scannedProfile?.model ?? '');
  const [expectedSku, setExpectedSku] = useState(scannedProfile?.sku ?? '');
  const [stockDir, setStockDir] = useState('');
  const [romDir, setRomDir] = useState('');
  const [romPath, setRomPath] = useState(latestInspection?.filePath ?? '');
  const [romProject, setRomProject] = useState('');
  const [romVersion, setRomVersion] = useState('');
  const [targetOverride, setTargetOverride] = useState('');
  const [unlockMethod, setUnlockMethod] = useState<BootloaderUnlockMethod>('fastboot_flashing_unlock');
  const [motorolaUnlockKey, setMotorolaUnlockKey] = useState('');
  const [erasureConsent, setErasureConsent] = useState(false);
  const [allowAdbReboot, setAllowAdbReboot] = useState(true);
  const [unlockConfirmed, setUnlockConfirmed] = useState(false);
  const [resumeJournal, setResumeJournal] = useState(false);
  const [typedExpertPhrase, setTypedExpertPhrase] = useState('');
  const [expertPartitionsInput, setExpertPartitionsInput] = useState('');

  const [dryRunResult, setDryRunResult] = useState<Step5DryRunResponseDto | null>(null);
  const [executionResult, setExecutionResult] = useState<Step5WriteExecutionDto | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [copyStatus, setCopyStatus] = useState<string | null>(null);
  const [guideStatus, setGuideStatus] = useState<string | null>(null);
  const [busyAction, setBusyAction] = useState<'probe' | 'dry_run' | 'stock' | 'guided' | 'expert' | null>(null);

  if (prevResetCounter !== resetCounter) {
    setPrevResetCounter(resetCounter);
    setFastbootProbe(null);
    setFastbootNote(null);
    setDryRunResult(null);
    setExecutionResult(null);
    setError(null);
    setErasureConsent(false);
    setResumeJournal(false);
    setTypedExpertPhrase('');
  }

  const nextCodename = scannedProfile?.codename ?? '';
  if (prevCodename !== nextCodename) {
    setPrevCodename(nextCodename);
    if (scannedProfile) {
      setExpectedCodename(scannedProfile.codename);
      setExpectedModel(scannedProfile.model);
      setExpectedSku(scannedProfile.sku ?? '');
    }
  }

  const nextInspectionSha = latestInspection?.report.staged_sha256 ?? '';
  if (prevInspectionSha !== nextInspectionSha) {
    setPrevInspectionSha(nextInspectionSha);
    if (latestInspection?.filePath) {
      setRomPath(latestInspection.filePath);
    }
    if (latestInspection?.report.may_flash_guided) {
      setOperation('guided_install');
    } else if (latestInspection?.report.may_flash_expert_only) {
      setOperation('expert_lane_l1');
    }
  }

  useEffect(() => {
    if (!hasTauriRuntime()) {
      return;
    }
    let active = true;
    void invoke<Step5ProgressDto>('get_step5_progress')
      .then((dto) => {
        if (active && dto && typeof dto.stock_restores_completed === 'number') {
          setProgress(dto);
        }
      })
      .catch(() => {});
    return () => {
      active = false;
    };
  }, []);

  const canExecuteTestBuild = hasTauriRuntime() && runtimeInfo.real_flash_enabled;

  function buildRequest(op: Step5Operation): Step5ExecutionRequest {
    const partitions = expertPartitionsInput
      .split(',')
      .map((s) => s.trim())
      .filter((s) => s.length > 0);
    return {
      operation: op,
      expected_codename: expectedCodename.trim(),
      expected_model: expectedModel.trim(),
      expected_sku: expectedSku.trim() || null,
      bundle_json: bundleJsonInput.trim() || null,
      verifying_key_hex: verifyingKeyInput.trim() || null,
      android_profile: scannedProfile,
      fastboot_probe: fastbootProbe,
      inspection_report: latestInspection?.report ?? null,
      stock_dir: stockDir.trim(),
      rom_dir: romDir.trim() || null,
      rom_path: romPath.trim() || null,
      rom_project: romProject.trim() || null,
      rom_version: romVersion.trim() || null,
      target_override: targetOverride.trim() || null,
      unlock_method: unlockMethod,
      erasure_consent_granted: erasureConsent,
      allow_adb_reboot_to_bootloader: allowAdbReboot,
      unlock_confirmed_on_device: unlockConfirmed,
      motorola_unlock_key: motorolaUnlockKey.trim() || null,
      typed_expert_confirmation: typedExpertPhrase.trim() || null,
      requested_expert_partitions: partitions,
      resume_existing_journal: resumeJournal,
    };
  }

  async function handleProbeFastboot() {
    setError(null);
    setCopyStatus(null);
    if (!hasTauriRuntime()) {
      setError('USB fastboot probing requires the Tauri desktop runtime.');
      return;
    }
    setBusyAction('probe');
    try {
      const snap = await invoke<UsbFastbootSnapshotDto>('inspect_usb_fastboot_devices', {
        useSimulator: false,
      });
      setFastbootProbe(snap.probe);
      setFastbootNote(snap.note);
      if (snap.devices.length > 0 && !targetOverride.trim()) {
        setTargetOverride(snap.devices[0].target);
      }
    } catch (err: unknown) {
      setError(`Fastboot probe failed: ${toErrorMessage(err)}`);
    } finally {
      setBusyAction(null);
    }
  }

  async function handleDryRunPreflight() {
    setError(null);
    setCopyStatus(null);
    if (!canExecuteTestBuild) {
      return;
    }
    setBusyAction('dry_run');
    try {
      const response = await invoke<Step5DryRunResponseDto>('run_step5_dry_run_preflight', {
        request: buildRequest(operation),
      });
      setDryRunResult(response);
      setProgress(response.progress);
    } catch (err: unknown) {
      setError(`Step 5 preflight failed: ${toErrorMessage(err)}`);
    } finally {
      setBusyAction(null);
    }
  }

  async function handleLiveWrite(
    kind: 'stock' | 'guided' | 'expert',
    commandName: 'run_step5_stock_recovery' | 'run_step5_guided_execution' | 'run_step5_expert_execution',
    op: Step5Operation,
  ) {
    setError(null);
    setCopyStatus(null);
    if (!canExecuteTestBuild) {
      return;
    }
    setBusyAction(kind);
    try {
      const response = await invoke<Step5WriteExecutionDto>(commandName, {
        request: buildRequest(op),
      });
      setExecutionResult(response);
      setProgress(response.progress);
    } catch (err: unknown) {
      setError(`Step 5 execution refused: ${toErrorMessage(err)}`);
    } finally {
      setBusyAction(null);
    }
  }

  const activePreflight: Step5PreflightReport | null =
    executionResult?.preflight ?? dryRunResult?.plan.preflight ?? null;
  const activeJournalJson =
    executionResult?.redacted_journal_json ?? dryRunResult?.redacted_journal_json ?? null;
  const recoveryGuideMarkdown = buildSecondPersonRecoveryGuideMarkdown(
    expectedCodename,
    expectedModel,
    locale,
  );

  return (
    <section className="card" aria-labelledby="step5-flash-heading">
      <div className="section-header-row">
        <h2 id="step5-flash-heading">
          <TerminalIcon size={18} />
          <span>{t(locale, 'step5Heading')}</span>
        </h2>

        <div className="pills-row" style={{ marginTop: 0 }}>
          <span className={runtimeInfo.real_flash_enabled ? 'badge badge-warn' : 'badge badge-safe'}>
            {runtimeInfo.real_flash_enabled
              ? 'Test Build (test-flash Active)'
              : 'Writes Disabled (Nightly Safe)'}
          </span>
          <span className={progress.stock_streak_satisfied ? 'pill pill-safe' : 'pill'}>
            Stock Restores: {progress.stock_restores_completed}/5
          </span>
          <span className={progress.guided_installs_completed >= 1 ? 'pill pill-safe' : 'pill'}>
            Guided Installs: {progress.guided_installs_completed}
          </span>
          <span className={progress.expert_lane_unlocked ? 'pill pill-warn' : 'pill'}>
            Expert L1: {progress.expert_lane_unlocked ? 'Unlocked' : 'Locked (Needs 5 Stock + 1 Guided)'}
          </span>
        </div>
      </div>

      <div className="pills-row" aria-label="Step 5 Readiness Progression">
        <span className={scannedProfile ? 'pill pill-safe' : 'pill'}>
          1. Scan: {scannedProfile ? scannedProfile.codename : 'Pending'}
        </span>
        <span className={fastbootProbe ? 'pill pill-safe' : 'pill'}>
          2. Fastboot: {fastbootProbe ? 'Probed' : 'Pending'}
        </span>
        <span className={latestInspection ? 'pill pill-safe' : 'pill'}>
          3. Drop &amp; Check: {latestInspection ? latestInspection.report.trust_level : 'Pending'}
        </span>
        <span className={activePreflight?.all_passed ? 'pill pill-safe' : 'pill'}>
          4. 8-Check Preflight: {activePreflight?.all_passed ? 'Passed' : 'Run Dry-Run'}
        </span>
        <span className={progress.stock_streak_satisfied ? 'pill pill-safe' : 'pill'}>
          5. Streak Gate: {progress.stock_restores_completed}/5 Stock
        </span>
      </div>

      {runtimeInfo.real_flash_enabled ? (
        <p className="notice notice-preview">{t(locale, 'step5TestBuildActiveNotice')}</p>
      ) : (
        <p className="notice notice-tauri">{t(locale, 'step5NightlyDisabledNotice')}</p>
      )}

      <div className="subblock panel-block">
        <div className="section-header-row">
          <h3>{t(locale, 'step5LaneContextHeading')}</h3>
          <button
            type="button"
            className="secondary-button button-sm"
            onClick={() => void handleProbeFastboot()}
            disabled={!hasTauriRuntime() || busyAction !== null}
          >
            {t(locale, 'step5ProbeFastbootButton')}
          </button>
        </div>

        <div className="mode-bar" role="group" aria-label="Step 5 operation lane">
          <button
            type="button"
            className={operation === 'restore_to_stock' ? 'mode-button mode-button-active' : 'mode-button'}
            aria-pressed={operation === 'restore_to_stock'}
            onClick={() => setOperation('restore_to_stock')}
          >
            {t(locale, 'step5OperationRestore')}
          </button>
          <button
            type="button"
            className={operation === 'guided_install' ? 'mode-button mode-button-active' : 'mode-button'}
            aria-pressed={operation === 'guided_install'}
            onClick={() => setOperation('guided_install')}
          >
            {t(locale, 'step5OperationGuided')}
          </button>
          <button
            type="button"
            className={operation === 'expert_lane_l1' ? 'mode-button mode-button-active' : 'mode-button'}
            aria-pressed={operation === 'expert_lane_l1'}
            onClick={() => setOperation('expert_lane_l1')}
          >
            {t(locale, 'step5OperationExpert')}
          </button>
        </div>

        {fastbootNote && <p className="panel-hint">{fastbootNote}</p>}

        <dl className="scan-grid" style={{ marginTop: '0.75rem' }}>
          <div className="scan-field">
            <dt>Scanned Android Profile</dt>
            <dd>
              {scannedProfile
                ? `${scannedProfile.model} (${scannedProfile.codename}) · Battery ${scannedProfile.battery_percent ?? 'Unknown'}%`
                : 'None (run Step 1 USB scan)'}
            </dd>
          </div>
          <div className="scan-field">
            <dt>USB Fastboot Probe</dt>
            <dd>
              {fastbootProbe
                ? `${fastbootProbe.codename} · Unlocked: ${fastbootProbe.unlocked ? 'Yes' : 'No'} · ARB: ${fastbootProbe.anti_rollback_index ?? 'Unknown'}`
                : 'Not probed yet'}
            </dd>
          </div>
          <div className="scan-field">
            <dt>Step 3 Drop &amp; Check Trust</dt>
            <dd>
              {latestInspection
                ? `${latestInspection.report.trust_label} (${formatBytesDisplay(latestInspection.report.staged_bytes)})`
                : 'No inspected ROM in this session'}
            </dd>
          </div>
        </dl>
      </div>

      <div className="subblock pairing-layout">
        <div className="pairing-panel pairing-form">
          <h3>{t(locale, 'step5IdentityConfigHeading')}</h3>
          <label className="field-label">
            <span>Expected Codename</span>
            <input
              type="text"
              className="text-input"
              value={expectedCodename}
              onChange={(e) => setExpectedCodename(e.target.value)}
              placeholder="e.g., bluejay"
            />
          </label>
          <label className="field-label">
            <span>Expected Model</span>
            <input
              type="text"
              className="text-input"
              value={expectedModel}
              onChange={(e) => setExpectedModel(e.target.value)}
              placeholder="e.g., Pixel 6a"
            />
          </label>
          <label className="field-label">
            <span>Expected SKU (optional)</span>
            <input
              type="text"
              className="text-input"
              value={expectedSku}
              onChange={(e) => setExpectedSku(e.target.value)}
              placeholder="e.g., GX7AS"
            />
          </label>
          <label className="field-label">
            <span>Verified Stock Restore Directory (S4, absolute path)</span>
            <input
              type="text"
              className="text-input"
              value={stockDir}
              onChange={(e) => setStockDir(e.target.value)}
              placeholder="/path/to/verified-stock-images"
            />
          </label>
          <label className="field-label">
            <span>Target USB Device Serial (optional override)</span>
            <input
              type="text"
              className="text-input"
              value={targetOverride}
              onChange={(e) => setTargetOverride(e.target.value)}
              placeholder="Populated from USB scan/probe"
            />
          </label>
        </div>

        <div className="pairing-panel pairing-form">
          <h3>{t(locale, 'step5TargetConsentHeading')}</h3>
          <label className="field-label">
            <span>ROM Directory (Guided L2/L3)</span>
            <input
              type="text"
              className="text-input"
              value={romDir}
              onChange={(e) => setRomDir(e.target.value)}
              placeholder="/path/to/verified-rom-dir"
            />
          </label>
          <label className="field-label">
            <span>Local ROM Archive Path (L2/L3 or L1)</span>
            <input
              type="text"
              className="text-input"
              value={romPath}
              onChange={(e) => setRomPath(e.target.value)}
              placeholder="/path/to/rom.zip"
            />
          </label>
          <div className="pairing-layout" style={{ gap: '0.55rem' }}>
            <label className="field-label">
              <span>ROM Project</span>
              <input
                type="text"
                className="text-input"
                value={romProject}
                onChange={(e) => setRomProject(e.target.value)}
                placeholder="e.g., LineageOS"
              />
            </label>
            <label className="field-label">
              <span>ROM Version</span>
              <input
                type="text"
                className="text-input"
                value={romVersion}
                onChange={(e) => setRomVersion(e.target.value)}
                placeholder="e.g., 24.0"
              />
            </label>
          </div>
          <label className="field-label">
            <span>{t(locale, 'step5UnlockMethodLabel')}</span>
            <select
              className="text-input"
              value={unlockMethod}
              onChange={(e) => setUnlockMethod(e.target.value as BootloaderUnlockMethod)}
            >
              <option value="fastboot_flashing_unlock">
                {t(locale, 'step5UnlockMethodStandard')}
              </option>
              <option value="fastboot_oem_unlock">
                {t(locale, 'step5UnlockMethodOem')}
              </option>
              <option value="motorola_oem_unlock_key">
                {t(locale, 'step5UnlockMethodMotorola')}
              </option>
              <option value="xiaomi_community_approval">
                {t(locale, 'step5UnlockMethodXiaomi')}
              </option>
            </select>
          </label>
          {unlockMethod === 'motorola_oem_unlock_key' && (
            <label className="field-label">
              <span>Motorola 20-Char Unlock Key (Never logged)</span>
              <input
                type="password"
                className="text-input"
                value={motorolaUnlockKey}
                onChange={(e) => setMotorolaUnlockKey(e.target.value)}
                placeholder="20-character OEM unlock key"
              />
            </label>
          )}
          <label className="dev-toggle-chip">
            <input
              type="checkbox"
              checked={erasureConsent}
              onChange={(e) => setErasureConsent(e.target.checked)}
            />
            <span>{t(locale, 'step5ConsentLabel')}</span>
          </label>
          <label className="dev-toggle-chip">
            <input
              type="checkbox"
              checked={allowAdbReboot}
              onChange={(e) => setAllowAdbReboot(e.target.checked)}
            />
            <span>Allow controlled ADB reboot into bootloader / recovery</span>
          </label>
          <label className="dev-toggle-chip">
            <input
              type="checkbox"
              checked={unlockConfirmed}
              onChange={(e) => setUnlockConfirmed(e.target.checked)}
            />
            <span>On-device physical volume/power unlock confirmation acknowledged</span>
          </label>
          {progress.last_interrupted_step && (
            <label className="dev-toggle-chip">
              <input
                type="checkbox"
                checked={resumeJournal}
                onChange={(e) => setResumeJournal(e.target.checked)}
              />
              <span>
                {t(locale, 'step5ResumeLabel')} (last: <code>{progress.last_interrupted_step}</code>,{' '}
                {progress.last_interrupt_safe ? 'interrupt-safe' : 'NON-SAFE — use Stock Restore'})
              </span>
            </label>
          )}
        </div>
      </div>

      <details className="disclosure-card subblock" open={operation === 'expert_lane_l1'}>
        <summary className="disclosure-summary">
          Expert Lane (L1 Fits, unknown origin) Safety Gate — Locked until 5/5 Stock Restores + 1 Guided Install
        </summary>
        <div className="disclosure-body pairing-form">
          <p className="notice notice-error" role="alert" style={{ marginTop: 0 }}>
            {t(locale, 'step5ExpertPrivacyWarning')}
          </p>
          <p className="panel-hint" style={{ marginTop: 0 }}>
            Expert Lane blocks critical partitions (<code>bootloader</code>, <code>radio</code>,{' '}
            <code>modem</code>, <code>xbl</code>, <code>abl</code>, <code>tz</code>, <code>hyp</code>,{' '}
            <code>devcfg</code>, <code>persist</code>, <code>efs</code>), requires an already-unlocked
            bootloader plus verified S4 stock on disk, and falls back to stock via Lifeline on boot failure.
          </p>
          <label className="field-label">
            <span>
              Type exact confirmation phrase: <code>{EXPERT_CONFIRM_PHRASE}</code>
            </span>
            <input
              type="text"
              className="text-input"
              value={typedExpertPhrase}
              onChange={(e) => setTypedExpertPhrase(e.target.value)}
              placeholder={EXPERT_CONFIRM_PHRASE}
            />
          </label>
          <label className="field-label">
            <span>Optional Non-Critical Partitions (comma-separated, S8 enforced)</span>
            <input
              type="text"
              className="text-input"
              value={expertPartitionsInput}
              onChange={(e) => setExpertPartitionsInput(e.target.value)}
              placeholder="e.g., boot, dtbo, vendor_boot"
            />
          </label>
        </div>
      </details>

      <div className="subblock actions-row">
        <button
          type="button"
          className="primary-button"
          disabled={!canExecuteTestBuild || busyAction !== null}
          onClick={() => void handleDryRunPreflight()}
        >
          {t(locale, 'step5DryRunButton')}
        </button>
        <button
          type="button"
          className="secondary-button"
          disabled={!canExecuteTestBuild || busyAction !== null}
          onClick={() => void handleLiveWrite('stock', 'run_step5_stock_recovery', 'restore_to_stock')}
        >
          {t(locale, 'step5StockRestoreButton')}
        </button>
        <button
          type="button"
          className="secondary-button"
          disabled={!canExecuteTestBuild || busyAction !== null}
          onClick={() => void handleLiveWrite('guided', 'run_step5_guided_execution', 'guided_install')}
        >
          {t(locale, 'step5GuidedInstallButton')}
        </button>
        <button
          type="button"
          className="secondary-button"
          disabled={!canExecuteTestBuild || !progress.expert_lane_unlocked || busyAction !== null}
          onClick={() => void handleLiveWrite('expert', 'run_step5_expert_execution', 'expert_lane_l1')}
        >
          {t(locale, 'step5ExpertInstallButton')}
        </button>
      </div>

      {error && (
        <p className="notice notice-error" role="alert">
          <AlertTriangleIcon size={15} /> {error}
        </p>
      )}

      {activePreflight && (
        <div className="subblock panel-block">
          <div className="section-header-row">
            <h3>
              <ShieldCheckIcon size={16} /> {t(locale, 'step5PreflightVerdictHeading')}
            </h3>
            <span className={activePreflight.all_passed ? 'pill pill-safe' : 'pill pill-danger'}>
              {activePreflight.all_passed ? 'All 8 Checks Passed' : 'Preflight Blocked'}
            </span>
          </div>
          <dl className="scorecard-grid">
            {activePreflight.checks.map((item) => (
              <div key={item.id} className="scorecard-row">
                <dt>
                  {item.label}{' '}
                  <span className={item.passed ? 'pill pill-safe' : 'pill pill-danger'}>
                    {item.passed ? 'PASS' : 'FAIL'}
                  </span>
                </dt>
                <dd>{item.detail}</dd>
              </div>
            ))}
          </dl>
          <div className="pills-row">
            <span className={activePreflight.host_disk.sufficient ? 'pill pill-safe' : 'pill pill-danger'}>
              Host Disk Free: {formatBytesDisplay(activePreflight.host_disk.available_bytes)}
            </span>
            <span className={activePreflight.host_wake.sleep_guarded ? 'pill pill-safe' : 'pill pill-danger'}>
              Wake Lock: {activePreflight.host_wake.mechanism}
            </span>
          </div>
        </div>
      )}

      {dryRunResult && (
        <div className="subblock panel-block">
          <div className="section-header-row">
            <h3>{t(locale, 'step5DryRunPlanHeading')}</h3>
            <span className="pill pill-safe">
              <CheckCircleIcon size={12} /> Zero Writes Executed:{' '}
              {dryRunResult.plan.zero_writes_executed ? 'Yes' : 'No'}
            </span>
          </div>
          {dryRunResult.plan.commands_planned.length === 0 ? (
            <p className="panel-hint">
              No write commands planned yet (verify signed bundle + stock/ROM identity match).
            </p>
          ) : (
            <ul className="device-list" style={{ marginTop: '0.6rem' }}>
              {dryRunResult.plan.commands_planned.map((cmd, idx) => (
                <li key={`${cmd.step_id}-${idx}`} className="device-item">
                  <div>
                    <strong>{cmd.step_id}</strong>{' '}
                    <code>
                      {cmd.program} {cmd.redacted_args.join(' ')}
                    </code>
                    {cmd.reason && (
                      <div className="panel-hint" style={{ marginTop: '0.25rem', marginBottom: 0 }}>
                        <strong>{t(locale, 'step5CommandReasonLabel')}</strong> {cmd.reason}
                      </div>
                    )}
                  </div>
                  <div className="pills-row" style={{ marginTop: 0 }}>
                    <span className={cmd.interrupt_safe ? 'pill pill-safe' : 'pill pill-warn'}>
                      {cmd.interrupt_safe ? 'Interrupt-Safe' : 'Non-Interrupt-Safe'}
                    </span>
                    {cmd.destructive && <span className="pill pill-warn">Device Write</span>}
                  </div>
                </li>
              ))}
            </ul>
          )}
        </div>
      )}

      {executionResult && (
        <div
          className={`subblock verdict-banner ${
            executionResult.outcome_status === 'completed'
              ? 'verdict-banner--supported'
              : executionResult.recovered_to_stock
                ? 'verdict-banner--prerequisite'
                : 'verdict-banner--blocked'
          }`}
        >
          <p className="verdict-headline">
            Outcome: <code>{executionResult.outcome_status}</code>
            {executionResult.recovered_to_stock ? ' · Stock recovery verified cleanly' : ''}
            {executionResult.needs_unlock_guidance ? ' · Follow on-device bootloader unlock prompt' : ''}
          </p>
          <pre className="export-preview">{executionResult.outcome_json}</pre>
        </div>
      )}

      {activeJournalJson && (
        <div className="subblock panel-block">
          <div className="section-header-row">
            <h3>{t(locale, 'step5JournalHeading')}</h3>
            <div className="actions-row" style={{ marginTop: 0 }}>
              <button
                type="button"
                className="secondary-button button-sm"
                onClick={() => void copyTextToClipboard(activeJournalJson, 'Step 5 journal', setCopyStatus)}
              >
                <CopyIcon size={13} />
                <span>{copyStatus ? t(locale, 'copiedLabel') : t(locale, 'copyLabel')}</span>
              </button>
              <button
                type="button"
                className="secondary-button button-sm"
                onClick={() =>
                  exportTextFile(
                    'step5-journal-redacted.json',
                    activeJournalJson,
                    'application/json;charset=utf-8',
                    setCopyStatus,
                  )
                }
              >
                {t(locale, 'step5DownloadJournalButton')}
              </button>
            </div>
          </div>
          {copyStatus && <p className="panel-hint">{copyStatus}</p>}
          <pre className="export-preview">{activeJournalJson}</pre>
        </div>
      )}

      <details className="disclosure-card subblock">
        <summary className="disclosure-summary">{t(locale, 'step5RecoveryGuideTitle')}</summary>
        <div className="disclosure-body">
          <p className="panel-hint" style={{ marginTop: 0 }}>
            Aligned with <code>docs/guides/v0.5-lifeline-recovery.md</code> &amp;{' '}
            <code>05_REAL_FLASH.md</code> so a second operator can complete recovery using only this
            guide.
          </p>
          <div className="actions-row" style={{ marginTop: '0.45rem' }}>
            <button
              type="button"
              className="secondary-button button-sm"
              onClick={() =>
                void copyTextToClipboard(
                  recoveryGuideMarkdown,
                  'Second-person recovery guide',
                  setGuideStatus,
                )
              }
            >
              <CopyIcon size={13} />
              <span>{t(locale, 'step5CopyGuideButton')}</span>
            </button>
            <button
              type="button"
              className="secondary-button button-sm"
              onClick={() =>
                exportTextFile(
                  'rompilot-second-person-recovery-guide.md',
                  recoveryGuideMarkdown,
                  'text/markdown;charset=utf-8',
                  setGuideStatus,
                )
              }
            >
              {t(locale, 'step5DownloadGuideButton')}
            </button>
          </div>
          {guideStatus && <p className="panel-hint">{guideStatus}</p>}
          <pre className="export-preview">{recoveryGuideMarkdown}</pre>
        </div>
      </details>
    </section>
  );
}
