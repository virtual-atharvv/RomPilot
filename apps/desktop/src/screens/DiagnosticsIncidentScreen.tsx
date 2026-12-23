import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { ActivityIcon } from '../components/Icons';
import { formatI18n, t, type UiLocale } from '../i18n';
import {
  buildOfflinePreviewDiagnostics,
  buildOfflinePreviewIncidentTriage,
  copyTextToClipboard,
  defaultPreviewLocalCheckMetrics,
  exportTextFile,
  hasTauriRuntime,
  toErrorMessage,
} from '../preview';
import type {
  DeviceFamily,
  DiagnosticsRequest,
  ExportTab,
  IncidentSeverity,
  IncidentTriageReport,
  IncidentTriageRequest,
  LatestStep5IncidentContextDto,
  LocalCheckMetrics,
  OptInDiagnosticsDto,
  OracleViewState,
  RuntimeModeDto,
  ScoutScanViewState,
} from '../types';

export interface DiagnosticsIncidentScreenProps {
  locale: UiLocale;
  runtimeInfo: RuntimeModeDto;
  scanResult: ScoutScanViewState | null;
  oracleView: OracleViewState | null;
  sensitiveTokens: string[];
}

export function DiagnosticsIncidentScreen({
  locale,
  runtimeInfo,
  scanResult,
  oracleView,
  sensitiveTokens,
}: DiagnosticsIncidentScreenProps) {
  const [diagOptInConsent, setDiagOptInConsent] = useState(false);
  const [diagTab, setDiagTab] = useState<ExportTab>('json');
  const [diagBundleDto, setDiagBundleDto] = useState<OptInDiagnosticsDto | null>(null);
  const [diagError, setDiagError] = useState<string | null>(null);
  const [diagStatus, setDiagStatus] = useState<string | null>(null);
  const [isDiagBusy, setIsDiagBusy] = useState(false);

  const [incidentOptInConsent, setIncidentOptInConsent] = useState(false);
  const [incidentSeverity, setIncidentSeverity] = useState<IncidentSeverity>('P0');
  const [incidentFamily, setIncidentFamily] = useState<DeviceFamily>('pixel');
  const [incidentCodename, setIncidentCodename] = useState('unknown-device');
  const [incidentStep, setIncidentStep] = useState('verify_boot');
  const [incidentSymptom, setIncidentSymptom] = useState('');
  const [incidentPrevFirmware, setIncidentPrevFirmware] = useState('');
  const [incidentDeviceState, setIncidentDeviceState] = useState('');
  const [incidentJournalEntries, setIncidentJournalEntries] = useState<string[]>([]);
  const [isPrefillingIncident, setIsPrefillingIncident] = useState(false);
  const [incidentPrefillNote, setIncidentPrefillNote] = useState<string | null>(null);
  const [incidentReport, setIncidentReport] = useState<IncidentTriageReport | null>(null);
  const [incidentError, setIncidentError] = useState<string | null>(null);
  const [incidentStatus, setIncidentStatus] = useState<string | null>(null);
  const [isIncidentBusy, setIsIncidentBusy] = useState(false);

  const [localMetrics, setLocalMetrics] = useState<LocalCheckMetrics>(
    defaultPreviewLocalCheckMetrics,
  );
  const [metricsStatus, setMetricsStatus] = useState<string | null>(null);
  const [isMetricsBusy, setIsMetricsBusy] = useState(false);

  useEffect(() => {
    if (!hasTauriRuntime()) {
      return;
    }
    let active = true;
    void invoke<LocalCheckMetrics>('get_local_check_metrics')
      .then((dto) => {
        if (active && dto && typeof dto.files_checked_total === 'number') {
          setLocalMetrics(dto);
        }
      })
      .catch(() => {});
    return () => {
      active = false;
    };
  }, []);

  async function handleRefreshLocalMetrics() {
    setMetricsStatus(null);
    if (!hasTauriRuntime()) {
      setLocalMetrics(defaultPreviewLocalCheckMetrics());
      setMetricsStatus('Browser preview shows zeroed local metrics.');
      return;
    }
    setIsMetricsBusy(true);
    try {
      const dto = await invoke<LocalCheckMetrics>('get_local_check_metrics');
      setLocalMetrics(dto);
      setMetricsStatus('Refreshed local offline counters.');
    } catch (error: unknown) {
      setMetricsStatus(`Could not load metrics: ${toErrorMessage(error)}`);
    } finally {
      setIsMetricsBusy(false);
    }
  }

  async function handleResetLocalMetrics() {
    setMetricsStatus(null);
    if (!hasTauriRuntime()) {
      setLocalMetrics(defaultPreviewLocalCheckMetrics());
      return;
    }
    setIsMetricsBusy(true);
    try {
      const dto = await invoke<LocalCheckMetrics>('reset_local_check_metrics');
      setLocalMetrics(dto);
      setMetricsStatus('Local offline counters cleared.');
    } catch (error: unknown) {
      setMetricsStatus(`Reset failed: ${toErrorMessage(error)}`);
    } finally {
      setIsMetricsBusy(false);
    }
  }

  async function handlePreviewDiagnostics() {
    setDiagStatus(null);
    if (!diagOptInConsent) {
      setDiagBundleDto(null);
      setDiagError(t(locale, 'diagOptInConsentRequired'));
      return;
    }
    setIsDiagBusy(true);
    setDiagError(null);
    const request: DiagnosticsRequest = {
      consent: { opt_in_consented: true },
      app_version: runtimeInfo.app_version,
      platform_label:
        typeof navigator !== 'undefined' && navigator.platform ? navigator.platform : 'desktop',
      device_family: 'unselected',
      codename: scanResult?.data.report.profile.codename ?? 'none',
      verdict_kind: oracleView?.dto.assessment.verdict_kind ?? 'UnknownDevice',
      posture: {
        registry_trust_anchored: runtimeInfo.release_keys_provisioned,
        toctou_staging_enforced: true,
        dry_run_replay_blocked: true,
        external_audit_completed: false,
        internal_open_p0_p1_count: runtimeInfo.release_keys_provisioned ? 0 : 1,
        hardware_tested_units: 0,
      },
      journal_entries: [],
      warnings: scanResult ? [...scanResult.data.report.warnings] : [],
      sensitive_tokens: sensitiveTokens,
    };
    if (!hasTauriRuntime()) {
      setDiagBundleDto(buildOfflinePreviewDiagnostics(request));
      setIsDiagBusy(false);
      return;
    }
    try {
      const dto = await invoke<OptInDiagnosticsDto>('export_opt_in_diagnostics', { request });
      setDiagBundleDto(dto);
    } catch (error: unknown) {
      setDiagBundleDto(null);
      setDiagError(`Diagnostics bundle failed: ${toErrorMessage(error)}`);
    } finally {
      setIsDiagBusy(false);
    }
  }

  async function handlePrefillFlashFailureBundle() {
    setIncidentError(null);
    setIncidentPrefillNote(null);
    const scanned = scanResult?.data.report.profile;
    const matchedFamily = oracleView?.dto.assessment.device_family;
    if (
      matchedFamily === 'pixel' ||
      matchedFamily === 'motorola' ||
      matchedFamily === 'one_plus_global' ||
      matchedFamily === 'xiaomi'
    ) {
      setIncidentFamily(matchedFamily);
    }

    if (!hasTauriRuntime()) {
      if (scanned) {
        setIncidentCodename(scanned.codename);
        const fw = [scanned.android_version, scanned.security_patch].filter(Boolean).join(' / ');
        if (fw) setIncidentPrevFirmware(fw);
        setIncidentDeviceState(scanned.transport_mode);
      }
      setIncidentPrefillNote(t(locale, 'incidentPrefillNoneStatus'));
      return;
    }

    setIsPrefillingIncident(true);
    try {
      const ctx = await invoke<LatestStep5IncidentContextDto>('get_latest_step5_incident_context');
      if (ctx.found) {
        if (ctx.codename) setIncidentCodename(ctx.codename);
        else if (scanned?.codename) setIncidentCodename(scanned.codename);
        if (ctx.previous_firmware_version) {
          setIncidentPrevFirmware(ctx.previous_firmware_version);
        }
        if (ctx.failing_step) setIncidentStep(ctx.failing_step);
        setIncidentJournalEntries(ctx.journal_entries_redacted);
        if (!incidentSymptom.trim() && (ctx.failing_step || ctx.operation_kind)) {
          setIncidentSymptom(
            `Step 5 (${ctx.operation_kind ?? 'flash'}) stopped at '${ctx.failing_step ?? 'unknown'}'.`,
          );
        }
        if (scanned) {
          setIncidentDeviceState(scanned.transport_mode);
        }
        setIncidentPrefillNote(
          formatI18n(locale, 'incidentPrefilledStatus', {
            source: ctx.journal_file_label ?? 'step5-progress',
          }),
        );
      } else {
        if (scanned) {
          setIncidentCodename(scanned.codename);
          const fw = [scanned.android_version, scanned.security_patch].filter(Boolean).join(' / ');
          if (fw) setIncidentPrevFirmware(fw);
          setIncidentDeviceState(scanned.transport_mode);
        }
        setIncidentJournalEntries([]);
        setIncidentPrefillNote(t(locale, 'incidentPrefillNoneStatus'));
      }
    } catch (error: unknown) {
      setIncidentError(`Could not read Step 5 context: ${toErrorMessage(error)}`);
    } finally {
      setIsPrefillingIncident(false);
    }
  }

  async function handleBuildIncidentReport() {
    setIncidentStatus(null);
    if (!incidentOptInConsent) {
      setIncidentReport(null);
      setIncidentError(t(locale, 'incidentConsentRequiredError'));
      return;
    }
    setIsIncidentBusy(true);
    setIncidentError(null);
    const request: IncidentTriageRequest = {
      opt_in_consented: true,
      severity: incidentSeverity,
      app_version: runtimeInfo.app_version,
      host_os:
        typeof navigator !== 'undefined' && navigator.platform ? navigator.platform : 'desktop',
      device_family: incidentFamily,
      codename: incidentCodename.trim() || 'unknown-device',
      bootloader_unlocked: scanResult?.data.report.profile.bootloader_unlocked ?? null,
      failing_step: incidentStep.trim() || 'verify_boot',
      symptom:
        incidentSymptom.trim() ||
        'Device stopped during verification step; no writes attempted.',
      sensitive_tokens: sensitiveTokens,
      previous_firmware_version: incidentPrevFirmware.trim() || null,
      device_state: incidentDeviceState.trim() || null,
      journal_entries_redacted: incidentJournalEntries,
    };
    if (!hasTauriRuntime()) {
      setIncidentReport(buildOfflinePreviewIncidentTriage(request));
      setIsIncidentBusy(false);
      return;
    }
    try {
      const report = await invoke<IncidentTriageReport>('generate_incident_triage_report', {
        request,
      });
      setIncidentReport(report);
    } catch (error: unknown) {
      setIncidentReport(null);
      setIncidentError(`Incident report failed: ${toErrorMessage(error)}`);
    } finally {
      setIsIncidentBusy(false);
    }
  }

  return (
    <section className="card" aria-labelledby="diagnostics-heading">
      <h2 id="diagnostics-heading">
        <ActivityIcon size={17} />
        <span>{t(locale, 'diagnosticsHeading')}</span>
      </h2>

      <div className="panel-block">
        <h3>{t(locale, 'diagBundleHeading')}</h3>
        <p className="panel-hint">{t(locale, 'diagBundleDescription')}</p>
        <label
          className="notice notice-preview"
          style={{ display: 'flex', gap: '0.55rem', alignItems: 'center', cursor: 'pointer' }}
        >
          <input
            type="checkbox"
            checked={diagOptInConsent}
            onChange={(e) => {
              const checked = e.target.checked;
              setDiagOptInConsent(checked);
              if (!checked) {
                setDiagBundleDto(null);
                setDiagStatus(null);
              } else {
                setDiagError(null);
              }
            }}
          />
          <span>{t(locale, 'diagOptInLabel')}</span>
        </label>

        <div className="actions-row" style={{ marginTop: '0.65rem' }}>
          <button
            type="button"
            className="secondary-button"
            disabled={isDiagBusy}
            onClick={() => void handlePreviewDiagnostics()}
          >
            {isDiagBusy ? t(locale, 'diagBuildingButton') : t(locale, 'diagPreviewButton')}
          </button>
        </div>

        {diagError && (
          <p className="notice notice-error" role="alert" style={{ marginTop: '0.65rem' }}>
            {diagError}
          </p>
        )}

        {diagBundleDto && (
          <div style={{ marginTop: '0.75rem' }}>
            <div className="pills-row">
              <span className="pill">
                {formatI18n(locale, 'diagOfflineOnlyPill', {
                  value: diagBundleDto.bundle.offline_only
                    ? t(locale, 'yesLabel')
                    : t(locale, 'noLabel'),
                })}
              </span>
              <span className="pill">
                {formatI18n(locale, 'diagAutoUploadPill', {
                  value: diagBundleDto.bundle.auto_upload
                    ? t(locale, 'yesLabel')
                    : t(locale, 'noLabel'),
                })}
              </span>
              <span className="pill">
                {formatI18n(locale, 'diagScrubbedPill', {
                  value: diagBundleDto.bundle.scrubbed
                    ? t(locale, 'yesLabel')
                    : t(locale, 'cleanLabel'),
                })}
              </span>
            </div>

            <div className="actions-row" style={{ marginTop: '0.65rem' }}>
              <button
                type="button"
                className="secondary-button"
                onClick={() =>
                  exportTextFile(
                    'rompilot-opt-in-diagnostics.json',
                    diagBundleDto.json,
                    'application/json;charset=utf-8',
                    setDiagStatus,
                  )
                }
              >
                {t(locale, 'diagDownloadJsonButton')}
              </button>
              <button
                type="button"
                className="secondary-button"
                onClick={() =>
                  exportTextFile(
                    'rompilot-opt-in-diagnostics.md',
                    diagBundleDto.markdown,
                    'text/markdown;charset=utf-8',
                    setDiagStatus,
                  )
                }
              >
                {t(locale, 'diagDownloadMarkdownButton')}
              </button>
              <button
                type="button"
                className="secondary-button"
                onClick={() =>
                  void copyTextToClipboard(
                    diagTab === 'json' ? diagBundleDto.json : diagBundleDto.markdown,
                    `${diagTab.toUpperCase()} diagnostics`,
                    setDiagStatus,
                  )
                }
              >
                {t(locale, 'diagCopyButton')}
              </button>
            </div>
            {diagStatus && <p className="panel-hint">{diagStatus}</p>}

            <div
              className="mode-bar"
              role="tablist"
              aria-label="Diagnostics Bundle Preview"
              style={{ marginTop: '0.65rem' }}
            >
              <button
                type="button"
                role="tab"
                aria-selected={diagTab === 'json'}
                className={diagTab === 'json' ? 'mode-button mode-button-active' : 'mode-button'}
                onClick={() => setDiagTab('json')}
              >
                {t(locale, 'diagTabJson')}
              </button>
              <button
                type="button"
                role="tab"
                aria-selected={diagTab === 'markdown'}
                className={
                  diagTab === 'markdown' ? 'mode-button mode-button-active' : 'mode-button'
                }
                onClick={() => setDiagTab('markdown')}
              >
                {t(locale, 'diagTabMarkdown')}
              </button>
            </div>

            <pre className="export-preview">
              {diagTab === 'json' ? diagBundleDto.json : diagBundleDto.markdown}
            </pre>
          </div>
        )}
      </div>

      <div className="panel-block" style={{ marginTop: '1rem' }}>
        <div className="section-header-row">
          <h3>{t(locale, 'incidentPlaybookHeading')}</h3>
          <button
            type="button"
            className="secondary-button button-sm"
            disabled={isPrefillingIncident}
            onClick={() => void handlePrefillFlashFailureBundle()}
          >
            {isPrefillingIncident
              ? t(locale, 'incidentPrefillingButton')
              : t(locale, 'incidentPrefillButton')}
          </button>
        </div>
        <p className="notice notice-live">{t(locale, 'incidentEmergencyRulesNotice')}</p>
        {incidentPrefillNote && (
          <p className="notice notice-tauri" style={{ marginTop: '0.55rem' }}>
            {incidentPrefillNote}
          </p>
        )}

        <div className="oracle-grid" style={{ marginTop: '0.75rem' }}>
          <label className="field-label" htmlFor="incident-severity-select">
            {t(locale, 'incidentSeverityLabel')}
            <select
              id="incident-severity-select"
              className="text-input"
              value={incidentSeverity}
              onChange={(e) => setIncidentSeverity(e.target.value as IncidentSeverity)}
            >
              <option value="P0">{t(locale, 'incidentSeverityP0Option')}</option>
              <option value="P1">{t(locale, 'incidentSeverityP1Option')}</option>
              <option value="P2">{t(locale, 'incidentSeverityP2Option')}</option>
            </select>
          </label>

          <label className="field-label" htmlFor="incident-family-select">
            {t(locale, 'incidentFamilyLabel')}
            <select
              id="incident-family-select"
              className="text-input"
              value={incidentFamily}
              onChange={(e) => setIncidentFamily(e.target.value as DeviceFamily)}
            >
              <option value="pixel">{t(locale, 'familyPixelLabel')}</option>
              <option value="motorola">{t(locale, 'familyMotorolaLabel')}</option>
              <option value="one_plus_global">{t(locale, 'familyOnePlusGlobalLabel')}</option>
              <option value="xiaomi">{t(locale, 'familyXiaomiLabel')}</option>
            </select>
          </label>

          <label className="field-label" htmlFor="incident-codename-input">
            {t(locale, 'incidentCodenameLabel')}
            <input
              id="incident-codename-input"
              type="text"
              className="text-input"
              value={incidentCodename}
              onChange={(e) => setIncidentCodename(e.target.value)}
            />
          </label>

          <label className="field-label" htmlFor="incident-step-input">
            {t(locale, 'incidentStepLabel')}
            <input
              id="incident-step-input"
              type="text"
              className="text-input"
              value={incidentStep}
              onChange={(e) => setIncidentStep(e.target.value)}
            />
          </label>

          <label className="field-label" htmlFor="incident-prev-firmware-input">
            {t(locale, 'incidentPrevFirmwareLabel')}
            <input
              id="incident-prev-firmware-input"
              type="text"
              className="text-input"
              value={incidentPrevFirmware}
              placeholder={t(locale, 'incidentPrevFirmwarePlaceholder')}
              onChange={(e) => setIncidentPrevFirmware(e.target.value)}
            />
          </label>

          <label className="field-label" htmlFor="incident-device-state-select">
            {t(locale, 'incidentDeviceStateLabel')}
            <select
              id="incident-device-state-select"
              className="text-input"
              value={incidentDeviceState}
              onChange={(e) => setIncidentDeviceState(e.target.value)}
            >
              <option value="">{t(locale, 'incidentStateUnknownOption')}</option>
              <option value="Fastboot / bootloader">{t(locale, 'incidentStateFastbootOption')}</option>
              <option value="Recovery">{t(locale, 'incidentStateRecoveryOption')}</option>
              <option value="Boot loop">{t(locale, 'incidentStateBootLoopOption')}</option>
              <option value="Black screen">{t(locale, 'incidentStateBlackScreenOption')}</option>
              <option value="Boots with problems">{t(locale, 'incidentStateBootsProblemsOption')}</option>
              <option value="UsbAdb">{t(locale, 'incidentStateUsbAdbOption')}</option>
            </select>
          </label>
        </div>

        <label
          className="field-label"
          htmlFor="incident-symptom-input"
          style={{ marginTop: '0.65rem' }}
        >
          {t(locale, 'incidentSymptomLabel')}
          <input
            id="incident-symptom-input"
            type="text"
            className="text-input"
            value={incidentSymptom}
            placeholder={t(locale, 'incidentSymptomPlaceholder')}
            onChange={(e) => setIncidentSymptom(e.target.value)}
          />
        </label>

        <div className="subblock" style={{ marginTop: '0.65rem' }}>
          <p style={{ margin: '0 0 0.35rem', fontWeight: 600, fontSize: 'var(--text-body)' }}>
            {formatI18n(locale, 'incidentJournalPreviewHeading', {
              count: incidentJournalEntries.length,
            })}
          </p>
          {incidentJournalEntries.length === 0 ? (
            <p className="panel-hint" style={{ margin: 0 }}>
              {t(locale, 'incidentJournalEmpty')}
            </p>
          ) : (
            <ul className="evidence-list" style={{ margin: 0 }}>
              {incidentJournalEntries.map((line, idx) => (
                <li key={`${idx}-${line}`}>
                  <code>{line}</code>
                </li>
              ))}
            </ul>
          )}
        </div>

        <label
          className="notice notice-preview"
          style={{
            display: 'flex',
            gap: '0.55rem',
            alignItems: 'center',
            cursor: 'pointer',
            marginTop: '0.65rem',
          }}
        >
          <input
            type="checkbox"
            checked={incidentOptInConsent}
            onChange={(e) => {
              const checked = e.target.checked;
              setIncidentOptInConsent(checked);
              if (!checked) {
                setIncidentReport(null);
                setIncidentStatus(null);
              } else {
                setIncidentError(null);
              }
            }}
          />
          <span>{t(locale, 'incidentOptInLabel')}</span>
        </label>

        <div className="actions-row" style={{ marginTop: '0.65rem' }}>
          <button
            type="button"
            className="secondary-button"
            disabled={isIncidentBusy}
            onClick={() => void handleBuildIncidentReport()}
          >
            {isIncidentBusy
              ? t(locale, 'incidentBuildingButton')
              : t(locale, 'incidentBuildButton')}
          </button>
        </div>

        {incidentError && (
          <p className="notice notice-error" role="alert" style={{ marginTop: '0.65rem' }}>
            {incidentError}
          </p>
        )}

        {incidentReport && (
          <div style={{ marginTop: '0.75rem' }}>
            <p className="notice notice-tauri">{incidentReport.summary}</p>
            <div className="pills-row" style={{ marginTop: '0.5rem' }}>
              <span className="pill">
                {t(locale, 'incidentSeverityLabel')}: {incidentReport.severity}
              </span>
              <span className="pill">
                {formatI18n(locale, 'incidentFreezeRecommendedLabel', {
                  value: incidentReport.freeze_recipe_recommended
                    ? t(locale, 'incidentFreezeYesP0')
                    : t(locale, 'noLabel'),
                })}
              </span>
              <span className="pill">
                {formatI18n(locale, 'incidentOfflineOnlyLabel', {
                  value: incidentReport.offline_only
                    ? t(locale, 'yesLabel')
                    : t(locale, 'noLabel'),
                })}
              </span>
            </div>
            <ul className="evidence-list" style={{ marginTop: '0.6rem' }}>
              {incidentReport.safe_recovery_steps.map((step, idx) => (
                <li key={`${idx}-${step}`}>{step}</li>
              ))}
            </ul>
            <div className="actions-row" style={{ marginTop: '0.65rem' }}>
              <button
                type="button"
                className="secondary-button"
                onClick={() =>
                  exportTextFile(
                    'rompilot-incident-playbook.md',
                    incidentReport.markdown,
                    'text/markdown;charset=utf-8',
                    setIncidentStatus,
                  )
                }
              >
                {t(locale, 'incidentDownloadMarkdownButton')}
              </button>
              <button
                type="button"
                className="secondary-button"
                onClick={() =>
                  void copyTextToClipboard(
                    incidentReport.markdown,
                    'Incident Playbook Markdown',
                    setIncidentStatus,
                  )
                }
              >
                {t(locale, 'incidentCopyMarkdownButton')}
              </button>
            </div>
            {incidentStatus && <p className="panel-hint">{incidentStatus}</p>}
            <pre className="export-preview">{incidentReport.markdown}</pre>
          </div>
        )}
      </div>
      <div className="panel-block" style={{ marginTop: '1rem' }}>
        <div className="section-header-row">
          <h3>{t(locale, 'localMetricsHeading')}</h3>
          <div className="actions-row" style={{ marginTop: 0 }}>
            <button
              type="button"
              className="secondary-button button-sm"
              disabled={isMetricsBusy}
              onClick={() => void handleRefreshLocalMetrics()}
            >
              {t(locale, 'localMetricsRefreshButton')}
            </button>
            <button
              type="button"
              className="secondary-button button-sm"
              disabled={isMetricsBusy}
              onClick={() => void handleResetLocalMetrics()}
            >
              {t(locale, 'localMetricsResetButton')}
            </button>
          </div>
        </div>
        <p className="panel-hint">{localMetrics.summary}</p>
        <dl className="scan-grid" style={{ marginTop: '0.55rem' }}>
          <div className="scan-field">
            <dt>{t(locale, 'localMetricsFilesCheckedLabel')}</dt>
            <dd>{localMetrics.files_checked_total}</dd>
          </div>
          <div className="scan-field">
            <dt>{t(locale, 'localMetricsTrustBreakdownLabel')}</dt>
            <dd>
              L3: {localMetrics.l3_count} · L2: {localMetrics.l2_count} · L1: {localMetrics.l1_count}{' '}
              · L0: {localMetrics.l0_refused_count}
            </dd>
          </div>
          <div className="scan-field">
            <dt>{t(locale, 'localMetricsScansCodenamesLabel')}</dt>
            <dd>
              {formatI18n(locale, 'localMetricsScansSummary', {
                scans: localMetrics.scans_completed_total,
                codenames: localMetrics.distinct_codenames.length,
              })}
            </dd>
          </div>
          <div className="scan-field">
            <dt>{t(locale, 'localMetricsPrivacyPostureLabel')}</dt>
            <dd>
              {formatI18n(locale, 'incidentOfflineOnlyLabel', {
                value: localMetrics.offline_only ? t(locale, 'yesLabel') : t(locale, 'noLabel'),
              })}{' '}
              ·{' '}
              {formatI18n(locale, 'diagAutoUploadPill', {
                value: localMetrics.auto_upload ? t(locale, 'yesLabel') : t(locale, 'noLabel'),
              })}
            </dd>
          </div>
        </dl>
        {Object.keys(localMetrics.refusal_reasons).length > 0 && (
          <ul className="evidence-list" style={{ marginTop: '0.6rem' }}>
            {Object.entries(localMetrics.refusal_reasons).map(([reason, count]) => (
              <li key={reason}>
                <code>{count}x</code> — {reason}
              </li>
            ))}
          </ul>
        )}
        {metricsStatus && <p className="panel-hint">{metricsStatus}</p>}
      </div>
    </section>
  );
}
