import { fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import App, {
  type AggregatedSearchReport,
  type ArtifactVerifyDto,
  type DropCheckResultDto,
  type FetchedUpdateManifestDto,
  type IncidentTriageReport,
  type LatestStep5IncidentContextDto,
  type LaunchedUpdateDto,
  type LocalCheckMetrics,
  type OptInDiagnosticsDto,
  type OracleEvaluationDto,
  type PairingOutcome,
  type PairingQrResponse,
  type PlatformToolsStatus,
  type PublicDevicePageDto,
  type ReadOnlyFlashPlanPreviewDto,
  type RegistryCompatibilityReport,
  type RuntimeModeDto,
  type ScoutDiscoveryResponse,
  type ScoutScanResultDto,
  type StagedUpdateInstallDto,
  type Step5DryRunResponseDto,
  type Step5ProgressDto,
  type Step5WriteExecutionDto,
  type UsbFastbootSnapshotDto,
  type VaultBackupResultDto,
  type VaultBackupVerifyDto,
  type VaultRestoreResultDto,
  type VerifiedPublisherManifestDto,
  type VerifiedUpdatePlan,
} from './App';
import { TRANSLATIONS } from './i18n';
import { buildOfflinePreviewPublicBetaSuite } from './preview';

const mockInvoke = vi.fn();
const originalCreateObjectUrl = URL.createObjectURL;
const originalRevokeObjectURL = URL.revokeObjectURL;

vi.mock('@tauri-apps/api/core', () => ({
  invoke: (...args: unknown[]) => mockInvoke(...args),
}));

function baseRuntimeMode(overrides: Partial<RuntimeModeDto> = {}): RuntimeModeDto {
  return {
    app_version: '0.0.1',
    dev_sim_enabled: false,
    dev_key_override_enabled: false,
    real_flash_enabled: false,
    release_keys_provisioned: false,
    update_keys_provisioned: false,
    active_flash_in_progress: false,
    ...overrides,
  };
}

function defaultStep5Progress(overrides: Partial<Step5ProgressDto> = {}): Step5ProgressDto {
  return {
    stock_restores_completed: 0,
    guided_installs_completed: 0,
    expert_installs_completed: 0,
    stock_streak_satisfied: false,
    expert_lane_unlocked: false,
    last_operation: null,
    last_journal_file: null,
    last_interrupted_step: null,
    last_interrupt_safe: true,
    ...overrides,
  };
}

function unprovisionedToolsStatus(): PlatformToolsStatus {
  return {
    installed: false,
    revision: '37.0.3',
    platform: 'linux',
    install_dir: '/home/user/.local/share/io.rompilot.desktop/platform-tools',
    adb_path: null,
    fastboot_path: null,
    adb_sha256: null,
    license_accepted: false,
    license_terms_url: 'https://developer.android.com/studio/terms',
    license_notice: 'Google Android SDK Platform-Tools notice.',
  };
}

function enableMockTauriRuntime(
  handlers: Record<string, (args?: Record<string, unknown>) => unknown> = {},
) {
  Object.defineProperty(window, '__TAURI_INTERNALS__', {
    value: {},
    configurable: true,
  });
  mockInvoke.mockImplementation(async (cmd: string, args?: Record<string, unknown>) => {
    if (cmd in handlers) {
      return handlers[cmd](args);
    }
    if (cmd === 'get_runtime_mode') {
      return baseRuntimeMode();
    }
    if (cmd === 'get_platform_tools_status') {
      return unprovisionedToolsStatus();
    }
    if (cmd === 'get_step5_progress') {
      return defaultStep5Progress();
    }
    if (cmd === 'get_local_check_metrics') {
      return {
        schema_version: 'rompilot.local_metrics.v1',
        offline_only: true,
        auto_upload: false,
        files_checked_total: 0,
        l3_count: 0,
        l2_count: 0,
        l1_count: 0,
        l0_refused_count: 0,
        scans_completed_total: 0,
        distinct_codenames: [],
        refusal_reasons: {},
        summary: 'Local offline counters: 0 artifact check(s). Never uploaded.',
      } satisfies LocalCheckMetrics;
    }
    throw new Error(`Unhandled mock Tauri command: ${cmd}`);
  });
}

function getDeveloperModeCheckbox(labelPattern: RegExp = /Developer mode/i): HTMLInputElement {
  const existing = screen.queryByRole('checkbox', { name: labelPattern });
  if (existing) {
    return existing as HTMLInputElement;
  }
  const settingsBtn = screen.getByRole('button', { name: /Settings|सेटिंग्स|Ajustes/i });
  fireEvent.click(settingsBtn);
  return screen.getByRole('checkbox', { name: labelPattern }) as HTMLInputElement;
}

describe('App (Step 1 Stabilize UI)', () => {
  beforeEach(() => {
    mockInvoke.mockReset();
    Reflect.deleteProperty(window, '__TAURI_INTERNALS__');
  });

  afterEach(() => {
    Reflect.deleteProperty(window, '__TAURI_INTERNALS__');
    Object.defineProperty(URL, 'createObjectURL', {
      value: originalCreateObjectUrl,
      configurable: true,
      writable: true,
    });
    Object.defineProperty(URL, 'revokeObjectURL', {
      value: originalRevokeObjectURL,
      configurable: true,
      writable: true,
    });
    vi.restoreAllMocks();
  });

  it('defaults to safe end-user Scout flow, states honest limits, and hides simulator panels behind Developer Mode', () => {
    render(<App />);

    expect(screen.getByRole('heading', { name: 'RomPilot' })).toBeInTheDocument();
    expect(screen.getByText('Preview, read-only')).toBeInTheDocument();
    expect(
      screen.getByText(/Read-only USB cable & Wi-Fi discovery work today; flashing does not/i),
    ).toBeInTheDocument();
    expect(
      screen.getByText(/turn USB debugging off in Developer options/i),
    ).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Discover Devices' })).not.toBeInTheDocument();
    expect(
      screen.queryByRole('tab', { name: /Simulator/i }),
    ).not.toBeInTheDocument();
    expect(
      screen.queryByRole('heading', { name: /Developer Mode — Simulator Only/i }),
    ).not.toBeInTheDocument();
    expect(
      screen.queryByRole('button', { name: 'Run Simulator Scout Scan' }),
    ).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole('tab', { name: 'Verdict' }));
    expect(
      screen.getByText(/Android app data, system settings, accounts, and keystore secrets are NOT backed up/i),
    ).toBeInTheDocument();
    fireEvent.click(screen.getByRole('tab', { name: 'Advanced' }));
    expect(screen.getByText('Installing is not available in this preview.')).toBeInTheDocument();
    expect(mockInvoke).not.toHaveBeenCalled();
  });

  it('gates Google platform-tools download on explicit Android SDK License acceptance and displays canonical paths', async () => {
    const installedStatus: PlatformToolsStatus = {
      ...unprovisionedToolsStatus(),
      installed: true,
      license_accepted: true,
      adb_path: '/home/user/.local/share/io.rompilot.desktop/platform-tools/adb',
      fastboot_path: '/home/user/.local/share/io.rompilot.desktop/platform-tools/fastboot',
      adb_sha256: 'a'.repeat(64),
    };

    enableMockTauriRuntime({
      install_platform_tools: (args) => {
        expect(args).toEqual({ licenseAccepted: true });
        return installedStatus;
      },
    });

    render(<App />);

    const installBtn = await screen.findByRole('button', {
      name: /Install Android tools/i,
    });
    expect(installBtn).toBeDisabled();
    expect(
      screen.getByRole('link', { name: /developer\.android\.com\/studio\/terms/i }),
    ).toHaveAttribute('href', 'https://developer.android.com/studio/terms');

    const consentBox = screen.getByRole('checkbox', {
      name: /accept Google’s Android SDK License terms/i,
    });
    fireEvent.click(consentBox);
    expect(installBtn).toBeEnabled();

    fireEvent.click(installBtn);

    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith('install_platform_tools', {
        licenseAccepted: true,
      });
    });

    expect(screen.getByRole('button', { name: 'Tools ready' })).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Tools ready' }));
    expect(await screen.findByText('Android tools (37.0.3): ready')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: /Paths & hash/i }));
    expect(screen.getByText(installedStatus.adb_path!)).toBeInTheDocument();
    expect(screen.getByText(installedStatus.fastboot_path!)).toBeInTheDocument();
  });

  it('runs Live QR generation, manual pairing, device discovery, scan, USB fastboot probe, and redacted exports via Tauri IPC', async () => {
    const createObjectUrlMock = vi.fn(() => 'blob:rompilot-test');
    const revokeObjectUrlMock = vi.fn();
    Object.defineProperty(URL, 'createObjectURL', {
      value: createObjectUrlMock,
      configurable: true,
      writable: true,
    });
    Object.defineProperty(URL, 'revokeObjectURL', {
      value: revokeObjectUrlMock,
      configurable: true,
      writable: true,
    });
    vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(() => {});

    const qrResp: PairingQrResponse = {
      qr_uri: 'WIFI:T:ADB;S:rompilot-112233445566;P:ABCDEF234567;;',
      qr_svg: '<svg xmlns="http://www.w3.org/2000/svg"><rect width="10" height="10"/></svg>',
      service_name: 'rompilot-112233445566',
    };
    const pairingOutcome: PairingOutcome = {
      method: 'pairing_code',
      paired_endpoint: '192.168.1.40:37123',
      connected_endpoint: '192.168.1.40:41234',
      device_redacted: '192.168.1.40:41234',
    };
    const discoveryResp: ScoutDiscoveryResponse = {
      devices: [
        {
          target: '192.168.1.40:41234',
          display_target: '[REDACTED]',
          state: 'Device',
          product: 'bluejay',
          model: 'Pixel 6a',
          device: 'bluejay',
          transport_mode: 'WirelessAdb',
          is_wireless: true,
        },
      ],
      mdns_services: [],
      m_dns_error_or_note: null,
    };
    const scanDto: ScoutScanResultDto = {
      report: {
        schema_version: 'rompilot.scout.v1',
        generated_by: 'RomPilot v0.1 Scout',
        hardware_verified: true,
        read_only_verified: true,
        commands_executed: 14,
        pairing_method: 'pairing_code',
        target_display: '[REDACTED]',
        profile: {
          codename: 'bluejay',
          model: 'Pixel 6a',
          sku: 'GX7AS',
          android_version: '15',
          security_patch: '2026-11-05',
          bootloader_unlocked: false,
          battery_percent: 82,
          ab_slots: true,
          anti_rollback_index: null,
          transport_mode: 'WirelessAdb',
          properties: { 'ro.serialno': '[REDACTED]' },
        },
        warnings: [],
        redacted: true,
        verdict_kind: 'UnknownDevice',
        verdict_reason: 'No compiled pinned production registry provisioned yet.',
        evidence: [],
      },
      json_export: '{"schema_version":"rompilot.scout.v1","redacted":true}\n',
      markdown_export: '# RomPilot Scout Report\n',
    };
    const usbSnap: UsbFastbootSnapshotDto = {
      devices: [{ target: '[REDACTED]', display_target: '[REDACTED]', mode: 'Bootloader' }],
      probe: {
        codename: 'bluejay',
        unlocked: false,
        current_slot: 'a',
        anti_rollback_index: 2,
        is_userspace: false,
        max_download_size: '0x10000000',
        sku: 'GX7AS',
        vars: { product: 'bluejay' },
        redacted: true,
      },
      note: 'Read-only fastboot probe completed.',
    };

    enableMockTauriRuntime({
      generate_pairing_qr: () => qrResp,
      pair_wireless_with_code: () => pairingOutcome,
      discover_scout_devices: () => discoveryResp,
      run_scout_scan: () => scanDto,
      inspect_usb_fastboot_devices: () => usbSnap,
    });

    render(<App />);

    fireEvent.click(screen.getByRole('button', { name: 'Generate Pairing QR' }));
    expect(
      await screen.findByRole('img', { name: `Wireless ADB pairing QR code for ${qrResp.service_name}` }),
    ).toBeInTheDocument();

    fireEvent.change(screen.getByLabelText('Pairing IP:port'), {
      target: { value: '192.168.1.40:37123' },
    });
    fireEvent.change(screen.getByLabelText('6-Digit Pairing Code'), {
      target: { value: '123456' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Pair with Code' }));
    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith('pair_wireless_with_code', {
        endpoint: '192.168.1.40:37123',
        pairingCode: '123456',
        connectEndpoint: null,
        useSimulator: false,
      });
    });

    expect(screen.queryByRole('button', { name: 'Discover Devices' })).not.toBeInTheDocument();
    await screen.findByRole('button', { name: 'Selected' });

    fireEvent.click(screen.getByRole('button', { name: 'Scan Selected Device' }));
    await waitFor(() => {
      expect(mockInvoke).toHaveBeenCalledWith('run_scout_scan', {
        target: '192.168.1.40:41234',
        transportMode: 'WirelessAdb',
        pairingMethod: 'pairing_code',
        useSimulator: false,
      });
    });

    expect(await screen.findByText('Commands Executed: 14')).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Inspect USB Bootloader (Read-Only)' }));
    expect(await screen.findByText('Read-only fastboot probe completed.')).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Download JSON' }));
    fireEvent.click(screen.getByRole('button', { name: 'Download Markdown' }));
    expect(createObjectUrlMock).toHaveBeenCalledTimes(2);
    expect(revokeObjectUrlMock).toHaveBeenCalledTimes(2);

    const shareBtn = screen.getByRole('button', { name: 'Share Redacted Report' });
    expect(shareBtn).toHaveAttribute('aria-expanded', 'false');
    fireEvent.click(shareBtn);
    expect(shareBtn).toHaveAttribute('aria-expanded', 'true');
    expect(screen.getByRole('heading', { name: 'Shareable Redacted Report Preview' })).toBeInTheDocument();
    expect(screen.getByText(/Serials & IMEIs: Redacted/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Download Shareable (.md)' }));
    expect(createObjectUrlMock).toHaveBeenCalledTimes(3);
  });

  it('evaluates bundles fail-closed using pinned keys and verifies local SHA-256 & signed updates without unpinned keys', async () => {
    const evalFailClosed: OracleEvaluationDto = {
      assessment: {
        verdict_kind: 'UnknownDevice',
        headline: 'Refused (Unknown / Unverified): Pixel 6a (bluejay)',
        why_summary: 'Unknown signing key rejected fail-closed.',
        prerequisites: [],
        next_steps: ['Wait for pinned production registry bundle.'],
        safety_notes: ['Invariant S1/S2 enforced.'],
        registry_verified: false,
        registry_key_id: null,
        matched_recipe: null,
        verdict: { UnknownDevice: { evidence: [] } },
      },
      signature_error: "registry signing key 'rogue-key' is revoked or untrusted by policy",
      loaded_recipes_count: 0,
      trust_tier: null,
    };
    const verifyDto: ArtifactVerifyDto = {
      verified: true,
      actual_sha256: 'b'.repeat(64),
      bytes: 1024,
      message: 'SHA-256 verified (1024 bytes).',
      backup_limitation_notice: 'Media and shared files only.',
    };
    const compatReport: RegistryCompatibilityReport = {
      bundle_schema_version: 'rompilot.registry.v1',
      bundle_version: 2,
      key_id: 'prod-reg-1',
      trust_tier: 'pinned_production_key',
      supported_format_major: 1,
      stable_format_version: '1.0.0',
      recipes_count: 1,
      versioned_recipes_count: 1,
      legacy_unversioned_recipes_count: 0,
      experimental_recipes_count: 0,
      attested_recipes_count: 1,
      backwards_compatible: true,
      summary: 'Verified rompilot.registry.v1 bundle v2.',
    };
    const updatePlan: VerifiedUpdatePlan = {
      schema_version: 'rompilot.update.v1',
      key_id: 'prod-rel-1',
      trust_tier: 'pinned_production_key',
      channel: 'stable',
      app_version: '0.1.0',
      manifest_version: 2,
      issued_at: '2026-12-15T00:00:00Z',
      summary: 'Pinned release update.',
      artifact: {
        platform: 'linux',
        filename: 'RomPilot_0.1.0.AppImage',
        url: 'https://github.com/virtual-atharvv/RomPilot/releases/download/v0.1.0/RomPilot_0.1.0.AppImage',
        sha256: 'c'.repeat(64),
        bytes: 1234,
      },
      needs_user_confirmation: true,
    };

    enableMockTauriRuntime({
      discover_scout_devices: () => ({
        devices: [
          {
            target: 'dev-1',
            display_target: '[REDACTED]',
            state: 'Device',
            product: 'bluejay',
            model: 'Pixel 6a',
            device: 'bluejay',
            transport_mode: 'WirelessAdb',
            is_wireless: true,
          },
        ],
        mdns_services: [],
        m_dns_error_or_note: null,
      }),
      run_scout_scan: () => ({
        report: {
          schema_version: 'rompilot.scout.v1',
          generated_by: 'RomPilot',
          hardware_verified: true,
          read_only_verified: true,
          commands_executed: 5,
          pairing_method: null,
          target_display: '[REDACTED]',
          profile: {
            codename: 'bluejay',
            model: 'Pixel 6a',
            sku: 'GX7AS',
            android_version: '15',
            security_patch: '2026-11-05',
            bootloader_unlocked: false,
            battery_percent: 90,
            ab_slots: true,
            anti_rollback_index: 2,
            transport_mode: 'WirelessAdb',
            properties: {},
          },
          warnings: [],
          redacted: true,
          verdict_kind: 'UnknownDevice',
          verdict_reason: 'Unverified',
          evidence: [],
        },
        json_export: '{}',
        markdown_export: '#',
      }),
      evaluate_oracle_verdict: (args) => {
        expect(args?.verifyingKeyHex).toBeNull();
        return evalFailClosed;
      },
      verify_local_artifact_sha256: () => verifyDto,
      check_registry_format_compatibility: (args) => {
        expect(args?.verifyingKeyHex).toBeNull();
        return compatReport;
      },
      verify_signed_update_manifest: (args) => {
        expect(args?.verifyingKeyHex).toBeNull();
        return updatePlan;
      },
    });

    render(<App />);

    // Notice unpinned custom verifying key input is absent unless dev_key_override_enabled === true.
    expect(screen.queryByLabelText(/Dev-Override Verifying Key/i)).not.toBeInTheDocument();

    await screen.findByRole('button', { name: 'Selected' });
    fireEvent.click(screen.getByRole('button', { name: 'Scan Selected Device' }));
    await screen.findByText('Commands Executed: 5');

    fireEvent.click(screen.getByRole('tab', { name: 'Verdict' }));
    fireEvent.change(screen.getByLabelText('Signed Registry Bundle JSON'), {
      target: { value: '{"schema_version":"rompilot.registry.v1"}' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Evaluate Scanned Device' }));
    expect(await screen.findByText(/rogue-key/i)).toBeInTheDocument();
    expect(screen.getByText('Verdict: UnknownDevice')).toBeInTheDocument();

    fireEvent.change(screen.getByLabelText('Local Artifact Path'), {
      target: { value: '/tmp/image.zip' },
    });
    fireEvent.change(screen.getByLabelText('Expected Signed SHA-256 (64-char hex)'), {
      target: { value: 'b'.repeat(64) },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Verify Artifact SHA-256' }));
    expect(await screen.findByText('SHA-256 verified (1024 bytes).')).toBeInTheDocument();

    fireEvent.change(
      screen.getByLabelText(/Signed Update Manifest JSON/i),
      { target: { value: '{"schema_version":"rompilot.update.v1"}' } },
    );
    fireEvent.click(screen.getByRole('button', { name: 'Verify Signed Update Manifest' }));
    expect(await screen.findByText(/Verified Update Plan: v0\.1\.0/i)).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Check Registry 1.0.0 Compatibility' }));
    expect(await screen.findByText('Verified rompilot.registry.v1 bundle v2.')).toBeInTheDocument();
  });

  it('keeps opt-in diagnostics & incident triage OFF by default and supports Hindi locale switch', async () => {
    const diagDto: OptInDiagnosticsDto = {
      bundle: {
        schema_version: 'rompilot.diagnostics.v1',
        app_version: '0.0.1',
        opt_in_consented: true,
        offline_only: true,
        auto_upload: false,
        privacy_notice: 'Offline only.',
        platform_label: 'linux',
        device_family: 'unselected',
        codename: 'none',
        verdict_kind: 'UnknownDevice',
        posture: {
          registry_trust_anchored: false,
          toctou_staging_enforced: true,
          dry_run_replay_blocked: true,
          external_audit_completed: false,
          internal_open_p0_p1_count: 1,
          hardware_tested_units: 0,
        },
        journal_entries: [],
        warnings: [],
        scrubbed: false,
      },
      json: '{"offline_only":true}',
      markdown: '# Diagnostics',
    };
    const incidentDto: IncidentTriageReport = {
      schema_version: 'rompilot.incident_report.v1',
      opt_in_consented: true,
      offline_only: true,
      severity: 'P0',
      freeze_recipe_recommended: true,
      never_relock_bootloader_rule: 'NEVER relock bootloader (S7).',
      safe_recovery_steps: ['Stop ad-hoc writes.'],
      app_version: '0.0.1',
      host_os: 'linux',
      device_family: 'pixel',
      codename: 'bluejay',
      bootloader_unlocked: false,
      failing_step: 'verify_boot',
      symptom: '[REDACTED_PATH] error',
      scrubbed: true,
      summary: 'Incident triage (P0, freeze_recipe=true): pixel / bluejay.',
      markdown: '# Incident Playbook',
      json: '{"severity":"P0"}',
    };

    enableMockTauriRuntime({
      export_opt_in_diagnostics: () => diagDto,
      generate_incident_triage_report: () => incidentDto,
    });

    render(<App />);

    fireEvent.click(screen.getByRole('button', { name: 'हिन्दी' }));
    expect(document.documentElement.lang).toBe('hi');
    expect(
      screen.getByRole('heading', { name: /रीड-ऑनली क्षमताएँ और स्पष्ट सीमाएँ/i }),
    ).toBeInTheDocument();

    fireEvent.click(screen.getByRole('tab', { name: 'सहायता' }));
    fireEvent.click(screen.getByRole('button', { name: 'ऑप्ट-इन डायग्नोस्टिक्स बंडल देखें' }));
    expect(
      await screen.findByText(/ऑप्ट-इन सहमति डिफ़ॉल्ट रूप से बंद है/i),
    ).toBeInTheDocument();

    fireEvent.click(
      screen.getByRole('checkbox', { name: /ऑफ़लाइन गोपनीयता-शोधित डायग्नोस्टिक्स बंडल/i }),
    );
    fireEvent.click(screen.getByRole('button', { name: 'ऑप्ट-इन डायग्नोस्टिक्स बंडल देखें' }));
    expect(await screen.findByText('offline_only: हाँ')).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'English' }));
    expect(document.documentElement.lang).toBe('en');

    fireEvent.click(screen.getByRole('button', { name: 'Español' }));
    expect(document.documentElement.lang).toBe('es');
    expect(
      screen.getByRole('heading', { name: /triaje de incidentes/i }),
    ).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'English' }));
    expect(document.documentElement.lang).toBe('en');

    fireEvent.click(screen.getByRole('button', { name: 'Build Scrubbed Incident Report' }));
    expect(await screen.findByText(/Incident report opt-in is OFF by default/i)).toBeInTheDocument();

    fireEvent.click(
      screen.getByRole('checkbox', { name: /opt in to build an offline, privacy-scrubbed incident/i }),
    );
    fireEvent.click(screen.getByRole('button', { name: 'Build Scrubbed Incident Report' }));
    expect(await screen.findByText(/Incident triage \(P0/i)).toBeInTheDocument();
  });

  it('exposes Simulator harnesses ONLY when Developer Mode toggle is explicitly turned ON and hides/resets on OFF', async () => {
    render(<App />);

    const devToggle = getDeveloperModeCheckbox();
    expect(devToggle).not.toBeChecked();
    expect(screen.queryByRole('heading', { name: /Developer Mode — Simulator Only/i })).not.toBeInTheDocument();

    fireEvent.click(devToggle);
    expect(devToggle).toBeChecked();
    fireEvent.click(screen.getByRole('tab', { name: 'Advanced' }));
    expect(
      await screen.findByRole('heading', { name: /Developer Mode — Simulator Only/i }),
    ).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Run Oracle Scenario' }));
    expect(await screen.findByText('Simulated Verdict: Supported')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Open in Trust & Verify' }));
    expect(screen.getByRole('tab', { name: 'Verdict' })).toHaveAttribute(
      'aria-selected',
      'true',
    );
    expect(screen.getByText('Verdict: Supported')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('tab', { name: 'Advanced' }));

    fireEvent.click(screen.getByRole('button', { name: 'Run Full Fault Matrix' }));
    expect(await screen.findByText('Matrix: 20/20 passed')).toBeInTheDocument();

    fireEvent.click(getDeveloperModeCheckbox());
    expect(
      screen.queryByRole('heading', { name: /Developer Mode — Simulator Only/i }),
    ).not.toBeInTheDocument();
  });

  it('polls adb devices every 2s, passes UsbAdb transport_mode, blocks non-booted states, and clears report on disconnect', async () => {
    let discoverCount = 0;
    let shouldFailScan = false;
    enableMockTauriRuntime({
      discover_scout_devices: () => {
        discoverCount += 1;
        if (discoverCount === 1) {
          return {
            devices: [
              {
                target: 'USB999',
                display_target: '[REDACTED]',
                state: 'NoPermissions',
                product: null,
                model: null,
                device: null,
                transport_mode: 'UsbAdb',
                is_wireless: false,
              },
              {
                target: 'REC999',
                display_target: '[REDACTED]',
                state: 'Recovery',
                product: null,
                model: null,
                device: null,
                transport_mode: 'UsbAdb',
                is_wireless: false,
              },
            ],
            mdns_services: [],
            m_dns_error_or_note: null,
            merged_duplicates_count: 0,
          };
        }
        return {
          devices: [
            {
              target: 'USB999',
              display_target: '[REDACTED]',
              state: 'Device',
              product: 'flame',
              model: 'Pixel 4',
              device: 'flame',
              transport_mode: 'UsbAdb',
              is_wireless: false,
            },
          ],
          mdns_services: [],
          m_dns_error_or_note: 'Merged 1 duplicate Wi-Fi entry(ies) by hardware serial; preferring USB cable.',
          merged_duplicates_count: 1,
        };
      },
      run_scout_scan: () => {
        if (shouldFailScan) {
          throw new Error('Device disconnected mid-scan');
        }
        return {
          report: {
            schema_version: 'rompilot.scout.v1',
            generated_by: 'RomPilot v0.1 Scout',
            hardware_verified: true,
            read_only_verified: true,
            commands_executed: 20,
            pairing_method: null,
            target_display: '[REDACTED]',
            profile: {
              codename: 'flame',
              model: 'Pixel 4',
              sku: null,
              android_version: '11',
              security_patch: '2021-10-05',
              bootloader_unlocked: false,
              battery_percent: 78,
              ab_slots: true,
              anti_rollback_index: null,
              transport_mode: 'UsbAdb',
              properties: {},
            },
            warnings: [],
            redacted: true,
            verdict_kind: 'UnknownDevice',
            verdict_reason: 'Unverified',
            evidence: [],
          },
          json_export: '{"redacted":true}',
          markdown_export:
            '# USB Report\n- **Target:** `192.168.1.40:41234`\n- **Codename:** `gta7lite`\n',
        };
      },
    });

    vi.useFakeTimers({ shouldAdvanceTime: false });
    try {
      render(<App />);

      await vi.advanceTimersByTimeAsync(0);
      expect(discoverCount).toBeGreaterThanOrEqual(1);
      expect(screen.getByText(/Linux USB permission required \(no permissions\)/i)).toBeInTheDocument();
      const scanBtn = screen.getByRole('button', { name: 'Scan Selected Device' });
      expect(scanBtn).toBeDisabled();

      // Switch selection to Recovery mode — must stay disabled and explain mode only.
      fireEvent.click(screen.getByRole('button', { name: 'Select' }));
      expect(screen.getByText(/Phone is in Recovery mode/i)).toBeInTheDocument();
      expect(scanBtn).toBeDisabled();

      // Advance 2000ms to fire the 2s interval poll returning ready USB device (merged from Wi-Fi).
      await vi.advanceTimersByTimeAsync(2000);
      expect(discoverCount).toBeGreaterThanOrEqual(2);
      expect(screen.getByText(/Pixel 4/i)).toBeInTheDocument();
      expect(scanBtn).toBeEnabled();

      // Scan passes UsbAdb transport_mode cleanly.
      fireEvent.click(scanBtn);
      await vi.advanceTimersByTimeAsync(0);
      expect(screen.getByText('Commands Executed: 20')).toBeInTheDocument();
      expect(mockInvoke).toHaveBeenCalledWith('run_scout_scan', {
        target: 'USB999',
        transportMode: 'UsbAdb',
        pairingMethod: null,
        useSimulator: false,
      });

      // Open Share Redacted Report preview and confirm LAN IPs are scrubbed before sharing.
      fireEvent.click(screen.getByRole('button', { name: 'Share Redacted Report' }));
      const sharePre = screen.getByLabelText('Shareable Redacted Report Preview');
      expect(sharePre.textContent).toContain('[IP_REDACTED]');
      expect(sharePre.textContent).not.toContain('192.168.1.40');

      // Unplugging mid-scan clears report cleanly and shows explicit error (no partial verdict).
      shouldFailScan = true;
      fireEvent.click(scanBtn);
      await vi.advanceTimersByTimeAsync(0);
      expect(screen.getByText(/Device disconnected mid-scan/i)).toBeInTheDocument();
      expect(screen.queryByText('Commands Executed: 20')).not.toBeInTheDocument();
    } finally {
      vi.useRealTimers();
    }
  });

  it('stages and inspects dropped ROMs via Drop & Check with L1/L0 boundaries, 5 summary rows, and redacted export', async () => {
    (window as unknown as { __TAURI_INTERNALS__?: Record<string, unknown> }).__TAURI_INTERNALS__ = {};
    mockInvoke.mockImplementation(async (command: string): Promise<unknown> => {
      if (command === 'get_runtime_mode') {
        return baseRuntimeMode();
      }
      if (command === 'get_platform_tools_status') {
        return {
          ...unprovisionedToolsStatus(),
          installed: true,
          license_accepted: true,
          adb_path: '/usr/bin/adb',
        };
      }
      if (command === 'discover_scout_devices') {
        return {
          devices: [
            {
              target: 'USBBLUE1',
              display_target: '[REDACTED]',
              state: 'Device',
              product: 'bluejay',
              model: 'Pixel_6a',
              device: 'bluejay',
              transport_mode: 'UsbAdb',
              is_wireless: false,
            },
          ],
          merged_duplicates_count: 0,
          mdns_services: [],
          m_dns_error_or_note: null,
        } satisfies ScoutDiscoveryResponse;
      }
      if (command === 'run_scout_scan') {
        return {
          report: {
            schema_version: 'rompilot.scout.v1',
            generated_by: 'rompilot-desktop/0.0.1',
            hardware_verified: true,
            read_only_verified: true,
            commands_executed: 20,
            pairing_method: null,
            target_display: '[REDACTED]',
            profile: {
              codename: 'bluejay',
              model: 'Pixel 6a',
              sku: 'GX7AS',
              android_version: '15',
              security_patch: '2026-05-01',
              bootloader_unlocked: true,
              battery_percent: 88,
              ab_slots: true,
              anti_rollback_index: 4,
              transport_mode: 'UsbAdb',
              properties: { 'ro.product.cpu.abi': 'arm64-v8a' },
            },
            warnings: [],
            redacted: true,
            verdict_kind: 'UnknownDevice',
            verdict_reason: 'Unverified',
            evidence: [],
          },
          json_export: '{}',
          markdown_export: '# Report\n',
        } satisfies ScoutScanResultDto;
      }
      if (command === 'inspect_local_artifact') {
        return {
          report: {
            trust_level: 'L1FitsUnknownOrigin',
            trust_label: 'L1 Fits, unknown origin',
            headline: 'L1 Fits, unknown origin: OTA ZIP claims to fit Pixel 6a (bluejay) — Expert lane only.',
            may_flash_guided: false,
            may_flash_expert_only: true,
            artifact_kind: 'OtaZip',
            staged_sha256: 'a'.repeat(64),
            staged_bytes: 2048,
            redacted_file_label: '<FILE>.zip',
            device_row: { label: 'Device', status: 'Fit', detail: 'OTA pre-device matches bluejay.' },
            firmware_row: { label: 'Firmware', status: 'Inspected', detail: 'ota-type=AB' },
            rollback_row: { label: 'Rollback', status: 'OK', detail: 'Security patch >= current' },
            origin_row: { label: 'Origin', status: 'Unknown Origin (L1)', detail: 'No official hash or pinned key verified.' },
            not_checked_row: { label: 'Not Checked', status: 'Honest Limits', detail: 'Cannot confirm malware absence.' },
            malware_notice:
              'A file check can show that a file says it is for your phone and matches a published hash. It cannot prove an unknown ROM is free of malware.',
            expert_warning:
              'Unknown origin (L1): An unverified ROM can read everything on the phone. Expert lane only.',
            warnings: ['Internal CERT signature not pinned.'],
          },
          share_markdown_export:
            '# RomPilot Drop & Check Report\n- Verdict: **L1 Fits, unknown origin**\n- Redacted File: `<FILE>.zip`\n',
        } satisfies DropCheckResultDto;
      }
      return null;
    });

    render(<App />);

    // Wait for USB device discovery first on Connect & Scan, verify Drop & Check starts disabled until scanned.
    fireEvent.click(screen.getByRole('tab', { name: 'Files' }));
    const inspectBtn = screen.getByRole('button', { name: 'Stage & Inspect Local File (Read-Only)' });
    expect(inspectBtn).toBeDisabled();

    fireEvent.click(screen.getByRole('tab', { name: 'Phone' }));
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Scan Selected Device' })).toBeEnabled(),
    );
    fireEvent.click(screen.getByRole('button', { name: 'Scan Selected Device' }));
    fireEvent.click(screen.getByRole('tab', { name: 'Files' }));
    await waitFor(() => expect(inspectBtn).toBeEnabled());

    fireEvent.change(screen.getByLabelText('Local ROM / .img / Add-on File Path'), {
      target: { value: '/home/alice/Downloads/my_secret_rom.zip' },
    });
    fireEvent.click(inspectBtn);

    await waitFor(() =>
      expect(
        screen.getByText(/L1 Fits, unknown origin: OTA ZIP claims to fit Pixel 6a/i),
      ).toBeInTheDocument(),
    );

    expect(screen.getByText('Expert Lane Only (Unlocked + Stock Required)')).toBeInTheDocument();
    expect(screen.getByText('Device — Fit')).toBeInTheDocument();
    expect(screen.getByText('Firmware — Inspected')).toBeInTheDocument();
    expect(screen.getByText('Rollback — OK')).toBeInTheDocument();
    expect(screen.getByText('Origin — Unknown Origin (L1)')).toBeInTheDocument();
    expect(screen.getByText('Not Checked — Honest Limits')).toBeInTheDocument();
    expect(
      screen.getByText(/An unverified ROM can read everything on the phone/i),
    ).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Share Redacted Check Report' }));
    const sharePreview = screen.getByLabelText('Shareable Redacted Drop Check Preview');
    expect(sharePreview.textContent).toContain('<FILE>.zip');
    expect(sharePreview.textContent).not.toContain('my_secret_rom');
    expect(sharePreview.textContent).not.toContain('/home/alice');
  });

  it('discovers official ROM sources, distinguishes Unavailable vs no ROM, verifies Telegram Path B claims honestly, and prefills Step 3 hashes', async () => {
    (window as unknown as { __TAURI_INTERNALS__?: Record<string, unknown> }).__TAURI_INTERNALS__ = {};
    const sampleSha = 'd'.repeat(64);
    mockInvoke.mockImplementation(async (command: string): Promise<unknown> => {
      if (command === 'get_runtime_mode') {
        return baseRuntimeMode();
      }
      if (command === 'get_platform_tools_status') {
        return {
          ...unprovisionedToolsStatus(),
          installed: true,
          license_accepted: true,
          adb_path: '/usr/bin/adb',
        };
      }
      if (command === 'discover_scout_devices') {
        return {
          devices: [],
          merged_duplicates_count: 0,
          mdns_services: [],
          m_dns_error_or_note: null,
        } satisfies ScoutDiscoveryResponse;
      }
      if (command === 'search_official_rom_sources') {
        return {
          codename: 'bluejay',
          queried_at: '2026-12-16T00:00:00Z',
          total_builds: 1,
          unavailable_sources: 1,
          connectors: [
            {
              status: 'available',
              source_id: 'lineageos',
              source_name: 'LineageOS',
              order: 1,
              cached: false,
              builds: [
                {
                  project: 'LineageOS',
                  version: '24.0 (nightly)',
                  android: '17',
                  url: 'https://mirrorbits.lineageos.org/full/bluejay/20261212/lineage-24.0-bluejay-signed.zip',
                  size: 1442246519,
                  sha256: sampleSha,
                  signature: 'LineageOS/update_verifier',
                  published_at: '2026-12-12T00:00:00Z',
                  official: true,
                  filename: 'lineage-24.0-bluejay-signed.zip',
                  auxiliary_files: [],
                  unverified_claim: null,
                  provenance_note: 'Official feed',
                },
              ],
            },
            {
              status: 'unavailable',
              source_id: 'eos',
              source_name: '/e/OS',
              order: 3,
              reason: 'Upstream rate limited (Retry-After: 60s)',
              retry_after_secs: 60,
            },
            {
              status: 'official_link_only',
              source_id: 'grapheneos',
              source_name: 'GrapheneOS',
              order: 4,
              installer_url: 'https://grapheneos.org/install/web',
              signing_note: 'Official Pixel signing keys.',
              summary: 'Link out; no scraping.',
            },
          ],
        } satisfies AggregatedSearchReport;
      }
      if (command === 'verify_telegram_publisher_manifest') {
        return {
          verified: {
            publisher_id: 'alice',
            channel_handle: '@alice_bluejay',
            key_id: 'pub-k1',
            trust_tier: 'PinnedProductionKey',
            build: {
              project: 'CustomOSS',
              version: '1.0',
              android: '16',
              url: 'https://sourceforge.net/projects/crdroid/files/bluejay/custom.zip/download',
              size: 1000000,
              sha256: sampleSha,
              signature: 'Telegram Path B signed',
              published_at: '2026-12-15T12:00:00Z',
              official: false,
              filename: 'custom.zip',
              auxiliary_files: [],
              unverified_claim: 'Claim (NOT verified by RomPilot): Booted cleanly',
              provenance_note: 'Opt-in signed manifest',
            },
          },
          discovery_notice: 'Step 3 Inspector decides trust.',
        } satisfies VerifiedPublisherManifestDto;
      }
      return null;
    });

    render(<App />);

    fireEvent.click(screen.getByRole('tab', { name: 'ROMs' }));
    fireEvent.change(screen.getByLabelText('Source Lookup Codename'), {
      target: { value: 'bluejay' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Search Official ROM Sources' }));

    await waitFor(() =>
      expect(screen.getByText(/lineage-24\.0-bluejay-signed\.zip/i)).toBeInTheDocument(),
    );
    expect(screen.getByText(/1\.34 GB/i)).toBeInTheDocument();
    expect(screen.getByText(/Source unavailable \(never shown as .no ROM.\)/i)).toBeInTheDocument();
    expect(screen.getByText('https://grapheneos.org/install/web')).toBeInTheDocument();

    // Clicking "Use Hash in Drop & Check" populates Step 3 & switches automatically to Drop & Check tab.
    fireEvent.click(screen.getByRole('button', { name: /Use Hash in Drop & Check/i }));
    expect(screen.getByRole('tab', { name: 'Files' })).toHaveAttribute(
      'aria-selected',
      'true',
    );
    expect(
      (screen.getByLabelText(/Optional Official HTTPS Source URL/i) as HTMLInputElement).value,
    ).toBe('https://mirrorbits.lineageos.org/full/bluejay/20261212/lineage-24.0-bluejay-signed.zip');
    expect(
      (screen.getByLabelText(/Optional Official Expected SHA-256/i) as HTMLInputElement).value,
    ).toBe(sampleSha);

    // Returning to ROM Sources preserves state; Telegram Path B signed manifest shows maintainer badge.
    fireEvent.click(screen.getByRole('tab', { name: 'ROMs' }));
    fireEvent.change(
      screen.getByLabelText(/Signed Maintainer Manifest JSON/i),
      { target: { value: '{"schema_version":"rompilot.publisher.v1"}' } },
    );
    fireEvent.click(screen.getByRole('button', { name: 'Verify Signed Maintainer Manifest' }));
    await waitFor(() => expect(screen.getByText('@alice_bluejay')).toBeInTheDocument());
    expect(screen.getByText(/Signed by alice — NOT vouched safe/i)).toBeInTheDocument();
    expect(
      screen.getByText(/Claim \(NOT verified by RomPilot\): Booted cleanly/i),
    ).toBeInTheDocument();
  });

  it('allows Drop & Check offline manual codename inspection without a connected phone while preserving state labels', async () => {
    (window as unknown as { __TAURI_INTERNALS__?: Record<string, unknown> }).__TAURI_INTERNALS__ = {};
    mockInvoke.mockImplementation(async (command: string): Promise<unknown> => {
      if (command === 'get_runtime_mode') return baseRuntimeMode();
      if (command === 'get_platform_tools_status') return unprovisionedToolsStatus();
      if (command === 'discover_scout_devices') {
        return { devices: [], merged_duplicates_count: 0, mdns_services: [], m_dns_error_or_note: null };
      }
      if (command === 'inspect_local_artifact') {
        return {
          report: {
            trust_level: 'L1FitsUnknownOrigin',
            trust_label: 'L1 Fits, unknown origin',
            headline: 'L1 Fits, unknown origin: verified offline target match for pantera.',
            may_flash_guided: false,
            may_flash_expert_only: true,
            artifact_kind: 'OtaZip',
            staged_sha256: 'e'.repeat(64),
            staged_bytes: 2048,
            redacted_file_label: '<FILE>.zip',
            device_row: { label: 'Device', status: 'Fit', detail: 'Matches offline target codename.' },
            firmware_row: { label: 'Firmware', status: 'Inspected', detail: 'OTA parsed' },
            rollback_row: { label: 'Rollback', status: 'Not Checked', detail: 'No phone SPL' },
            origin_row: { label: 'Origin', status: 'Unknown Origin (L1)', detail: 'Unpinned' },
            not_checked_row: { label: 'Not Checked', status: 'Honest Limits', detail: 'Malware' },
            malware_notice: 'Malware notice',
            expert_warning: 'Expert warning',
            warnings: [],
          },
          share_markdown_export: '# Offline Target Check\n',
        } satisfies DropCheckResultDto;
      }
      return null;
    });

    render(<App />);
    fireEvent.click(screen.getByRole('tab', { name: 'Files' }));
    fireEvent.click(screen.getByRole('button', { name: /Offline Target \(No Phone Attached\)/i }));
    const inspectBtn = screen.getByRole('button', { name: 'Stage & Inspect Local File (Read-Only)' });
    expect(inspectBtn).toBeDisabled();

    fireEvent.change(screen.getByLabelText(/Target Codename/i), { target: { value: 'pantera' } });
    fireEvent.change(screen.getByLabelText('Local ROM / .img / Add-on File Path'), {
      target: { value: '/tmp/rom.zip' },
    });
    expect(inspectBtn).toBeEnabled();
    fireEvent.click(inspectBtn);

    expect(await screen.findByText('Offline Manual Codename Only')).toBeInTheDocument();
  });

  it('imports CanIFlash rompilot.scout.v1 JSON into Connect & Scan and exposes LineageOS auxiliary images in ROM Sources', async () => {
    const sampleSha = 'f'.repeat(64);
    const auxSha = '9'.repeat(64);
    enableMockTauriRuntime({
      discover_scout_devices: () => ({
        devices: [],
        merged_duplicates_count: 0,
        mdns_services: [],
        m_dns_error_or_note: null,
      }),
      import_scout_report: (args) => {
        expect(String(args?.reportJson ?? '')).toContain('beryllium');
        return {
          report: {
            schema_version: 'rompilot.scout.v1',
            generated_by: 'Imported (RomPilot Android Scout 0.1)',
            hardware_verified: false,
            read_only_verified: true,
            commands_executed: 1,
            pairing_method: 'imported_android_scout',
            target_display: 'this phone (on-device scan)',
            profile: {
              codename: 'beryllium',
              model: 'POCO F1',
              sku: null,
              android_version: '15',
              security_patch: null,
              bootloader_unlocked: null,
              battery_percent: null,
              ab_slots: false,
              anti_rollback_index: null,
              transport_mode: 'Unknown',
              properties: { 'ro.product.device': 'beryllium' },
            },
            warnings: ['Imported external/on-device Scout JSON (hardware_verified=false)'],
            redacted: true,
            verdict_kind: 'UnknownDevice',
            verdict_reason: 'Device registry signature is unverified; failing closed.',
            evidence: [{ source: 'registry', key: 'signature_status', value: 'Unverified' }],
          },
          json_export: '{"schema_version":"rompilot.scout.v1"}\n',
          markdown_export: '# Imported Scout Report\n',
          share_markdown_export: '# Imported Share Report\n',
        } satisfies ScoutScanResultDto;
      },
      search_official_rom_sources: () =>
        ({
          codename: 'beryllium',
          queried_at: '2026-12-17T00:00:00Z',
          total_builds: 1,
          unavailable_sources: 0,
          connectors: [
            {
              status: 'available',
              source_id: 'lineageos',
              source_name: 'LineageOS',
              order: 1,
              cached: false,
              builds: [
                {
                  project: 'LineageOS',
                  version: '24.0 (official)',
                  android: '17',
                  url: 'https://mirrorbits.lineageos.org/full/beryllium/lineage-24.0-beryllium.zip',
                  size: 1_200_000_000,
                  sha256: sampleSha,
                  signature: 'Whole-file OTA signature checked on-device by recovery (LineageOS/update_verifier).',
                  published_at: '2026-12-16T00:00:00Z',
                  official: true,
                  filename: 'lineage-24.0-beryllium.zip',
                  auxiliary_files: [
                    {
                      filename: 'recovery.img',
                      url: 'https://mirrorbits.lineageos.org/full/beryllium/recovery.img',
                      sha256: auxSha,
                      size: 67_108_864,
                    },
                  ],
                  unverified_claim: null,
                  provenance_note: 'Official LineageOS feed.',
                },
              ],
            },
          ],
        }) satisfies AggregatedSearchReport,
    });

    render(<App />);

    fireEvent.change(screen.getByLabelText(/Android Scout Report JSON/i), {
      target: {
        value: '{"schema_version":"rompilot.scout.v1","profile":{"codename":"beryllium","model":"POCO F1"}}',
      },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Import Scout Report' }));

    expect(await screen.findByText(/Imported On-Device Report \(rompilot\.scout\.v1\)/i)).toBeInTheDocument();
    expect(screen.getByText('POCO F1, ready')).toBeInTheDocument();
    expect(screen.getByText('Hardware Verified: No')).toBeInTheDocument();

    fireEvent.click(screen.getByRole('tab', { name: 'ROMs' }));
    fireEvent.click(screen.getByRole('button', { name: 'Search Official ROM Sources' }));

    expect(await screen.findByText(/Companion Recovery \/ Boot Images \(1\)/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Use Aux Hash (recovery.img)' }));

    expect(screen.getByRole('tab', { name: 'Files' })).toHaveAttribute(
      'aria-selected',
      'true',
    );
    expect(
      (screen.getByLabelText(/Optional Official HTTPS Source URL/i) as HTMLInputElement).value,
    ).toBe('https://mirrorbits.lineageos.org/full/beryllium/recovery.img');
    expect(
      (screen.getByLabelText(/Optional Official Expected SHA-256/i) as HTMLInputElement).value,
    ).toBe(auxSha);
  });

  it('keeps Step 5 write buttons disabled in default Nightly builds and runs Step 5 workflows when test-flash is active', async () => {
    enableMockTauriRuntime({
      get_runtime_mode: () => baseRuntimeMode({ real_flash_enabled: false }),
    });

    const { unmount } = render(<App />);

    expect(await screen.findByText('Preview, read-only')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('tab', { name: 'Advanced' }));

    expect(
      screen.getByRole('button', { name: /Run 8-Check Dry-Run Preflight \(Zero Writes\)/i }),
    ).toBeDisabled();
    expect(
      screen.getByRole('button', { name: /Execute Stock Recovery \(Lifeline\)/i }),
    ).toBeDisabled();
    expect(
      screen.getByRole('button', { name: /Execute Guided ROM Install \(L2\/L3\)/i }),
    ).toBeDisabled();
    expect(screen.getByRole('button', { name: /Execute Expert Lane \(L1\)/i })).toBeDisabled();

    unmount();

    const eightChecks = [
      { id: 'identity_match', label: 'Android & Fastboot Identity Match (S2)', passed: true, detail: 'bluejay match' },
      { id: 'battery_level', label: 'Battery >= 60% (S5)', passed: true, detail: '88%' },
      { id: 'anti_rollback_known', label: 'Anti-Rollback Known (S6)', passed: true, detail: 'ARB 1 <= 2' },
      { id: 'stock_restore_verified', label: 'Verified Stock Restore on Disk (S4)', passed: true, detail: 'boot.img verified' },
      { id: 'rom_trust_gate', label: 'Artifact Trust Gate (S3, D-011)', passed: true, detail: 'L2/L1 OK' },
      { id: 'host_sleep_guard', label: 'Host Will Not Sleep', passed: true, detail: 'systemd-inhibit active' },
      { id: 'host_disk_space', label: 'Host Disk Space', passed: true, detail: '5 GB free' },
      { id: 'consent_recorded', label: 'S12 Erasure Consent', passed: true, detail: 'Recorded' },
    ];
    const preflightReport = {
      operation: 'restore_to_stock' as const,
      all_passed: true,
      checks: eightChecks,
      host_disk: {
        path_checked: '<STOCK_DIR>',
        required_bytes: 536_870_912,
        available_bytes: 5_000_000_000,
        headroom_bytes: 536_870_912,
        sufficient: true,
        detail: 'Sufficient disk space',
      },
      host_wake: {
        sleep_guarded: true,
        mechanism: 'systemd-inhibit',
        on_ac_power: true,
        detail: 'Sleep inhibited',
      },
      safe_interrupt_steps: ['lifeline-verify-stock'],
    };

    enableMockTauriRuntime({
      get_runtime_mode: () => baseRuntimeMode({ real_flash_enabled: true }),
      inspect_usb_fastboot_devices: () =>
        ({
          devices: [{ target: 'USB_BLUEJAY', display_target: 'bluejay [Fastboot]', mode: 'Bootloader' }],
          probe: {
            codename: 'bluejay',
            unlocked: true,
            current_slot: 'a',
            anti_rollback_index: 1,
            is_userspace: false,
            max_download_size: '0x10000000',
            sku: 'GX7AS',
            vars: {},
            redacted: true,
          },
          note: 'Fastboot probe complete.',
        }) satisfies UsbFastbootSnapshotDto,
      run_step5_dry_run_preflight: () =>
        ({
          plan: {
            preflight: preflightReport,
            commands_planned: [
              {
                step_id: 'lifeline-flash-boot',
                interrupt_safe: false,
                destructive: true,
                program: 'fastboot',
                redacted_args: ['-s', '[REDACTED_TARGET]', 'flash', 'boot', '<REDACTED_FILE>'],
                reason: 'Writes the verified stock boot image for Lifeline recovery.',
              },
            ],
            zero_writes_executed: true,
            dry_run_journal: { entries: [] },
          },
          progress: defaultStep5Progress(),
          redacted_journal_json: '{"entries":[]}',
        }) satisfies Step5DryRunResponseDto,
      run_step5_stock_recovery: () =>
        ({
          preflight: preflightReport,
          progress: defaultStep5Progress({
            stock_restores_completed: 5,
            guided_installs_completed: 1,
            stock_streak_satisfied: true,
            expert_lane_unlocked: true,
            last_operation: 'restore_to_stock',
          }),
          outcome_status: 'completed',
          outcome_json: '{"status":"restored_to_stock"}',
          redacted_journal_json: '{"entries":[{"step_id":"lifeline-verify-stock","phase":"PostVerified","detail":"ok"}]}',
          recovered_to_stock: true,
          needs_unlock_guidance: false,
        }) satisfies Step5WriteExecutionDto,
      run_step5_expert_execution: () =>
        ({
          preflight: { ...preflightReport, operation: 'expert_lane_l1' },
          progress: defaultStep5Progress({
            stock_restores_completed: 5,
            guided_installs_completed: 1,
            stock_streak_satisfied: true,
            expert_lane_unlocked: true,
            last_operation: 'expert_lane_l1',
          }),
          outcome_status: 'recovered_to_stock',
          outcome_json: '{"status":"recovered_to_stock"}',
          redacted_journal_json: '{"entries":[{"step_id":"expert-verify-boot","phase":"Recovered","detail":"Lifeline restored stock"}]}',
          recovered_to_stock: true,
          needs_unlock_guidance: false,
        }) satisfies Step5WriteExecutionDto,
    });

    render(<App />);
    expect((await screen.findAllByText('Test build active')).length).toBeGreaterThanOrEqual(1);
    fireEvent.click(screen.getByRole('tab', { name: 'Advanced' }));

    fireEvent.click(screen.getByRole('button', { name: /Probe Attached USB Fastboot State/i }));
    expect(await screen.findByText(/bluejay · Unlocked: Yes · ARB: 1/i)).toBeInTheDocument();

    fireEvent.change(screen.getByLabelText(/Expected Codename/i), { target: { value: 'bluejay' } });
    fireEvent.change(screen.getByLabelText(/Expected Model/i), { target: { value: 'Pixel 6a' } });
    fireEvent.change(screen.getByLabelText(/Verified Stock Restore Directory/i), {
      target: { value: '/tmp/stock-bluejay' },
    });
    fireEvent.click(
      screen.getByLabelText(/I understand unlocking, restoring stock, or flashing custom partitions erases all data/i),
    );

    fireEvent.click(
      screen.getByRole('button', { name: /Run 8-Check Dry-Run Preflight \(Zero Writes\)/i }),
    );
    expect(await screen.findByText(/All 8 Checks Passed/i)).toBeInTheDocument();
    expect(screen.getByText(/Zero Writes Executed: Yes/i)).toBeInTheDocument();
    expect(screen.getByText(/lifeline-flash-boot/i)).toBeInTheDocument();
    expect(
      screen.getByText(/Writes the verified stock boot image for Lifeline recovery\./i),
    ).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: /Execute Stock Recovery \(Lifeline\)/i }));
    expect(await screen.findByText('Stock Restores: 5/5')).toBeInTheDocument();
    expect(screen.getByText('Expert L1: Unlocked')).toBeInTheDocument();

    const expertBtn = screen.getByRole('button', { name: /Execute Expert Lane \(L1\)/i });
    expect(expertBtn).not.toBeDisabled();
    fireEvent.change(screen.getByPlaceholderText('I ACCEPT UNVERIFIED ROM RISK'), {
      target: { value: 'I ACCEPT UNVERIFIED ROM RISK' },
    });
    fireEvent.click(expertBtn);
    expect(await screen.findByText(/Stock recovery verified cleanly/i)).toBeInTheDocument();
  });

  it('supports Public Device Page export, local check metrics reset, L0/L2 Step 5 handoff gating, and Second-Person Recovery Guide', async () => {
    let inspectCalls = 0;
    let metricsState: LocalCheckMetrics = {
      schema_version: 'rompilot.local_metrics.v1',
      offline_only: true,
      auto_upload: false,
      files_checked_total: 4,
      l3_count: 1,
      l2_count: 2,
      l1_count: 0,
      l0_refused_count: 1,
      scans_completed_total: 2,
      distinct_codenames: ['beryllium', 'bluejay'],
      refusal_reasons: { 'Wrong device codename': 1 },
      summary: 'Local offline counters: 4 artifact check(s) (L3=1, L2=2, L1=0, L0=1), 2 scan(s).',
    };

    enableMockTauriRuntime({
      get_runtime_mode: () => baseRuntimeMode({ real_flash_enabled: true }),
      get_local_check_metrics: () => metricsState,
      reset_local_check_metrics: () => {
        metricsState = {
          schema_version: 'rompilot.local_metrics.v1',
          offline_only: true,
          auto_upload: false,
          files_checked_total: 0,
          l3_count: 0,
          l2_count: 0,
          l1_count: 0,
          l0_refused_count: 0,
          scans_completed_total: 0,
          distinct_codenames: [],
          refusal_reasons: {},
          summary: 'Local offline counters cleared.',
        };
        return metricsState;
      },
      import_scout_report: () =>
        ({
          report: {
            schema_version: 'rompilot.scout.v1',
            generated_by: 'RomPilot Android Scout 0.1',
            hardware_verified: false,
            read_only_verified: true,
            commands_executed: 1,
            pairing_method: null,
            target_display: 'this phone (on-device scan)',
            profile: {
              codename: 'beryllium',
              model: 'POCO F1',
              sku: null,
              android_version: '10',
              security_patch: '2020-12-05',
              bootloader_unlocked: true,
              battery_percent: 82,
              ab_slots: false,
              anti_rollback_index: null,
              transport_mode: 'Unknown',
              properties: { 'ro.product.manufacturer': 'Xiaomi' },
            },
            warnings: [],
            redacted: true,
            verdict_kind: 'UnknownDevice',
            verdict_reason: 'No signed production recipe.',
            evidence: [],
          },
          json_export: '{"schema_version":"rompilot.scout.v1"}\n',
          markdown_export: '# POCO F1\n',
          share_markdown_export: '# POCO F1 Redacted\n',
        }) satisfies ScoutScanResultDto,
      inspect_local_artifact: () => {
        inspectCalls += 1;
        if (inspectCalls === 1) {
          return {
            report: {
              trust_level: 'L0Refused',
              trust_label: 'L0 Refused',
              headline: 'Wrong device codename (expected beryllium)',
              may_flash_guided: false,
              may_flash_expert_only: false,
              artifact_kind: 'OtaZip',
              staged_sha256: '0'.repeat(64),
              staged_bytes: 1024,
              redacted_file_label: '<FILE>.zip',
              device_row: { label: 'Device', status: 'Mismatch', detail: 'Wrong codename' },
              firmware_row: { label: 'Firmware', status: 'Refused', detail: 'Wrong device' },
              rollback_row: { label: 'Rollback', status: 'Blocked', detail: 'N/A' },
              origin_row: { label: 'Origin', status: 'Refused', detail: 'L0' },
              not_checked_row: { label: 'Not Checked', status: 'Refused', detail: 'Stopped' },
              malware_notice: 'Malware notice',
              expert_warning: null,
              warnings: [],
            },
            share_markdown_export: '# Refused L0\n',
          } satisfies DropCheckResultDto;
        }
        return {
          report: {
            trust_level: 'L2SourceMatched',
            trust_label: 'L2 Source-matched',
            headline: 'Official LineageOS 24.0 matched for beryllium',
            may_flash_guided: true,
            may_flash_expert_only: false,
            artifact_kind: 'OtaZip',
            staged_sha256: 'b'.repeat(64),
            staged_bytes: 4096,
            redacted_file_label: '<FILE>.zip',
            device_row: { label: 'Device', status: 'Fit', detail: 'beryllium match' },
            firmware_row: { label: 'Firmware', status: 'Inspected', detail: 'OTA valid' },
            rollback_row: { label: 'Rollback', status: 'OK', detail: 'SPL >= current' },
            origin_row: { label: 'Origin', status: 'Official Source', detail: 'LineageOS SHA match' },
            not_checked_row: { label: 'Not Checked', status: 'Limits', detail: 'Unsigned by registry' },
            malware_notice: 'Malware notice',
            expert_warning: null,
            warnings: [],
          },
          share_markdown_export: '# L2 Report\n',
        } satisfies DropCheckResultDto;
      },
      export_public_device_page: () =>
        ({
          codename: 'beryllium',
          markdown: '# POCO F1 (`beryllium`)\n\n## Bootloader & Brand Posture\n- Publisher Badge Rule: never safe guarantee.\n',
        }) satisfies PublicDevicePageDto,
    });

    render(<App />);

    // 1. Check Diagnostics screen local metrics & reset cleanly.
    fireEvent.click(screen.getByRole('tab', { name: 'Help' }));
    expect(await screen.findByText(/L3: 1 · L2: 2 · L1: 0 · L0: 1/i)).toBeInTheDocument();
    expect(screen.getByText(/Wrong device codename/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: /Reset Local Counters/i }));
    expect((await screen.findAllByText(/Local offline counters cleared\./i)).length).toBeGreaterThanOrEqual(1);

    // 2. Import scanned phone JSON in Connect screen, verify Public Device Page in Verdict screen.
    fireEvent.click(screen.getByRole('tab', { name: 'Phone' }));
    fireEvent.change(screen.getByLabelText(/Android Scout Report JSON/i), {
      target: { value: '{"schema_version":"rompilot.scout.v1"}' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Import Scout Report' }));
    expect(await screen.findByText(/Imported On-Device Report \(rompilot\.scout\.v1\)/i)).toBeInTheDocument();

    fireEvent.click(screen.getByRole('tab', { name: 'Verdict' }));
    fireEvent.click(
      screen.getAllByRole('button', { name: /Generate Public Device Page/i })[0],
    );
    expect(await screen.findByText(/Bootloader & Brand Posture/i)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: /Download Device Page/i })).toBeInTheDocument();

    // 3. Check Drop & Check blocks Step 5 CTA on L0Refused and allows it on L2SourceMatched.
    fireEvent.click(screen.getByRole('tab', { name: 'Files' }));
    fireEvent.change(screen.getByLabelText(/Local ROM \/ \.img \/ Add-on File Path/i), {
      target: { value: '/tmp/wrong.zip' },
    });
    fireEvent.click(screen.getByRole('button', { name: /Stage & Inspect Local File/i }));
    const blockedCta = await screen.findByRole('button', { name: /Open Step 5 Flash Preflight/i });
    expect(blockedCta).toBeDisabled();
    expect(
      screen.getByText(/Refused \(L0\): Step 5 Flash Preflight stays locked/i),
    ).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: /Stage & Inspect Local File/i }));
    const enabledCta = await screen.findByRole('button', { name: /Open Step 5 Flash Preflight/i });
    expect(enabledCta).not.toBeDisabled();
    fireEvent.click(enabledCta);

    // 4. Verify navigation into Advanced & Second-Person Stock Recovery Field Guide.
    expect(screen.getByRole('tab', { name: 'Advanced' })).toHaveAttribute(
      'aria-selected',
      'true',
    );
    expect(screen.getByText(/Second-Person Emergency Stock Recovery Field Guide/i)).toBeInTheDocument();
    expect(screen.getByText(/Step-by-Step Recovery Procedure/i)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: /Download Recovery Guide/i })).toBeInTheDocument();
  });

  it('imports raw adb shell getprop dumps and enforces whole-set ROM + add-on coherency', async () => {
    const inspectPayloads: Array<{
      filePath?: string;
      pairedRom?: { codename?: string; android_version?: string; arch?: string | null } | null;
    }> = [];
    const getpropPayloads: Array<{ getpropText?: string }> = [];

    enableMockTauriRuntime({
      get_runtime_mode: () => baseRuntimeMode({ real_flash_enabled: true }),
      import_raw_getprop_dump: (payload) => {
        getpropPayloads.push((payload as { getpropText?: string }) ?? {});
        return {
          report: {
            schema_version: 'rompilot.scout.v1',
            generated_by: 'RomPilot Android Scout 0.1',
            hardware_verified: false,
            read_only_verified: true,
            commands_executed: 1,
            pairing_method: null,
            target_display: 'pasted adb shell getprop dump',
            profile: {
              codename: 'gta7lite',
              model: 'SM-T225',
              sku: null,
              android_version: '13',
              security_patch: '2024-01-01',
              bootloader_unlocked: null,
              battery_percent: null,
              ab_slots: null,
              anti_rollback_index: null,
              transport_mode: 'Unknown',
              properties: { 'ro.product.cpu.abi': 'arm64-v8a' },
            },
            warnings: ['Lock state omitted from raw getprop dump; remaining Unknown.'],
            redacted: true,
            verdict_kind: 'UnknownDevice',
            verdict_reason: 'No signed recipe loaded.',
            evidence: [],
          },
          json_export: '{"schema_version":"rompilot.scout.v1"}\n',
          markdown_export: '# SM-T225 (gta7lite)\n',
          share_markdown_export: '# SM-T225 Redacted\n',
        } satisfies ScoutScanResultDto;
      },
      inspect_local_artifact: (payload) => {
        const typed = (payload as {
          filePath?: string;
          pairedRom?: { codename?: string; android_version?: string; arch?: string | null } | null;
        }) ?? {};
        inspectPayloads.push(typed);
        const path = typed.filePath ?? '';
        if (path.includes('bad-gapps')) {
          return {
            report: {
              trust_level: 'L0Refused',
              trust_label: 'L0 Refused',
              headline: 'GApps built for Android 14 does not match paired ROM Android 15',
              may_flash_guided: false,
              may_flash_expert_only: false,
              artifact_kind: 'AddonZip',
              staged_sha256: 'a'.repeat(64),
              staged_bytes: 2048,
              redacted_file_label: '<FILE>.zip',
              device_row: { label: 'Device', status: 'Verified', detail: 'arm64-v8a' },
              firmware_row: { label: 'Firmware', status: 'Refused', detail: 'Android 14 != 15' },
              rollback_row: { label: 'Rollback', status: 'Clear', detail: 'N/A' },
              origin_row: { label: 'Origin', status: 'Unknown', detail: 'Unverified add-on' },
              not_checked_row: { label: 'Not Checked', status: 'Offline', detail: 'Static check only' },
              malware_notice: 'Malware notice',
              expert_warning: null,
              warnings: [],
            },
            share_markdown_export: '# Refused Companion L0\n',
          } satisfies DropCheckResultDto;
        }
        if (path.includes('good-gapps')) {
          return {
            report: {
              trust_level: 'L1FitsUnknownOrigin',
              trust_label: 'L1 Fits Phone (Origin Unverified)',
              headline: 'MindTheGapps matches paired ROM Android 15 and arm64-v8a',
              may_flash_guided: false,
              may_flash_expert_only: true,
              artifact_kind: 'AddonZip',
              staged_sha256: 'b'.repeat(64),
              staged_bytes: 4096,
              redacted_file_label: '<FILE>.zip',
              device_row: { label: 'Device', status: 'Verified', detail: 'arm64-v8a' },
              firmware_row: { label: 'Firmware', status: 'Matched', detail: 'Android 15 coherent' },
              rollback_row: { label: 'Rollback', status: 'Clear', detail: 'N/A' },
              origin_row: { label: 'Origin', status: 'Unknown', detail: 'Optional add-on' },
              not_checked_row: { label: 'Not Checked', status: 'Offline', detail: 'Static check only' },
              malware_notice: 'Malware notice',
              expert_warning: null,
              warnings: [],
            },
            share_markdown_export: '# Coherent Companion L1\n',
          } satisfies DropCheckResultDto;
        }
        return {
          report: {
            trust_level: 'L2SourceMatched',
            trust_label: 'L2 Source-matched',
            headline: 'LineageOS 22.2 ROM matched primary build hash and codename gta7lite',
            may_flash_guided: true,
            may_flash_expert_only: false,
            artifact_kind: 'OtaZip',
            staged_sha256: 'c'.repeat(64),
            staged_bytes: 8192,
            redacted_file_label: '<FILE>.zip',
            device_row: { label: 'Device', status: 'Verified', detail: 'gta7lite' },
            firmware_row: { label: 'Firmware', status: 'Included', detail: 'ROM matched' },
            rollback_row: { label: 'Rollback', status: 'Clear', detail: 'Verified' },
            origin_row: { label: 'Origin', status: 'Source-matched', detail: 'SHA-256 verified' },
            not_checked_row: { label: 'Not Checked', status: 'Offline', detail: 'Signatures offline' },
            malware_notice: 'Malware notice',
            expert_warning: null,
            warnings: [],
          },
          share_markdown_export: '# Primary ROM L2\n',
        } satisfies DropCheckResultDto;
      },
    });

    render(<App />);

    // 1. Option 4: Paste raw adb shell getprop dump and confirm tab readiness dot activates.
    fireEvent.change(screen.getByLabelText(/Raw adb shell getprop Text Dump/i), {
      target: {
        value:
          '[ro.product.device]: [gta7lite]\n[ro.product.model]: [SM-T225]\n[ro.serialno]: [R99TESTSECRET]',
      },
    });
    fireEvent.click(screen.getByRole('button', { name: /Scrub & Import getprop Dump/i }));
    expect((await screen.findAllByText(/SM-T225 \(gta7lite\)/i)).length).toBeGreaterThanOrEqual(1);
    expect(getpropPayloads).toHaveLength(1);
    expect(screen.getByRole('tab', { name: 'Phone' }).querySelector('.tab-dot-ready')).not.toBeNull();

    // 2. Navigate to Drop & Check and verify mismatched companion blocks Step 5 CTA even if primary ROM is L2.
    fireEvent.click(screen.getByRole('tab', { name: 'Files' }));
    fireEvent.change(screen.getByLabelText(/Local ROM \/ \.img \/ Add-on File Path/i), {
      target: { value: '/tmp/lineage-gta7lite.zip' },
    });
    fireEvent.change(screen.getByLabelText(/Optional Paired ROM Android Version/i), {
      target: { value: '15' },
    });
    fireEvent.click(screen.getByText(/Optional Companion Add-On \/ Recovery Set Check/i));
    fireEvent.change(screen.getByLabelText(/Companion Add-On \/ Recovery File Path/i), {
      target: { value: '/tmp/bad-gapps-14.zip' },
    });

    fireEvent.click(screen.getByRole('button', { name: /Stage & Inspect Local File/i }));
    const blockedStep5Btn = await screen.findByRole('button', {
      name: /Open Step 5 Flash Preflight/i,
    });
    expect(blockedStep5Btn).toBeDisabled();
    expect(
      screen.getAllByText(/Set Blocked \(L0\): Companion add-on or recovery/i).length,
    ).toBeGreaterThanOrEqual(1);

    // 3. Replace companion with coherent Android 15 MindTheGapps -> Whole Set Coherent & CTA unlocked.
    fireEvent.change(screen.getByLabelText(/Companion Add-On \/ Recovery File Path/i), {
      target: { value: '/tmp/good-gapps-15.zip' },
    });
    fireEvent.click(screen.getByRole('button', { name: /Stage & Inspect Local File/i }));
    expect(
      await screen.findByText(/Whole Set Coherent: Primary package and companion/i),
    ).toBeInTheDocument();
    expect(screen.getByRole('button', { name: /Open Step 5 Flash Preflight/i })).not.toBeDisabled();
    expect(
      screen.getByRole('tab', { name: 'Files' }).querySelector('.tab-dot-ready'),
    ).not.toBeNull();
    expect(inspectPayloads.some((p) => p.pairedRom?.android_version === '15' && p.pairedRom?.arch === 'arm64-v8a')).toBe(
      true,
    );
  });

  it('supports WAI-ARIA keyboard tab navigation, collapsible platform-tools paths, Telegram Path A / companion handoff, and Expert L1 privacy warning', async () => {
    enableMockTauriRuntime({
      get_runtime_mode: () => baseRuntimeMode({ real_flash_enabled: true }),
      get_platform_tools_status: () => ({
        installed: true,
        revision: '37.0.3',
        install_dir: '/home/user/.local/share/io.rompilot.desktop/platform-tools',
        adb_path: '/usr/bin/adb',
        fastboot_path: '/usr/bin/fastboot',
        adb_sha256: 'e'.repeat(64),
        fastboot_sha256: 'f'.repeat(64),
        license_accepted: true,
        license_terms_url: 'https://developer.android.com/studio/terms',
        license_notice: 'Google Android SDK Terms',
      }),
      search_official_rom_sources: () =>
        ({
          codename: 'gta7lite',
          queried_at: '2026-12-17T18:25:00Z',
          total_builds: 1,
          unavailable_sources: 0,
          connectors: [
            {
              status: 'available',
              source_id: 'lineageos',
              source_name: 'LineageOS',
              order: 1,
              cached: false,
              builds: [
                {
                  project: 'LineageOS',
                  version: '22.2',
                  android: '15',
                  filename: 'lineage-22.2-gta7lite.zip',
                  url: 'https://download.lineageos.org/lineage-22.2-gta7lite.zip',
                  size: 1024,
                  sha256: 'd'.repeat(64),
                  signature: null,
                  published_at: '2026-12-17',
                  official: true,
                  unverified_claim: null,
                  provenance_note: 'LineageOS official download API.',
                  auxiliary_files: [
                    {
                      filename: 'recovery.img',
                      url: 'https://download.lineageos.org/recovery.img',
                      sha256: 'a'.repeat(64),
                      size: 512,
                    },
                  ],
                },
              ],
            },
          ],
        }) satisfies AggregatedSearchReport,
      inspect_local_artifact: () =>
        ({
          report: {
            trust_level: 'L1FitsUnknownOrigin',
            trust_label: 'L1 Fits Phone (Origin Unverified)',
            headline: 'Unofficial build metadata fits offline target',
            may_flash_guided: false,
            may_flash_expert_only: true,
            artifact_kind: 'OtaZip',
            staged_sha256: 'c'.repeat(64),
            staged_bytes: 4096,
            redacted_file_label: '<FILE>.zip',
            device_row: { label: 'Device', status: 'Verified', detail: 'gta7lite' },
            firmware_row: { label: 'Firmware', status: 'Parsed', detail: 'Android 15' },
            rollback_row: { label: 'Rollback', status: 'Clear', detail: 'Verified' },
            origin_row: { label: 'Origin', status: 'Unknown', detail: 'Unpinned build' },
            not_checked_row: { label: 'Not Checked', status: 'Offline', detail: 'No pinned key' },
            malware_notice: 'Static verification only.',
            expert_warning: 'Expert Lane warning: an unverified ROM can read everything on your phone.',
            warnings: [],
          },
          share_markdown_export: '# L1 Expert\n',
        }) satisfies DropCheckResultDto,
    });

    render(<App />);

    // 1. Installed Platform-Tools open from the TopBar Tools chip with Paths & hash collapsed by default.
    const toolsChip = await screen.findByRole('button', { name: 'Tools ready' });
    fireEvent.click(toolsChip);
    expect(await screen.findByText('Android tools (37.0.3): ready')).toBeInTheDocument();
    expect(screen.queryByText('/usr/bin/adb')).not.toBeInTheDocument();
    const togglePathsBtn = screen.getByRole('button', { name: /Paths & hash/i });
    expect(togglePathsBtn).toHaveAttribute('aria-expanded', 'false');
    fireEvent.click(togglePathsBtn);
    expect(screen.getByText('/usr/bin/adb')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: /Hide paths/i }));
    expect(screen.queryByText('/usr/bin/adb')).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Close' }));

    // 2. WAI-ARIA keyboard navigation across workspace tabs (ArrowRight, End, Home).
    const tabList = screen.getByRole('tablist', { name: 'RomPilot Workspace Navigation' });
    const phoneTab = screen.getByRole('tab', { name: 'Phone' });
    phoneTab.focus();
    fireEvent.keyDown(tabList, { key: 'ArrowRight' });
    expect(screen.getByRole('tab', { name: 'Verdict' })).toHaveAttribute('aria-selected', 'true');
    fireEvent.keyDown(tabList, { key: 'End' });
    expect(screen.getByRole('tab', { name: 'Advanced' })).toHaveAttribute('aria-selected', 'true');
    fireEvent.keyDown(tabList, { key: 'Home' });
    expect(phoneTab).toHaveAttribute('aria-selected', 'true');

    // 3. SourcesScreen Telegram Path A CTA + auxiliary Companion Hash handoff into Files.
    fireEvent.click(screen.getByRole('tab', { name: 'ROMs' }));
    expect(screen.getByText(/Path A: Drop Local Telegram File/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: /Drop Local Telegram File in Step 3/i }));
    expect(screen.getByRole('tab', { name: 'Files' })).toHaveAttribute('aria-selected', 'true');

    fireEvent.click(screen.getByRole('tab', { name: 'ROMs' }));
    fireEvent.change(screen.getByLabelText(/Source Lookup Codename/i), { target: { value: 'gta7lite' } });
    fireEvent.click(screen.getByRole('button', { name: /Search Official ROM Sources/i }));
    const companionHashBtn = await screen.findByRole('button', { name: /Set as Companion Hash \(recovery\.img\)/i });
    fireEvent.click(companionHashBtn);
    expect(screen.getByRole('tab', { name: 'Files' })).toHaveAttribute('aria-selected', 'true');
    expect(screen.getByLabelText(/Companion Official SHA-256/i)).toHaveValue('a'.repeat(64));

    // 4. Inspecting an L1 ROM auto-selects Expert Lane in Advanced and displays plain full-access privacy warning.
    fireEvent.click(screen.getByRole('button', { name: /Offline Target \(No Phone Attached\)/i }));
    fireEvent.change(screen.getByLabelText(/Target Codename \(required for offline check\)/i), {
      target: { value: 'gta7lite' },
    });
    fireEvent.change(screen.getByLabelText(/Local ROM \/ \.img \/ Add-on File Path/i), {
      target: { value: '/tmp/unofficial-gta7lite.zip' },
    });
    fireEvent.click(screen.getByRole('button', { name: /Stage & Inspect Local File/i }));
    const step5Cta = await screen.findByRole('button', { name: /Open Step 5 Flash Preflight/i });
    expect(step5Cta).not.toBeDisabled();
    fireEvent.click(step5Cta);

    expect(screen.getByRole('tab', { name: 'Advanced' })).toHaveAttribute('aria-selected', 'true');
    expect(screen.getByRole('button', { name: /Expert Lane \(L1 Fits Only\)/i })).toHaveAttribute(
      'aria-pressed',
      'true',
    );
    expect(screen.getByText(/Privacy & Full-Access Warning \(L1\): An unverified custom ROM has full access/i)).toBeInTheDocument();
  });

  it('tracks First-Run Guided Wizard progression, allows collapse/restore, and supports 4-Family Xiaomi options', async () => {
    enableMockTauriRuntime({
      get_platform_tools_status: () => ({
        installed: true,
        revision: '37.0.3',
        platform: 'linux',
        install_dir: '/home/user/.local/share/rompilot/platform-tools',
        adb_path: '/usr/bin/adb',
        fastboot_path: '/usr/bin/fastboot',
        adb_sha256: 'e'.repeat(64),
        license_accepted: true,
        license_terms_url: 'https://developer.android.com/studio/terms',
        license_notice: 'Official Google Android SDK Platform-Tools',
      }),
      discover_scout_devices: () =>
        ({
          devices: [
            {
              target: 'usb-1',
              display_target: 'Pixel USB',
              state: 'Device',
              product: 'bluejay',
              model: 'Pixel 6a',
              device: 'bluejay',
              transport_mode: 'UsbAdb',
              is_wireless: false,
            },
          ],
          mdns_services: [],
          m_dns_error_or_note: null,
          merged_duplicates_count: 0,
        }) satisfies ScoutDiscoveryResponse,
      run_scout_scan: () =>
        ({
          report: {
            schema_version: 'rompilot.scout.v1',
            generated_by: 'RomPilot',
            hardware_verified: true,
            read_only_verified: true,
            commands_executed: 4,
            pairing_method: null,
            target_display: '[REDACTED]',
            profile: {
              codename: 'bluejay',
              model: 'Pixel 6a',
              sku: null,
              android_version: '15',
              security_patch: '2026-05-01',
              bootloader_unlocked: false,
              battery_percent: 88,
              ab_slots: true,
              anti_rollback_index: 1,
              transport_mode: 'UsbAdb',
              properties: {},
            },
            warnings: [],
            redacted: true,
            verdict_kind: 'UnknownDevice',
            verdict_reason: 'No signed registry loaded.',
            evidence: [],
          },
          json_export: '{}',
          markdown_export: '# OK',
          share_markdown_export: '# OK',
        }) satisfies ScoutScanResultDto,
      evaluate_oracle_verdict: () =>
        ({
          assessment: {
            verdict_kind: 'UnknownDevice',
            headline: 'Unknown',
            why_summary: 'No bundle matched.',
            prerequisites: [],
            next_steps: [],
            safety_notes: [],
            registry_verified: false,
            registry_key_id: null,
            matched_recipe: null,
            verdict: { kind: 'UnknownDevice' },
          },
          signature_error: null,
          loaded_recipes_count: 0,
        }) satisfies OracleEvaluationDto,
    });

    render(<App />);

    // Platform tools installed + USB phone discovered => Step 3 (Scan your phone) is active next
    expect(await screen.findByText('Step 3 of 4')).toBeInTheDocument();

    // Scan selected device advances sequentially to Step 4 (Check your verdict)
    await screen.findByRole('button', { name: 'Selected' });
    fireEvent.click(screen.getByRole('button', { name: 'Scan Selected Device' }));
    expect(await screen.findByText('Step 4 of 4')).toBeInTheDocument();

    // "Open Verdict" navigates cleanly to Verdict tab
    fireEvent.click(screen.getByRole('button', { name: /Open Verdict/i }));
    expect(screen.getByRole('tab', { name: 'Verdict' })).toHaveAttribute(
      'aria-selected',
      'true',
    );

    fireEvent.change(screen.getByLabelText('Signed Registry Bundle JSON'), {
      target: { value: '{"schema_version":"rompilot.registry.v1"}' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Evaluate Scanned Device' }));
    expect(await screen.findByText('Setup complete')).toBeInTheDocument();
    expect(screen.getByText(/Phone scanned and verdict ready/i)).toBeInTheDocument();

    // Collapse & restore guided strip inside Phone without hiding workspace tabs
    fireEvent.click(screen.getByRole('tab', { name: 'Phone' }));
    expect(screen.getByText('Setup complete')).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: /Hide guide/i }));
    expect(screen.queryByText('Setup complete')).not.toBeInTheDocument();
    const showBtn = screen.getByRole('button', { name: /Show guide \(4\/4\)/i });
    fireEvent.click(showBtn);
    expect(screen.getByText('Setup complete')).toBeInTheDocument();

    // Verify Xiaomi unlock methods on Advanced and 4-Family Fleet button in Developer Mode
    fireEvent.click(screen.getByRole('tab', { name: 'Advanced' }));
    expect(screen.getByRole('option', { name: /Legacy \/ Global OEM/i })).toBeInTheDocument();
    expect(screen.getByRole('option', { name: /Xiaomi Community Approval/i })).toBeInTheDocument();

    fireEvent.click(getDeveloperModeCheckbox());
    expect(screen.getByRole('option', { name: 'Xiaomi (Global)' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: /Run Full 4-Family Fleet Suite/i })).toBeInTheDocument();
  });

  it('prefills Flash Failure Bundle from local Step 5 context and executes guarded Phase G updater with flash-lock block', async () => {
    let stagedArgsSeen: Record<string, unknown> | undefined;
    let launchedArgsSeen: Record<string, unknown> | undefined;
    let activeFlashBlocked = false;

    const samplePlan: VerifiedUpdatePlan = {
      schema_version: 'rompilot.update.v1',
      key_id: 'pinned-prod-key',
      trust_tier: 'PinnedProductionKey',
      channel: 'stable',
      app_version: '1.2.0',
      manifest_version: 5,
      issued_at: '2026-12-15T00:00:00Z',
      expires_at: '2099-01-01T00:00:00Z',
      release_notes_url: 'https://github.com/virtual-atharvv/RomPilot/releases/tag/v1.2.0',
      summary: 'Guarded release 1.2.0',
      artifact: {
        platform: 'linux',
        filename: 'RomPilot_1.2.0_amd64.AppImage',
        url: 'https://github.com/virtual-atharvv/RomPilot/releases/download/v1.2.0/RomPilot_1.2.0_amd64.AppImage',
        sha256: 'c'.repeat(64),
        bytes: 4096,
      },
      needs_user_confirmation: true,
    };

    enableMockTauriRuntime({
      get_runtime_mode: () =>
        baseRuntimeMode({ active_flash_in_progress: activeFlashBlocked }),
      get_latest_step5_incident_context: () =>
        ({
          found: true,
          codename: 'mondrian',
          model: 'POCO F5 Pro',
          previous_firmware_version: 'OS1.0.5.0.UMNMIXM',
          operation_kind: 'guided_install',
          failing_step: 'flash_boot',
          last_interrupt_safe: true,
          journal_file_label: 'step5-guided.journal.json',
          journal_entries_redacted: ['[flash_boot] (started) Timeout during fastboot'],
        }) satisfies LatestStep5IncidentContextDto,
      generate_incident_triage_report: (args) => {
        const req = (args as { request: Record<string, unknown> }).request;
        return {
          schema_version: 'rompilot.incident_report.v1',
          opt_in_consented: true,
          offline_only: true,
          severity: 'P0',
          freeze_recipe_recommended: true,
          never_relock_bootloader_rule: 'NEVER relock bootloader (S7).',
          safe_recovery_steps: ['Use verified S4 stock restore'],
          app_version: '0.0.1',
          host_os: 'linux',
          device_family: String(req.device_family),
          codename: String(req.codename),
          bootloader_unlocked: null,
          failing_step: String(req.failing_step),
          symptom: String(req.symptom),
          previous_firmware_version: String(req.previous_firmware_version ?? ''),
          device_state: String(req.device_state ?? ''),
          journal_entries_redacted: (req.journal_entries_redacted as string[]) ?? [],
          scrubbed: true,
          summary: `Flash Failure Bundle ready for ${String(req.codename)} (${String(req.previous_firmware_version)})`,
          markdown: '# Flash Failure Bundle\n- **Previous firmware/ROM version:** `OS1.0.5.0.UMNMIXM`',
          json: '{}',
        } satisfies IncidentTriageReport;
      },
      fetch_signed_update_manifest: () =>
        ({
          manifest_json: '{"schema_version":"rompilot.update.v1"}',
          plan: samplePlan,
        }) satisfies FetchedUpdateManifestDto,
      stage_verified_app_update: (args) => {
        stagedArgsSeen = args;
        return {
          app_version: '1.2.0',
          manifest_version: 5,
          key_id: 'pinned-prod-key',
          trust_tier: 'PinnedProductionKey',
          filename: 'RomPilot_1.2.0_amd64.AppImage',
          bytes: 4096,
          staged_sha256: 'c'.repeat(64),
          resumed_from_bytes: 0,
          needs_user_confirmation: true,
          staged_ready: true,
        } satisfies StagedUpdateInstallDto;
      },
      launch_staged_app_update: (args) => {
        launchedArgsSeen = args;
        return {
          app_version: '1.2.0',
          filename: 'RomPilot_1.2.0_amd64.AppImage',
          staged_sha256: 'c'.repeat(64),
          launched: true,
          message: 'Launched verified OS installer handoff for RomPilot_1.2.0_amd64.AppImage.',
        } satisfies LaunchedUpdateDto;
      },
    });

    render(<App />);

    // 1. Phase F: Report a problem prefill + Xiaomi family + journal checkpoints + Markdown bundle
    fireEvent.click(screen.getByRole('tab', { name: 'Help' }));
    fireEvent.click(
      screen.getByRole('button', { name: /Report a problem \(Flash Failure Bundle\)/i }),
    );
    expect(
      await screen.findByText(/Prefilled failure context from step5-guided\.journal\.json/i),
    ).toBeInTheDocument();
    expect(screen.getByLabelText(/Device Codename/i)).toHaveValue('mondrian');
    expect(screen.getByLabelText(/Previous Firmware \/ Stock Build Version/i)).toHaveValue(
      'OS1.0.5.0.UMNMIXM',
    );
    expect(
      screen.getByText('[flash_boot] (started) Timeout during fastboot'),
    ).toBeInTheDocument();

    fireEvent.change(screen.getByLabelText(/Device Family/i), { target: { value: 'xiaomi' } });
    fireEvent.change(screen.getByLabelText(/Phone Connection State/i), {
      target: { value: 'Fastboot / bootloader' },
    });
    fireEvent.click(
      screen.getByRole('checkbox', { name: /opt in to build an offline, privacy-scrubbed incident/i }),
    );
    fireEvent.click(screen.getByRole('button', { name: 'Build Scrubbed Incident Report' }));
    expect(
      await screen.findByText(/Flash Failure Bundle ready for mondrian \(OS1\.0\.5\.0\.UMNMIXM\)/i),
    ).toBeInTheDocument();

    // 2. Phase G: Guarded Auto-Updater URL fetch -> download consent -> stage -> launch consent -> handoff
    fireEvent.click(screen.getByRole('tab', { name: 'Verdict' }));
    fireEvent.change(screen.getByLabelText(/Allowlisted HTTPS Update Manifest URL/i), {
      target: {
        value: 'https://github.com/virtual-atharvv/RomPilot/releases/download/v1.2.0/manifest.json',
      },
    });
    fireEvent.click(screen.getByRole('button', { name: /Fetch & Verify Update URL/i }));
    expect(await screen.findByText(/Verified Update Plan: v1\.2\.0/i)).toBeInTheDocument();

    const stageBtn = screen.getByRole('button', { name: /Stage Verified Installer/i });
    expect(stageBtn).toBeDisabled();
    fireEvent.click(
      screen.getByRole('checkbox', { name: /I confirm downloading and SHA-256 verifying/i }),
    );
    expect(stageBtn).not.toBeDisabled();
    fireEvent.click(stageBtn);
    expect(await screen.findByText(/Staged Verified Installer: RomPilot_1\.2\.0_amd64\.AppImage/i)).toBeInTheDocument();
    expect(stagedArgsSeen?.userConfirmedDownload).toBe(true);

    const launchBtn = screen.getByRole('button', { name: /Launch Staged Installer/i });
    expect(launchBtn).toBeDisabled();
    fireEvent.click(
      screen.getByRole('checkbox', { name: /want to launch verified OS installer/i }),
    );
    expect(launchBtn).not.toBeDisabled();

    // 1. Consented launch succeeds when no flash is active
    fireEvent.click(launchBtn);
    expect(
      await screen.findByText(/Launched verified OS installer handoff for RomPilot_1\.2\.0_amd64\.AppImage\./i),
    ).toBeInTheDocument();
    expect(launchedArgsSeen?.userConfirmedInstall).toBe(true);

    // 2. Active flash lock blocks subsequent updater actions fail-closed via live get_runtime_mode check
    launchedArgsSeen = undefined;
    activeFlashBlocked = true;
    fireEvent.click(launchBtn);
    expect(
      await screen.findByText(/Updater blocked: a device flash or stock recovery operation/i),
    ).toBeInTheDocument();
    expect(launchedArgsSeen).toBeUndefined();
  });

  it('blocks Step 5 handoff and Expert Lane badge for GsiZip artifacts per ADR 0016 / R4', async () => {
    enableMockTauriRuntime({
      get_runtime_mode: () => baseRuntimeMode({ real_flash_enabled: true }),
      inspect_local_artifact: () =>
        ({
          report: {
            trust_level: 'L1FitsUnknownOrigin',
            trust_label: 'L1 Fits, unknown origin',
            headline: 'L1 Fits, unknown origin: GSI ZIP (Treble) claims to fit Pixel 6a (bluejay) — Expert lane only.',
            may_flash_guided: false,
            may_flash_expert_only: true,
            artifact_kind: 'GsiZip',
            staged_sha256: 'e'.repeat(64),
            staged_bytes: 8192,
            redacted_file_label: '<FILE>.zip',
            device_row: { label: 'Device', status: 'Treble', detail: 'Treble-capable target' },
            firmware_row: { label: 'Firmware', status: 'GSI', detail: 'Generic system image' },
            rollback_row: { label: 'Rollback', status: 'Unknown', detail: 'Not checked' },
            origin_row: { label: 'Origin', status: 'GSI (Experimental)', detail: 'Experimental generic image' },
            not_checked_row: { label: 'Not Checked', status: 'Honest Limits', detail: 'Hardware gates pending' },
            malware_notice: 'Static verification only.',
            expert_warning: 'Generic system images (GSIs) are experimental: Expert lane only.',
            warnings: ['GSI image requires M5 hardware gates before flashing.'],
          },
          share_markdown_export: '# GSI Check\n',
        }) satisfies DropCheckResultDto,
    });

    render(<App />);
    fireEvent.click(screen.getByRole('tab', { name: 'Files' }));
    fireEvent.click(screen.getByRole('button', { name: /Offline Target \(No Phone Attached\)/i }));
    fireEvent.change(screen.getByLabelText(/Target Codename/i), { target: { value: 'bluejay' } });
    fireEvent.change(screen.getByLabelText(/Local ROM \/ \.img \/ Add-on File Path/i), {
      target: { value: '/tmp/lineage-gsi.zip' },
    });
    fireEvent.click(screen.getByRole('button', { name: /Stage & Inspect Local File/i }));

    expect(
      await screen.findByText(/Inspection Only — GSI Flashing Disabled \(ADR 0016\)/i),
    ).toBeInTheDocument();
    expect(screen.queryByText(/Expert Lane Only \(Unlocked \+ Stock Required\)/i)).not.toBeInTheDocument();
    expect(
      screen.getAllByText(/GSI images are inspection-only prior to M5 hardware gates — flashing disabled per ADR 0016 \/ R4/i)
        .length,
    ).toBeGreaterThanOrEqual(1);
    const step5Cta = screen.getByRole('button', { name: /Open Step 5 Flash Preflight/i });
    expect(step5Cta).toBeDisabled();
    expect(screen.getByRole('tab', { name: 'Advanced' }).querySelector('.tab-dot-ready')).toBeNull();
  });

  it('displays R4 Tier A/B clarity, matched ROM digests, family/unlock metadata, and verdict evidence in VerdictScreen', async () => {
    let returnTierA = false;
    const romDigest = 'a1b2c3d4e5f6'.padEnd(64, '0');
    enableMockTauriRuntime({
      discover_scout_devices: () => ({
        devices: [
          {
            target: 'USBBLUE1',
            display_target: '[REDACTED]',
            state: 'Device',
            product: 'bluejay',
            model: 'Pixel 6a',
            device: 'bluejay',
            transport_mode: 'UsbAdb',
            is_wireless: false,
          },
        ],
        mdns_services: [],
        m_dns_error_or_note: null,
      }),
      run_scout_scan: () => ({
        report: {
          schema_version: 'rompilot.scout.v1',
          generated_by: 'RomPilot',
          hardware_verified: true,
          read_only_verified: true,
          commands_executed: 8,
          pairing_method: null,
          target_display: '[REDACTED]',
          profile: {
            codename: 'bluejay',
            model: 'Pixel 6a',
            sku: 'GX7AS',
            android_version: '15',
            security_patch: '2026-11-05',
            bootloader_unlocked: true,
            battery_percent: 90,
            ab_slots: true,
            anti_rollback_index: 2,
            transport_mode: 'UsbAdb',
            properties: {},
          },
          warnings: [],
          redacted: true,
          verdict_kind: 'UnknownDevice',
          verdict_reason: 'Unverified',
          evidence: [],
        },
        json_export: '{}',
        markdown_export: '#',
      }),
      evaluate_oracle_verdict: () => ({
        assessment: {
          verdict_kind: 'Supported',
          headline: 'Supported: Pixel 6a (bluejay) matched recipe',
          why_summary: 'Verified against pinned key.',
          prerequisites: [],
          next_steps: ['Proceed safely.'],
          safety_notes: ['Invariant S1/S2 enforced.'],
          registry_verified: true,
          registry_key_id: 'prod-k1',
          device_family: 'pixel',
          unlock_method: 'fastboot_flashing_unlock',
          hardware_attested: returnTierA,
          experimental: !returnTierA,
          matched_recipe: {
            codename: 'bluejay',
            models: ['Pixel 6a'],
            skus: ['GX7AS'],
            family: 'pixel',
            unlock_method: 'fastboot_flashing_unlock',
            roms: [
              {
                project: 'LineageOS',
                version: '24.0',
                sha256: romDigest,
                min_anti_rollback: 1,
              },
            ],
            actions: ['UnlockGuidance', 'FlashPartition', 'VerifyBoot'],
            unlock_policy: { kind: 'allowed' },
          },
          verdict: {
            Supported: {
              evidence: [
                { source: 'registry', key: 'codename', value: 'bluejay' },
                { source: 'brand_policy', key: 'unlock_method', value: 'fastboot_flashing_unlock' },
              ],
            },
          },
        },
        signature_error: null,
        loaded_recipes_count: 1,
        trust_tier: 'PinnedProductionKey',
      }),
    });

    render(<App />);
    await screen.findByRole('button', { name: 'Selected' });
    fireEvent.click(screen.getByRole('button', { name: 'Scan Selected Device' }));
    await screen.findByText('Commands Executed: 8');

    fireEvent.click(screen.getByRole('tab', { name: 'Verdict' }));
    fireEvent.change(screen.getByLabelText('Signed Registry Bundle JSON'), {
      target: { value: '{"schema_version":"rompilot.registry.v1"}' },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Evaluate Scanned Device' }));

    const verdictPanel = document.getElementById('panel-verdict')!;
    expect(
      await within(verdictPanel).findByText(
        'Tier B — Experimental / Unattested (Verdict Only per R4; Test Build Only)',
      ),
    ).toBeInTheDocument();
    expect(within(verdictPanel).getByText('Google Pixel')).toBeInTheDocument();
    expect(within(verdictPanel).getByText('Standard (fastboot flashing unlock)')).toBeInTheDocument();
    expect(within(verdictPanel).getByText('LineageOS 24.0')).toBeInTheDocument();
    expect(within(verdictPanel).getByText('Min ARB: 1')).toBeInTheDocument();
    expect(within(verdictPanel).getByText('a1b2c3d4e5…0000000000')).toBeInTheDocument();
    expect(within(verdictPanel).getByText('Verdict Evidence (2)')).toBeInTheDocument();
    expect(within(verdictPanel).getByText('registry.codename')).toBeInTheDocument();
    expect(within(verdictPanel).getByText(/Rule R4 \(Tier B \/ Unattested\)/i)).toBeInTheDocument();
    expect(
      within(verdictPanel).getByRole('button', { name: /Open Step 5 Flash Preflight/i }),
    ).toBeInTheDocument();

    returnTierA = true;
    fireEvent.click(within(verdictPanel).getByRole('button', { name: 'Evaluate Scanned Device' }));
    expect(
      await within(verdictPanel).findByText('Tier A — Hardware Attested (Guided Allowed)'),
    ).toBeInTheDocument();
    expect(within(verdictPanel).getByText(/Rule R4 \(Tier A Attested\)/i)).toBeInTheDocument();
  });

  it('interpolates runtime app_version dynamically, keeps i18n EN/HI/ES keys & placeholders in sync, and balances 4-family beta preview', async () => {
    enableMockTauriRuntime({
      get_runtime_mode: () => baseRuntimeMode({ app_version: '0.2.0' }),
    });

    render(<App />);
    fireEvent.click(screen.getByRole('button', { name: 'Settings' }));
    fireEvent.click(screen.getByRole('button', { name: 'About & technical status' }));
    expect(await screen.findByText('v0.2.0 Preview')).toBeInTheDocument();
    expect(screen.getByText(/v0\.2\.0 Preview — Read-Only Phone Scout/i)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'Close' }));

    // Verify Spanish recovery guide includes complete Spanish summary alongside EN/HI
    fireEvent.click(screen.getByRole('button', { name: 'Español' }));
    fireEvent.click(screen.getByRole('tab', { name: 'Avanzado' }));
    expect(screen.getByText(/Resumen en español:/i)).toBeInTheDocument();

    // Verify Xiaomi 4-family offline public beta preview totals
    const betaSuite = buildOfflinePreviewPublicBetaSuite();
    expect(Object.keys(betaSuite.ledger_report.per_family).sort()).toEqual([
      'motorola',
      'one_plus_global',
      'pixel',
      'xiaomi',
    ]);
    expect(betaSuite.ledger_report.opt_in_records).toBe(100);
    expect(
      betaSuite.ledger_report.clean_successes + betaSuite.ledger_report.recovered_to_stock,
    ).toBe(100);

    // Verify EN / HI / ES key & placeholder parity
    const enKeys = Object.keys(TRANSLATIONS.en).sort();
    expect(Object.keys(TRANSLATIONS.hi).sort()).toEqual(enKeys);
    expect(Object.keys(TRANSLATIONS.es).sort()).toEqual(enKeys);
    const extractPlaceholders = (text: string) =>
      [...text.matchAll(/\{[A-Za-z0-9_]+\}/g)].map((m) => m[0]).sort();
    for (const key of enKeys as Array<keyof typeof TRANSLATIONS.en>) {
      const expected = extractPlaceholders(TRANSLATIONS.en[key]);
      expect(extractPlaceholders(TRANSLATIONS.hi[key]), `HI placeholder mismatch on ${key}`).toEqual(
        expected,
      );
      expect(extractPlaceholders(TRANSLATIONS.es[key]), `ES placeholder mismatch on ${key}`).toEqual(
        expected,
      );
    }
  });

  it('rehearses zero-write v0.4 flash plan with matched ROM quick-fill, S12 consent, R4 Tier B vs Tier A badges, and localized EN/HI/ES labels', async () => {
    const romDigest = 'a'.repeat(64);
    const stockDigest = 'b'.repeat(64);
    let tierAEligible = false;

    enableMockTauriRuntime({
      discover_scout_devices: () => ({
        devices: [
          {
            target: 'USBBLUE1',
            display_target: '[REDACTED]',
            state: 'Device',
            product: 'bluejay',
            model: 'Pixel 6a',
            device: 'bluejay',
            transport_mode: 'UsbAdb',
            is_wireless: false,
          },
        ],
        mdns_services: [],
        m_dns_error_or_note: null,
      }),
      run_scout_scan: () => ({
        report: {
          schema_version: 'rompilot.scout.v1',
          generated_by: 'RomPilot',
          hardware_verified: true,
          read_only_verified: true,
          commands_executed: 8,
          pairing_method: null,
          target_display: '[REDACTED]',
          profile: {
            codename: 'bluejay',
            model: 'Pixel 6a',
            sku: 'GX7AS',
            android_version: '16',
            security_patch: '2026-11-05',
            bootloader_unlocked: true,
            battery_percent: 88,
            ab_slots: true,
            anti_rollback_index: 2,
            transport_mode: 'UsbAdb',
            properties: {},
          },
          warnings: [],
          redacted: true,
          verdict_kind: 'UnknownDevice',
          verdict_reason: 'Unverified',
          evidence: [],
        },
        json_export: '{}',
        markdown_export: '#',
      }),
      evaluate_oracle_verdict: () => ({
        assessment: {
          verdict_kind: 'Supported',
          headline: 'Supported: Pixel 6a (bluejay) matched recipe',
          why_summary: 'Verified against pinned key.',
          prerequisites: [],
          next_steps: ['Proceed safely.'],
          safety_notes: ['Invariant S1/S2 enforced.'],
          registry_verified: true,
          registry_key_id: 'prod-k1',
          device_family: 'pixel',
          unlock_method: 'fastboot_flashing_unlock',
          hardware_attested: false,
          experimental: true,
          matched_recipe: {
            codename: 'bluejay',
            models: ['Pixel 6a'],
            skus: ['GX7AS'],
            family: 'pixel',
            unlock_method: 'fastboot_flashing_unlock',
            roms: [
              {
                project: 'LineageOS',
                version: '24.0',
                sha256: romDigest,
                min_anti_rollback: 1,
              },
            ],
            actions: ['UnlockGuidance', 'FlashPartition', 'VerifyBoot'],
            unlock_policy: { kind: 'allowed' },
          },
          verdict: { Supported: { evidence: [] } },
        },
        signature_error: null,
        loaded_recipes_count: 1,
        trust_tier: 'PinnedProductionKey',
      }),
      preview_read_only_flash_plan: (args) => {
        const consent = Boolean(args?.erasureConsentGranted);
        expect(args?.stockSha256).toBe(stockDigest);
        expect(args?.romSha256).toBe(romDigest);
        const baseAssessment = {
          verdict_kind: 'Supported',
          headline: 'Supported: Pixel 6a (bluejay)',
          why_summary: 'Verified.',
          prerequisites: [],
          next_steps: [],
          safety_notes: [],
          registry_verified: true,
          registry_key_id: 'prod-k1',
          matched_recipe: null,
          hardware_attested: tierAEligible,
          experimental: !tierAEligible,
          verdict: { Supported: { evidence: [] } },
        };
        if (!consent) {
          return {
            assessment: baseAssessment,
            signature_error: null,
            loaded_recipes_count: 1,
            trust_tier: 'PinnedProductionKey',
            plan: null,
            refusal_reason:
              'explicit plain-language data erasure consent is required before planning (S12)',
            production_r4_eligible: false,
            production_r4_reason: 'R4: experimental recipe requires hardware attestation',
            read_only_rehearsal: true,
            device_writes_executed: 0,
          } satisfies ReadOnlyFlashPlanPreviewDto;
        }
        return {
          assessment: baseAssessment,
          signature_error: null,
          loaded_recipes_count: 1,
          trust_tier: 'PinnedProductionKey',
          plan: {
            codename: 'bluejay',
            steps: [
              {
                id: 'preflight',
                action: 'VerifyPreflight',
                preconditions: ['USB connection active', 'Battery >= 60%'],
                postcondition: 'Preflight confirmed',
                on_failure: 'Abort safely',
                needs_user: false,
                destructive: false,
                interrupt_safe: true,
              },
              {
                id: 'flash-verified-rom',
                action: 'FlashVerifiedRom',
                preconditions: ['Stock SHA-256 verified', 'S12 consent granted'],
                postcondition: 'ROM flashed cleanly',
                on_failure: 'Recover to stock',
                needs_user: true,
                destructive: true,
                interrupt_safe: false,
              },
            ],
          },
          refusal_reason: null,
          production_r4_eligible: tierAEligible,
          production_r4_reason: tierAEligible
            ? null
            : 'R4: experimental or unattested recipe cannot authorize a production guided install',
          read_only_rehearsal: true,
          device_writes_executed: 0,
        } satisfies ReadOnlyFlashPlanPreviewDto;
      },
    });

    render(<App />);
    await screen.findByRole('button', { name: 'Selected' });
    fireEvent.click(screen.getByRole('button', { name: 'Scan Selected Device' }));
    await screen.findByText('Commands Executed: 8');

    fireEvent.click(screen.getByRole('tab', { name: 'Verdict' }));
    const verdictPanel = document.getElementById('panel-verdict')!;

    fireEvent.change(within(verdictPanel).getByLabelText('Signed Registry Bundle JSON'), {
      target: { value: '{"schema_version":"rompilot.registry.v1"}' },
    });
    fireEvent.click(within(verdictPanel).getByRole('button', { name: 'Evaluate Scanned Device' }));
    await within(verdictPanel).findByText('LineageOS 24.0');

    // Quick-fill matched ROM SHA-256 and fill Stock SHA-256
    fireEvent.click(
      within(verdictPanel).getByRole('button', { name: 'Use Selected Verified ROM SHA-256' }),
    );
    expect(
      (within(verdictPanel).getByLabelText('ROM Archive SHA-256 (64-char hex, S3)') as HTMLInputElement)
        .value,
    ).toBe(romDigest);
    fireEvent.change(within(verdictPanel).getByLabelText('Stock Restore SHA-256 (64-char hex, S4)'), {
      target: { value: stockDigest },
    });

    // Without S12 consent, rehearsal fails closed
    fireEvent.click(within(verdictPanel).getByRole('button', { name: 'Rehearse Flash Plan (0 Writes)' }));
    expect(await within(verdictPanel).findByText(/Plan refused \(fail-closed\):/i)).toBeInTheDocument();
    expect(within(verdictPanel).getAllByText('0 device writes executed').length).toBeGreaterThanOrEqual(1);

    // Grant S12 consent -> displays ordered steps and Tier B badge
    fireEvent.click(within(verdictPanel).getByLabelText(/I understand that unlocking the bootloader/i));
    fireEvent.click(within(verdictPanel).getByRole('button', { name: 'Rehearse Flash Plan (0 Writes)' }));
    expect(
      await within(verdictPanel).findByText('Ordered Plan Steps (2) — Codename bluejay'),
    ).toBeInTheDocument();
    expect(within(verdictPanel).getByText(/1\. preflight \(VerifyPreflight\)/i)).toBeInTheDocument();
    expect(
      within(verdictPanel).getByText(/2\. flash-verified-rom \(FlashVerifiedRom\)/i),
    ).toBeInTheDocument();
    expect(
      within(verdictPanel).getAllByText(
        'Tier B — Experimental / Unattested (Verdict Only per R4; Test Build Only)',
      ).length,
    ).toBeGreaterThanOrEqual(1);

    // Re-run with Tier A hardware-attested recipe
    tierAEligible = true;
    fireEvent.click(within(verdictPanel).getByRole('button', { name: 'Rehearse Flash Plan (0 Writes)' }));
    expect(
      await within(verdictPanel).findByText('Tier A — Hardware Attested (Guided Allowed)'),
    ).toBeInTheDocument();

    // Verify localized labels render cleanly in HI and ES
    fireEvent.click(screen.getByRole('button', { name: 'हिन्दी' }));
    expect(
      within(verdictPanel).getByText('फ़्लैश प्लान पूर्वाभ्यास (शून्य लेखन — v0.4 पूर्वावलोकन)'),
    ).toBeInTheDocument();
    expect(
      within(verdictPanel).getByText('डिवाइस मीडिया बैकअप, सत्यापन और पुनर्स्थापना (v0.3 Vault)'),
    ).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: 'Español' }));
    expect(
      within(verdictPanel).getByText('Ensayar plan de flasheo (cero escrituras — vista previa v0.4)'),
    ).toBeInTheDocument();
    expect(
      within(verdictPanel).getByText('Respaldo, verificación y restauración multimedia del dispositivo (Vault v0.3)'),
    ).toBeInTheDocument();
  });

  it('runs live Vault media backup and SHA-256 manifest verify with 0 writes and gates restore behind R2 and test-flash confirmation', async () => {
    let realFlash = false;
    let verifyShouldPass = true;
    const backupNotice =
      'Media and shared files only (/sdcard/DCIM, Pictures, Documents, Download). Android app data, system settings, accounts, and keystore secrets are NOT backed up. Bootloader unlocking erases all data on the phone.';

    const installHandlers = () =>
      enableMockTauriRuntime({
        get_runtime_mode: () => baseRuntimeMode({ real_flash_enabled: realFlash }),
        backup_device_media_to_vault: (args) => {
          expect(args?.backupRootDir).toBe('/tmp/rompilot-vault-test');
          expect(args?.targetSerial).toBe('USBVAULT01');
          expect(args?.folders).toEqual(['DCIM', 'Documents', 'Download']);
          return {
            manifest: {
              schema_version: 'rompilot.vault.backup.v1',
              limitation_notice: backupNotice,
              includes_app_data: false,
              files: [
                {
                  relative_path: 'DCIM/Camera/IMG_001.jpg',
                  redacted_label: 'media_item_0001',
                  bytes: 4096,
                  sha256: '1'.repeat(64),
                },
                {
                  relative_path: 'Download/notes.pdf',
                  redacted_label: 'media_item_0002',
                  bytes: 2048,
                  sha256: '2'.repeat(64),
                },
              ],
            },
            file_count: 2,
            total_bytes: 6144,
            folders_requested: ['DCIM', 'Documents', 'Download'],
            folders_absent_on_device: ['Documents'],
            limitation_notice: backupNotice,
            device_writes_executed: 0,
          } satisfies VaultBackupResultDto;
        },
        verify_local_backup_manifest: () =>
          verifyShouldPass
            ? ({
                verified: true,
                manifest: null,
                file_count: 2,
                total_bytes: 6144,
                message: 'Vault SHA-256 manifest verified (2 file(s), 6144 bytes).',
                limitation_notice: backupNotice,
              } satisfies VaultBackupVerifyDto)
            : ({
                verified: false,
                manifest: null,
                file_count: 0,
                total_bytes: 0,
                message: 'Vault verification failed (fail-closed): integrity check failed for media_item_0001',
                limitation_notice: backupNotice,
              } satisfies VaultBackupVerifyDto),
        restore_device_media_from_vault: (args) => {
          expect(args?.backupRootDir).toBe('/tmp/rompilot-vault-test');
          expect(args?.targetSerial).toBe('USBVAULT01');
          return {
            restored_files_count: 2,
            limitation_notice: backupNotice,
            note: 'Verified SHA-256 readback on /sdcard/ for 2 shared media file(s).',
          } satisfies VaultRestoreResultDto;
        },
      });

    // Part A: real_flash_enabled === false (default/Nightly build)
    installHandlers();
    const { unmount } = render(<App />);
    fireEvent.click(screen.getByRole('tab', { name: 'Verdict' }));
    const verdictPanel = document.getElementById('panel-verdict')!;

    expect(within(verdictPanel).getByText(backupNotice)).toBeInTheDocument();
    expect(
      within(verdictPanel).getByText(/Rule R2: Device writes are disabled in default and Nightly builds/i),
    ).toBeInTheDocument();
    const disabledRestoreBtn = within(verdictPanel).getByRole('button', {
      name: 'Restore Verified Backup to Phone',
    });
    expect(disabledRestoreBtn).toBeDisabled();

    fireEvent.change(within(verdictPanel).getByLabelText('Local Backup Root Directory (absolute path)'), {
      target: { value: '/tmp/rompilot-vault-test' },
    });
    fireEvent.change(within(verdictPanel).getByLabelText('Target ADB Serial (optional)'), {
      target: { value: 'USBVAULT01' },
    });
    fireEvent.click(within(verdictPanel).getByLabelText('/sdcard/Pictures'));

    fireEvent.click(
      within(verdictPanel).getByRole('button', { name: 'Back Up Device Media (Read-Only Pull)' }),
    );
    expect(
      await within(verdictPanel).findByText(
        /Verified manifest written: 2 file\(s\), .* 0 device writes executed, app data included: false\./i,
      ),
    ).toBeInTheDocument();
    expect(within(verdictPanel).getByText('media_item_0001')).toBeInTheDocument();
    expect(
      within(verdictPanel).getByText('Folders not present on device (skipped cleanly): Documents'),
    ).toBeInTheDocument();

    fireEvent.click(
      within(verdictPanel).getByRole('button', { name: 'Verify Backup Manifest (SHA-256)' }),
    );
    expect(
      await within(verdictPanel).findByText('Vault SHA-256 manifest verified (2 file(s), 6144 bytes).'),
    ).toBeInTheDocument();

    verifyShouldPass = false;
    fireEvent.click(
      within(verdictPanel).getByRole('button', { name: 'Verify Backup Manifest (SHA-256)' }),
    );
    expect(
      await within(verdictPanel).findByText(/Vault verification failed \(fail-closed\):/i),
    ).toBeInTheDocument();

    unmount();

    // Part B: real_flash_enabled === true (test-flash build)
    realFlash = true;
    installHandlers();
    render(<App />);
    fireEvent.click(screen.getByRole('tab', { name: 'Verdict' }));
    const flashPanel = document.getElementById('panel-verdict')!;

    await waitFor(() => {
      expect(
        within(flashPanel).getByLabelText(/Confirm pushing SHA-256 verified media files back to \/sdcard\//i),
      ).toBeInTheDocument();
    });

    fireEvent.change(within(flashPanel).getByLabelText('Local Backup Root Directory (absolute path)'), {
      target: { value: '/tmp/rompilot-vault-test' },
    });
    fireEvent.change(within(flashPanel).getByLabelText('Target ADB Serial (optional)'), {
      target: { value: 'USBVAULT01' },
    });

    const gatedRestoreBtn = within(flashPanel).getByRole('button', {
      name: 'Restore Verified Backup to Phone',
    });
    expect(gatedRestoreBtn).toBeDisabled();

    fireEvent.click(
      within(flashPanel).getByLabelText(/Confirm pushing SHA-256 verified media files back to \/sdcard\//i),
    );
    expect(gatedRestoreBtn).toBeEnabled();
    fireEvent.click(gatedRestoreBtn);

    expect(
      await within(flashPanel).findByText(/Restored 2 verified media file\(s\) to \/sdcard\//i),
    ).toBeInTheDocument();
  });

  it('supports deterministic browser-preview fallback for v0.4 plan rehearsal and Vault media backup/verify without Tauri runtime', async () => {
    render(<App />);
    fireEvent.click(getDeveloperModeCheckbox());
    fireEvent.click(screen.getByRole('tab', { name: 'Advanced' }));
    fireEvent.click(screen.getByRole('button', { name: 'Simulator (crates/sim)' }));
    fireEvent.click(screen.getByRole('tab', { name: 'Phone' }));
    fireEvent.click(screen.getByRole('button', { name: 'Run Simulator Scout Scan' }));
    await screen.findAllByText(/RomPilot Sim Phone.*sim-device/i);

    fireEvent.click(screen.getByRole('tab', { name: 'Verdict' }));
    const verdictPanel = document.getElementById('panel-verdict')!;

    fireEvent.change(within(verdictPanel).getByLabelText('Stock Restore SHA-256 (64-char hex, S4)'), {
      target: { value: 'b'.repeat(64) },
    });
    fireEvent.change(within(verdictPanel).getByLabelText('ROM Archive SHA-256 (64-char hex, S3)'), {
      target: { value: 'a'.repeat(64) },
    });
    fireEvent.click(within(verdictPanel).getByLabelText(/I understand that unlocking the bootloader/i));
    fireEvent.click(within(verdictPanel).getByRole('button', { name: 'Rehearse Flash Plan (0 Writes)' }));

    expect(
      await within(verdictPanel).findByText(/Ordered Plan Steps \(5\)/i),
    ).toBeInTheDocument();
    expect(
      within(verdictPanel).getByText(/Browser Preview.*live Ed25519 signature verification/i),
    ).toBeInTheDocument();

    fireEvent.change(within(verdictPanel).getByLabelText('Local Backup Root Directory (absolute path)'), {
      target: { value: '/tmp/preview-vault' },
    });
    fireEvent.click(
      within(verdictPanel).getByRole('button', { name: 'Back Up Device Media (Read-Only Pull)' }),
    );
    expect(await within(verdictPanel).findByText('media_item_0001')).toBeInTheDocument();

    fireEvent.click(
      within(verdictPanel).getByRole('button', { name: 'Verify Backup Manifest (SHA-256)' }),
    );
    expect(
      await within(verdictPanel).findByText(/Browser Preview: sample Vault manifest/i),
    ).toBeInTheDocument();
  });

  it('enforces U1 6-tab outcome IA, theme persistence, Escape dismissal, and sequential wizard ordering', () => {
    window.localStorage.removeItem('rompilot.theme');
    render(<App />);

    const tabs = screen.getAllByRole('tab').map((tab) => tab.textContent?.trim());
    expect(tabs).toEqual(['Phone', 'Verdict', 'Files', 'ROMs', 'Help', 'Advanced']);

    const topbarText = document.querySelector('header.app-topbar')?.textContent ?? '';
    for (const forbidden of ['ADR', 'S12', 'R2', 'mDNS', 'TlsPairing', 'Ed25519', 'fail-closed']) {
      expect(topbarText).not.toContain(forbidden);
    }

    fireEvent.click(screen.getByRole('button', { name: 'Settings' }));
    fireEvent.click(screen.getByRole('button', { name: 'Light' }));
    expect(document.documentElement.dataset.theme).toBe('light');
    expect(window.localStorage.getItem('rompilot.theme')).toBe('light');

    fireEvent.click(screen.getByRole('button', { name: 'Dark' }));
    expect(document.documentElement.dataset.theme).toBe('dark');

    fireEvent.click(screen.getByRole('button', { name: 'Auto' }));
    expect(document.documentElement.dataset.theme).toBe('system');

    fireEvent.click(screen.getByRole('button', { name: 'About & technical status' }));
    expect(screen.getByRole('dialog', { name: /About RomPilot/i })).toBeInTheDocument();
    fireEvent.keyDown(window, { key: 'Escape' });
    expect(screen.queryByRole('dialog', { name: /About RomPilot/i })).not.toBeInTheDocument();
  });

  it('never marks Step 2 done in sequential FirstRunWizard while Android tools remain uninstalled', async () => {
    enableMockTauriRuntime({
      get_platform_tools_status: () => unprovisionedToolsStatus(),
      discover_scout_devices: () => ({
        devices: [
          {
            target: 'USB1',
            display_target: '[REDACTED]',
            state: 'Device',
            product: 'bluejay',
            model: 'Pixel 6a',
            device: 'bluejay',
            transport_mode: 'UsbAdb',
            is_wireless: false,
          },
        ],
        mdns_services: [],
        m_dns_error_or_note: null,
      }),
    });

    render(<App />);
    expect(await screen.findByText('Step 1 of 4')).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: 'Install Android tools' })).toBeInTheDocument();
    expect(screen.queryByText('Step 2 of 4')).not.toBeInTheDocument();
  });
});
