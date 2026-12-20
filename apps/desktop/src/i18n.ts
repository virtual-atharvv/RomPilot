export type UiLocale = 'en' | 'hi' | 'es';

export interface TranslationDictionary {
  appSubtitle: string;
  languageLabel: string;
  languageEnglish: string;
  languageHindi: string;
  languageSpanish: string;
  developerModeToggleLabel: string;
  developerModeOffNotice: string;
  activeModeLabel: string;
  modeSimulator: string;
  modeLive: string;
  liveModeNoticePrefix: string;
  platformToolsHeading: string;
  platformToolsLicenseLabel: string;
  platformToolsInstallButton: string;
  platformToolsInstallingButton: string;
  scoutLimitsHeading: string;
  usbConnectHeading: string;
  usbDebuggingOffReminder: string;
  pairingHeading: string;
  discoveryHeading: string;
  reportHeading: string;
  shareRedactedReportButton: string;
  shareRedactedHideButton: string;
  shareRedactedPreviewHeading: string;
  shareRedactedNotice: string;
  shareRedactedCopyButton: string;
  shareRedactedDownloadButton: string;
  oracleHeading: string;
  vaultHeading: string;
  dropCheckHeading: string;
  dropCheckSubtitle: string;
  dropCheckZonePrompt: string;
  dropCheckFilePathLabel: string;
  dropCheckSourceUrlLabel: string;
  dropCheckExpectedShaLabel: string;
  dropCheckPairedAndroidLabel: string;
  dropCheckRunButton: string;
  dropCheckRunningButton: string;
  dropCheckShareButton: string;
  dropCheckHideShareButton: string;
  dropCheckResetButton: string;
  dropCheckNeedsScanNotice: string;
  sourcesHeading: string;
  sourcesSubtitle: string;
  sourcesRuleNotice: string;
  sourcesCodenameLabel: string;
  sourcesPixelHintLabel: string;
  sourcesSearchButton: string;
  sourcesSearchingButton: string;
  sourcesTelegramHeading: string;
  sourcesTelegramHelp: string;
  sourcesTelegramManifestLabel: string;
  sourcesTelegramVerifyButton: string;
  sourcesMaintainerSignedBy: string;
  sourcesMaintainerNotSafeSuffix: string;
  diagnosticsHeading: string;
  rehearsalHeading: string;
  lifelineHeading: string;
  firstFlightHeading: string;
  fleetHeading: string;
  armorHeading: string;
  vaultBackupNotice: string;
  rehearsalConsent: string;
  lifelineConsent: string;
  firstFlightConsent: string;
  publicBetaHeading: string;
  publicBetaHonestyNotice: string;
  publicBetaRunButton: string;
  publicBetaRunningButton: string;
  incidentPlaybookHeading: string;
  incidentEmergencyRulesNotice: string;
  incidentOptInLabel: string;
  incidentConsentRequiredError: string;
  incidentSeverityLabel: string;
  incidentFamilyLabel: string;
  incidentCodenameLabel: string;
  incidentStepLabel: string;
  incidentSymptomLabel: string;
  incidentBuildButton: string;
  incidentBuildingButton: string;
  incidentDownloadMarkdownButton: string;
  incidentCopyMarkdownButton: string;
  betaPillLedgerStatus: string;
  betaPillLocales: string;
  betaPillPlaybook: string;
  gaHeading: string;
  gaHonestyNotice: string;
  gaRunButton: string;
  gaRunningButton: string;
  gaPillRegistry: string;
  gaPillUpdater: string;
  gaPillGate: string;
  gaUpdaterHeading: string;
  gaUpdaterManifestLabel: string;
  gaUpdaterKeyLabel: string;
  gaUpdaterCheckButton: string;
  gaUpdaterCheckingButton: string;
  gaRegistryCheckButton: string;
  gaRegistryCheckingButton: string;
  navConnectTab: string;
  navSourcesTab: string;
  navDropCheckTab: string;
  navVerifyTab: string;
  navDiagnosticsTab: string;
  navSimulatorTab: string;
  devicePillNone: string;
  toolsPillReady: string;
  toolsPillSetup: string;
  dropCheckModeScanned: string;
  dropCheckModeManual: string;
  dropCheckManualCodenameLabel: string;
  dropCheckManualModelLabel: string;
  dropCheckManualAndroidLabel: string;
  dropCheckManualPatchLabel: string;
  dropCheckManualNotice: string;
  useScannedCodenameButton: string;
  openDropCheckCta: string;
  openSourcesCta: string;
  importReportHeading: string;
  importReportHelp: string;
  importReportJsonLabel: string;
  importReportButton: string;
  importReportFileButton: string;
  copyLabel: string;
  copiedLabel: string;
  navFlashTab: string;
  step5Heading: string;
  step5NightlyDisabledNotice: string;
  step5TestBuildActiveNotice: string;
  step5DryRunButton: string;
  step5StockRestoreButton: string;
  step5GuidedInstallButton: string;
  step5ExpertInstallButton: string;
  step5ProbeFastbootButton: string;
  step5ConsentLabel: string;
  step5ResumeLabel: string;
  publicPageHeading: string;
  publicPageExportButton: string;
  publicPageDownloadButton: string;
  localMetricsHeading: string;
  localMetricsRefreshButton: string;
  localMetricsResetButton: string;
  step5RecoveryGuideTitle: string;
  step5OpenPreflightCta: string;
  step5BlockedL0Notice: string;
  importGetpropHeading: string;
  importGetpropHelp: string;
  importGetpropLabel: string;
  importGetpropButton: string;
  importGetpropFileButton: string;
  dropCheckCompanionHeading: string;
  dropCheckCompanionHelp: string;
  dropCheckCompanionPathLabel: string;
  dropCheckCompanionUrlLabel: string;
  dropCheckCompanionShaLabel: string;
  dropCheckSetCoherent: string;
  dropCheckSetIncoherent: string;
  sourcesTelegramPathAHeading: string;
  sourcesTelegramPathAHelp: string;
  sourcesTelegramPathAButton: string;
  sourcesAuxUseCompanion: string;
  sourcesAuxDownloadCompanion: string;
  step5OperationRestore: string;
  step5OperationGuided: string;
  step5OperationExpert: string;
  step5ExpertPrivacyWarning: string;
  platformToolsShowDetailsButton: string;
  platformToolsHideDetailsButton: string;
  topbarPreAlphaBadge: string;
  topbarProbeBadge: string;
  topbarFlashDisabledBadge: string;
  topbarFlashTestBadge: string;
  workspaceNavLabel: string;
  wizardTitle: string;
  wizardSubtitle: string;
  wizardProgressCount: string;
  wizardStep1Title: string;
  wizardStep1Hint: string;
  wizardStep2Title: string;
  wizardStep2Hint: string;
  wizardStep3Title: string;
  wizardStep3Hint: string;
  wizardStep4Title: string;
  wizardStep4Hint: string;
  wizardStatusDone: string;
  wizardStatusPending: string;
  wizardJumpNextButton: string;
  wizardOpenStepButton: string;
  wizardHideButton: string;
  wizardShowButton: string;
  wizardAllDoneNotice: string;
  platformToolsInstalledBadge: string;
  platformToolsNotInstalledBadge: string;
  platformToolsTestFlashBadge: string;
  platformToolsReleaseKeysLabel: string;
  platformToolsKeysPinned: string;
  platformToolsKeysUnprovisioned: string;
  platformToolsRecheckButton: string;
  platformToolsRefreshStatusButton: string;
  platformToolsTermsLinkPrefix: string;
  platformToolsUnprovisionedSummary: string;
  connectAutoPollPill: string;
  connectScanButton: string;
  connectScanningButton: string;
  connectUsbFastbootButton: string;
  connectInspectingUsbButton: string;
  connectSimScanButton: string;
  connectAdbDevicesHeading: string;
  connectMdnsServicesHeading: string;
  connectEvidenceHeading: string;
  connectWarningsHeading: string;
  connectExportReportHeading: string;
  connectPairQrHeading: string;
  connectGenerateQrButton: string;
  connectPairQrButton: string;
  connectPairCodeHeading: string;
  connectPairCodeButton: string;
  connectFillSimButton: string;
  sourcesFeedsHeading: string;
  dropCheckGuidedAllowed: string;
  dropCheckExpertOnly: string;
  dropCheckRefused: string;
  oracleSectionSubheading: string;
  oracleBundleJsonLabel: string;
  oracleVerifyButton: string;
  oracleVerifyingButton: string;
  vaultVerifySectionHeading: string;
  vaultFilePathLabel: string;
  vaultExpectedShaLabel: string;
  vaultVerifyButton: string;
  updaterHttpsUrlLabel: string;
  updaterFetchUrlButton: string;
  updaterFetchingUrlButton: string;
  updaterPlanVerifiedNotice: string;
  updaterConfirmDownloadLabel: string;
  updaterStageButton: string;
  updaterStagingButton: string;
  updaterStagedReadyNotice: string;
  updaterConfirmInstallLabel: string;
  updaterLaunchButton: string;
  updaterLaunchingButton: string;
  updaterActiveFlashBlockedNotice: string;
  diagBundleHeading: string;
  diagBundleDescription: string;
  diagOptInLabel: string;
  diagOptInConsentRequired: string;
  diagPreviewButton: string;
  diagBuildingButton: string;
  diagDownloadJsonButton: string;
  diagDownloadMarkdownButton: string;
  diagCopyButton: string;
  diagTabJson: string;
  diagTabMarkdown: string;
  diagOfflineOnlyPill: string;
  incidentPrefillButton: string;
  incidentPrefillingButton: string;
  incidentPrefilledStatus: string;
  incidentPrefillNoneStatus: string;
  incidentPrevFirmwareLabel: string;
  incidentPrevFirmwarePlaceholder: string;
  incidentDeviceStateLabel: string;
  incidentJournalPreviewHeading: string;
  incidentJournalEmpty: string;
  step5LaneContextHeading: string;
  step5IdentityConfigHeading: string;
  step5TargetConsentHeading: string;
  step5PreflightVerdictHeading: string;
  step5DryRunPlanHeading: string;
  step5CommandReasonLabel: string;
  step5JournalHeading: string;
  step5DownloadJournalButton: string;
  step5CopyGuideButton: string;
  step5DownloadGuideButton: string;
  step5UnlockMethodLabel: string;
  step5UnlockMethodStandard: string;
  step5UnlockMethodOem: string;
  step5UnlockMethodMotorola: string;
  step5UnlockMethodXiaomi: string;
  fleetSuiteFourButton: string;
}

export const TRANSLATIONS: Record<UiLocale, TranslationDictionary> = {
  en: {
    appSubtitle:
      'v0.0.1 Preview — Read-Only Phone Scout (USB Cable & Wi-Fi ADB Discovery, Fastboot Probe & SHA-256 Checks)',
    languageLabel: 'Language / भाषा:',
    languageEnglish: 'English',
    languageHindi: 'हिन्दी',
    languageSpanish: 'Español',
    developerModeToggleLabel: 'Developer Mode (Simulator Only — OFF by default)',
    developerModeOffNotice:
      'Safe End-User Flow: read-only Scout discovery, offline signed-bundle checks, and artifact SHA-256 verification only. Real-phone bootloader unlock, backup restore, and flashing are NOT implemented yet.',
    activeModeLabel: 'Active Transport:',
    modeSimulator: 'Simulator (crates/sim)',
    modeLive: 'Live USB Cable / Wi-Fi ADB (Read-Only)',
    liveModeNoticePrefix:
      'Live Read-Only Mode active: USB cable and Wi-Fi devices are polled every 2 seconds via resolved platform-tools (no adb tcpip, no silent drivers). Scans always target one device with -s.',
    platformToolsHeading: 'Google Android SDK Platform-Tools (r37.0.3)',
    platformToolsLicenseLabel:
      'I accept Google’s Android SDK License terms (https://developer.android.com/studio/terms) for downloading adb & fastboot.',
    platformToolsInstallButton: 'Download & Verify Google Platform-Tools (r37.0.3)',
    platformToolsInstallingButton: 'Downloading & Verifying SHA-256...',
    scoutLimitsHeading: 'Read-Only Capabilities & Honest Scope',
    usbConnectHeading: 'Option 1: Connect with a USB Cable (Works on Android < 11 & Needed for Flashing)',
    usbDebuggingOffReminder:
      'Session hygiene: when your session ends, remember to turn USB debugging off in Developer options on your phone.',
    pairingHeading: 'Option 2: Connect over Wi-Fi (Android 11+ QR & Pairing Code)',
    discoveryHeading: 'Live Device Polling (Every 2s), Read-Only Scan & USB Bootloader',
    reportHeading: 'Redacted Scout Report & Offline Exports',
    shareRedactedReportButton: 'Share Redacted Report',
    shareRedactedHideButton: 'Hide Share Preview',
    shareRedactedPreviewHeading: 'Shareable Redacted Report Preview',
    shareRedactedNotice:
      'Preview before sharing: hardware serials, IMEIs, MACs, LAN IPv4/IPv6 endpoints, and OS home directories are scrubbed cleanly.',
    shareRedactedCopyButton: 'Copy Shareable Report',
    shareRedactedDownloadButton: 'Download Shareable (.md)',
    oracleHeading: 'Compatibility Verdict & Local Artifact / Update Verification',
    vaultHeading: 'Local Artifact SHA-256 Check & Honest Backup Scope',
    dropCheckHeading: 'Drop & Check — Offline ROM / Image Compatibility Check (Step 3)',
    dropCheckSubtitle:
      'Drop or choose a local OTA .zip, fastboot .zip, legacy recovery .zip, bare .img, or add-on package. RomPilot hashes and inspects a private staged copy without flashing or executing scripts.',
    dropCheckZonePrompt:
      'Drag a ROM, fastboot, recovery, or image file onto this window — or enter its local path below:',
    dropCheckFilePathLabel: 'Local ROM / .img / Add-on File Path',
    dropCheckSourceUrlLabel: 'Optional Official HTTPS Source URL (for L2 verification)',
    dropCheckExpectedShaLabel: 'Optional Official Expected SHA-256 (64 hex chars)',
    dropCheckPairedAndroidLabel: 'Optional Paired ROM Android Version (for GApps / Add-ons)',
    dropCheckRunButton: 'Stage & Inspect Local File (Read-Only)',
    dropCheckRunningButton: 'Staging & Inspecting File...',
    dropCheckShareButton: 'Share Redacted Check Report',
    dropCheckHideShareButton: 'Hide Redacted Check Report',
    dropCheckResetButton: 'Clear Check Result',
    dropCheckNeedsScanNotice:
      'Scan your phone above first so RomPilot can match this artifact against your real codename, model, ABI, and security patch.',
    sourcesHeading: 'Official ROM Sources & Maintainer Manifests (Step 4)',
    sourcesSubtitle:
      'Connectors only discover official HTTPS builds (LineageOS, crDroid, /e/OS, GrapheneOS/CalyxOS links) with TTL caching. Step 3 Drop & Check always decides file trust.',
    sourcesRuleNotice:
      'HTTPS allowlisted hosts only; failing feeds always show as Unavailable (never "no ROM"); Telegram scraping (t.me/s/) is forbidden.',
    sourcesCodenameLabel: 'Source Lookup Codename',
    sourcesPixelHintLabel: 'Include Google Pixel official installer links (GrapheneOS / CalyxOS)',
    sourcesSearchButton: 'Search Official ROM Sources',
    sourcesSearchingButton: 'Querying Official Sources...',
    sourcesTelegramHeading: 'Telegram Community Paths (A: Manual Drop · B: Signed rompilot.json)',
    sourcesTelegramHelp:
      'Path A: Download files in your own Telegram app and drop them into Step 3 below. Path B: Verify an opt-in maintainer-signed rompilot.json manifest against pinned publisher keys. Path C (user client) is disabled.',
    sourcesTelegramManifestLabel: 'Signed Maintainer Manifest JSON (rompilot.json)',
    sourcesTelegramVerifyButton: 'Verify Signed Maintainer Manifest',
    sourcesMaintainerSignedBy: 'Signed by',
    sourcesMaintainerNotSafeSuffix: 'NOT vouched safe',
    diagnosticsHeading: 'Opt-In Offline Diagnostics & Incident Triage (OFF by Default)',
    rehearsalHeading: 'Simulator Only — Rehearsal Planner, Journal & Fault Injection',
    lifelineHeading: 'Simulator Only — USB Stock Restore (Not Implemented on Hardware)',
    firstFlightHeading: 'Simulator Only — Guided Unlock & ROM Install (Not Implemented on Hardware)',
    fleetHeading: 'Simulator Only — Multi-Family Device Recipes & Gates',
    armorHeading: 'Simulator Only — Threat Model & Security Gate Harness',
    vaultBackupNotice:
      'Media and shared files only (/sdcard/DCIM, Pictures, Documents, Download). Android app data, system settings, accounts, and keystore secrets are NOT backed up. Bootloader unlocking erases all data on the phone.',
    rehearsalConsent:
      'I understand that unlocking the bootloader and flashing a custom ROM erases all apps, settings, and user files on this phone, and that RomPilot backs up media/shared files only.',
    lifelineConsent:
      'I understand that restoring factory stock images over USB overwrites device partitions and erases user data; bootloader lock remains unlocked (S7) and no non-media app data is backed up.',
    firstFlightConsent:
      'I understand that unlocking the bootloader and installing LineageOS erases all apps and user files on this reference phone; verified stock restore images (S4) are on disk for automatic rollback.',
    publicBetaHeading: 'Simulator Only — Public Beta Ledger (100 Simulated Runs)',
    publicBetaHonestyNotice:
      'Simulation harness only: 0 real physical beta installs have been executed. Production beta remains gated behind Step 2 hardware exit checks.',
    publicBetaRunButton: 'Run 100-Install Beta Success-Rate Simulation',
    publicBetaRunningButton: 'Running 100 Beta Runs...',
    incidentPlaybookHeading: 'Incident Response Playbook & Scrubbed Triage (OFF by Default)',
    incidentEmergencyRulesNotice:
      'P0 Emergency Rules: (1) STOP ad-hoc writes immediately. (2) NEVER relock the bootloader (Invariant S7). (3) Recover strictly via your verified stock image on disk (Invariant S4) or official vendor rescue guide.',
    incidentOptInLabel:
      'I opt in to build an offline, privacy-scrubbed incident triage report (never auto-uploaded)',
    incidentConsentRequiredError:
      'Incident report opt-in is OFF by default. Enable explicit consent above before building a scrubbed triage draft.',
    incidentSeverityLabel: 'Incident Severity',
    incidentFamilyLabel: 'Device Family',
    incidentCodenameLabel: 'Device Codename',
    incidentStepLabel: 'Failing Step ID',
    incidentSymptomLabel: 'Observed Symptom (paths, IPs & custom tokens are scrubbed)',
    incidentBuildButton: 'Build Scrubbed Incident Report',
    incidentBuildingButton: 'Building Triage Report...',
    incidentDownloadMarkdownButton: 'Download Incident Playbook Markdown',
    incidentCopyMarkdownButton: 'Copy Incident Playbook Markdown',
    betaPillLedgerStatus: 'Real Beta Opt-In Units: 0 (Sim 100 Ready)',
    betaPillLocales: 'UI Locales: English + हिन्दी + Español',
    betaPillPlaybook: 'Incident Playbook: S7 & P0 Freeze Active',
    gaHeading: 'Simulator Only — GA Readiness & Exit Gate Suite',
    gaHonestyNotice:
      'Simulation harness only. Production releases remain blocked until real hardware exit gates, offline owner signing keys, and independent external security review are completed.',
    gaRunButton: 'Run Simulator GA Readiness Suite',
    gaRunningButton: 'Running Simulator GA Suite...',
    gaPillRegistry: 'Registry Format: 1.0.0 Schema',
    gaPillUpdater: 'Auto-Update: Ed25519 + SemVer Monotonic',
    gaPillGate: 'Gate Status: Hardware & Keys Pending',
    gaUpdaterHeading: 'Offline Signed Auto-Update & Registry Bundle Verifier (Pinned Keys)',
    gaUpdaterManifestLabel: 'Signed Update Manifest JSON (rompilot.update.v1) or Registry Bundle JSON',
    gaUpdaterKeyLabel: 'Optional Dev-Override Ed25519 Key (64 hex chars; rejected in release)',
    gaUpdaterCheckButton: 'Verify Signed Update Manifest',
    gaUpdaterCheckingButton: 'Verifying Update Manifest...',
    gaRegistryCheckButton: 'Check Registry 1.0.0 Compatibility',
    gaRegistryCheckingButton: 'Checking Registry Compatibility...',
    navConnectTab: '1. Connect & Scan',
    navSourcesTab: '2. ROM Sources',
    navDropCheckTab: '3. Drop & Check',
    navVerifyTab: '4. Trust & Verify',
    navDiagnosticsTab: '5. Support & Logs',
    navSimulatorTab: 'Simulator (Dev)',
    devicePillNone: 'No Device Scanned',
    toolsPillReady: 'Platform-Tools Ready',
    toolsPillSetup: 'Setup Platform-Tools',
    dropCheckModeScanned: 'Scanned Phone Target',
    dropCheckModeManual: 'Offline Target (No Phone Attached)',
    dropCheckManualCodenameLabel: 'Target Codename (required for offline check)',
    dropCheckManualModelLabel: 'Target Model (optional)',
    dropCheckManualAndroidLabel: 'Current Android Version (optional)',
    dropCheckManualPatchLabel: 'Current Security Patch (optional)',
    dropCheckManualNotice:
      'Offline Target Mode: checking compatibility metadata only against a manually entered codename. Connect and scan your physical phone before relying on device state or future Step 5 installs.',
    useScannedCodenameButton: 'Use Scanned Codename',
    openDropCheckCta: 'Inspect a ROM in Drop & Check',
    openSourcesCta: 'Browse Official ROM Sources',
    importReportHeading: 'Option 3: Import On-Device Android Scout Report (CanIFlash / JSON)',
    importReportHelp:
      'Paste or load either raw rompilot.scout.v1 JSON or the full "Copy / Share redacted report" output from CanIFlash (human summary + ```json``` block) to browse ROM Sources or run Drop & Check without USB debugging.',
    importReportJsonLabel: 'Android Scout Report JSON (rompilot.scout.v1 / CanIFlash Share)',
    importReportButton: 'Import Scout Report',
    importReportFileButton: 'Load .json / .md File',
    copyLabel: 'Copy',
    copiedLabel: 'Copied',
    navFlashTab: '6. Device Flash',
    step5Heading: 'Step 5: Guided First Flash & Lifeline Stock Restore (test-flash Build Only)',
    step5NightlyDisabledNotice:
      'Writes Disabled (Nightly Safe): Live unlock, restore, and flash IPC commands are compiled out of default/Nightly builds. Use --features test-flash strictly in a test build after hardware gates.',
    step5TestBuildActiveNotice:
      'Test Build (test-flash Active): Every write still enforces all 8 preflight checks, verified SHA-256 stock on disk (S4), S12 consent, active wake guard, and atomic execution journals.',
    step5DryRunButton: 'Run 8-Check Dry-Run Preflight (Zero Writes)',
    step5StockRestoreButton: 'Execute Stock Recovery (Lifeline)',
    step5GuidedInstallButton: 'Execute Guided ROM Install (L2/L3)',
    step5ExpertInstallButton: 'Execute Expert Lane (L1)',
    step5ProbeFastbootButton: 'Probe Attached USB Fastboot State',
    step5ConsentLabel:
      'I understand unlocking, restoring stock, or flashing custom partitions erases all data on this phone (S12).',
    step5ResumeLabel: 'Resume last interrupted session journal (safe checkpoints only)',
    publicPageHeading: 'Public Codename Readiness Page (Offline & Redacted)',
    publicPageExportButton: 'Generate Public Device Page (.md)',
    publicPageDownloadButton: 'Download Device Page (.md)',
    localMetricsHeading: 'Local Check & Refusal Metrics (06_STARTUP_PLAN — Strict Offline)',
    localMetricsRefreshButton: 'Refresh Local Counters',
    localMetricsResetButton: 'Reset Local Counters',
    step5RecoveryGuideTitle: 'Second-Person Emergency Stock Recovery Field Guide (EN / हिन्दी / ES)',
    step5OpenPreflightCta: 'Open Step 5 Flash Preflight',
    step5BlockedL0Notice:
      'Refused (L0): Step 5 Flash Preflight stays locked for an L0 file (no override allowed).',
    importGetpropHeading: 'Option 4: Paste Raw adb shell getprop Dump (Offline Text Redactor)',
    importGetpropHelp:
      'Paste or load a plain adb shell getprop text dump from any phone. RomPilot extracts the read-only device profile locally and strips serials, IMEI, MACs, and build IDs (does not invent unlock or battery state).',
    importGetpropLabel: 'Raw adb shell getprop Text Dump',
    importGetpropButton: 'Scrub & Import getprop Dump',
    importGetpropFileButton: 'Load .txt / .log Dump',
    dropCheckCompanionHeading: 'Optional Companion Add-On / Recovery Set Check (Coherency)',
    dropCheckCompanionHelp:
      'Inspect an add-on zip (GApps, Magisk, firmware, kernel) or recovery image alongside the primary ROM. The whole set must be coherent before opening Step 5.',
    dropCheckCompanionPathLabel: 'Companion Add-On / Recovery File Path (Optional)',
    dropCheckCompanionUrlLabel: 'Companion Official Source URL (Optional)',
    dropCheckCompanionShaLabel: 'Companion Official SHA-256 (Optional)',
    dropCheckSetCoherent:
      'Whole Set Coherent: Primary package and companion add-on/recovery pass set checks for this device.',
    dropCheckSetIncoherent:
      'Set Blocked (L0): Companion add-on or recovery was refused for this phone/ROM pair. Replace it before Step 5.',
    sourcesTelegramPathAHeading: 'Path A: Drop Local Telegram File (Zero Scraping, Never Trust Claims)',
    sourcesTelegramPathAHelp:
      'Downloaded a ROM or recovery build from your own Telegram app? Drop it directly into Step 3 Drop & Check. A channel post is never a trust signal — unpinned community files remain L1 at most.',
    sourcesTelegramPathAButton: 'Drop Local Telegram File in Step 3',
    sourcesAuxUseCompanion: 'Set as Companion Hash',
    sourcesAuxDownloadCompanion: 'Stage Companion',
    step5OperationRestore: 'Restore to Stock (Lifeline 5x)',
    step5OperationGuided: 'Guided Custom ROM (L2/L3)',
    step5OperationExpert: 'Expert Lane (L1 Fits Only)',
    step5ExpertPrivacyWarning:
      'Privacy & Full-Access Warning (L1): An unverified custom ROM has full access to everything on this phone (photos, messages, accounts, and keys). Proceed in Expert Lane ONLY with an already-unlocked bootloader, verified S4 stock restore on disk, and typed confirmation.',
    platformToolsShowDetailsButton: 'Show Paths & SHA-256',
    platformToolsHideDetailsButton: 'Hide Paths',
    topbarPreAlphaBadge: 'v0.0.1 Preview',
    topbarProbeBadge: 'Read-Only USB / Wi-Fi ADB & Fastboot Probe',
    topbarFlashDisabledBadge: 'Flashing Not Implemented Yet',
    topbarFlashTestBadge: 'Test Flash Build (test-flash)',
    workspaceNavLabel: 'RomPilot Workspace Navigation',
    wizardTitle: 'First-Run Guided Check',
    wizardSubtitle:
      'Follow these 4 safe read-only checkpoints in order, or jump straight to any tab below.',
    wizardProgressCount: 'Step {done} of {total} completed',
    wizardStep1Title: '1. Platform-Tools Licence',
    wizardStep1Hint: 'Accept Android SDK Terms to stage verified adb and fastboot.',
    wizardStep2Title: '2. Connect Phone',
    wizardStep2Hint: 'Attach via USB cable, Wi-Fi ADB pairing, or CanIFlash report.',
    wizardStep3Title: '3. Read-Only Scan',
    wizardStep3Hint: 'Capture redacted codename, patch, and bootloader state.',
    wizardStep4Title: '4. Compatibility Verdict',
    wizardStep4Hint: 'Verify signed registry bundle and inspect your ROM SHA-256.',
    wizardStatusDone: 'Done',
    wizardStatusPending: 'Next',
    wizardJumpNextButton: 'Jump to Next Step',
    wizardOpenStepButton: 'Go to Step {step}',
    wizardHideButton: 'Hide Guided Strip',
    wizardShowButton: 'Show Guided Setup ({done}/{total})',
    wizardAllDoneNotice:
      'All 4 first-run readiness checks passed. Proceed safely to Drop & Check or Step 5 Preflight.',
    platformToolsInstalledBadge: 'Platform-Tools ({revision}): Installed & Verified',
    platformToolsNotInstalledBadge: 'Platform-Tools ({revision}): Not Installed',
    platformToolsTestFlashBadge: 'Test Build (test-flash Active)',
    platformToolsReleaseKeysLabel: 'Release Keys:',
    platformToolsKeysPinned: 'Pinned',
    platformToolsKeysUnprovisioned: 'Unprovisioned (Fail-Closed)',
    platformToolsRecheckButton: 'Re-check Local Platform-Tools',
    platformToolsRefreshStatusButton: 'Refresh Status',
    platformToolsTermsLinkPrefix: 'Review Google Android SDK Terms',
    platformToolsUnprovisionedSummary:
      'Production signing keys not yet provisioned (bundle evaluation stays fail-closed)',
    connectAutoPollPill: '2s Auto-Poll',
    connectScanButton: 'Scan Selected Device',
    connectScanningButton: 'Scanning…',
    connectUsbFastbootButton: 'Inspect USB Bootloader (Read-Only)',
    connectInspectingUsbButton: 'Inspecting USB…',
    connectSimScanButton: 'Run Simulator Scout Scan',
    connectAdbDevicesHeading: 'ADB Devices ({count})',
    connectMdnsServicesHeading: 'mDNS Services ({count})',
    connectEvidenceHeading: 'Verdict Evidence ({count})',
    connectWarningsHeading: 'Warnings ({count})',
    connectExportReportHeading: 'Export Report',
    connectPairQrHeading: 'Pair by QR Code',
    connectGenerateQrButton: 'Generate Pairing QR',
    connectPairQrButton: 'Find & Pair QR Phone',
    connectPairCodeHeading: 'Pair with 6-Digit Code',
    connectPairCodeButton: 'Pair with Code',
    connectFillSimButton: 'Fill Simulator Defaults',
    sourcesFeedsHeading: 'Official Discovery Feeds (1–4)',
    dropCheckGuidedAllowed: 'Guided Lane Allowed (Step 5+)',
    dropCheckExpertOnly: 'Expert Lane Only (Unlocked + Stock Required)',
    dropCheckRefused: 'Refused — No Override',
    oracleSectionSubheading: 'Signed Registry Bundle Compatibility Check',
    oracleBundleJsonLabel: 'Signed Registry Bundle JSON',
    oracleVerifyButton: 'Evaluate Scanned Device',
    oracleVerifyingButton: 'Verifying…',
    vaultVerifySectionHeading: 'Verify Local ROM / Stock Restore SHA-256',
    vaultFilePathLabel: 'Local Artifact Path',
    vaultExpectedShaLabel: 'Expected Signed SHA-256 (64-char hex)',
    vaultVerifyButton: 'Verify Artifact SHA-256',
    updaterHttpsUrlLabel:
      'Allowlisted HTTPS Update Manifest URL (github.com / objects.githubusercontent.com)',
    updaterFetchUrlButton: 'Fetch & Verify Update URL',
    updaterFetchingUrlButton: 'Fetching HTTPS Manifest...',
    updaterPlanVerifiedNotice:
      'Verified Update Plan: v{version} ({channel}, key {keyId}, trust tier {trustTier}) — artifact {filename} ({size}), explicit confirmation {confirmState}.',
    updaterConfirmDownloadLabel:
      'I confirm downloading and SHA-256 verifying {filename} (v{version}) into private app storage.',
    updaterStageButton: 'Stage Verified Installer',
    updaterStagingButton: 'Downloading & Verifying Installer...',
    updaterStagedReadyNotice:
      'Staged Verified Installer: {filename} (v{version}, {size}, SHA-256 {sha256}, resumed {resumed} bytes). Ready for consented launch.',
    updaterConfirmInstallLabel:
      'I have closed any phone tasks and want to launch verified OS installer {filename}.',
    updaterLaunchButton: 'Launch Staged Installer',
    updaterLaunchingButton: 'Handing Off to OS Installer...',
    updaterActiveFlashBlockedNotice:
      'Updater blocked: a device flash or stock recovery operation is currently in progress (ADR 0013 / D-013). Wait until Step 5 finishes before checking, staging, or launching app updates.',
    diagBundleHeading: 'Offline Opt-In Diagnostics Bundle (OFF by Default)',
    diagBundleDescription:
      'Disabled by default and strictly offline (never uploaded automatically). Scrubs serials, IMEIs, MACs, IPs, unlock keys, passcodes, and OS user paths before preview or manual export.',
    diagOptInLabel: 'I opt in to generate an offline redacted diagnostics bundle (no auto-upload)',
    diagOptInConsentRequired:
      'Opt-in consent is OFF by default. Enable explicit consent above before generating an offline diagnostics bundle.',
    diagPreviewButton: 'Preview Opt-In Diagnostics Bundle',
    diagBuildingButton: 'Building Bundle...',
    diagDownloadJsonButton: 'Download Diagnostics JSON',
    diagDownloadMarkdownButton: 'Download Diagnostics Markdown',
    diagCopyButton: 'Copy Diagnostics',
    diagTabJson: 'Diagnostics JSON',
    diagTabMarkdown: 'Diagnostics Markdown',
    diagOfflineOnlyPill: 'offline_only: {value}',
    incidentPrefillButton: 'Report a problem (Flash Failure Bundle)',
    incidentPrefillingButton: 'Reading Local Step 5 Context...',
    incidentPrefilledStatus:
      'Prefilled failure context from {source} (privacy-scrubbed, zero PII).',
    incidentPrefillNoneStatus:
      'No local Step 5 journal found; prefilled from active scanned phone context.',
    incidentPrevFirmwareLabel: 'Previous Firmware / Stock Build Version',
    incidentPrevFirmwarePlaceholder: 'e.g., TQ3A.230901.001 or HyperOS 1.0.5',
    incidentDeviceStateLabel: 'Phone Connection State',
    incidentJournalPreviewHeading: 'Attached Redacted Step 5 Journal Checkpoints ({count})',
    incidentJournalEmpty: 'No local Step 5 journal checkpoints attached yet.',
    step5LaneContextHeading: 'Operation Lane & Live Preflight Context',
    step5IdentityConfigHeading: 'Device Identity, Stock S4 & Unlock Configuration',
    step5TargetConsentHeading: 'Custom ROM Target, Consent & Expert L1 Guards',
    step5PreflightVerdictHeading: 'Step 5 Eight-Item Preflight Verdict',
    step5DryRunPlanHeading: 'Dry-Run Ordered Command Plan',
    step5CommandReasonLabel: 'Why:',
    step5JournalHeading: 'Redacted Step 5 Execution Journal',
    step5DownloadJournalButton: 'Download Journal (.json)',
    step5CopyGuideButton: 'Copy Recovery Guide',
    step5DownloadGuideButton: 'Download Recovery Guide (.md)',
    step5UnlockMethodLabel: 'Unlock Method',
    step5UnlockMethodStandard: 'Standard (fastboot flashing unlock)',
    step5UnlockMethodOem: 'Legacy / Global OEM (fastboot oem unlock)',
    step5UnlockMethodMotorola: 'Motorola OEM Unlock Key',
    step5UnlockMethodXiaomi: 'Xiaomi Community Approval + Mi Unlock',
    fleetSuiteFourButton: 'Run Full 4-Family Fleet Suite',
  },
  hi: {
    appSubtitle:
      'v0.0.1 प्रीव्यू — रीड-ऑनली फ़ोन स्काउट (USB केबल व Wi-Fi ADB जांच, फ़ास्टबूट प्रोब और SHA-256 सत्यापन)',
    languageLabel: 'Language / भाषा:',
    languageEnglish: 'English',
    languageHindi: 'हिन्दी',
    languageSpanish: 'Español',
    developerModeToggleLabel: 'डेवलपर मोड (केवल सिम्युलेटर — डिफ़ॉल्ट बंद)',
    developerModeOffNotice:
      'सुरक्षित सामान्य उपयोग: केवल रीड-ऑनली स्काउट जांच, ऑफ़लाइन हस्ताक्षरित बंडल सत्यापन और फ़ाइल SHA-256 जांच सक्रिय हैं। वास्तविक फ़ोन पर अनलॉक, रिस्टोर या फ़्लैशिंग अभी लागू नहीं है।',
    activeModeLabel: 'सक्रिय मोड:',
    modeSimulator: 'सिम्युलेटर (crates/sim)',
    modeLive: 'लाइव USB केबल / Wi-Fi ADB (रीड-ऑनली)',
    liveModeNoticePrefix:
      'लाइव रीड-ऑनली मोड सक्रिय है: Connect स्क्रीन खुले रहने पर हर 2 सेकंड में adb devices -l जांचा जाता है (कोई adb tcpip नहीं, कोई मौन ड्राइवर इंस्टॉल नहीं)। सभी स्कैन -s के साथ एक ही डिवाइस पर चलते हैं।',
    platformToolsHeading: 'Google Android SDK Platform-Tools (r37.0.3)',
    platformToolsLicenseLabel:
      'मैं adb और fastboot डाउनलोड करने के लिए Google की Android SDK लाइसेंस शर्तों (https://developer.android.com/studio/terms) को स्वीकार करता/करती हूँ।',
    platformToolsInstallButton: 'Google Platform-Tools (r37.0.3) डाउनलोड व सत्यापित करें',
    platformToolsInstallingButton: 'डाउनलोड व SHA-256 जांच जारी...',
    scoutLimitsHeading: 'रीड-ऑनली क्षमताएँ और स्पष्ट सीमाएँ',
    usbConnectHeading: 'विकल्प 1: USB केबल से जोड़ें (Android 11 से पहले के फ़ोन पर ज़रूरी और फ़्लैशिंग के लिए आवश्यक)',
    usbDebuggingOffReminder:
      'सत्र स्वच्छता: सत्र समाप्त होने पर फ़ोन की Developer options में जाकर USB debugging बंद कर दें।',
    pairingHeading: 'विकल्प 2: Wi-Fi से जोड़ें (Android 11+ QR और पेयरिंग कोड)',
    discoveryHeading: 'लाइव डिवाइस पोलिंग (हर 2 सेकंड), रीड-ऑनली स्कैन व USB फ़ास्टबूट',
    reportHeading: 'गोपनीयता-शोधित स्काउट रिपोर्ट व ऑफ़लाइन निर्यात',
    shareRedactedReportButton: 'शोधित रिपोर्ट साझा करें',
    shareRedactedHideButton: 'साझा पूर्वावलोकन छिपाएँ',
    shareRedactedPreviewHeading: 'साझा करने योग्य शोधित रिपोर्ट पूर्वावलोकन',
    shareRedactedNotice:
      'साझा करने से पहले जाँच लें: सीरियल, IMEI, MAC, LAN IP और होम फ़ोल्डर पाथ हटाए गए हैं।',
    shareRedactedCopyButton: 'साझा रिपोर्ट कॉपी करें',
    shareRedactedDownloadButton: 'साझा रिपोर्ट (.md) डाउनलोड करें',
    oracleHeading: 'संगतता निर्णय और स्थानीय फ़ाइल / अपडेट सत्यापन',
    vaultHeading: 'स्थानीय फ़ाइल SHA-256 जांच व स्पष्ट बैकअप सीमा',
    dropCheckHeading: 'फ़ाइल जाँचें — ऑफ़लाइन ROM / इमेज संगतता परीक्षण (चरण 3)',
    dropCheckSubtitle:
      'स्थानीय OTA .zip, फ़ास्टबूट .zip, लिगेसी रिकवरी .zip, केवल .img या ऐड-ऑन पैकेज डालें। RomPilot बिना किसी फ़्लैश या स्क्रिप्ट निष्पादन के निजी कॉपी का हैश बनाकर जाँच करता है।',
    dropCheckZonePrompt:
      'इस विंडो पर ROM, फ़ास्टबूट, रिकवरी या .img फ़ाइल खींचकर छोड़ें — या नीचे उसका स्थानीय पाथ दर्ज करें:',
    dropCheckFilePathLabel: 'स्थानीय ROM / .img / ऐड-ऑन फ़ाइल पाथ',
    dropCheckSourceUrlLabel: 'वैकल्पिक आधिकारिक HTTPS स्रोत URL (L2 जाँच के लिए)',
    dropCheckExpectedShaLabel: 'वैकल्पिक आधिकारिक SHA-256 हैश (64 हेक्स वर्ण)',
    dropCheckPairedAndroidLabel: 'वैकल्पिक पेयर्ड ROM Android संस्करण (GApps / ऐड-ऑन हेतु)',
    dropCheckRunButton: 'निजी कॉपी बनाकर फ़ाइल जाँचें (रीड-ऑनली)',
    dropCheckRunningButton: 'फ़ाइल जाँच जारी है...',
    dropCheckShareButton: 'शोधित जाँच रिपोर्ट साझा करें',
    dropCheckHideShareButton: 'शोधित जाँच रिपोर्ट छिपाएँ',
    dropCheckResetButton: 'परिणाम साफ़ करें',
    dropCheckNeedsScanNotice:
      'कृपया पहले ऊपर अपना फ़ोन स्कैन करें ताकि फ़ाइल को सही कोडनेम, मॉडल, ABI और पैच से मिलाया जा सके।',
    sourcesHeading: 'आधिकारिक ROM स्रोत व अनुरक्षक मैनिफ़ेस्ट (चरण 4)',
    sourcesSubtitle:
      'कनेक्टर केवल आधिकारिक HTTPS बिल्ड खोजते हैं (LineageOS, crDroid, /e/OS, GrapheneOS/CalyxOS)। फ़ाइल का भरोसा हमेशा चरण 3 जाँच द्वारा तय होता है।',
    sourcesRuleNotice:
      'केवल अनुमति-सूचीबद्ध HTTPS होस्ट; विफल स्रोत "Unavailable" दिखते हैं ("कोई ROM नहीं" नहीं); Telegram स्क्रैपिंग (t.me/s/) प्रतिबंधित है।',
    sourcesCodenameLabel: 'स्रोत खोज डिवाइस कोडनेम',
    sourcesPixelHintLabel: 'Google Pixel आधिकारिक वेब इंस्टॉलर लिंक दिखाएँ (GrapheneOS / CalyxOS)',
    sourcesSearchButton: 'आधिकारिक ROM स्रोत खोजें',
    sourcesSearchingButton: 'आधिकारिक स्रोत खोजे जा रहे हैं...',
    sourcesTelegramHeading: 'Telegram पथ (A: मैनुअल फ़ाइल ड्रॉप · B: हस्ताक्षरित rompilot.json)',
    sourcesTelegramHelp:
      'पथ A: Telegram से फ़ाइल डाउनलोड कर नीचे चरण 3 में डालें। पथ B: पिन की गई पब्लिशर कुंजी से हस्ताक्षरित rompilot.json सत्यापित करें। पथ C अक्षम है।',
    sourcesTelegramManifestLabel: 'हस्ताक्षरित अनुरक्षक मैनिफ़ेस्ट JSON (rompilot.json)',
    sourcesTelegramVerifyButton: 'हस्ताक्षरित अनुरक्षक मैनिफ़ेस्ट सत्यापित करें',
    sourcesMaintainerSignedBy: 'हस्ताक्षरकर्ता:',
    sourcesMaintainerNotSafeSuffix: 'सुरक्षित होने की गारंटी नहीं',
    diagnosticsHeading: 'ऑप्ट-इन ऑफ़लाइन डायग्नोस्टिक्स व इन्सिडेंट प्लेबुक (डिफ़ॉल्ट बंद)',
    rehearsalHeading: 'केवल सिम्युलेटर — रिहर्सल योजना, जर्नल व फ़ॉल्ट परीक्षण',
    lifelineHeading: 'केवल सिम्युलेटर — USB स्टॉक रिस्टोर (हार्डवेयर पर अभी लागू नहीं)',
    firstFlightHeading: 'केवल सिम्युलेटर — अनलॉक व ROM इंस्टॉल (हार्डवेयर पर अभी लागू नहीं)',
    fleetHeading: 'केवल सिम्युलेटर — मल्टी-फ़ैमिली रेसिपी व सुरक्षा द्वार',
    armorHeading: 'केवल सिम्युलेटर — थ्रेट मॉडल व सुरक्षा परीक्षण सूट',
    vaultBackupNotice:
      'केवल मीडिया और साझा फ़ाइलें (/sdcard/DCIM, Pictures, Documents, Download)। Android ऐप डेटा, सिस्टम सेटिंग्स, खाते और कीस्टोर कुंजियाँ बैकअप नहीं होतीं। बूटलोडर अनलॉक करने से फ़ोन का पूरा डेटा मिट जाता है।',
    rehearsalConsent:
      'मैं समझता/समझती हूँ कि बूटलोडर अनलॉक करने और कस्टम ROM फ़्लैश करने से इस फ़ोन के सभी ऐप, सेटिंग्स और फ़ाइलें मिट जाएँगी, और RomPilot केवल मीडिया/साझा फ़ाइलों का बैकअप लेता है।',
    lifelineConsent:
      'मैं समझता/समझती हूँ कि USB के माध्यम से फ़ैक्टरी स्टॉक इमेज पुनर्स्थापित करने पर पार्टीशन ओवरराइट होते हैं और उपयोगकर्ता डेटा मिट जाता है; बूटलोडर अनलॉक रहता है (नियम S7) और गैर-मीडिया ऐप डेटा बैकअप नहीं होता।',
    firstFlightConsent:
      'मैं समझता/समझती हूँ कि बूटलोडर अनलॉक करने और LineageOS इंस्टॉल करने से इस रेफ़रेंस फ़ोन के सभी ऐप और उपयोगकर्ता फ़ाइलें मिट जाएँगी; स्वचालित रोलबैक के लिए डिस्क पर सत्यापित स्टॉक इमेज (S4) मौजूद हैं।',
    publicBetaHeading: 'केवल सिम्युलेटर — पब्लिक बीटा लेजर (100 सिम्युलेटेड रन)',
    publicBetaHonestyNotice:
      'यह केवल सिम्युलेटर परीक्षण है: 0 वास्तविक उपकरणों पर बीटा इंस्टॉल चलाया गया है। प्रोडक्शन बीटा चरण 2 के हार्डवेयर गेट पूरे होने तक रुका हुआ है।',
    publicBetaRunButton: '100-इंस्टॉल बीटा सफलता-दर सिम्युलेशन चलाएँ',
    publicBetaRunningButton: '100 बीटा रन चल रहे हैं...',
    incidentPlaybookHeading: 'इन्सिडेंट प्रतिक्रिया प्लेबुक और गोपनीयता-शोधित रिपोर्ट (डिफ़ॉल्ट बंद)',
    incidentEmergencyRulesNotice:
      'P0 आपातकालीन नियम: (1) तुरंत मैन्युअल राइट कमांड रोकें। (2) बूटलोडर को कभी री-लॉक न करें (नियम S7)। (3) केवल डिस्क पर सत्यापित स्टॉक इमेज (नियम S4) या आधिकारिक निर्माता गाइड से रिकवरी करें।',
    incidentOptInLabel:
      'मैं ऑफ़लाइन, गोपनीयता-शोधित इन्सिडेंट ट्राइएज रिपोर्ट तैयार करने की सहमति देता/देती हूँ (कोई स्वचालित अपलोड नहीं)',
    incidentConsentRequiredError:
      'इन्सिडेंट रिपोर्ट ऑप्ट-इन डिफ़ॉल्ट रूप से बंद है। रिपोर्ट बनाने से पहले ऊपर स्पष्ट सहमति चुनें।',
    incidentSeverityLabel: 'इन्सिडेंट गंभीरता',
    incidentFamilyLabel: 'डिवाइस परिवार',
    incidentCodenameLabel: 'डिवाइस कोडनेम',
    incidentStepLabel: 'विफल चरण ID',
    incidentSymptomLabel: 'लक्षण विवरण (पाथ, IP और गुप्त टोकन स्वतः हटाए जाते हैं)',
    incidentBuildButton: 'शोधित इन्सिडेंट रिपोर्ट बनाएँ',
    incidentBuildingButton: 'रिपोर्ट बन रही है...',
    incidentDownloadMarkdownButton: 'इन्सिडेंट प्लेबुक Markdown डाउनलोड करें',
    incidentCopyMarkdownButton: 'इन्सिडेंट प्लेबुक Markdown कॉपी करें',
    betaPillLedgerStatus: 'वास्तविक बीटा ऑप्ट-इन: 0 (सिम 100 तैयार)',
    betaPillLocales: 'UI भाषाएँ: English + हिन्दी + Español',
    betaPillPlaybook: 'इन्सिडेंट प्लेबुक: S7 व P0 फ़्रीज़ सक्रिय',
    gaHeading: 'केवल सिम्युलेटर — GA तत्परता परीक्षण सूट',
    gaHonestyNotice:
      'यह केवल सिम्युलेटर परीक्षण है। वास्तविक हार्डवेयर परीक्षण, ऑफ़लाइन साइनिंग कुंजियाँ और स्वतंत्र ऑडिट पूरा होने तक रिलीज़ रुकी रहेगी।',
    gaRunButton: 'सिम्युलेटर GA तत्परता जाँच चलाएँ',
    gaRunningButton: 'सिम्युलेटर GA जांच चल रही है...',
    gaPillRegistry: 'रजिस्ट्री प्रारूप: 1.0.0 स्कीमा',
    gaPillUpdater: 'ऑटो-अपडेट: Ed25519 + SemVer मोनोटोनिक',
    gaPillGate: 'स्थिति: हार्डवेयर व कुंजियाँ शेष',
    gaUpdaterHeading: 'ऑफ़लाइन हस्ताक्षरित ऑटो-अपडेट व रजिस्ट्री 1.0.0 सत्यापनकर्ता (पिन की हुई कुंजियाँ)',
    gaUpdaterManifestLabel: 'हस्ताक्षरित अपडेट मैनिफ़ेस्ट JSON (rompilot.update.v1) या रजिस्ट्री बंडल JSON',
    gaUpdaterKeyLabel: 'वैकल्पिक देव-ओवरराइड कुंजी (रिलीज़ बिल्ड में अस्वीकृत)',
    gaUpdaterCheckButton: 'हस्ताक्षरित अपडेट सत्यापित करें',
    gaUpdaterCheckingButton: 'अपडेट सत्यापन जारी...',
    gaRegistryCheckButton: 'रजिस्ट्री 1.0.0 संगतता जाँचें',
    gaRegistryCheckingButton: 'रजिस्ट्री संगतता जाँच जारी...',
    navConnectTab: '1. कनेक्ट और स्कैन',
    navSourcesTab: '2. ROM स्रोत',
    navDropCheckTab: '3. फ़ाइल जाँच (Drop & Check)',
    navVerifyTab: '4. भरोसा व सत्यापन',
    navDiagnosticsTab: '5. सहायता व लॉग',
    navSimulatorTab: 'सिम्युलेटर (डेव)',
    devicePillNone: 'कोई फ़ोन स्कैन नहीं हुआ',
    toolsPillReady: 'Platform-Tools तैयार',
    toolsPillSetup: 'Platform-Tools सेटअप शेष',
    dropCheckModeScanned: 'स्कैन किया गया फ़ोन',
    dropCheckModeManual: 'ऑफ़लाइन लक्ष्य (बिना फ़ोन जोड़े जाँचें)',
    dropCheckManualCodenameLabel: 'लक्ष्य डिवाइस कोडनेम (आवश्यक)',
    dropCheckManualModelLabel: 'लक्ष्य मॉडल (वैकल्पिक)',
    dropCheckManualAndroidLabel: 'वर्तमान Android संस्करण (वैकल्पिक)',
    dropCheckManualPatchLabel: 'सुरक्षा पैच तिथि (वैकल्पिक)',
    dropCheckManualNotice:
      'ऑफ़लाइन लक्ष्य मोड: यह केवल दर्ज किए गए कोडनेम से फ़ाइल की संगतता जाँचता है। वास्तविक स्थिति देखने हेतु फ़ोन जोड़कर स्कैन अवश्य करें।',
    useScannedCodenameButton: 'स्कैन कोडनेम भरें',
    openDropCheckCta: 'Drop & Check में ROM जाँचें',
    openSourcesCta: 'आधिकारिक ROM स्रोत खोजें',
    importReportHeading: 'विकल्प 3: ऑन-डिवाइस Android Scout रिपोर्ट (CanIFlash / JSON) आयात करें',
    importReportHelp:
      'USB डिबगिंग के बिना आधिकारिक ROM स्रोत खोजने या Drop & Check चलाने के लिए CanIFlash की सीधे साझा रिपोर्ट (टेक्स्ट + ```json``` ब्लॉक) या कच्चा rompilot.scout.v1 JSON पेस्ट/लोड करें।',
    importReportJsonLabel: 'Android Scout रिपोर्ट JSON (rompilot.scout.v1 / CanIFlash साझा पाठ)',
    importReportButton: 'स्काउट रिपोर्ट आयात करें',
    importReportFileButton: '.json / .md फ़ाइल चुनें',
    copyLabel: 'कॉपी करें',
    copiedLabel: 'कॉपी हो गया',
    navFlashTab: '6. डिवाइस फ़्लैश',
    step5Heading: 'चरण 5: गाइडेड फ़्लैश और स्टॉक रिस्टोर (केवल test-flash बिल्ड)',
    step5NightlyDisabledNotice:
      'फ़्लैशिंग बंद है (Nightly सुरक्षित): डिफ़ॉल्ट/Nightly बिल्ड में अनलॉक, रिस्टोर व फ़्लैश कमांड कंपाइल से बाहर हैं। --features test-flash का उपयोग केवल हार्डवेयर गेट पूरे होने के बाद टेस्ट बिल्ड में करें।',
    step5TestBuildActiveNotice:
      'टेस्ट बिल्ड सक्रिय (test-flash): हर लेखन से पहले सभी 8 प्रीफ़्लाइट जाँचें, डिस्क पर सत्यापित SHA-256 स्टॉक (S4), S12 सहमति, सक्रिय स्लीप-रोधी गार्ड और परमाणु निष्पादन जर्नल लागू होते हैं।',
    step5DryRunButton: '8-जाँच ड्राई-रन प्रीफ़्लाइट चलाएँ (शून्य लेखन)',
    step5StockRestoreButton: 'स्टॉक रिकवरी चलाएँ (Lifeline)',
    step5GuidedInstallButton: 'गाइडेड ROM इंस्टॉल चलाएँ (L2/L3)',
    step5ExpertInstallButton: 'एक्सपर्ट लेन चलाएँ (L1)',
    step5ProbeFastbootButton: 'USB फ़ास्टबूट स्थिति जाँचें',
    step5ConsentLabel:
      'मैं समझता/समझती हूँ कि अनलॉक, स्टॉक रिस्टोर या कस्टम पार्टीशन फ़्लैश करने से इस फ़ोन का सारा डेटा मिट जाएगा (S12)।',
    step5ResumeLabel: 'पिछला रुका हुआ सत्र जर्नल फिर से शुरू करें (केवल सुरक्षित बिंदु)',
    publicPageHeading: 'सार्वजनिक कोडनेम तैयारी पृष्ठ (ऑफ़लाइन व गोपनीयता-रक्षित)',
    publicPageExportButton: 'सार्वजनिक डिवाइस पृष्ठ बनाएँ (.md)',
    publicPageDownloadButton: 'डिवाइस पृष्ठ डाउनलोड करें (.md)',
    localMetricsHeading: 'स्थानीय फ़ाइल जाँच व अस्वीकृति आँकड़े (06_STARTUP_PLAN — पूर्णतः ऑफ़लाइन)',
    localMetricsRefreshButton: 'स्थानीय आँकड़े ताज़ा करें',
    localMetricsResetButton: 'स्थानीय आँकड़े रीसेट करें',
    step5RecoveryGuideTitle: 'आपातकालीन स्टॉक रिकवरी चरणबद्ध गाइड (EN / हिन्दी / ES — दूसरा व्यक्ति भी उपयोग कर सके)',
    step5OpenPreflightCta: 'चरण 5 फ़्लैश प्रीफ़्लाइट खोलें',
    step5BlockedL0Notice: 'अस्वीकृत (L0): L0 फ़ाइल के लिए चरण 5 प्रीफ़्लाइट नहीं खोला जा सकता।',
    importGetpropHeading: 'विकल्प 4: कच्चा adb shell getprop डंप पेस्ट करें (ऑफ़लाइन टेक्स्ट जांच)',
    importGetpropHelp:
      'किसी भी फ़ोन का adb shell getprop टेक्स्ट डंप पेस्ट या लोड करें। RomPilot स्थानीय रूप से रीड-ऑनली प्रोफ़ाइल निकालता है और सीरियल, IMEI, MAC व बिल्ड पहचान छिपा देता है (अज्ञात स्थिति का अनुमान नहीं लगाता)।',
    importGetpropLabel: 'कच्चा adb shell getprop टेक्स्ट डंप',
    importGetpropButton: 'डंप साफ़ व आयात करें',
    importGetpropFileButton: '.txt / .log फ़ाइल चुनें',
    dropCheckCompanionHeading: 'वैकल्पिक सह-फ़ाइल / Add-On व रिकवरी सेट जांच (संपूर्ण सेट संगति)',
    dropCheckCompanionHelp:
      'मुख्य ROM के साथ GApps, Magisk, फ़र्मवेयर या रिकवरी फ़ाइल भी जांचें। चरण 5 खोलने से पहले पूरा सेट संगत होना आवश्यक है।',
    dropCheckCompanionPathLabel: 'सह-फ़ाइल / Add-On / रिकवरी पथ (वैकल्पिक)',
    dropCheckCompanionUrlLabel: 'सह-फ़ाइल आधिकारिक स्रोत URL (वैकल्पिक)',
    dropCheckCompanionShaLabel: 'सह-फ़ाइल आधिकारिक SHA-256 (वैकल्पिक)',
    dropCheckSetCoherent:
      'संपूर्ण सेट संगत: मुख्य पैकेज और सह-फ़ाइल दोनों इस फ़ोन के लिए वैध पाए गए हैं।',
    dropCheckSetIncoherent:
      'सेट अवरुद्ध (L0): सह-फ़ाइल या रिकवरी इस फ़ोन/ROM जोड़ी के लिए अस्वीकृत हुई। चरण 5 से पहले इसे बदलें।',
    sourcesTelegramPathAHeading: 'पथ A: स्थानीय Telegram फ़ाइल सीधे जाँचें (स्क्रैपिंग रहित)',
    sourcesTelegramPathAHelp:
      'क्या आपने अपने Telegram ऐप से कोई ROM या रिकवरी फ़ाइल डाउनलोड की है? उसे सीधे चरण 3 (Drop & Check) में जाँचें। किसी चैनल का दावा सुरक्षित होने का प्रमाण नहीं है — ऐसी फ़ाइलें अधिकतम L1 रहती हैं।',
    sourcesTelegramPathAButton: 'चरण 3 में स्थानीय Telegram फ़ाइल जाँचें',
    sourcesAuxUseCompanion: 'सह-फ़ाइल हैश भरें',
    sourcesAuxDownloadCompanion: 'सह-फ़ाइल डाउनलोड करें',
    step5OperationRestore: 'स्टॉक रिकवरी (Lifeline 5x)',
    step5OperationGuided: 'गाइडेड कस्टम ROM (L2/L3)',
    step5OperationExpert: 'एक्सपर्ट लेन (केवल L1 फिट)',
    step5ExpertPrivacyWarning:
      'गोपनीयता व पूर्ण-पहुँच चेतावनी (L1): असत्यापित कस्टम ROM के पास इस फ़ोन की हर चीज़ (फ़ोटो, संदेश, खाते व कुंजियाँ) तक पूर्ण पहुँच होगी। एक्सपर्ट लेन में केवल तब आगे बढ़ें जब बूटलोडर पहले से अनलॉक हो, डिस्क पर सत्यापित S4 स्टॉक रिस्टोर मौजूद हो और टाइप की गई पुष्टि दी गई हो।',
    platformToolsShowDetailsButton: 'पथ और SHA-256 दिखाएँ',
    platformToolsHideDetailsButton: 'पथ छिपाएँ',
    topbarPreAlphaBadge: 'v0.0.1 प्रीव्यू',
    topbarProbeBadge: 'रीड-ऑनली USB / Wi-Fi ADB व फ़ास्टबूट जांच',
    topbarFlashDisabledBadge: 'फ़्लैशिंग अभी लागू नहीं हुई है',
    topbarFlashTestBadge: 'टेस्ट फ़्लैश बिल्ड (test-flash)',
    workspaceNavLabel: 'RomPilot कार्यक्षेत्र नेविगेशन',
    wizardTitle: 'प्रथम-उपयोग गाइडेड जांच',
    wizardSubtitle:
      'नीचे दिए गए 4 सुरक्षित रीड-ऑनली चरण क्रम से पूरे करें, या सीधे किसी भी टैब पर जाएँ।',
    wizardProgressCount: '{total} में से {done} चरण पूर्ण',
    wizardStep1Title: '1. Platform-Tools लाइसेंस',
    wizardStep1Hint: 'सत्यापित adb व fastboot पाने के लिए Android SDK शर्तें स्वीकार करें।',
    wizardStep2Title: '2. फ़ोन जोड़ें',
    wizardStep2Hint: 'USB केबल, Wi-Fi ADB पेयरिंग या CanIFlash रिपोर्ट से जोड़ें।',
    wizardStep3Title: '3. रीड-ऑनली स्कैन',
    wizardStep3Hint: 'गोपनीयता-शोधित कोडनेम, सुरक्षा पैच व बूटलोडर स्थिति प्राप्त करें।',
    wizardStep4Title: '4. संगतता निर्णय (Verdict)',
    wizardStep4Hint: 'हस्ताक्षरित रजिस्ट्री बंडल और अपनी ROM फ़ाइल का SHA-256 जांचें।',
    wizardStatusDone: 'पूर्ण',
    wizardStatusPending: 'अगला',
    wizardJumpNextButton: 'अगले चरण पर जाएँ',
    wizardOpenStepButton: 'चरण {step} खोलें',
    wizardHideButton: 'गाइड पट्टी छिपाएँ',
    wizardShowButton: 'प्रथम-उपयोग गाइड दिखाएँ ({done}/{total})',
    wizardAllDoneNotice:
      'सभी 4 प्रारंभिक जांचें पूर्ण हैं। अब सुरक्षित रूप से Drop & Check या चरण 5 प्रीफ़्लाइट खोलें।',
    platformToolsInstalledBadge: 'Platform-Tools ({revision}): इंस्टॉल व सत्यापित',
    platformToolsNotInstalledBadge: 'Platform-Tools ({revision}): इंस्टॉल नहीं है',
    platformToolsTestFlashBadge: 'टेस्ट बिल्ड (test-flash सक्रिय)',
    platformToolsReleaseKeysLabel: 'रिलीज़ कुंजियाँ:',
    platformToolsKeysPinned: 'पिन की गई (Pinned)',
    platformToolsKeysUnprovisioned: 'अप्रावधानित (बंद / Fail-Closed)',
    platformToolsRecheckButton: 'स्थानीय Platform-Tools पुनः जांचें',
    platformToolsRefreshStatusButton: 'स्थिति ताज़ा करें',
    platformToolsTermsLinkPrefix: 'Google Android SDK शर्तें देखें',
    platformToolsUnprovisionedSummary:
      'उत्पादन हस्ताक्षर कुंजियाँ अभी प्रावधानित नहीं हैं (बंडल जाँच Fail-Closed रहती है)',
    connectAutoPollPill: 'हर 2 सेकंड जांच',
    connectScanButton: 'चयनित डिवाइस स्कैन करें',
    connectScanningButton: 'स्कैन हो रहा है…',
    connectUsbFastbootButton: 'USB बूटलोडर जांचें (रीड-ऑनली)',
    connectInspectingUsbButton: 'USB जांच जारी…',
    connectSimScanButton: 'सिम्युलेटर स्काउट स्कैन चलाएँ',
    connectAdbDevicesHeading: 'ADB डिवाइस ({count})',
    connectMdnsServicesHeading: 'mDNS सेवाएँ ({count})',
    connectEvidenceHeading: 'निर्णय साक्ष्य ({count})',
    connectWarningsHeading: 'चेतावनियाँ ({count})',
    connectExportReportHeading: 'रिपोर्ट निर्यात करें',
    connectPairQrHeading: 'QR कोड से पेयर करें',
    connectGenerateQrButton: 'पेयरिंग QR बनाएँ',
    connectPairQrButton: 'QR फ़ोन खोजें व पेयर करें',
    connectPairCodeHeading: '6-अंकीय कोड से पेयर करें',
    connectPairCodeButton: 'कोड से पेयर करें',
    connectFillSimButton: 'सिम्युलेटर मान भरें',
    sourcesFeedsHeading: 'आधिकारिक खोज फ़ीड (1–4)',
    dropCheckGuidedAllowed: 'गाइडेड लेन मान्य (चरण 5+)',
    dropCheckExpertOnly: 'केवल एक्सपर्ट लेन (अनलॉक + स्टॉक आवश्यक)',
    dropCheckRefused: 'अस्वीकृत — कोई छूट नहीं',
    oracleSectionSubheading: 'हस्ताक्षरित रजिस्ट्री बंडल संगतता जांच',
    oracleBundleJsonLabel: 'हस्ताक्षरित रजिस्ट्री बंडल JSON',
    oracleVerifyButton: 'स्कैन किए गए फ़ोन का मूल्यांकन करें',
    oracleVerifyingButton: 'सत्यापन जारी…',
    vaultVerifySectionHeading: 'स्थानीय ROM / स्टॉक रिस्टोर SHA-256 सत्यापन',
    vaultFilePathLabel: 'स्थानीय फ़ाइल पथ',
    vaultExpectedShaLabel: 'अपेक्षित हस्ताक्षरित SHA-256 (64-अक्षर हेक्स)',
    vaultVerifyButton: 'फ़ाइल SHA-256 सत्यापित करें',
    updaterHttpsUrlLabel:
      'अनुमत HTTPS अपडेट मेनिफ़ेस्ट URL (github.com / objects.githubusercontent.com)',
    updaterFetchUrlButton: 'अपडेट URL लाएँ व सत्यापित करें',
    updaterFetchingUrlButton: 'HTTPS मेनिफ़ेस्ट प्राप्त हो रहा है...',
    updaterPlanVerifiedNotice:
      'सत्यापित अपडेट योजना: v{version} ({channel}, कुंजी {keyId}, ट्रस्ट स्तर {trustTier}) — फ़ाइल {filename} ({size}), स्पष्ट पुष्टि {confirmState}।',
    updaterConfirmDownloadLabel:
      'मैं {filename} (v{version}) को निजी ऐप भंडारण में डाउनलोड व SHA-256 सत्यापित करने की पुष्टि करता/करती हूँ।',
    updaterStageButton: 'सत्यापित इंस्टॉलर डाउनलोड व स्टेज करें',
    updaterStagingButton: 'इंस्टॉलर डाउनलोड व सत्यापन जारी...',
    updaterStagedReadyNotice:
      'स्टेज किया गया सत्यापित इंस्टॉलर: {filename} (v{version}, {size}, SHA-256 {sha256}, पुनः प्रारंभ {resumed} बाइट्स)। सहमति के बाद चलाने के लिए तैयार।',
    updaterConfirmInstallLabel:
      'मैंने सभी फ़ोन कार्य बंद कर दिए हैं और सत्यापित OS इंस्टॉलर {filename} चलाना चाहता/चाहती हूँ।',
    updaterLaunchButton: 'स्टेज किया गया इंस्टॉलर चलाएँ',
    updaterLaunchingButton: 'OS इंस्टॉलर शुरू किया जा रहा है...',
    updaterActiveFlashBlockedNotice:
      'अपडेटर अवरुद्ध: अभी डिवाइस फ़्लैश या स्टॉक रिकवरी चल रही है (ADR 0013 / D-013)। ऐप अपडेट जांचने, डाउनलोड या चलाने से पहले चरण 5 पूरा होने की प्रतीक्षा करें।',
    diagBundleHeading: 'ऑफ़लाइन ऑप्ट-इन डायग्नोस्टिक्स बंडल (डिफ़ॉल्ट बंद)',
    diagBundleDescription:
      'डिफ़ॉल्ट रूप से बंद और पूर्णतः ऑफ़लाइन (स्वतः अपलोड नहीं)। पूर्वावलोकन या निर्यात से पहले सीरियल, IMEI, MAC, IP, अनलॉक कुंजी व उपयोगकर्ता पथ हटाए जाते हैं।',
    diagOptInLabel:
      'मैं ऑफ़लाइन गोपनीयता-शोधित डायग्नोस्टिक्स बंडल बनाने हेतु सहमति देता/देती हूँ (स्वतः अपलोड नहीं)',
    diagOptInConsentRequired:
      'ऑप्ट-इन सहमति डिफ़ॉल्ट रूप से बंद है। ऑफ़लाइन डायग्नोस्टिक्स बंडल बनाने से पहले ऊपर सहमति चुनें।',
    diagPreviewButton: 'ऑप्ट-इन डायग्नोस्टिक्स बंडल देखें',
    diagBuildingButton: 'बंडल तैयार हो रहा है...',
    diagDownloadJsonButton: 'डायग्नोस्टिक्स JSON डाउनलोड करें',
    diagDownloadMarkdownButton: 'डायग्नोस्टिक्स Markdown डाउनलोड करें',
    diagCopyButton: 'डायग्नोस्टिक्स कॉपी करें',
    diagTabJson: 'डायग्नोस्टिक्स JSON',
    diagTabMarkdown: 'डायग्नोस्टिक्स Markdown',
    diagOfflineOnlyPill: 'offline_only: {value}',
    incidentPrefillButton: 'समस्या रिपोर्ट करें (फ़्लैश विफलता बंडल)',
    incidentPrefillingButton: 'स्थानीय चरण 5 लॉग पढ़ा जा रहा है...',
    incidentPrefilledStatus:
      '{source} से विफलता विवरण स्वतः भरा गया (गोपनीयता-शोधित, शून्य PII)।',
    incidentPrefillNoneStatus:
      'कोई स्थानीय चरण 5 जर्नल नहीं मिला; वर्तमान स्कैन किए गए फ़ोन से विवरण भरा गया।',
    incidentPrevFirmwareLabel: 'पिछला फ़र्मवेयर / स्टॉक ROM संस्करण',
    incidentPrevFirmwarePlaceholder: 'जैसे TQ3A.230901.001 या HyperOS 1.0.5',
    incidentDeviceStateLabel: 'फ़ोन कनेक्शन स्थिति',
    incidentJournalPreviewHeading: 'संलग्न शोधित चरण 5 जर्नल बिंदु ({count})',
    incidentJournalEmpty: 'अभी कोई स्थानीय चरण 5 जर्नल बिंदु संलग्न नहीं है।',
    step5LaneContextHeading: 'ऑपरेशन लेन और लाइव प्रीफ़्लाइट संदर्भ',
    step5IdentityConfigHeading: 'डिवाइस पहचान, स्टॉक S4 और अनलॉक सेटिंग्स',
    step5TargetConsentHeading: 'कस्टम ROM लक्ष्य, सहमति व एक्सपर्ट L1 सुरक्षा',
    step5PreflightVerdictHeading: 'चरण 5 आठ-बिंदु प्रीफ़्लाइट निर्णय',
    step5DryRunPlanHeading: 'ड्राई-रन क्रमबद्ध कमांड योजना',
    step5CommandReasonLabel: 'कारण:',
    step5JournalHeading: 'शोधित चरण 5 निष्पादन जर्नल',
    step5DownloadJournalButton: 'जर्नल डाउनलोड करें (.json)',
    step5CopyGuideButton: 'रिकवरी गाइड कॉपी करें',
    step5DownloadGuideButton: 'रिकवरी गाइड डाउनलोड करें (.md)',
    step5UnlockMethodLabel: 'अनलॉक विधि',
    step5UnlockMethodStandard: 'मानक (fastboot flashing unlock)',
    step5UnlockMethodOem: 'लीगेसी / ग्लोबल OEM (fastboot oem unlock)',
    step5UnlockMethodMotorola: 'Motorola OEM अनलॉक कुंजी',
    step5UnlockMethodXiaomi: 'Xiaomi कम्युनिटी अनुमति + Mi Unlock',
    fleetSuiteFourButton: 'पूर्ण 4-परिवार फ़्लीट सूट चलाएँ',
  },
  es: {
    appSubtitle: 'v0.0.1 Vista previa — Explorador de teléfono de solo lectura (descubrimiento por cable USB y Wi-Fi ADB, sonda Fastboot y comprobaciones SHA-256)',
    languageLabel: 'Idioma / Language:',
    languageEnglish: 'English',
    languageHindi: 'हिन्दी',
    languageSpanish: 'Español',
    developerModeToggleLabel: 'Modo de desarrollador (solo simulador — desactivado por defecto)',
    developerModeOffNotice: 'Flujo seguro de usuario final: descubrimiento de solo lectura, comprobaciones locales de paquetes firmados y verificación SHA-256 de artefactos únicamente. El desbloqueo del gestor de arranque, la restauración de copias y el flasheo en un teléfono real todavía NO están implementados.',
    activeModeLabel: 'Transporte activo:',
    modeSimulator: 'Simulador (crates/sim)',
    modeLive: 'Cable USB / Wi-Fi ADB en vivo (solo lectura)',
    liveModeNoticePrefix: 'Modo en vivo de solo lectura activo: los dispositivos USB y Wi-Fi se consultan cada 2 segundos mediante las platform-tools resueltas (sin adb tcpip, sin controladores silenciosos). Los análisis siempre apuntan a un solo dispositivo con -s.',
    platformToolsHeading: 'Google Android SDK Platform-Tools (r37.0.3)',
    platformToolsLicenseLabel: 'Acepto los términos de la licencia del Android SDK de Google (https://developer.android.com/studio/terms) para descargar adb y fastboot.',
    platformToolsInstallButton: 'Descargar y verificar Google Platform-Tools',
    platformToolsInstallingButton: 'Descargando y verificando SHA-256...',
    scoutLimitsHeading: 'Capacidades de solo lectura y alcance honesto',
    usbConnectHeading: 'Opción 1: conectar con un cable USB (funciona en Android < 11 y es necesario para flashear)',
    usbDebuggingOffReminder: 'Higiene de sesión: cuando termine tu sesión, recuerda desactivar la depuración USB en las opciones de desarrollador de tu teléfono.',
    pairingHeading: 'Opción 2: conectar por Wi-Fi (QR y código de emparejamiento en Android 11+)',
    discoveryHeading: 'Consulta de dispositivos en vivo (cada 2 s), análisis de solo lectura y gestor de arranque USB',
    reportHeading: 'Informe Scout redactado y exportaciones sin conexión',
    shareRedactedReportButton: 'Compartir informe redactado',
    shareRedactedHideButton: 'Ocultar vista previa',
    shareRedactedPreviewHeading: 'Vista previa del informe redactado para compartir',
    shareRedactedNotice: 'Revisa antes de compartir: los números de serie del hardware, IMEI, MAC, extremos IPv4/IPv6 de la LAN y directorios personales del sistema se eliminan por completo.',
    shareRedactedCopyButton: 'Copiar informe para compartir',
    shareRedactedDownloadButton: 'Descargar informe para compartir (.md)',
    oracleHeading: 'Veredicto de compatibilidad y verificación local de artefactos y actualizaciones',
    vaultHeading: 'Comprobación local SHA-256 de artefactos y alcance honesto de la copia de seguridad',
    dropCheckHeading: 'Solta y comprueba — comprobación sin conexión de compatibilidad de ROM/imágenes (Paso 3)',
    dropCheckSubtitle: 'Suelta o elige un .zip OTA local, un .zip de fastboot, un .zip de recuperación antiguo, un .img sin procesar o un paquete complementario. RomPilot calcula el hash e inspecciona una copia privada preparada sin flashear ni ejecutar scripts.',
    dropCheckZonePrompt: 'Arrastra un archivo ROM, de fastboot, de recuperación o de imagen a esta ventana, o introduce su ruta local abajo:',
    dropCheckFilePathLabel: 'Ruta local del archivo ROM / .img / complementario',
    dropCheckSourceUrlLabel: 'URL HTTPS oficial opcional (para verificación L2)',
    dropCheckExpectedShaLabel: 'SHA-256 oficial esperado opcional (64 caracteres hex)',
    dropCheckPairedAndroidLabel: 'Versión de Android de la ROM emparejada opcional (para GApps / complementos)',
    dropCheckRunButton: 'Preparar e inspeccionar archivo local (solo lectura)',
    dropCheckRunningButton: 'Preparando e inspeccionando el archivo...',
    dropCheckShareButton: 'Compartir informe de comprobación redactado',
    dropCheckHideShareButton: 'Ocultar informe de comprobación redactado',
    dropCheckResetButton: 'Borrar resultado de la comprobación',
    dropCheckNeedsScanNotice: 'Primero escanea tu teléfono arriba para que RomPilot pueda comparar este artefacto con tu codename, modelo, ABI y parche de seguridad reales.',
    sourcesHeading: 'Fuentes oficiales de ROM y manifiestos de mantenedores (Paso 4)',
    sourcesSubtitle: 'Los conectores solo descubren compilaciones oficiales HTTPS (LineageOS, crDroid, /e/OS, enlaces de GrapheneOS/CalyxOS) con caché TTL. El Paso 3 (Suelta y comprueba) siempre decide la confianza del archivo.',
    sourcesRuleNotice: 'Solo hosts HTTPS permitidos; los feeds que fallan siempre se muestran como No disponible (nunca «sin ROM»); el scraping de Telegram (t.me/s/) está prohibido.',
    sourcesCodenameLabel: 'Codename de búsqueda en fuentes',
    sourcesPixelHintLabel: 'Incluir enlaces oficiales de instalador de Google Pixel (GrapheneOS / CalyxOS)',
    sourcesSearchButton: 'Buscar fuentes oficiales de ROM',
    sourcesSearchingButton: 'Consultando fuentes oficiales...',
    sourcesTelegramHeading: 'Rutas comunitarias de Telegram (A: soltar manualmente · B: rompilot.json firmado)',
    sourcesTelegramHelp: 'Ruta A: descarga los archivos en tu propia app de Telegram y suéltalos en el Paso 3 abajo. Ruta B: verifica un manifiesto rompilot.json firmado por un mantenedor voluntario contra las claves de editor fijadas. La ruta C (cliente de usuario) está deshabilitada.',
    sourcesTelegramManifestLabel: 'JSON del manifiesto firmado del mantenedor (rompilot.json)',
    sourcesTelegramVerifyButton: 'Verificar manifiesto firmado del mantenedor',
    sourcesMaintainerSignedBy: 'Firmado por',
    sourcesMaintainerNotSafeSuffix: 'NO avalado como seguro',
    diagnosticsHeading: 'Diagnóstico sin conexión voluntario y triaje de incidentes (desactivado por defecto)',
    rehearsalHeading: 'Solo simulador — planificador de ensayo, diario e inyección de fallos',
    lifelineHeading: 'Solo simulador — restauración USB de stock (no implementado en hardware)',
    firstFlightHeading: 'Solo simulador — desbloqueo guiado e instalación de ROM (no implementado en hardware)',
    fleetHeading: 'Solo simulador — recetas de dispositivos de varias familias y puertas de control',
    armorHeading: 'Solo simulador — modelo de amenazas y arnés de puerta de seguridad',
    vaultBackupNotice: 'Solo multimedia y archivos compartidos (/sdcard/DCIM, Pictures, Documents, Download). Los datos de apps de Android, los ajustes del sistema, las cuentas y los secretos del almacén de claves NO se respaldan. Desbloquear el gestor de arranque borra todos los datos del teléfono.',
    rehearsalConsent: 'Entiendo que desbloquear el gestor de arranque y flashear una ROM personalizada borra todas las aplicaciones, ajustes y archivos de usuario de este teléfono, y que RomPilot solo respalda archivos multimedia/compartidos.',
    lifelineConsent: 'Entiendo que restaurar imágenes de fábrica por USB sobrescribe particiones del dispositivo y borra los datos de usuario; el gestor de arranque sigue desbloqueado (S7) y no se respalda ningún dato de aplicaciones que no sea multimedia.',
    firstFlightConsent: 'Entiendo que desbloquear el gestor de arranque e instalar LineageOS borra todas las aplicaciones y archivos de usuario de este teléfono de referencia; las imágenes verificadas de restauración de stock están en disco para una reversión automática.',
    publicBetaHeading: 'Solo simulador — registro de beta pública (100 ejecuciones simuladas)',
    publicBetaHonestyNotice: 'Solo arnés de simulación: no se ha ejecutado ninguna instalación beta en un teléfono físico real. La beta de producción sigue bloqueada tras las comprobaciones de hardware del Paso 2.',
    publicBetaRunButton: 'Ejecutar simulación de tasa de éxito beta de 100 instalaciones',
    publicBetaRunningButton: 'Ejecutando 100 simulaciones beta...',
    incidentPlaybookHeading: 'Respuesta a incidentes y triaje redactado (desactivado por defecto)',
    incidentEmergencyRulesNotice: 'Reglas de emergencia P0: (1) DETÉN de inmediato las escrituras improvisadas. (2) NUNCA vuelvas a bloquear el gestor de arranque (invariante S7). (3) Recupera estrictamente con tu imagen de stock verificada en disco o la guía oficial de rescate del fabricante.',
    incidentOptInLabel: 'Acepto generar un informe de triaje de incidentes sin conexión y con datos personales eliminados (nunca se sube automáticamente)',
    incidentConsentRequiredError: 'La aceptación del informe de incidentes está DESACTIVADA por defecto. Activa el consentimiento explícito arriba antes de generar un borrador de triaje redactado.',
    incidentSeverityLabel: 'Gravedad del incidente',
    incidentFamilyLabel: 'Familia del dispositivo',
    incidentCodenameLabel: 'Codename del dispositivo',
    incidentStepLabel: 'ID del paso que falló',
    incidentSymptomLabel: 'Síntoma observado (rutas, IP y tokens personalizados se eliminan)',
    incidentBuildButton: 'Generar informe de incidente redactado',
    incidentBuildingButton: 'Generando informe de incidente...',
    incidentDownloadMarkdownButton: 'Descargar Markdown del manual de incidentes',
    incidentCopyMarkdownButton: 'Copiar Markdown del manual de incidentes',
    betaPillLedgerStatus: 'Unidades beta reales con aceptación: 0 (Sim 100 listas)',
    betaPillLocales: 'Idiomas de la interfaz: English + हिन्दी + Español',
    betaPillPlaybook: 'Manual de incidentes: congelación S7 y P0 activa',
    gaHeading: 'Solo simulador — suite de preparación GA y puerta de salida',
    gaHonestyNotice: 'Solo arnés de simulación. Los lanzamientos de producción siguen bloqueados hasta completar las puertas de salida en hardware real, las claves de firma sin conexión del propietario y una revisión de seguridad externa independiente.',
    gaRunButton: 'Ejecutar suite de preparación GA del simulador',
    gaRunningButton: 'Ejecutando suite GA del simulador...',
    gaPillRegistry: 'Formato del registro: esquema 1.0.0',
    gaPillUpdater: 'Actualización automática: Ed25519 + SemVer monotónico',
    gaPillGate: 'Estado de la puerta: hardware y claves pendientes',
    gaUpdaterHeading: 'Verificador sin conexión de actualización automática firmada y paquete del registro (claves fijadas)',
    gaUpdaterManifestLabel: 'JSON del manifiesto de actualización firmado (rompilot.update.v1) o JSON del paquete del registro',
    gaUpdaterKeyLabel: 'Clave Ed25519 de anulación de desarrollo opcional (64 caracteres hex; rechazada en versiones de lanzamiento)',
    gaUpdaterCheckButton: 'Verificar manifiesto de actualización firmado',
    gaUpdaterCheckingButton: 'Verificando manifiesto de actualización...',
    gaRegistryCheckButton: 'Comprobar compatibilidad con el registro 1.0.0',
    gaRegistryCheckingButton: 'Comprobando compatibilidad del registro...',
    navConnectTab: '1. Conectar y escanear',
    navSourcesTab: '2. Fuentes de ROM',
    navDropCheckTab: '3. Soltar y comprobar',
    navVerifyTab: '4. Confianza y verificación',
    navDiagnosticsTab: '5. Soporte y registros',
    navSimulatorTab: 'Simulador (desarrollo)',
    devicePillNone: 'Sin dispositivo escaneado',
    toolsPillReady: 'Platform-Tools listas',
    toolsPillSetup: 'Configurar Platform-Tools',
    dropCheckModeScanned: 'Objetivo: teléfono escaneado',
    dropCheckModeManual: 'Objetivo sin conexión (sin teléfono conectado)',
    dropCheckManualCodenameLabel: 'Codename objetivo (obligatorio para la comprobación sin conexión)',
    dropCheckManualModelLabel: 'Modelo objetivo (opcional)',
    dropCheckManualAndroidLabel: 'Versión actual de Android (opcional)',
    dropCheckManualPatchLabel: 'Parche de seguridad actual (opcional)',
    dropCheckManualNotice: 'Modo objetivo sin conexión: solo se comprueban los metadatos de compatibilidad contra un codename introducido manualmente. Conecta y escanea tu teléfono físico antes de confiar en el estado del dispositivo o en futuras instalaciones del Paso 5.',
    useScannedCodenameButton: 'Usar codename escaneado',
    openDropCheckCta: 'Inspeccionar una ROM en Soltar y comprobar',
    openSourcesCta: 'Explorar fuentes oficiales de ROM',
    importReportHeading: 'Opción 3: importar informe de Android Scout en el dispositivo (CanIFlash / JSON)',
    importReportHelp: 'Pega o carga el JSON rompilot.scout.v1 sin procesar o la salida completa de «Copiar / compartir informe redactado» de CanIFlash (resumen legible + bloque ```json```) para explorar las fuentes de ROM o ejecutar Soltar y comprobar sin depuración USB.',
    importReportJsonLabel: 'JSON del informe de Android Scout (rompilot.scout.v1 / compartir de CanIFlash)',
    importReportButton: 'Importar informe Scout',
    importReportFileButton: 'Cargar archivo .json / .md',
    copyLabel: 'Copiar',
    copiedLabel: 'Copiado',
    navFlashTab: '6. Flasheo del dispositivo',
    step5Heading: 'Paso 5: primer flasheo guiado y restauración de stock Lifeline (solo compilación test-flash)',
    step5NightlyDisabledNotice: 'Escrituras deshabilitadas (seguro para Nightly): los comandos IPC de desbloqueo, restauración y flasheo en vivo están compilados fuera de las compilaciones predeterminadas/Nightly. Usa --features test-flash estrictamente en una compilación de prueba después de las puertas de hardware.',
    step5TestBuildActiveNotice: 'Compilación de prueba (test-flash activa): cada escritura sigue aplicando las 8 comprobaciones previas, el stock SHA-256 verificado en disco (S4), el consentimiento S12, la guardia de activación y los diarios de ejecución atómicos.',
    step5DryRunButton: 'Ejecutar precomprobación de 8 puntos sin escribir (simulación)',
    step5StockRestoreButton: 'Ejecutar recuperación de stock (Lifeline)',
    step5GuidedInstallButton: 'Ejecutar instalación guiada de ROM (L2/L3)',
    step5ExpertInstallButton: 'Ejecutar vía experta (L1)',
    step5ProbeFastbootButton: 'Sondear el estado de Fastboot USB conectado',
    step5ConsentLabel: 'Entiendo que desbloquear, restaurar el stock o flashear particiones personalizadas borra todos los datos de este teléfono (S12).',
    step5ResumeLabel: 'Reanudar el último diario de sesión interrumpido (solo puntos de control seguros)',
    publicPageHeading: 'Página pública de preparación por codename (sin conexión y redactada)',
    publicPageExportButton: 'Generar página pública del dispositivo (.md)',
    publicPageDownloadButton: 'Descargar página del dispositivo (.md)',
    localMetricsHeading: 'Métricas locales de comprobaciones y rechazos (06_STARTUP_PLAN — estrictamente sin conexión)',
    localMetricsRefreshButton: 'Actualizar contadores locales',
    localMetricsResetButton: 'Restablecer contadores locales',
    step5RecoveryGuideTitle: 'Guía de campo de recuperación de stock de emergencia para una segunda persona (EN / हिन्दी / ES)',
    step5OpenPreflightCta: 'Abrir precomprobación de flasheo del Paso 5',
    step5BlockedL0Notice: 'Rechazado (L0): la precomprobación de flasheo del Paso 5 permanece bloqueada para un archivo L0 (sin anulación posible).',
    importGetpropHeading: 'Opción 4: pegar un volcado sin procesar de adb shell getprop (redactor de texto sin conexión)',
    importGetpropHelp: 'Pega o carga un volcado de texto de adb shell getprop de cualquier teléfono. RomPilot extrae el perfil de dispositivo de solo lectura localmente y elimina números de serie, IMEI, MAC e ID de compilación (no inventa el estado de desbloqueo ni de batería).',
    importGetpropLabel: 'Volcado de texto sin procesar de adb shell getprop',
    importGetpropButton: 'Limpiar e importar getprop',
    importGetpropFileButton: 'Cargar archivo .txt / .log',
    dropCheckCompanionHeading: 'Comprobación opcional de coherencia del conjunto complementario / de recuperación',
    dropCheckCompanionHelp: 'Inspecciona un .zip complementario (GApps, Magisk, firmware, kernel) o una imagen de recuperación junto a la ROM principal. Todo el conjunto debe ser coherente antes de abrir el Paso 5.',
    dropCheckCompanionPathLabel: 'Ruta del archivo complementario/de recuperación (opcional)',
    dropCheckCompanionUrlLabel: 'URL oficial de la fuente complementaria (opcional)',
    dropCheckCompanionShaLabel: 'SHA-256 oficial complementario (opcional)',
    dropCheckSetCoherent: 'Conjunto coherente: el paquete principal y el complemento/recuperación superan las comprobaciones para este dispositivo.',
    dropCheckSetIncoherent: 'Conjunto bloqueado (L0): el complemento o la recuperación fue rechazado para este teléfono/ROM. Reemplázalo antes del Paso 5.',
    sourcesTelegramPathAHeading: 'Ruta A: soltar un archivo local de Telegram (sin scraping, nunca confíes en afirmaciones)',
    sourcesTelegramPathAHelp: '¿Descargaste una ROM o una compilación de recuperación desde tu propia app de Telegram? Suéltala directamente en el Paso 3. Una publicación de un canal nunca es una señal de confianza: los archivos comunitarios sin fijar siguen siendo como máximo L1.',
    sourcesTelegramPathAButton: 'Soltar archivo local de Telegram en el Paso 3',
    sourcesAuxUseCompanion: 'Usar como hash complementario',
    sourcesAuxDownloadCompanion: 'Preparar complemento',
    step5OperationRestore: 'Restaurar stock (Lifeline 5x)',
    step5OperationGuided: 'ROM personalizada guiada (L2/L3)',
    step5OperationExpert: 'Vía experta (solo L1 que encaja)',
    step5ExpertPrivacyWarning: 'Advertencia de privacidad y acceso total (L1): una ROM personalizada no verificada tiene acceso completo a todo en este teléfono (fotos, mensajes, cuentas y claves). Procede en la vía experta SOLO con un gestor de arranque ya desbloqueado, la restauración de stock S4 verificada en disco y confirmación escrita.',
    platformToolsShowDetailsButton: 'Mostrar rutas y SHA-256',
    platformToolsHideDetailsButton: 'Ocultar rutas',
    topbarPreAlphaBadge: 'v0.0.1 Vista previa',
    topbarProbeBadge: 'Sonda USB / Wi-Fi ADB y Fastboot de solo lectura',
    topbarFlashDisabledBadge: 'Flasheo aún no implementado',
    topbarFlashTestBadge: 'Compilación de flasheo de prueba (test-flash)',
    workspaceNavLabel: 'Navegación del espacio de trabajo de RomPilot',
    wizardTitle: 'Comprobación guiada inicial',
    wizardSubtitle: 'Sigue estos 4 puntos de control seguros de solo lectura en orden, o salta directamente a cualquier pestaña.',
    wizardProgressCount: 'Paso {done} de {total} completado',
    wizardStep1Title: '1. Licencia de Platform-Tools',
    wizardStep1Hint: 'Acepta los términos del SDK de Android para preparar adb y fastboot verificados.',
    wizardStep2Title: '2. Conectar el teléfono',
    wizardStep2Hint: 'Adjúntalo por cable USB, emparejamiento Wi-Fi ADB o informe de CanIFlash.',
    wizardStep3Title: '3. Análisis de solo lectura',
    wizardStep3Hint: 'Captura el codename redactado, el parche y el estado del gestor de arranque.',
    wizardStep4Title: '4. Veredicto de compatibilidad',
    wizardStep4Hint: 'Verifica el paquete del registro firmado e inspecciona el SHA-256 de tu ROM.',
    wizardStatusDone: 'Hecho',
    wizardStatusPending: 'Siguiente',
    wizardJumpNextButton: 'Ir al siguiente paso',
    wizardOpenStepButton: 'Ir al paso {step}',
    wizardHideButton: 'Ocultar banda guiada',
    wizardShowButton: 'Mostrar configuración guiada ({done}/{total})',
    wizardAllDoneNotice: 'Las 4 comprobaciones de preparación inicial superaron. Continúa de forma segura a Soltar y comprobar o a la precomprobación del Paso 5.',
    platformToolsInstalledBadge: 'Platform-Tools ({revision}): instaladas y verificadas',
    platformToolsNotInstalledBadge: 'Platform-Tools ({revision}): no instaladas',
    platformToolsTestFlashBadge: 'Compilación de prueba (test-flash activa)',
    platformToolsReleaseKeysLabel: 'Claves de lanzamiento:',
    platformToolsKeysPinned: 'Fijadas',
    platformToolsKeysUnprovisioned: 'Sin provisionar (fallo cerrado)',
    platformToolsRecheckButton: 'Volver a comprobar Platform-Tools locales',
    platformToolsRefreshStatusButton: 'Actualizar estado',
    platformToolsTermsLinkPrefix: 'Revisar los términos del Android SDK de Google',
    platformToolsUnprovisionedSummary: 'Las claves de firma de producción aún no están provisionadas (la evaluación de paquetes sigue fallando cerrada)',
    connectAutoPollPill: 'Consulta automática cada 2 s',
    connectScanButton: 'Escanear dispositivo seleccionado',
    connectScanningButton: 'Escaneando…',
    connectUsbFastbootButton: 'Inspeccionar gestor de arranque USB (solo lectura)',
    connectInspectingUsbButton: 'Inspeccionando USB…',
    connectSimScanButton: 'Ejecutar análisis Scout del simulador',
    connectAdbDevicesHeading: 'Dispositivos ADB ({count})',
    connectMdnsServicesHeading: 'Servicios mDNS ({count})',
    connectEvidenceHeading: 'Evidencia del veredicto ({count})',
    connectWarningsHeading: 'Advertencias ({count})',
    connectExportReportHeading: 'Exportar informe',
    connectPairQrHeading: 'Emparejar por QR',
    connectGenerateQrButton: 'Generar QR y emparejar el teléfono',
    connectPairQrButton: 'Emparejar con QR',
    connectPairCodeHeading: 'Emparejar con código de 6 dígitos',
    connectPairCodeButton: 'Emparejar con código',
    connectFillSimButton: 'Rellenar valores del simulador',
    sourcesFeedsHeading: 'Feeds oficiales de descubrimiento (1–4)',
    dropCheckGuidedAllowed: 'Vía guiada permitida (Paso 5+)',
    dropCheckExpertOnly: 'Solo vía experta (desbloqueado + stock obligatorio)',
    dropCheckRefused: 'Rechazado — sin anulación',
    oracleSectionSubheading: 'Comprobación de compatibilidad del paquete del registro firmado',
    oracleBundleJsonLabel: 'JSON del paquete del registro firmado',
    oracleVerifyButton: 'Evaluar dispositivo escaneado',
    oracleVerifyingButton: 'Verificando…',
    vaultVerifySectionHeading: 'Verificar SHA-256 local de ROM / restauración de stock',
    vaultFilePathLabel: 'Ruta del artefacto local',
    vaultExpectedShaLabel: 'SHA-256 firmado esperado (hex de 64 caracteres)',
    vaultVerifyButton: 'Verificar SHA-256 del artefacto',
    updaterHttpsUrlLabel: 'URL HTTPS permitida del manifiesto de actualización (github.com / objects.githubusercontent.com)',
    updaterFetchUrlButton: 'Obtener y verificar URL de actualización',
    updaterFetchingUrlButton: 'Obteniendo manifiesto HTTPS...',
    updaterPlanVerifiedNotice: 'Plan de actualización verificado: v{version} ({channel}, clave {keyId}, nivel de confianza {trustTier}) — artefacto {filename} ({size}), confirmación explícita {confirmState}.',
    updaterConfirmDownloadLabel: 'Confirmo descargar y verificar el SHA-256 de {filename} (v{version}) en el almacenamiento privado de la app.',
    updaterStageButton: 'Preparar instalador verificado',
    updaterStagingButton: 'Descargando y verificando el instalador...',
    updaterStagedReadyNotice: 'Instalador verificado preparado: {filename} (v{version}, {size}, SHA-256 {sha256}, reanudados {resumed} bytes). Listo para iniciarlo con tu consentimiento.',
    updaterConfirmInstallLabel: 'Cerré cualquier tarea en el teléfono y quiero iniciar el instalador verificado del SO {filename}.',
    updaterLaunchButton: 'Iniciar instalador preparado',
    updaterLaunchingButton: 'Entregando al instalador del SO...',
    updaterActiveFlashBlockedNotice: 'Actualizador bloqueado: hay un flasheo del dispositivo o una recuperación de stock en curso (ADR 0013 / D-013). Espera a que termine el Paso 5 antes de comprobar, preparar o iniciar actualizaciones de la app.',
    diagBundleHeading: 'Paquete de diagnóstico sin conexión voluntario (desactivado por defecto)',
    diagBundleDescription: 'Deshabilitado por defecto y estrictamente sin conexión (nunca se sube automáticamente). Elimina números de serie, IMEI, MAC, IP, claves de desbloqueo, contraseñas y rutas personales del SO antes de la vista previa o la exportación manual.',
    diagOptInLabel: 'Acepto generar un paquete de diagnóstico redactado sin conexión (sin subida automática)',
    diagOptInConsentRequired: 'El consentimiento voluntario está DESACTIVADO por defecto. Actívalo arriba antes de generar un paquete de diagnóstico sin conexión.',
    diagPreviewButton: 'Vista previa del paquete de diagnóstico voluntario',
    diagBuildingButton: 'Generando paquete...',
    diagDownloadJsonButton: 'Descargar JSON de diagnóstico',
    diagDownloadMarkdownButton: 'Descargar Markdown de diagnóstico',
    diagCopyButton: 'Copiar diagnóstico',
    diagTabJson: 'JSON de diagnóstico',
    diagTabMarkdown: 'Markdown de diagnóstico',
    diagOfflineOnlyPill: 'offline_only: {value}',
    incidentPrefillButton: 'Reportar un problema (paquete de fallo de flasheo)',
    incidentPrefillingButton: 'Leyendo contexto local del Paso 5...',
    incidentPrefilledStatus: 'Contexto de fallo prefllenado desde {source} (datos personales eliminados, cero PII).',
    incidentPrefillNoneStatus: 'No se encontró ningún diario local del Paso 5; se prefllenó desde el contexto del teléfono escaneado activo.',
    incidentPrevFirmwareLabel: 'Firmware anterior / versión de compilación de stock',
    incidentPrevFirmwarePlaceholder: 'p. ej., TQ3A.230901.001 o HyperOS 1.0.5',
    incidentDeviceStateLabel: 'Estado de conexión del teléfono',
    incidentJournalPreviewHeading: 'Puntos de control redactados del diario del Paso 5 adjuntos ({count})',
    incidentJournalEmpty: 'Aún no hay puntos de control del diario del Paso 5 adjuntos.',
    step5LaneContextHeading: 'Vía de operación y contexto de precomprobación en vivo',
    step5IdentityConfigHeading: 'Identidad del dispositivo, stock S4 y configuración de desbloqueo',
    step5TargetConsentHeading: 'Objetivo de ROM personalizada, consentimiento y guardias L1 expertas',
    step5PreflightVerdictHeading: 'Veredicto de precomprobación de ocho puntos del Paso 5',
    step5DryRunPlanHeading: 'Plan ordenado de comandos de la simulación',
    step5CommandReasonLabel: 'Por qué:',
    step5JournalHeading: 'Diario de ejecución redactado del Paso 5',
    step5DownloadJournalButton: 'Descargar diario (.json)',
    step5CopyGuideButton: 'Copiar guía de recuperación',
    step5DownloadGuideButton: 'Descargar guía de recuperación (.md)',
    step5UnlockMethodLabel: 'Método de desbloqueo',
    step5UnlockMethodStandard: 'Estándar (fastboot flashing unlock)',
    step5UnlockMethodOem: 'OEM antiguo/global (fastboot oem unlock)',
    step5UnlockMethodMotorola: 'Clave de desbloqueo OEM de Motorola',
    step5UnlockMethodXiaomi: 'Aprobación de la comunidad Xiaomi + Mi Unlock',
    fleetSuiteFourButton: 'Ejecutar suite completa de flota de 4 familias',
  },
};

export function t(locale: UiLocale, key: keyof TranslationDictionary): string {
  return TRANSLATIONS[locale][key];
}

export function formatI18n(
  locale: UiLocale,
  key: keyof TranslationDictionary,
  vars: Record<string, string | number>,
): string {
  let result = TRANSLATIONS[locale][key];
  for (const [varKey, value] of Object.entries(vars)) {
    result = result.replaceAll(`{${varKey}}`, String(value));
  }
  return result;
}
