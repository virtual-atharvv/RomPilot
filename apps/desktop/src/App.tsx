import { type KeyboardEvent, type ReactNode, useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { FirstRunWizard } from './components/FirstRunWizard';
import {
  ActivityIcon,
  CheckCircleIcon,
  ChevronDownIcon,
  InfoCircleIcon,
  SearchIcon,
  SettingsIcon,
  ShieldCheckIcon,
  TerminalIcon,
  UploadDropIcon,
  UsbCableIcon,
  WrenchIcon,
} from './components/Icons';
import { RomPilotLogo } from './components/RomPilotLogo';
import { Banner, Dialog, Disclosure, StatusChip } from './components/ui';
import { formatI18n, t, type UiLocale } from './i18n';
import {
  defaultPreviewPlatformToolsStatus,
  defaultPreviewRuntimeMode,
  hasTauriRuntime,
} from './preview';
import { ConnectScanScreen } from './screens/ConnectScanScreen';
import { DeveloperSimScreen } from './screens/DeveloperSimScreen';
import { DiagnosticsIncidentScreen } from './screens/DiagnosticsIncidentScreen';
import { DropCheckScreen } from './screens/DropCheckScreen';
import { PlatformToolsBanner } from './screens/PlatformToolsBanner';
import { SourcesScreen } from './screens/SourcesScreen';
import { Step5FlashScreen } from './screens/Step5FlashScreen';
import { VerdictScreen } from './screens/VerdictScreen';
import type {
  DropCheckPrefill,
  InspectionReport,
  OracleViewState,
  PlatformToolsStatus,
  RuntimeMode,
  RuntimeModeDto,
  ScoutScanViewState,
} from './types';

export * from './types';

export type WorkspaceTab = 'phone' | 'verdict' | 'files' | 'roms' | 'help' | 'advanced';
export type ThemePreference = 'system' | 'dark' | 'light';

const THEME_STORAGE_KEY = 'rompilot.theme';

function readStoredTheme(): ThemePreference {
  try {
    const raw = window.localStorage.getItem(THEME_STORAGE_KEY);
    if (raw === 'dark' || raw === 'light' || raw === 'system') {
      return raw;
    }
  } catch {
    // Ignore restricted storage contexts.
  }
  return 'system';
}

export default function App() {
  const [locale, setLocale] = useState<UiLocale>('en');
  useEffect(() => {
    document.documentElement.lang = locale;
  }, [locale]);

  const [theme, setTheme] = useState<ThemePreference>(readStoredTheme);
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    try {
      window.localStorage.setItem(THEME_STORAGE_KEY, theme);
    } catch {
      // Ignore restricted storage contexts.
    }
  }, [theme]);

  const [activeTab, setActiveTab] = useState<WorkspaceTab>('phone');
  const [developerMode, setDeveloperMode] = useState(false);
  const [runtimeMode, setRuntimeMode] = useState<RuntimeMode>('live');
  const [resetCounter, setResetCounter] = useState(0);
  const useSimulator = developerMode && runtimeMode === 'simulator';

  const [settingsOpen, setSettingsOpen] = useState(false);
  const [toolsDialogOpen, setToolsDialogOpen] = useState(false);
  const [aboutDialogOpen, setAboutDialogOpen] = useState(false);
  const settingsAnchorRef = useRef<HTMLDivElement | null>(null);

  const [runtimeInfo, setRuntimeInfo] = useState<RuntimeModeDto>(defaultPreviewRuntimeMode);
  const [toolsStatus, setToolsStatus] = useState<PlatformToolsStatus>(
    defaultPreviewPlatformToolsStatus,
  );
  const [scanResult, setScanResult] = useState<ScoutScanViewState | null>(null);
  const [phoneConnected, setPhoneConnected] = useState(false);
  const [wizardCollapsed, setWizardCollapsed] = useState(false);
  const [oracleView, setOracleView] = useState<OracleViewState | null>(null);
  const [bundleJsonInput, setBundleJsonInput] = useState('');
  const [verifyingKeyInput, setVerifyingKeyInput] = useState('');
  const [sensitiveTokens, setSensitiveTokens] = useState<string[]>([]);
  const [dropCheckPrefill, setDropCheckPrefill] = useState<DropCheckPrefill | null>(null);
  const [latestInspection, setLatestInspection] = useState<{
    report: InspectionReport;
    filePath?: string;
  } | null>(null);

  useEffect(() => {
    if (!hasTauriRuntime()) {
      return;
    }
    let active = true;
    void invoke<RuntimeModeDto>('get_runtime_mode')
      .then((info) => {
        if (active && info && typeof info.app_version === 'string') {
          setRuntimeInfo(info);
        }
      })
      .catch(() => {});
    void invoke<PlatformToolsStatus>('get_platform_tools_status')
      .then((status) => {
        if (active && status && typeof status.revision === 'string') {
          setToolsStatus(status);
        }
      })
      .catch(() => {});
    return () => {
      active = false;
    };
  }, []);

  useEffect(() => {
    if (!settingsOpen) {
      return;
    }
    function handleOutside(event: MouseEvent) {
      if (
        settingsAnchorRef.current &&
        event.target instanceof Node &&
        !settingsAnchorRef.current.contains(event.target)
      ) {
        setSettingsOpen(false);
      }
    }
    function handleEscape(event: globalThis.KeyboardEvent) {
      if (event.key === 'Escape') {
        setSettingsOpen(false);
      }
    }
    window.addEventListener('mousedown', handleOutside);
    window.addEventListener('keydown', handleEscape);
    return () => {
      window.removeEventListener('mousedown', handleOutside);
      window.removeEventListener('keydown', handleEscape);
    };
  }, [settingsOpen]);

  function handleScanResultChange(next: ScoutScanViewState | null) {
    setScanResult(next);
    if (next === null) {
      setOracleView(null);
    }
  }

  function clearTransientState() {
    setScanResult(null);
    setPhoneConnected(false);
    setOracleView(null);
    setSensitiveTokens([]);
    setDropCheckPrefill(null);
    setLatestInspection(null);
    setResetCounter((count) => count + 1);
  }

  function handleDeveloperModeToggle(enabled: boolean) {
    setDeveloperMode(enabled);
    if (!enabled) {
      setRuntimeMode('live');
      clearTransientState();
    }
  }

  function switchRuntimeMode(nextMode: RuntimeMode) {
    if (nextMode === runtimeMode) {
      return;
    }
    setRuntimeMode(nextMode);
    clearTransientState();
  }

  const scannedProfile = scanResult?.data.report.profile ?? null;
  const tabRefs = useRef<Partial<Record<WorkspaceTab, HTMLButtonElement | null>>>({});

  const workspaceTabs: Array<{
    id: WorkspaceTab;
    label: string;
    icon: ReactNode;
    dotClass?: 'tab-dot' | 'tab-dot tab-dot-ready' | 'tab-dot tab-dot-danger';
  }> = [
    {
      id: 'phone',
      label: t(locale, 'navConnectTab'),
      icon: <UsbCableIcon size={15} />,
      dotClass: scannedProfile ? 'tab-dot tab-dot-ready' : undefined,
    },
    {
      id: 'verdict',
      label: t(locale, 'navVerifyTab'),
      icon: <CheckCircleIcon size={15} />,
      dotClass: oracleView ? 'tab-dot tab-dot-ready' : undefined,
    },
    {
      id: 'files',
      label: t(locale, 'navDropCheckTab'),
      icon: <UploadDropIcon size={15} />,
      dotClass: latestInspection
        ? latestInspection.report.artifact_kind !== 'GsiZip' &&
          (latestInspection.report.may_flash_guided ||
            latestInspection.report.may_flash_expert_only)
          ? 'tab-dot tab-dot-ready'
          : 'tab-dot tab-dot-danger'
        : undefined,
    },
    {
      id: 'roms',
      label: t(locale, 'navSourcesTab'),
      icon: <SearchIcon size={15} />,
    },
    {
      id: 'help',
      label: t(locale, 'navDiagnosticsTab'),
      icon: <ActivityIcon size={15} />,
    },
    {
      id: 'advanced',
      label: t(locale, 'navAdvancedTab'),
      icon: <TerminalIcon size={15} />,
    },
  ];

  function handleTabListKeyDown(event: KeyboardEvent<HTMLElement>) {
    const idx = workspaceTabs.findIndex((item) => item.id === activeTab);
    if (idx === -1) return;
    let nextIdx: number | null = null;
    if (event.key === 'ArrowRight') {
      nextIdx = (idx + 1) % workspaceTabs.length;
    } else if (event.key === 'ArrowLeft') {
      nextIdx = (idx - 1 + workspaceTabs.length) % workspaceTabs.length;
    } else if (event.key === 'Home') {
      nextIdx = 0;
    } else if (event.key === 'End') {
      nextIdx = workspaceTabs.length - 1;
    }
    if (nextIdx === null) return;
    event.preventDefault();
    const nextTab = workspaceTabs[nextIdx].id;
    setActiveTab(nextTab);
    tabRefs.current[nextTab]?.focus();
  }

  return (
    <main className="app-shell">
      <header className="app-topbar">
        <div className="topbar-row">
          <div className="brand-block">
            <RomPilotLogo size={36} className="brand-logo" />
            <h1 className="brand-wordmark">RomPilot</h1>
            <StatusChip
              tone={runtimeInfo.real_flash_enabled ? 'brass' : 'verdigris'}
              icon={<ShieldCheckIcon size={13} />}
            >
              {runtimeInfo.real_flash_enabled
                ? t(locale, 'previewTestBuildLabel')
                : t(locale, 'previewHonestyLabel')}
            </StatusChip>
          </div>

          <div className="topbar-actions">
            <StatusChip
              tone={scannedProfile ? 'verdigris' : 'neutral'}
              icon={<span className={scannedProfile ? 'live-dot live-dot-active' : 'live-dot'} />}
            >
              {scannedProfile
                ? formatI18n(locale, 'deviceChipReady', { model: scannedProfile.model })
                : t(locale, 'deviceChipNone')}
            </StatusChip>

            <button
              type="button"
              className={
                toolsStatus.installed
                  ? 'topbar-status-chip-btn chip-ready'
                  : 'topbar-status-chip-btn chip-warn'
              }
              onClick={() => setToolsDialogOpen(true)}
            >
              <WrenchIcon size={13} />
              <span>
                {toolsStatus.installed ? t(locale, 'toolsChipReady') : t(locale, 'toolsChipSetup')}
              </span>
            </button>

            <div className="locale-switcher" role="group" aria-label={t(locale, 'languageLabel')}>
              <button
                type="button"
                className={locale === 'en' ? 'locale-button locale-button-active' : 'locale-button'}
                aria-pressed={locale === 'en'}
                onClick={() => setLocale('en')}
              >
                {t(locale, 'languageEnglish')}
              </button>
              <button
                type="button"
                className={locale === 'hi' ? 'locale-button locale-button-active' : 'locale-button'}
                aria-pressed={locale === 'hi'}
                onClick={() => setLocale('hi')}
              >
                {t(locale, 'languageHindi')}
              </button>
              <button
                type="button"
                className={locale === 'es' ? 'locale-button locale-button-active' : 'locale-button'}
                aria-pressed={locale === 'es'}
                onClick={() => setLocale('es')}
              >
                {t(locale, 'languageSpanish')}
              </button>
            </div>

            <div className="settings-anchor" ref={settingsAnchorRef}>
              <button
                type="button"
                className="settings-trigger"
                aria-expanded={settingsOpen}
                aria-haspopup="dialog"
                onClick={() => setSettingsOpen((prev) => !prev)}
              >
                <SettingsIcon size={15} />
                <span>{t(locale, 'settingsButtonLabel')}</span>
                <ChevronDownIcon size={13} />
              </button>

              {settingsOpen && (
                <div
                  className="settings-popover"
                  role="dialog"
                  aria-label={t(locale, 'settingsMenuLabel')}
                >
                  <div className="settings-section">
                    <p className="settings-section-title">{t(locale, 'themeGroupLabel')}</p>
                    <div className="mode-bar" role="group" aria-label={t(locale, 'themeGroupLabel')}>
                      {(['system', 'dark', 'light'] as const).map((option) => (
                        <button
                          key={option}
                          type="button"
                          className={theme === option ? 'mode-button mode-button-active' : 'mode-button'}
                          aria-pressed={theme === option}
                          onClick={() => setTheme(option)}
                        >
                          {option === 'system'
                            ? t(locale, 'themeSystem')
                            : option === 'dark'
                              ? t(locale, 'themeDark')
                              : t(locale, 'themeLight')}
                        </button>
                      ))}
                    </div>
                  </div>

                  <div className="settings-section">
                    <label className="settings-check-row" title={t(locale, 'developerModeOffNotice')}>
                      <input
                        type="checkbox"
                        checked={developerMode}
                        onChange={(e) => handleDeveloperModeToggle(e.target.checked)}
                      />
                      <span>
                        {t(locale, 'developerModeShortLabel')}
                        <span className="settings-check-hint">{t(locale, 'developerModeMenuHint')}</span>
                      </span>
                    </label>
                  </div>

                  <div className="settings-section">
                    <button
                      type="button"
                      className="secondary-button button-sm"
                      onClick={() => {
                        setSettingsOpen(false);
                        setAboutDialogOpen(true);
                      }}
                    >
                      <InfoCircleIcon size={14} />
                      <span>{t(locale, 'aboutButtonLabel')}</span>
                    </button>
                  </div>
                </div>
              )}
            </div>
          </div>
        </div>

        <nav
          className="workspace-nav"
          role="tablist"
          aria-label={t(locale, 'workspaceNavLabel')}
          onKeyDown={handleTabListKeyDown}
        >
          {workspaceTabs.map((tab) => {
            const isActive = activeTab === tab.id;
            const classes = [
              'workspace-tab',
              isActive ? 'workspace-tab-active' : '',
            ]
              .filter(Boolean)
              .join(' ');
            return (
              <button
                key={tab.id}
                ref={(el) => {
                  tabRefs.current[tab.id] = el;
                }}
                id={`tab-${tab.id}`}
                type="button"
                role="tab"
                tabIndex={isActive ? 0 : -1}
                aria-selected={isActive}
                aria-controls={`panel-${tab.id}`}
                className={classes}
                onClick={() => setActiveTab(tab.id)}
              >
                {tab.icon}
                <span>{tab.label}</span>
                {tab.dotClass && <span className={tab.dotClass} aria-hidden="true" />}
              </button>
            );
          })}
        </nav>
      </header>

      <div
        id="panel-phone"
        role="tabpanel"
        aria-labelledby="tab-phone"
        className="workspace-panel"
        hidden={activeTab !== 'phone'}
      >
        <FirstRunWizard
          locale={locale}
          toolsInstalled={toolsStatus.installed}
          phoneConnected={phoneConnected}
          scanCompleted={Boolean(scanResult)}
          verdictCompleted={Boolean(oracleView || latestInspection)}
          isCollapsed={wizardCollapsed}
          onToggleCollapse={setWizardCollapsed}
          onNavigateTab={setActiveTab}
        />

        {!toolsStatus.installed && (
          <PlatformToolsBanner
            locale={locale}
            status={toolsStatus}
            onStatusChange={setToolsStatus}
          />
        )}

        <ConnectScanScreen
          key={resetCounter}
          locale={locale}
          useSimulator={useSimulator}
          scanResult={scanResult}
          onScanResultChange={handleScanResultChange}
          onSensitiveTokensChange={setSensitiveTokens}
          onDeviceConnectedChange={setPhoneConnected}
          onNavigateTab={setActiveTab}
        />
      </div>

      <div
        id="panel-verdict"
        role="tabpanel"
        aria-labelledby="tab-verdict"
        className="workspace-panel"
        hidden={activeTab !== 'verdict'}
      >
        <VerdictScreen
          locale={locale}
          runtimeInfo={runtimeInfo}
          scanResult={scanResult}
          resetCounter={resetCounter}
          bundleJsonInput={bundleJsonInput}
          verifyingKeyInput={verifyingKeyInput}
          oracleView={oracleView}
          latestInspection={latestInspection}
          onBundleJsonChange={setBundleJsonInput}
          onVerifyingKeyChange={setVerifyingKeyInput}
          onOracleViewChange={setOracleView}
          onOpenStep5={() => setActiveTab('advanced')}
        />
      </div>

      <div
        id="panel-files"
        role="tabpanel"
        aria-labelledby="tab-files"
        className="workspace-panel"
        hidden={activeTab !== 'files'}
      >
        <DropCheckScreen
          locale={locale}
          scanResult={scanResult}
          resetCounter={resetCounter}
          bundleJson={bundleJsonInput}
          prefill={dropCheckPrefill}
          onInspectionComplete={(report, filePath) =>
            setLatestInspection(report ? { report, filePath } : null)
          }
          onOpenStep5={() => setActiveTab('advanced')}
        />
      </div>

      <div
        id="panel-roms"
        role="tabpanel"
        aria-labelledby="tab-roms"
        className="workspace-panel"
        hidden={activeTab !== 'roms'}
      >
        <SourcesScreen
          locale={locale}
          runtimeInfo={runtimeInfo}
          scanResult={scanResult}
          resetCounter={resetCounter}
          onPrefillDropCheck={(args) => {
            setDropCheckPrefill((prev) => ({
              seq: (prev?.seq ?? 0) + 1,
              filePath: args.filePath,
              sourceUrl: args.sourceUrl,
              expectedSha256: args.expectedSha256,
              companionPath: args.companionPath,
              companionSourceUrl: args.companionSourceUrl,
              companionExpectedSha256: args.companionExpectedSha256,
            }));
            setActiveTab('files');
          }}
        />
      </div>

      <div
        id="panel-help"
        role="tabpanel"
        aria-labelledby="tab-help"
        className="workspace-panel"
        hidden={activeTab !== 'help'}
      >
        <DiagnosticsIncidentScreen
          locale={locale}
          runtimeInfo={runtimeInfo}
          scanResult={scanResult}
          oracleView={oracleView}
          sensitiveTokens={sensitiveTokens}
        />
      </div>

      <div
        id="panel-advanced"
        role="tabpanel"
        aria-labelledby="tab-advanced"
        className="workspace-panel"
        hidden={activeTab !== 'advanced'}
      >
        {!runtimeInfo.real_flash_enabled && (
          <Banner tone="neutral" title={t(locale, 'advancedFlashHeading')}>
            {t(locale, 'advancedFlashUnavailableNotice')}
          </Banner>
        )}

        <Step5FlashScreen
          locale={locale}
          runtimeInfo={runtimeInfo}
          scanResult={scanResult}
          bundleJsonInput={bundleJsonInput}
          verifyingKeyInput={verifyingKeyInput}
          latestInspection={latestInspection}
          resetCounter={resetCounter}
        />

        {developerMode && (
          <section className="workspace-panel" aria-label={t(locale, 'advancedSimHeading')}>
            <DeveloperSimScreen
              locale={locale}
              runtimeInfo={runtimeInfo}
              runtimeMode={runtimeMode}
              onSwitchRuntimeMode={switchRuntimeMode}
              onApplySimOracleOutcome={(_scenario, view, bundleJson, keyHex) => {
                setOracleView(view);
                if (bundleJson !== undefined) setBundleJsonInput(bundleJson);
                if (keyHex !== undefined) setVerifyingKeyInput(keyHex);
              }}
              onOpenVerdictTab={() => setActiveTab('verdict')}
            />
          </section>
        )}
      </div>

      <Dialog
        isOpen={toolsDialogOpen}
        onClose={() => setToolsDialogOpen(false)}
        title={t(locale, 'toolsDialogTitle')}
        titleId="tools-dialog-title"
        closeLabel={t(locale, 'closeButtonLabel')}
      >
        <PlatformToolsBanner
          locale={locale}
          status={toolsStatus}
          onStatusChange={setToolsStatus}
          embeddedInDialog
        />
      </Dialog>

      <Dialog
        isOpen={aboutDialogOpen}
        onClose={() => setAboutDialogOpen(false)}
        title={t(locale, 'aboutDialogTitle')}
        titleId="about-dialog-title"
        closeLabel={t(locale, 'closeButtonLabel')}
      >
        <p className="panel-hint" style={{ margin: 0 }}>
          {formatI18n(locale, 'appSubtitle', { version: runtimeInfo.app_version })}
        </p>

        <dl className="scan-grid about-meta-grid" style={{ marginTop: 0 }}>
          <div className="scan-field">
            <dt>{t(locale, 'aboutVersionLabel')}</dt>
            <dd>
              <code>{formatI18n(locale, 'topbarPreAlphaBadge', { version: runtimeInfo.app_version })}</code>
            </dd>
          </div>
          <div className="scan-field">
            <dt>{t(locale, 'aboutBuildModeLabel')}</dt>
            <dd>
              {runtimeInfo.real_flash_enabled
                ? t(locale, 'topbarFlashTestBadge')
                : t(locale, 'topbarFlashDisabledBadge')}
            </dd>
          </div>
          <div className="scan-field">
            <dt>{t(locale, 'aboutKeyStatusLabel')}</dt>
            <dd>
              {runtimeInfo.release_keys_provisioned
                ? t(locale, 'platformToolsKeysPinned')
                : t(locale, 'platformToolsKeysUnprovisioned')}
            </dd>
          </div>
          <div className="scan-field">
            <dt>{t(locale, 'aboutSimulatorStatusLabel')}</dt>
            <dd>
              {runtimeInfo.dev_sim_enabled
                ? t(locale, 'platformToolsSimulatorEnabled')
                : t(locale, 'platformToolsSimulatorDisabled')}
            </dd>
          </div>
        </dl>

        {!runtimeInfo.real_flash_enabled && (
          <Banner tone="verdigris">{t(locale, 'advancedFlashUnavailableNotice')}</Banner>
        )}

        {!runtimeInfo.release_keys_provisioned && (
          <Disclosure summary={t(locale, 'platformToolsUnprovisionedSummary')}>
            <p className="panel-hint" style={{ margin: 0 }}>
              {t(locale, 'platformToolsUnprovisionedDetail')}
            </p>
          </Disclosure>
        )}
      </Dialog>
    </main>
  );
}
