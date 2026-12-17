export type UiLocale = 'en' | 'hi';

export interface TranslationDictionary {
  appSubtitle: string;
  languageLabel: string;
  languageEnglish: string;
  languageHindi: string;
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
}

export const TRANSLATIONS: Record<UiLocale, TranslationDictionary> = {
  en: {
    appSubtitle:
      'v0.0.1 Pre-Alpha — Read-Only Phone Scout (USB Cable & Wi-Fi ADB Discovery, Fastboot Probe & SHA-256 Checks)',
    languageLabel: 'Language / भाषा:',
    languageEnglish: 'English',
    languageHindi: 'हिन्दी',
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
    betaPillLocales: 'UI Locales: English + हिन्दी',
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
    step5RecoveryGuideTitle: 'Second-Person Emergency Stock Recovery Field Guide (EN / हिन्दी)',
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
  },
  hi: {
    appSubtitle:
      'v0.0.1 प्री-अल्फ़ा — रीड-ऑनली फ़ोन स्काउट (USB केबल व Wi-Fi ADB जांच, फ़ास्टबूट प्रोब और SHA-256 सत्यापन)',
    languageLabel: 'Language / भाषा:',
    languageEnglish: 'English',
    languageHindi: 'हिन्दी',
    developerModeToggleLabel: 'डेवलपर मोड (केवल सिम्युलेटर — डिफ़ॉल्ट बंद)',
    developerModeOffNotice:
      'सुरक्षित सामान्य उपयोग: केवल रीड-ऑनली स्काउट जांच, ऑफ़लाइन हस्ताक्षरित बंडल सत्यापन और फ़ाइल SHA-256 जांच सक्रिय हैं। वास्तविक फ़ोन पर अनलॉक, रिस्टोर या फ़्लैशिंग अभी लागू नहीं है।',
    activeModeLabel: 'सक्रिय मोड:',
    modeSimulator: 'सिम्युलेटर (crates/sim)',
    modeLive: 'लाइव USB केबल / Wi-Fi ADB (रीड-ऑनली)',
    liveModeNoticePrefix:
      'लाइव रीड-ऑनली मोड सक्रिय है: Connect स्क्रीन खुले रहने पर हर 2 सेकंड में adb devices -l जांचा जाता है और सभी स्कैन -s से चलते हैं।',
    platformToolsHeading: 'Google Android SDK Platform-Tools (r37.0.3)',
    platformToolsLicenseLabel:
      'मैं adb और fastboot डाउनलोड करने के लिए Google की Android SDK लाइसेंस शर्तों (https://developer.android.com/studio/terms) को स्वीकार करता/करती हूँ।',
    platformToolsInstallButton: 'Google Platform-Tools (r37.0.3) डाउनलोड व सत्यापित करें',
    platformToolsInstallingButton: 'डाउनलोड व SHA-256 जांच जारी...',
    scoutLimitsHeading: 'रीड-ऑनली क्षमताएँ और स्पष्ट सीमाएँ',
    usbConnectHeading: 'विकल्प 1: USB केबल से जोड़ें (Android 11 से पुराने फ़ोन और फ़्लैशिंग के लिए आवश्यक)',
    usbDebuggingOffReminder:
      'सत्र समाप्त होने पर कृपया फ़ोन की Developer options में जाकर USB debugging बंद कर दें।',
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
      'स्थानीय OTA .zip, फ़ास्टबूट .zip, लिगेसी रिकवरी .zip, .img या ऐड-ऑन पैकेज डालें। RomPilot बिना किसी फ़्लैश या स्क्रिप्ट निष्पादन के निजी कॉपी की जाँच करता है।',
    dropCheckZonePrompt:
      'इस विंडो पर ROM या .img फ़ाइल खींचकर छोड़ें — या नीचे फ़ाइल पाथ दर्ज करें:',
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
      'मैं समझता/समझती हूँ कि बूटलोडर अनलॉक करने और LineageOS इंस्टॉल करने से इस संदर्भ फ़ोन के सभी ऐप और उपयोगकर्ता फ़ाइलें मिट जाएँगी; स्वचालित रोलबैक के लिए सत्यापित स्टॉक इमेज (नियम S4) डिस्क पर मौजूद हैं।',
    publicBetaHeading: 'केवल सिम्युलेटर — पब्लिक बीटा लेजर (100 सिम्युलेटेड रन)',
    publicBetaHonestyNotice:
      'यह केवल सिम्युलेटर परीक्षण है: 0 वास्तविक उपकरणों पर बीटा इंस्टॉल चलाया गया है।',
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
    betaPillLocales: 'UI भाषाएँ: English + हिन्दी',
    betaPillPlaybook: 'इन्सिडेंट प्लेबुक: S7 व P0 फ़्रीज़ सक्रिय',
    gaHeading: 'केवल सिम्युलेटर — GA तत्परता परीक्षण सूट',
    gaHonestyNotice:
      'यह केवल सिम्युलेटर परीक्षण है। वास्तविक हार्डवेयर परीक्षण, ऑफ़लाइन साइनिंग कुंजियाँ और स्वतंत्र ऑडिट पूरा होने तक रिलीज़ रुकी रहेगी।',
    gaRunButton: 'सिम्युलेटर GA तत्परता जाँच चलाएँ',
    gaRunningButton: 'सिम्युलेटर GA जांच चल रही है...',
    gaPillRegistry: 'रजिस्ट्री प्रारूप: 1.0.0 स्थिर',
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
      'फ़्लैशिंग बंद है (Nightly सुरक्षित): सामान्य/Nightly बिल्ड में अनलॉक, रिस्टोर व फ़्लैश कमांड शामिल नहीं हैं। केवल सत्यापित हार्डवेयर टेस्ट बिल्ड (--features test-flash) में ही सक्रिय होते हैं।',
    step5TestBuildActiveNotice:
      'टेस्ट बिल्ड सक्रिय (test-flash): हर लेखन से पहले सभी 8 प्रीफ़्लाइट जाँचें, सत्यापित स्टॉक बैकअप (S4), S12 सहमति, स्लीप-रोधी गार्ड और परमाणु जर्नल लागू होते हैं।',
    step5DryRunButton: '8-चरणीय ड्राई-रन प्रीफ़्लाइट चलाएँ (शून्य लेखन)',
    step5StockRestoreButton: 'स्टॉक रिकवरी चलाएँ (Lifeline)',
    step5GuidedInstallButton: 'गाइडेड ROM इंस्टॉल चलाएँ (L2/L3)',
    step5ExpertInstallButton: 'एक्सपर्ट लेन चलाएँ (L1)',
    step5ProbeFastbootButton: 'USB फ़ास्टबूट स्थिति जाँचें',
    step5ConsentLabel:
      'मैं समझता/समझती हूँ कि अनलॉक, स्टॉक रिस्टोर या ROM फ़्लैश करने से इस फ़ोन का सारा डेटा मिट जाएगा (S12)।',
    step5ResumeLabel: 'पिछला रुका हुआ सत्र जर्नल फिर से शुरू करें (केवल सुरक्षित बिंदु)',
    publicPageHeading: 'सार्वजनिक कोडनेम तैयारी पृष्ठ (ऑफ़लाइन व गोपनीयता-रक्षित)',
    publicPageExportButton: 'सार्वजनिक डिवाइस पृष्ठ बनाएँ (.md)',
    publicPageDownloadButton: 'डिवाइस पृष्ठ डाउनलोड करें (.md)',
    localMetricsHeading: 'स्थानीय फ़ाइल जाँच व अस्वीकृति आँकड़े (पूर्णतः ऑफ़लाइन)',
    localMetricsRefreshButton: 'स्थानीय आँकड़े ताज़ा करें',
    localMetricsResetButton: 'स्थानीय आँकड़े रीसेट करें',
    step5RecoveryGuideTitle: 'आपातकालीन स्टॉक रिकवरी चरणबद्ध गाइड (EN / हिन्दी — दूसरा व्यक्ति भी उपयोग कर सके)',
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
    sourcesTelegramPathAButton: 'चरण 3 में फ़ाइल जाँचें',
    sourcesAuxUseCompanion: 'सह-फ़ाइल हैश भरें',
    sourcesAuxDownloadCompanion: 'सह-फ़ाइल डाउनलोड करें',
    step5OperationRestore: 'स्टॉक रिकवरी (Lifeline 5x)',
    step5OperationGuided: 'गाइडेड कस्टम ROM (L2/L3)',
    step5OperationExpert: 'एक्सपर्ट लेन (केवल L1 फिट)',
    step5ExpertPrivacyWarning:
      'गोपनीयता चेतावनी (L1): असत्यापित कस्टम ROM के पास पूरे फ़ोन की पहुँच होती है और वह फ़ोन का सारा डेटा (फ़ोटो, संदेश, खाते, कुंजियाँ) पढ़ सकता है। केवल पहले से अनलॉक बूटलोडर, सत्यापित स्टॉक बैकअप (S4) और टाइप पुष्टि के बाद ही आगे बढ़ें।',
    platformToolsShowDetailsButton: 'पथ और SHA-256 दिखाएँ',
    platformToolsHideDetailsButton: 'पथ छिपाएँ',
  },
};

export function t(locale: UiLocale, key: keyof TranslationDictionary): string {
  return TRANSLATIONS[locale][key];
}
