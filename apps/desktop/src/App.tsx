import { type KeyboardEvent, type ReactNode, useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { FirstRunWizard } from './components/FirstRunWizard';
import {
  ActivityIcon,
  CheckCircleIcon,
  SearchIcon,
  ShieldCheckIcon,
  TerminalIcon,
  UploadDropIcon,
  UsbCableIcon,
} from './components/Icons';
import { formatI18n, t, type UiLocale } from './i18n';
import { defaultPreviewPlatformToolsStatus, defaultPreviewRuntimeMode, hasTauriRuntime } from './preview';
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

export type WorkspaceTab =
  | 'connect'
  | 'sources'
  | 'drop-check'
  | 'verdict'
  | 'diagnostics'
  | 'step5'
  | 'simulator';

export default function App() {
  const [locale, setLocale] = useState<UiLocale>('en');
  useEffect(() => {
    document.documentElement.lang = locale;
  }, [locale]);

  const [activeTab, setActiveTab] = useState<WorkspaceTab>('connect');
  const [developerMode, setDeveloperMode] = useState(false);
  const [runtimeMode, setRuntimeMode] = useState<RuntimeMode>('live');
  const [resetCounter, setResetCounter] = useState(0);
  const useSimulator = developerMode && runtimeMode === 'simulator';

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
    return () => {
      active = false;
    };
  }, []);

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
      setActiveTab((prev) => (prev === 'simulator' ? 'connect' : prev));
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
    isDev?: boolean;
  }> = [
    {
      id: 'connect',
      label: t(locale, 'navConnectTab'),
      icon: <UsbCableIcon size={15} />,
      dotClass: scannedProfile ? 'tab-dot tab-dot-ready' : 'tab-dot',
    },
    {
      id: 'sources',
      label: t(locale, 'navSourcesTab'),
      icon: <SearchIcon size={15} />,
      dotClass: bundleJsonInput.trim() ? 'tab-dot tab-dot-ready' : 'tab-dot',
    },
    {
      id: 'drop-check',
      label: t(locale, 'navDropCheckTab'),
      icon: <UploadDropIcon size={15} />,
      dotClass: latestInspection
        ? latestInspection.report.artifact_kind !== 'GsiZip' &&
          (latestInspection.report.may_flash_guided ||
            latestInspection.report.may_flash_expert_only)
          ? 'tab-dot tab-dot-ready'
          : 'tab-dot tab-dot-danger'
        : 'tab-dot',
    },
    {
      id: 'verdict',
      label: t(locale, 'navVerifyTab'),
      icon: <CheckCircleIcon size={15} />,
      dotClass: oracleView ? 'tab-dot tab-dot-ready' : 'tab-dot',
    },
    {
      id: 'diagnostics',
      label: t(locale, 'navDiagnosticsTab'),
      icon: <ActivityIcon size={15} />,
    },
    {
      id: 'step5',
      label: t(locale, 'navFlashTab'),
      icon: <TerminalIcon size={15} />,
      dotClass:
        runtimeInfo.real_flash_enabled &&
        latestInspection &&
        latestInspection.report.artifact_kind !== 'GsiZip' &&
        (latestInspection.report.may_flash_guided ||
          latestInspection.report.may_flash_expert_only)
          ? 'tab-dot tab-dot-ready'
          : 'tab-dot',
    },
    ...(developerMode
      ? [
          {
            id: 'simulator' as const,
            label: t(locale, 'navSimulatorTab'),
            icon: <TerminalIcon size={15} />,
            isDev: true,
          },
        ]
      : []),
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
        <div className="app-header">
          <div className="brand-block">
            <span className="brand-icon">
              <ShieldCheckIcon size={20} />
            </span>
            <div>
              <h1>RomPilot</h1>
              <p className="subtitle">
                {formatI18n(locale, 'appSubtitle', { version: runtimeInfo.app_version })}
              </p>
            </div>
          </div>

          <div className="topbar-controls">
            <div className="mode-bar" role="group" aria-label={t(locale, 'languageLabel')}>
              <span className="mode-label">{t(locale, 'languageLabel')}</span>
              <button
                type="button"
                className={locale === 'en' ? 'mode-button mode-button-active' : 'mode-button'}
                aria-pressed={locale === 'en'}
                onClick={() => setLocale('en')}
              >
                {t(locale, 'languageEnglish')}
              </button>
              <button
                type="button"
                className={locale === 'hi' ? 'mode-button mode-button-active' : 'mode-button'}
                aria-pressed={locale === 'hi'}
                onClick={() => setLocale('hi')}
              >
                {t(locale, 'languageHindi')}
              </button>
              <button
                type="button"
                className={locale === 'es' ? 'mode-button mode-button-active' : 'mode-button'}
                aria-pressed={locale === 'es'}
                onClick={() => setLocale('es')}
              >
                {t(locale, 'languageSpanish')}
              </button>
            </div>

            <label className="dev-toggle-chip" title={t(locale, 'developerModeOffNotice')}>
              <input
                type="checkbox"
                checked={developerMode}
                onChange={(e) => handleDeveloperModeToggle(e.target.checked)}
              />
              <span>{t(locale, 'developerModeToggleLabel')}</span>
            </label>
          </div>
        </div>

        <div className="topbar-telemetry">
          <span className="badge">
            {formatI18n(locale, 'topbarPreAlphaBadge', { version: runtimeInfo.app_version })}
          </span>
          <span className="badge">{t(locale, 'topbarProbeBadge')}</span>
          <span className={!runtimeInfo.real_flash_enabled ? 'badge badge-safe' : 'badge badge-warn'}>
            {runtimeInfo.real_flash_enabled
              ? t(locale, 'topbarFlashTestBadge')
              : t(locale, 'topbarFlashDisabledBadge')}
          </span>
          <span className={scannedProfile ? 'pill pill-safe' : 'pill'}>
            <span className={scannedProfile ? 'live-dot live-dot-active' : 'live-dot'} />
            {scannedProfile
              ? `${scannedProfile.model} (${scannedProfile.codename})`
              : t(locale, 'devicePillNone')}
          </span>
          <span className={toolsStatus.installed ? 'pill pill-safe' : 'pill pill-warn'}>
            {toolsStatus.installed ? t(locale, 'toolsPillReady') : t(locale, 'toolsPillSetup')}
          </span>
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
              tab.isDev ? 'workspace-tab-dev' : '',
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

      <PlatformToolsBanner
        locale={locale}
        runtimeInfo={runtimeInfo}
        onStatusChange={setToolsStatus}
      />

      <div
        id="panel-connect"
        role="tabpanel"
        aria-labelledby="tab-connect"
        className="workspace-panel"
        hidden={activeTab !== 'connect'}
      >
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
        id="panel-sources"
        role="tabpanel"
        aria-labelledby="tab-sources"
        className="workspace-panel"
        hidden={activeTab !== 'sources'}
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
            setActiveTab('drop-check');
          }}
        />
      </div>

      <div
        id="panel-drop-check"
        role="tabpanel"
        aria-labelledby="tab-drop-check"
        className="workspace-panel"
        hidden={activeTab !== 'drop-check'}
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
          onOpenStep5={() => setActiveTab('step5')}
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
          onOpenStep5={() => setActiveTab('step5')}
        />
      </div>

      <div
        id="panel-diagnostics"
        role="tabpanel"
        aria-labelledby="tab-diagnostics"
        className="workspace-panel"
        hidden={activeTab !== 'diagnostics'}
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
        id="panel-step5"
        role="tabpanel"
        aria-labelledby="tab-step5"
        className="workspace-panel"
        hidden={activeTab !== 'step5'}
      >
        <Step5FlashScreen
          locale={locale}
          runtimeInfo={runtimeInfo}
          scanResult={scanResult}
          bundleJsonInput={bundleJsonInput}
          verifyingKeyInput={verifyingKeyInput}
          latestInspection={latestInspection}
          resetCounter={resetCounter}
        />
      </div>

      {developerMode && (
        <div
          id="panel-simulator"
          role="tabpanel"
          aria-labelledby="tab-simulator"
          className="workspace-panel"
          hidden={activeTab !== 'simulator'}
        >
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
        </div>
      )}
    </main>
  );
}
