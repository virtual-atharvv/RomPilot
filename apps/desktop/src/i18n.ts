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
  gaRunButton: string;
  gaRunningButton: string;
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
  yesLabel: string;
  noLabel: string;
  unavailableLabel: string;
  naLabel: string;
  cleanLabel: string;
  noneLabel: string;
  platformToolsAcceptFirstError: string;
  platformToolsRuntimeError: string;
  previewHonestyLabel: string;
  previewTestBuildLabel: string;
  deviceChipReady: string;
  deviceChipNone: string;
  toolsChipReady: string;
  toolsChipSetup: string;
  settingsButtonLabel: string;
  settingsMenuLabel: string;
  themeGroupLabel: string;
  themeSystem: string;
  themeDark: string;
  themeLight: string;
  developerModeShortLabel: string;
  developerModeMenuHint: string;
  aboutButtonLabel: string;
  aboutDialogTitle: string;
  aboutVersionLabel: string;
  aboutBuildModeLabel: string;
  aboutKeyStatusLabel: string;
  aboutSimulatorStatusLabel: string;
  toolsDialogTitle: string;
  closeButtonLabel: string;
  navAdvancedTab: string;
  advancedFlashHeading: string;
  advancedFlashUnavailableNotice: string;
  advancedSimHeading: string;
  wizardInlineStepCounter: string;
  wizardInlineStep1: string;
  wizardInlineStep1Hint: string;
  wizardInlineStep2: string;
  wizardInlineStep2Hint: string;
  wizardInlineStep3: string;
  wizardInlineStep3Hint: string;
  wizardInlineStep4: string;
  wizardInlineStep4Hint: string;
  wizardInlineReadyTitle: string;
  platformToolsSimulatorLabel: string;
  platformToolsSimulatorEnabled: string;
  platformToolsSimulatorDisabled: string;
  platformToolsWritesLabel: string;
  platformToolsUnprovisionedDetail: string;
  platformToolsLicenseVerifiedLabel: string;
  platformToolsAdbBinaryLabel: string;
  platformToolsFastbootBinaryLabel: string;
  platformToolsAdbShaLabel: string;
  connectPreviewNotice: string;
  connectImportedReportNotice: string;
  connectWaitingToolsNote: string;
  connectDiscoveryHint: string;
  connectSimPollingNotice: string;
  connectLivePollingNotice: string;
  connectSelectedStatusLabel: string;
  connectNoDevicesHint: string;
  connectDeviceMeta: string;
  connectSelectedButton: string;
  connectSelectButton: string;
  connectNoMdnsHint: string;
  connectFastbootProductLabel: string;
  connectFastbootUnlockedLabel: string;
  connectFastbootSlotLabel: string;
  connectFastbootArbLabel: string;
  connectFastbootSerialLabel: string;
  connectLinuxUdevTitle: string;
  connectLinuxUdevSubtitle: string;
  connectGuideSummary: string;
  connectGuideNothingLabel: string;
  connectGuideNothingBody: string;
  connectGuideUnauthorizedLabel: string;
  connectGuideUnauthorizedBody: string;
  connectGuideNoPermsLabel: string;
  connectGuideNoPermsBody: string;
  connectGuideOfflineLabel: string;
  connectGuideOfflineBody: string;
  connectGuideRecoveryLabel: string;
  connectGuideRecoveryBody: string;
  connectReportEmptyPrompt: string;
  connectSimScanNotice: string;
  connectLiveScanNotice: string;
  connectHardwareVerifiedPill: string;
  connectReadOnlyVerifiedPill: string;
  connectCommandsExecutedPill: string;
  connectRedactedPill: string;
  connectVerdictLabel: string;
  connectVerdictReasonLabel: string;
  connectCodenameLabel: string;
  connectModelLabel: string;
  connectSkuLabel: string;
  connectAndroidPatchLabel: string;
  connectBootloaderUnlockedLabel: string;
  connectBatterySlotsLabel: string;
  connectTargetRedactedLabel: string;
  connectPairingMethodLabel: string;
  connectNextCtaPrefix: string;
  connectNextCtaSuffix: string;
  connectDownloadJsonButton: string;
  connectDownloadMarkdownButton: string;
  connectCopyMarkdownButton: string;
  connectShareSerialsPill: string;
  connectShareNetworkPill: string;
  connectShareKeysPill: string;
  connectMarkdownPreviewTab: string;
  connectJsonPreviewTab: string;
  connectUsbStep1: string;
  connectUsbStep2: string;
  connectUsbStep3: string;
  connectScoutLimitFlashTitle: string;
  connectScoutLimitFlashBody: string;
  connectScoutLimitReadOnlyTitle: string;
  connectScoutLimitReadOnlyBody: string;
  connectSimulatorActiveNotice: string;
  connectPairQrHelp: string;
  connectPreviewQrNotice: string;
  connectQrServiceLabel: string;
  connectQrUriLabel: string;
  connectPairCodeHelp: string;
  connectPairCodeSimSuffix: string;
  connectPairingEndpointLabel: string;
  connectPairingCodeInputLabel: string;
  connectConnectEndpointLabel: string;
  connectAutoMdnsPlaceholder: string;
  connectSimPairingNotice: string;
  connectLivePairingNotice: string;
  connectPairedEndpointLabel: string;
  connectConnectedEndpointLabel: string;
  connectNotConnectedYet: string;
  connectRedactedTargetLabel: string;
  sourcesDevPublisherKeyLabel: string;
  sourcesDownloadVerifyStep3Button: string;
  sourcesCodenamePill: string;
  sourcesDiscoveredBuildsPill: string;
  sourcesUnavailableSourcesPill: string;
  sourcesUnavailableBadge: string;
  sourcesUnavailableReasonPrefix: string;
  sourcesOfficialInstallerPill: string;
  sourcesInstallerUrlLabel: string;
  sourcesBuildsCountLabel: string;
  sourcesCachedSuffix: string;
  sourcesZeroBuildsHint: string;
  sourcesAndroidBadge: string;
  sourcesShaNotProvided: string;
  sourcesUseHashButton: string;
  sourcesDownloadingHashingButton: string;
  sourcesDownloadInspectButton: string;
  sourcesAuxHeading: string;
  sourcesUseAuxHashButton: string;
  sourcesDownloadingFileButton: string;
  dropCheckMalwareDisclaimer: string;
  dropCheckOfflineManualPill: string;
  dropCheckStagedShaLabel: string;
  dropCheckWarningsHeading: string;
  dropCheckCompanionPillPrefix: string;
  dropCheckGsiInspectionOnlyPill: string;
  step5BlockedGsiNotice: string;
  oracleDescription: string;
  oracleDevKeyLabel: string;
  oracleSignatureErrorPrefix: string;
  oracleVerdictPill: string;
  oracleRegistrySignatureLabel: string;
  oracleRegistryVerifiedLabel: string;
  oracleRegistryUnverifiedLabel: string;
  oracleTrustTierLabel: string;
  oracleTrustTierPinned: string;
  oracleTrustTierUnpinned: string;
  oracleTierABadge: string;
  oracleTierBBadge: string;
  oracleWhyLabel: string;
  oraclePrerequisitesHeading: string;
  oracleMatchedRecipeHeading: string;
  oracleCodenameLabel: string;
  oracleModelsLabel: string;
  oracleSkusLabel: string;
  oracleAnySkuLabel: string;
  oracleDeviceFamilyLabel: string;
  oracleUnlockMethodLabel: string;
  oracleUnlockPolicyLabel: string;
  oracleTypedActionsLabel: string;
  oracleMatchedRomsHeading: string;
  oracleRomMinArbLabel: string;
  oracleRomNoArbLabel: string;
  oracleEvidenceHeading: string;
  oracleNextStepsHeading: string;
  oracleSafetyNotesHeading: string;
  oracleStep5R4TierBNotice: string;
  oracleStep5R4TierANotice: string;
  publicPageDescription: string;
  vaultVerifyDescription: string;
  planRehearsalHeading: string;
  planRehearsalDescription: string;
  planRehearsalZeroWritesPill: string;
  planRehearsalStockShaLabel: string;
  planRehearsalRomShaLabel: string;
  planRehearsalUseMatchedRomButton: string;
  planRehearsalConsentLabel: string;
  planRehearsalRunButton: string;
  planRehearsalRunningButton: string;
  planRehearsalRefusedPrefix: string;
  planRehearsalStepsHeading: string;
  planRehearsalDestructivePill: string;
  planRehearsalNonDestructivePill: string;
  planRehearsalUserActionPill: string;
  vaultMediaHeading: string;
  vaultMediaDescription: string;
  vaultBackupRootLabel: string;
  vaultTargetSerialLabel: string;
  vaultFoldersGroupLabel: string;
  vaultBackupRunButton: string;
  vaultBackupRunningButton: string;
  vaultVerifyManifestButton: string;
  vaultBackupResultSummary: string;
  vaultBackupAbsentFoldersNotice: string;
  vaultRestoreSectionHeading: string;
  vaultRestoreDisabledR2Notice: string;
  vaultRestoreConfirmLabel: string;
  vaultRestoreButton: string;
  vaultRestoreRunningButton: string;
  vaultRestoreSuccessNotice: string;
  familyPixelLabel: string;
  familyMotorolaLabel: string;
  familyOnePlusGlobalLabel: string;
  familyXiaomiLabel: string;
  diagAutoUploadPill: string;
  diagScrubbedPill: string;
  incidentSeverityP0Option: string;
  incidentSeverityP1Option: string;
  incidentSeverityP2Option: string;
  incidentStateUnknownOption: string;
  incidentStateFastbootOption: string;
  incidentStateRecoveryOption: string;
  incidentStateBootLoopOption: string;
  incidentStateBlackScreenOption: string;
  incidentStateBootsProblemsOption: string;
  incidentStateUsbAdbOption: string;
  incidentSymptomPlaceholder: string;
  incidentFreezeRecommendedLabel: string;
  incidentFreezeYesP0: string;
  incidentOfflineOnlyLabel: string;
  localMetricsFilesCheckedLabel: string;
  localMetricsTrustBreakdownLabel: string;
  localMetricsScansCodenamesLabel: string;
  localMetricsScansSummary: string;
  localMetricsPrivacyPostureLabel: string;
  step5StockRestoresPill: string;
  step5GuidedInstallsPill: string;
  step5ExpertUnlockedPill: string;
  step5ExpertLockedPill: string;
  step5ReadinessAriaLabel: string;
  step5ReadinessScan: string;
  step5ReadinessFastboot: string;
  step5ReadinessDropCheck: string;
  step5ReadinessPreflight: string;
  step5ReadinessStreak: string;
  step5StatusPending: string;
  step5StatusProbed: string;
  step5StatusPassed: string;
  step5StatusRunDryRun: string;
  step5ScannedProfileLabel: string;
  step5ScannedProfileNone: string;
  step5FastbootProbeLabel: string;
  step5FastbootProbeNone: string;
  step5DropCheckTrustLabel: string;
  step5DropCheckTrustNone: string;
  step5ExpectedCodenameLabel: string;
  step5ExpectedModelLabel: string;
  step5ExpectedSkuLabel: string;
  step5StockDirLabel: string;
  step5TargetSerialLabel: string;
  step5RomDirLabel: string;
  step5RomPathLabel: string;
  step5RomProjectLabel: string;
  step5RomVersionLabel: string;
  step5MotorolaKeyLabel: string;
  step5AllowAdbRebootLabel: string;
  step5UnlockConfirmedLabel: string;
  step5ExpertSummary: string;
  step5ExpertPartitionRules: string;
  step5ExpertPhraseLabel: string;
  step5ExpertPartitionsLabel: string;
  step5AllChecksPassedPill: string;
  step5PreflightBlockedPill: string;
  step5HostDiskFreePill: string;
  step5WakeLockPill: string;
  step5ZeroWritesPill: string;
  step5NoPlannedCommandsHint: string;
  step5InterruptSafePill: string;
  step5NonInterruptSafePill: string;
  step5DeviceWritePill: string;
  step5OutcomeLabel: string;
  step5RecoveredToStockNote: string;
  step5UnlockGuidanceNote: string;
  step5GuideAlignedNote: string;
}

export const TRANSLATIONS: Record<UiLocale, TranslationDictionary> = {
  en: {
    appSubtitle:
      'v{version} Preview — Read-Only Phone Scout (USB Cable & Wi-Fi ADB Discovery, Fastboot Probe & SHA-256 Checks)',
    languageLabel: 'Language / भाषा:',
    languageEnglish: 'English',
    languageHindi: 'हिन्दी',
    languageSpanish: 'Español',
    developerModeToggleLabel: 'Developer Mode (Simulator Only — OFF by default)',
    developerModeOffNotice:
      'Safe End-User Flow: read-only Scout discovery, offline signed-bundle checks, and artifact SHA-256 verification only. Device writes are compiled out of default & Nightly builds (opt-in --features test-flash test builds only; 0 phones flashed yet).',
    activeModeLabel: 'Active Transport:',
    modeSimulator: 'Simulator (crates/sim)',
    modeLive: 'Live USB Cable / Wi-Fi ADB (Read-Only)',
    liveModeNoticePrefix:
      'Live Read-Only Mode active: USB cable and Wi-Fi devices are polled every 2 seconds via resolved platform-tools (no adb tcpip, no silent drivers). Scans always target one device with -s.',
    platformToolsHeading: 'Android tools (Google SDK Platform-Tools)',
    platformToolsLicenseLabel:
      'I accept Google’s Android SDK License terms to install Android tools.',
    platformToolsInstallButton: 'Install Android tools',
    platformToolsInstallingButton: 'Installing and checking SHA-256...',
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
    gaRunButton: 'Run Simulator GA Readiness Suite',
    gaRunningButton: 'Running Simulator GA Suite...',
    gaUpdaterHeading: 'Offline Signed Auto-Update & Registry Bundle Verifier (Pinned Keys)',
    gaUpdaterManifestLabel: 'Signed Update Manifest JSON (rompilot.update.v1) or Registry Bundle JSON',
    gaUpdaterKeyLabel: 'Optional Dev-Override Ed25519 Key (64 hex chars; rejected in release)',
    gaUpdaterCheckButton: 'Verify Signed Update Manifest',
    gaUpdaterCheckingButton: 'Verifying Update Manifest...',
    gaRegistryCheckButton: 'Check Registry 1.0.0 Compatibility',
    gaRegistryCheckingButton: 'Checking Registry Compatibility...',
    navConnectTab: 'Phone',
    navSourcesTab: 'ROMs',
    navDropCheckTab: 'Files',
    navVerifyTab: 'Verdict',
    navDiagnosticsTab: 'Help',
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
    platformToolsShowDetailsButton: 'Paths & hash',
    platformToolsHideDetailsButton: 'Hide paths',
    topbarPreAlphaBadge: 'v{version} Preview',
    topbarProbeBadge: 'Read-Only USB / Wi-Fi ADB & Fastboot Probe',
    topbarFlashDisabledBadge: 'Writes Disabled (Nightly Safe)',
    topbarFlashTestBadge: 'Test Flash Build (test-flash)',
    workspaceNavLabel: 'RomPilot Workspace Navigation',
    wizardTitle: 'First-Run Guided Check',
    wizardSubtitle:
      'Follow these 4 safe read-only checkpoints in order, or jump straight to any tab below.',
    wizardProgressCount: 'Step {done} of {total} completed',
    wizardStep1Title: '1. Android tools licence',
    wizardStep1Hint: 'Accept Android SDK Terms to stage verified tools.',
    wizardStep2Title: '2. Connect Phone',
    wizardStep2Hint: 'Attach via USB cable, Wi-Fi pairing, or imported report.',
    wizardStep3Title: '3. Read-Only Scan',
    wizardStep3Hint: 'Capture redacted codename, patch, and bootloader state.',
    wizardStep4Title: '4. Check Verdict',
    wizardStep4Hint: 'Inspect device readiness and verify files.',
    wizardStatusDone: 'Done',
    wizardStatusPending: 'Next',
    wizardJumpNextButton: 'Open Verdict',
    wizardOpenStepButton: 'Go to Step {step}',
    wizardHideButton: 'Hide guide',
    wizardShowButton: 'Show guide ({done}/{total})',
    wizardAllDoneNotice:
      'Phone scanned and verdict ready. Check any file or browse official ROMs cleanly.',
    platformToolsInstalledBadge: 'Android tools ({revision}): ready',
    platformToolsNotInstalledBadge: 'Android tools ({revision}): not installed',
    platformToolsTestFlashBadge: 'Test build active',
    platformToolsReleaseKeysLabel: 'Release Keys:',
    platformToolsKeysPinned: 'Pinned',
    platformToolsKeysUnprovisioned: 'Unprovisioned (verification locked)',
    platformToolsRecheckButton: 'Check again',
    platformToolsRefreshStatusButton: 'Refresh status',
    platformToolsTermsLinkPrefix: 'Review Google Android SDK terms',
    platformToolsUnprovisionedSummary:
      'Official signing keys not added yet (compatibility lists stay unverified)',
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
    yesLabel: 'Yes',
    noLabel: 'No',
    unavailableLabel: 'Unavailable',
    naLabel: 'N/A',
    cleanLabel: 'Clean',
    noneLabel: 'None',
    platformToolsAcceptFirstError:
      'Accept Google’s Android SDK License terms first before downloading platform-tools.',
    platformToolsRuntimeError:
      'Downloading and verifying Google platform-tools requires the Tauri desktop runtime.',
    platformToolsSimulatorLabel: 'Simulator:',
    platformToolsSimulatorEnabled: 'Enabled (dev-sim)',
    platformToolsSimulatorDisabled: 'Compiled Out (Release Safe)',
    platformToolsWritesLabel: 'Device Writes:',
    platformToolsUnprovisionedDetail:
      'Production registry & release update public keys await the repository owner’s offline key ceremony (docs/security/key-ceremony.md + crates/signer). Registry bundle verification fails closed (UnknownDevice) until pinned public keys are compiled in.',
    platformToolsLicenseVerifiedLabel:
      'Verified under android-sdk-license (canonical absolute paths only)',
    platformToolsAdbBinaryLabel: 'adb Binary',
    platformToolsFastbootBinaryLabel: 'fastboot Binary',
    platformToolsAdbShaLabel: 'adb SHA-256',
    connectPreviewNotice:
      'Offline Preview (outside Tauri): Tauri IPC is unavailable in a standalone browser; no real phone was scanned.',
    connectImportedReportNotice:
      'Imported On-Device Report (rompilot.scout.v1): self-reported Android fields re-scrubbed and evaluated fail-closed (hardware_verified is false; never enables flashing).',
    connectWaitingToolsNote:
      'Waiting for Google platform-tools above to start automatic 2-second USB & Wi-Fi polling.',
    connectDiscoveryHint:
      'Automatically polling adb devices -l every 2 seconds while active. Dual USB + Wi-Fi phones merge automatically by serial (hidden), preferring USB cable.',
    connectSimPollingNotice:
      'Tauri Simulator Polling (crates/sim): querying SimTransport::default() every 2s with zero real hardware.',
    connectLivePollingNotice:
      'Live ADB Polling (Every 2s): queried local adb devices -l (USB + Wi-Fi) and adb mdns services.',
    connectSelectedStatusLabel: 'Selected Device Status:',
    connectNoDevicesHint:
      'Nothing detected yet. Plug in a USB data cable and tap Allow, or pair over Wi-Fi below. On Windows, install the phone maker’s USB driver if needed.',
    connectDeviceMeta: 'Model: {model} · Product: {product}',
    connectSelectedButton: 'Selected',
    connectSelectButton: 'Select',
    connectNoMdnsHint: 'No mDNS services listed.',
    connectFastbootProductLabel: 'Fastboot Product (S2)',
    connectFastbootUnlockedLabel: 'Unlocked',
    connectFastbootSlotLabel: 'Current Slot',
    connectFastbootArbLabel: 'Anti-Rollback (S6)',
    connectFastbootSerialLabel: 'Redacted USB Serial',
    connectLinuxUdevTitle: 'Linux USB permission required (no permissions)',
    connectLinuxUdevSubtitle:
      'Add udev rules & plugdev membership, log out/in, then restart ADB:',
    connectGuideSummary: 'USB & Connection Status Guide',
    connectGuideNothingLabel: 'Nothing detected:',
    connectGuideNothingBody:
      'try a data cable and another port; on Windows, install the phone maker’s USB driver (never installed silently).',
    connectGuideUnauthorizedLabel: 'unauthorized / authorizing:',
    connectGuideUnauthorizedBody:
      'unlock the phone and tap Allow on the USB debugging prompt.',
    connectGuideNoPermsLabel: 'no permissions (Linux):',
    connectGuideNoPermsBody:
      'run sudo apt install -y android-sdk-platform-tools-common, sudo usermod -aG plugdev "$USER", then re-login and run adb kill-server && adb devices.',
    connectGuideOfflineLabel: 'offline:',
    connectGuideOfflineBody: 'replug the USB cable or toggle USB debugging off and on.',
    connectGuideRecoveryLabel: 'recovery / sideload:',
    connectGuideRecoveryBody:
      'mode is shown for status only and never scanned as booted Android.',
    connectReportEmptyPrompt:
      'Select a connected device above and click Scan Selected Device to inspect the redacted compatibility summary and JSON / Markdown exports.',
    connectSimScanNotice:
      'Tauri Simulator Scan (crates/sim): simulated device only — hardware_verified is false.',
    connectLiveScanNotice:
      'Live Hardware ADB Scan: strictly read-only commands executed and serials redacted.',
    connectHardwareVerifiedPill: 'Hardware Verified: {value}',
    connectReadOnlyVerifiedPill: 'Read-Only Verified: {value}',
    connectCommandsExecutedPill: 'Commands Executed: {count}',
    connectRedactedPill: 'Redacted: {value}',
    connectVerdictLabel: 'Verdict',
    connectVerdictReasonLabel: 'Verdict Reason',
    connectCodenameLabel: 'Codename',
    connectModelLabel: 'Model',
    connectSkuLabel: 'SKU',
    connectAndroidPatchLabel: 'Android / Security Patch',
    connectBootloaderUnlockedLabel: 'Bootloader Unlocked',
    connectBatterySlotsLabel: 'Battery / A/B Slots',
    connectTargetRedactedLabel: 'Target (Redacted)',
    connectPairingMethodLabel: 'Pairing Method',
    connectNextCtaPrefix: 'Next: fetch official builds for',
    connectNextCtaSuffix: 'or verify a local ROM file offline.',
    connectDownloadJsonButton: 'Download JSON',
    connectDownloadMarkdownButton: 'Download Markdown',
    connectCopyMarkdownButton: 'Copy Markdown',
    connectShareSerialsPill: 'Serials & IMEIs: Redacted',
    connectShareNetworkPill: 'LAN IPs & Home Paths: Scrubbed',
    connectShareKeysPill: 'Private Keys: None',
    connectMarkdownPreviewTab: 'Markdown Preview',
    connectJsonPreviewTab: 'JSON Preview',
    connectUsbStep1:
      'Open phone Settings -> About phone (tap Build number 7 times), then enable Developer options -> USB debugging.',
    connectUsbStep2:
      'Plug the phone in with a USB data cable (charging-only cables do not expose ADB).',
    connectUsbStep3:
      'Unlock your phone and tap Allow on the Allow USB debugging? prompt. If connected over both USB and Wi-Fi, Scout merges duplicate entries automatically and prefers USB.',
    connectScoutLimitFlashTitle:
      'Read-only USB cable & Wi-Fi discovery work today; flashing does not:',
    connectScoutLimitFlashBody:
      'ADB scans over USB cable or Wi-Fi and read-only USB fastboot probes work today. Device writes are compiled out of default & Nightly builds (opt-in --features test-flash test builds only; 0 phones flashed yet; USB only per ADR D-010).',
    connectScoutLimitReadOnlyTitle: 'Zero write commands, no adb tcpip, & redacted serials:',
    connectScoutLimitReadOnlyBody:
      'Scout runs only allowlisted read-only -s queries, never switches devices to adb tcpip, and scrubs serials, IMEIs, accounts, and MACs.',
    connectSimulatorActiveNotice: 'Developer Mode: Simulator transport (crates/sim) is active.',
    connectPairQrHelp:
      'On Android: Developer options -> Wireless debugging -> Pair device with QR code.',
    connectPreviewQrNotice:
      'Offline Preview (outside Tauri): preview QR shown without Tauri IPC.',
    connectQrServiceLabel: 'Service:',
    connectQrUriLabel: 'URI:',
    connectPairCodeHelp:
      'Developer options -> Wireless debugging -> Pair device with pairing code.',
    connectPairCodeSimSuffix: 'Simulator fixture uses {endpoint} and code {code}.',
    connectPairingEndpointLabel: 'Pairing IP:port',
    connectPairingCodeInputLabel: '6-Digit Pairing Code',
    connectConnectEndpointLabel: 'Connect IP:port (optional)',
    connectAutoMdnsPlaceholder: 'auto via mDNS',
    connectSimPairingNotice:
      'Tauri Simulator Pairing (crates/sim): paired against SimulatedPhone only.',
    connectLivePairingNotice:
      'Live Wireless ADB Pairing: paired and connected over read-only Scout transport.',
    connectPairedEndpointLabel: 'Paired Endpoint',
    connectConnectedEndpointLabel: 'Connected Endpoint',
    connectNotConnectedYet: 'Not connected yet',
    connectRedactedTargetLabel: 'Redacted Target',
    sourcesDevPublisherKeyLabel:
      'Optional Dev-Override Publisher Key (64 hex chars; rejected in release)',
    sourcesDownloadVerifyStep3Button: 'Download & Verify via Step 3',
    sourcesCodenamePill: 'Codename: {codename}',
    sourcesDiscoveredBuildsPill: 'Discovered Builds: {count}',
    sourcesUnavailableSourcesPill: 'Unavailable Sources: {count}',
    sourcesUnavailableBadge: 'Unavailable',
    sourcesUnavailableReasonPrefix: 'Source unavailable (never shown as “no ROM”):',
    sourcesOfficialInstallerPill: 'Official Installer Link',
    sourcesInstallerUrlLabel: 'Installer URL:',
    sourcesBuildsCountLabel: '{count} build(s)',
    sourcesCachedSuffix: '· cached',
    sourcesZeroBuildsHint:
      'Upstream feed responded cleanly with 0 listed builds for {codename}.',
    sourcesAndroidBadge: 'Android {version}',
    sourcesShaNotProvided: 'Not provided in feed',
    sourcesUseHashButton: 'Use Hash in Drop & Check',
    sourcesDownloadingHashingButton: 'Downloading & Hashing...',
    sourcesDownloadInspectButton: 'Download & Inspect',
    sourcesAuxHeading: 'Companion Recovery / Boot Images ({count})',
    sourcesUseAuxHashButton: 'Use Aux Hash',
    sourcesDownloadingFileButton: 'Downloading {filename}...',
    dropCheckMalwareDisclaimer:
      'A file check can show that a file says it is for your phone and matches a published hash. It cannot prove an unknown ROM is free of malware.',
    dropCheckOfflineManualPill: 'Offline Manual Codename Only',
    dropCheckStagedShaLabel: 'Staged SHA-256:',
    dropCheckWarningsHeading: 'Warnings',
    dropCheckCompanionPillPrefix: 'Companion:',
    dropCheckGsiInspectionOnlyPill: 'Inspection Only — GSI Flashing Disabled (ADR 0016)',
    step5BlockedGsiNotice:
      'GSI images are inspection-only prior to M5 hardware gates — flashing disabled per ADR 0016 / R4.',
    oracleDescription:
      'Verifies an offline Ed25519-signed registry bundle exclusively against compiled-in pinned production public keys (invariants S1, S2, S3, S11). Unpinned keys are rejected in production builds; dev-key overrides can never yield Supported.',
    oracleDevKeyLabel: 'Dev-Override Verifying Key (yields Unverified, never Supported)',
    oracleSignatureErrorPrefix: 'Signature check failed closed (no downgrade to unsigned):',
    oracleVerdictPill: 'Verdict: {kind}',
    oracleRegistrySignatureLabel: 'Registry Signature:',
    oracleRegistryVerifiedLabel: 'Verified',
    oracleRegistryUnverifiedLabel: 'Unverified (Fail-Closed)',
    oracleTrustTierLabel: 'Trust Tier:',
    oracleTrustTierPinned: 'Pinned Production Key',
    oracleTrustTierUnpinned: 'Custom Key (Unpinned)',
    oracleTierABadge: 'Tier A — Hardware Attested (Guided Allowed)',
    oracleTierBBadge: 'Tier B — Experimental / Unattested (Verdict Only per R4; Test Build Only)',
    oracleWhyLabel: 'Why:',
    oraclePrerequisitesHeading: 'Prerequisites Required ({count})',
    oracleMatchedRecipeHeading: 'Matched Verified Recipe',
    oracleCodenameLabel: 'Codename',
    oracleModelsLabel: 'Models',
    oracleSkusLabel: 'SKUs',
    oracleAnySkuLabel: 'Any',
    oracleDeviceFamilyLabel: 'Device Family',
    oracleUnlockMethodLabel: 'Unlock Method',
    oracleUnlockPolicyLabel: 'Unlock Policy',
    oracleTypedActionsLabel: 'Typed Actions (S11)',
    oracleMatchedRomsHeading: 'Verified Recipe ROMs ({count})',
    oracleRomMinArbLabel: 'Min ARB: {arb}',
    oracleRomNoArbLabel: 'Min ARB: None',
    oracleEvidenceHeading: 'Verdict Evidence ({count})',
    oracleNextStepsHeading: 'Next Steps',
    oracleSafetyNotesHeading: 'Safety Guarantees',
    oracleStep5R4TierBNotice:
      'Rule R4 (Tier B / Unattested): This verdict does not attest real hardware flashing; default & Nightly builds keep writes disabled (Step 5 runs dry-run preflight or test-flash hardware tests only).',
    oracleStep5R4TierANotice:
      'Rule R4 (Tier A Attested): Hardware attestation recorded; default & Nightly builds remain read-only until Step 5 execution in an authorized build.',
    publicPageDescription:
      'Builds a redacted per-codename Markdown summary page (06_STARTUP_PLAN.md) showing identity, brand unlock posture, and trust disclaimers without leaking identifiers.',
    vaultVerifyDescription:
      'Streams and hashes an explicit non-symlink file handle on disk (audited sha2).',
    planRehearsalHeading: 'Rehearse Flash Plan (Zero Writes — v0.4 Preview)',
    planRehearsalDescription:
      'Simulates ordered planner steps and R4/S3/S4/S5/S12 safety gates against your scanned device and signed registry bundle with 0 device writes executed and zero USB subprocesses.',
    planRehearsalZeroWritesPill: '{count} device writes executed',
    planRehearsalStockShaLabel: 'Stock Restore SHA-256 (64-char hex, S4)',
    planRehearsalRomShaLabel: 'ROM Archive SHA-256 (64-char hex, S3)',
    planRehearsalUseMatchedRomButton: 'Use Selected Verified ROM SHA-256',
    planRehearsalConsentLabel:
      'I understand that unlocking the bootloader and flashing a custom ROM erases all apps, settings, and user files on this phone, and that RomPilot backs up media/shared files only (S12).',
    planRehearsalRunButton: 'Rehearse Flash Plan (0 Writes)',
    planRehearsalRunningButton: 'Rehearsing Plan…',
    planRehearsalRefusedPrefix: 'Plan refused (fail-closed):',
    planRehearsalStepsHeading: 'Ordered Plan Steps ({count}) — Codename {codename}',
    planRehearsalDestructivePill: 'Destructive',
    planRehearsalNonDestructivePill: 'Non-destructive',
    planRehearsalUserActionPill: 'Requires User Confirmation',
    vaultMediaHeading: 'Device Media Backup, Verification & Recovery (v0.3 Vault)',
    vaultMediaDescription:
      'Pulls shared folders under /sdcard/ read-only via adb pull and generates a SHA-256 manifest.json locally (0 device writes).',
    vaultBackupRootLabel: 'Local Backup Root Directory (absolute path)',
    vaultTargetSerialLabel: 'Target ADB Serial (optional)',
    vaultFoldersGroupLabel: 'Shared Media Folders (/sdcard/)',
    vaultBackupRunButton: 'Back Up Device Media (Read-Only Pull)',
    vaultBackupRunningButton: 'Pulling & Hashing Media…',
    vaultVerifyManifestButton: 'Verify Backup Manifest (SHA-256)',
    vaultBackupResultSummary:
      'Verified manifest written: {files} file(s), {size} total, {writes} device writes executed, app data included: false.',
    vaultBackupAbsentFoldersNotice: 'Folders not present on device (skipped cleanly): {folders}',
    vaultRestoreSectionHeading: 'Restore Verified Backup to Phone',
    vaultRestoreDisabledR2Notice:
      'Rule R2: Device writes are disabled in default and Nightly builds (real_flash_enabled: false). Media restore to /sdcard/ is only compiled and enabled in --features test-flash builds.',
    vaultRestoreConfirmLabel:
      'Confirm pushing SHA-256 verified media files back to /sdcard/ on the attached test phone with readback verification.',
    vaultRestoreButton: 'Restore Verified Backup to Phone',
    vaultRestoreRunningButton: 'Restoring & Verifying Readback…',
    vaultRestoreSuccessNotice: 'Restored {count} verified media file(s) to /sdcard/. {note}',
    familyPixelLabel: 'Google Pixel',
    familyMotorolaLabel: 'Motorola',
    familyOnePlusGlobalLabel: 'OnePlus Global',
    familyXiaomiLabel: 'Xiaomi (Global)',
    diagAutoUploadPill: 'auto_upload: {value}',
    diagScrubbedPill: 'scrubbed: {value}',
    incidentSeverityP0Option: 'P0 — Critical / Boot Fail / Stock Recovery',
    incidentSeverityP1Option: 'P1 — Blocked Action / Integrity Abort',
    incidentSeverityP2Option: 'P2 — Non-destructive UX / Docs Clarification',
    incidentStateUnknownOption: 'Unknown / Not Connected',
    incidentStateFastbootOption: 'Fastboot / bootloader',
    incidentStateRecoveryOption: 'Recovery',
    incidentStateBootLoopOption: 'Boot loop',
    incidentStateBlackScreenOption: 'Black screen',
    incidentStateBootsProblemsOption: 'Boots with problems',
    incidentStateUsbAdbOption: 'ADB online (USB)',
    incidentSymptomPlaceholder: 'e.g. Device stopped during verify_boot step',
    incidentFreezeRecommendedLabel: 'Freeze Recipe Recommended: {value}',
    incidentFreezeYesP0: 'Yes (P0)',
    incidentOfflineOnlyLabel: 'offline_only: {value}',
    localMetricsFilesCheckedLabel: 'Files Checked (North Star)',
    localMetricsTrustBreakdownLabel: 'Trust Breakdown',
    localMetricsScansCodenamesLabel: 'Scans & Codenames',
    localMetricsScansSummary: '{scans} scan(s) across {codenames} codename(s)',
    localMetricsPrivacyPostureLabel: 'Privacy Posture',
    step5StockRestoresPill: 'Stock Restores: {done}/5',
    step5GuidedInstallsPill: 'Guided Installs: {done}',
    step5ExpertUnlockedPill: 'Expert L1: Unlocked',
    step5ExpertLockedPill: 'Expert L1: Locked (Needs 5 Stock + 1 Guided)',
    step5ReadinessAriaLabel: 'Step 5 Readiness Progression',
    step5ReadinessScan: '1. Scan: {value}',
    step5ReadinessFastboot: '2. Fastboot: {value}',
    step5ReadinessDropCheck: '3. Drop & Check: {value}',
    step5ReadinessPreflight: '4. 8-Check Preflight: {value}',
    step5ReadinessStreak: '5. Streak Gate: {done}/5 Stock',
    step5StatusPending: 'Pending',
    step5StatusProbed: 'Probed',
    step5StatusPassed: 'Passed',
    step5StatusRunDryRun: 'Run Dry-Run',
    step5ScannedProfileLabel: 'Scanned Android Profile',
    step5ScannedProfileNone: 'None (run Step 1 USB scan)',
    step5FastbootProbeLabel: 'USB Fastboot Probe',
    step5FastbootProbeNone: 'Not probed yet',
    step5DropCheckTrustLabel: 'Step 3 Drop & Check Trust',
    step5DropCheckTrustNone: 'No inspected ROM in this session',
    step5ExpectedCodenameLabel: 'Expected Codename',
    step5ExpectedModelLabel: 'Expected Model',
    step5ExpectedSkuLabel: 'Expected SKU (optional)',
    step5StockDirLabel: 'Verified Stock Restore Directory (S4, absolute path)',
    step5TargetSerialLabel: 'Target USB Device Serial (optional override)',
    step5RomDirLabel: 'ROM Directory (Guided L2/L3)',
    step5RomPathLabel: 'Local ROM Archive Path (L2/L3 or L1)',
    step5RomProjectLabel: 'ROM Project',
    step5RomVersionLabel: 'ROM Version',
    step5MotorolaKeyLabel: 'Motorola 20-Char Unlock Key (Never logged)',
    step5AllowAdbRebootLabel: 'Allow controlled ADB reboot into bootloader / recovery',
    step5UnlockConfirmedLabel:
      'On-device physical volume/power unlock confirmation acknowledged',
    step5ExpertSummary:
      'Expert Lane (L1 Fits, unknown origin) Safety Gate — Locked until 5/5 Stock Restores + 1 Guided Install',
    step5ExpertPartitionRules:
      'Expert Lane blocks critical partitions (bootloader, radio, modem, xbl, abl, tz, hyp, devcfg, persist, efs), requires an already-unlocked bootloader plus verified S4 stock on disk, and falls back to stock via Lifeline on boot failure.',
    step5ExpertPhraseLabel: 'Type exact confirmation phrase:',
    step5ExpertPartitionsLabel: 'Optional Non-Critical Partitions (comma-separated, S8 enforced)',
    step5AllChecksPassedPill: 'All 8 Checks Passed',
    step5PreflightBlockedPill: 'Preflight Blocked',
    step5HostDiskFreePill: 'Host Disk Free: {size}',
    step5WakeLockPill: 'Wake Lock: {mechanism}',
    step5ZeroWritesPill: 'Zero Writes Executed: {value}',
    step5NoPlannedCommandsHint:
      'No write commands planned yet (verify signed bundle + stock/ROM identity match).',
    step5InterruptSafePill: 'Interrupt-Safe',
    step5NonInterruptSafePill: 'Non-Interrupt-Safe',
    step5DeviceWritePill: 'Device Write',
    step5OutcomeLabel: 'Outcome:',
    step5RecoveredToStockNote: ' · Stock recovery verified cleanly',
    step5UnlockGuidanceNote: ' · Follow on-device bootloader unlock prompt',
    step5GuideAlignedNote:
      'Aligned with docs/guides/v0.5-lifeline-recovery.md & docs/archive/next/05_REAL_FLASH.md so a second operator can complete recovery using only this guide.',
    previewHonestyLabel: 'Preview, read-only',
    previewTestBuildLabel: 'Test build active',
    deviceChipReady: '{model}, ready',
    deviceChipNone: 'No phone',
    toolsChipReady: 'Tools ready',
    toolsChipSetup: 'Tools setup',
    settingsButtonLabel: 'Settings',
    settingsMenuLabel: 'App settings menu',
    themeGroupLabel: 'Appearance',
    themeSystem: 'Auto',
    themeDark: 'Dark',
    themeLight: 'Light',
    developerModeShortLabel: 'Developer mode',
    developerModeMenuHint: 'Show simulator tools in Advanced',
    aboutButtonLabel: 'About & technical status',
    aboutDialogTitle: 'About RomPilot & technical status',
    aboutVersionLabel: 'App version',
    aboutBuildModeLabel: 'Build mode',
    aboutKeyStatusLabel: 'Signing keys',
    aboutSimulatorStatusLabel: 'Simulator tools',
    toolsDialogTitle: 'Android SDK Platform-Tools',
    closeButtonLabel: 'Close',
    navAdvancedTab: 'Advanced',
    advancedFlashHeading: 'Device flash preview',
    advancedFlashUnavailableNotice: 'Installing is not available in this preview.',
    advancedSimHeading: 'Developer simulator',
    wizardInlineStepCounter: 'Step {current} of {total}',
    wizardInlineStep1: 'Install Android tools',
    wizardInlineStep1Hint: 'Accept Google’s Android SDK terms below so this computer can inspect your phone cleanly.',
    wizardInlineStep2: 'Connect your phone',
    wizardInlineStep2Hint: 'Plug in a USB cable, pair over Wi-Fi, or import a report.',
    wizardInlineStep3: 'Scan your phone',
    wizardInlineStep3Hint: 'Run a read-only scan to read your phone model and lock state.',
    wizardInlineStep4: 'Check your verdict',
    wizardInlineStep4Hint: 'Open Verdict to see what works for your phone or check a file.',
    wizardInlineReadyTitle: 'Setup complete',
  },
  hi: {
    appSubtitle:
      'v{version} प्रीव्यू — रीड-ऑनली फ़ोन स्काउट (USB केबल व Wi-Fi ADB जांच, फ़ास्टबूट प्रोब और SHA-256 सत्यापन)',
    languageLabel: 'Language / भाषा:',
    languageEnglish: 'English',
    languageHindi: 'हिन्दी',
    languageSpanish: 'Español',
    developerModeToggleLabel: 'डेवलपर मोड (केवल सिम्युलेटर — डिफ़ॉल्ट बंद)',
    developerModeOffNotice:
      'सुरक्षित सामान्य उपयोग: केवल रीड-ऑनली स्काउट जांच, ऑफ़लाइन हस्ताक्षरित बंडल सत्यापन और फ़ाइल SHA-256 जांच सक्रिय हैं। डिफ़ॉल्ट व Nightly बिल्ड में डिवाइस लेखन कंपाइल से बाहर है (केवल --features test-flash टेस्ट बिल्ड; अभी तक 0 फ़ोन फ़्लैश हुए हैं)।',
    activeModeLabel: 'सक्रिय मोड:',
    modeSimulator: 'सिम्युलेटर (crates/sim)',
    modeLive: 'लाइव USB केबल / Wi-Fi ADB (रीड-ऑनली)',
    liveModeNoticePrefix:
      'लाइव रीड-ऑनली मोड सक्रिय है: Connect स्क्रीन खुले रहने पर हर 2 सेकंड में adb devices -l जांचा जाता है (कोई adb tcpip नहीं, कोई मौन ड्राइवर इंस्टॉल नहीं)। सभी स्कैन -s के साथ एक ही डिवाइस पर चलते हैं।',
    platformToolsHeading: 'Android टूल (Google SDK Platform-Tools)',
    platformToolsLicenseLabel:
      'मैं Android टूल इंस्टॉल करने के लिए Google की Android SDK लाइसेंस शर्तों को स्वीकार करता/करती हूँ।',
    platformToolsInstallButton: 'Android टूल इंस्टॉल करें',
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
    gaRunButton: 'सिम्युलेटर GA तत्परता जाँच चलाएँ',
    gaRunningButton: 'सिम्युलेटर GA जांच चल रही है...',
    gaUpdaterHeading: 'ऑफ़लाइन हस्ताक्षरित ऑटो-अपडेट व रजिस्ट्री 1.0.0 सत्यापनकर्ता (पिन की हुई कुंजियाँ)',
    gaUpdaterManifestLabel: 'हस्ताक्षरित अपडेट मैनिफ़ेस्ट JSON (rompilot.update.v1) या रजिस्ट्री बंडल JSON',
    gaUpdaterKeyLabel: 'वैकल्पिक देव-ओवरराइड कुंजी (रिलीज़ बिल्ड में अस्वीकृत)',
    gaUpdaterCheckButton: 'हस्ताक्षरित अपडेट सत्यापित करें',
    gaUpdaterCheckingButton: 'अपडेट सत्यापन जारी...',
    gaRegistryCheckButton: 'रजिस्ट्री 1.0.0 संगतता जाँचें',
    gaRegistryCheckingButton: 'रजिस्ट्री संगतता जाँच जारी...',
    navConnectTab: 'फ़ोन',
    navSourcesTab: 'ROM',
    navDropCheckTab: 'फ़ाइलें',
    navVerifyTab: 'निर्णय',
    navDiagnosticsTab: 'सहायता',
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
    platformToolsShowDetailsButton: 'पथ और हैश',
    platformToolsHideDetailsButton: 'पथ छिपाएँ',
    topbarPreAlphaBadge: 'v{version} प्रीव्यू',
    topbarProbeBadge: 'रीड-ऑनली USB / Wi-Fi ADB व फ़ास्टबूट जांच',
    topbarFlashDisabledBadge: 'लेखन अक्षम (Nightly सुरक्षित)',
    topbarFlashTestBadge: 'टेस्ट फ़्लैश बिल्ड (test-flash)',
    workspaceNavLabel: 'RomPilot कार्यक्षेत्र नेविगेशन',
    wizardTitle: 'प्रथम-उपयोग गाइडेड जांच',
    wizardSubtitle:
      'नीचे दिए गए 4 सुरक्षित रीड-ऑनली चरण क्रम से पूरे करें, या सीधे किसी भी टैब पर जाएँ।',
    wizardProgressCount: '{total} में से {done} चरण पूर्ण',
    wizardStep1Title: '1. Android टूल लाइसेंस',
    wizardStep1Hint: 'सत्यापित टूल पाने के लिए Android SDK शर्तें स्वीकार करें।',
    wizardStep2Title: '2. फ़ोन जोड़ें',
    wizardStep2Hint: 'USB केबल, Wi-Fi पेयरिंग या आयातित रिपोर्ट से जोड़ें।',
    wizardStep3Title: '3. रीड-ऑनली स्कैन',
    wizardStep3Hint: 'गोपनीयता-शोधित कोडनेम, पैच व बूटलोडर स्थिति प्राप्त करें।',
    wizardStep4Title: '4. निर्णय देखें',
    wizardStep4Hint: 'अपने फ़ोन की संगतता और फ़ाइलें जाँचें।',
    wizardStatusDone: 'पूर्ण',
    wizardStatusPending: 'अगला',
    wizardJumpNextButton: 'निर्णय खोलें',
    wizardOpenStepButton: 'चरण {step} खोलें',
    wizardHideButton: 'गाइड छिपाएँ',
    wizardShowButton: 'गाइड दिखाएँ ({done}/{total})',
    wizardAllDoneNotice:
      'फ़ोन स्कैन व निर्णय तैयार है। अब किसी भी फ़ाइल की जांच करें या आधिकारिक ROM देखें।',
    platformToolsInstalledBadge: 'Android टूल ({revision}): तैयार',
    platformToolsNotInstalledBadge: 'Android टूल ({revision}): इंस्टॉल नहीं है',
    platformToolsTestFlashBadge: 'टेस्ट बिल्ड सक्रिय',
    platformToolsReleaseKeysLabel: 'रिलीज़ कुंजियाँ:',
    platformToolsKeysPinned: 'पिन की गई (Pinned)',
    platformToolsKeysUnprovisioned: 'अप्रावधानित (सत्यापन अवरुद्ध)',
    platformToolsRecheckButton: 'पुनः जांचें',
    platformToolsRefreshStatusButton: 'स्थिति ताज़ा करें',
    platformToolsTermsLinkPrefix: 'Google Android SDK शर्तें देखें',
    platformToolsUnprovisionedSummary:
      'आधिकारिक हस्ताक्षर कुंजियाँ अभी नहीं जोड़ी गईं (संगतता सूची असत्यापित रहती है)',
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
    yesLabel: 'हाँ',
    noLabel: 'नहीं',
    unavailableLabel: 'अनुपलब्ध',
    naLabel: 'लागू नहीं',
    cleanLabel: 'स्वच्छ',
    noneLabel: 'कोई नहीं',
    platformToolsAcceptFirstError:
      'Platform-Tools डाउनलोड करने से पहले Google की Android SDK लाइसेंस शर्तें स्वीकार करें।',
    platformToolsRuntimeError:
      'Google Platform-Tools डाउनलोड व सत्यापित करने के लिए Tauri डेस्कटॉप रनटाइम आवश्यक है।',
    platformToolsSimulatorLabel: 'सिम्युलेटर:',
    platformToolsSimulatorEnabled: 'सक्रिय (dev-sim)',
    platformToolsSimulatorDisabled: 'कंपाइल से बाहर (रिलीज़ सुरक्षित)',
    platformToolsWritesLabel: 'डिवाइस लेखन:',
    platformToolsUnprovisionedDetail:
      'उत्पादन रजिस्ट्री व रिलीज़ अपडेट सार्वजनिक कुंजियाँ रिपॉज़िटरी स्वामी की ऑफ़लाइन कुंजी प्रक्रिया (docs/security/key-ceremony.md + crates/signer) की प्रतीक्षा में हैं। पिन की गई कुंजियाँ जुड़ने तक रजिस्ट्री बंडल जाँच Fail-Closed (UnknownDevice) रहती है।',
    platformToolsLicenseVerifiedLabel:
      'android-sdk-license के अंतर्गत सत्यापित (केवल कैनोनिकल पूर्ण पथ)',
    platformToolsAdbBinaryLabel: 'adb बाइनरी',
    platformToolsFastbootBinaryLabel: 'fastboot बाइनरी',
    platformToolsAdbShaLabel: 'adb SHA-256',
    connectPreviewNotice:
      'ऑफ़लाइन पूर्वावलोकन (Tauri के बाहर): ब्राउज़र में Tauri IPC उपलब्ध नहीं है; कोई वास्तविक फ़ोन स्कैन नहीं हुआ।',
    connectImportedReportNotice:
      'आयातित ऑन-डिवाइस रिपोर्ट (rompilot.scout.v1): फ़ोन द्वारा बताए गए फ़ील्ड पुनः शोधित कर Fail-Closed जाँचे गए (hardware_verified false है; फ़्लैशिंग सक्षम नहीं करता)।',
    connectWaitingToolsNote:
      'हर 2 सेकंड की स्वचालित USB व Wi-Fi जांच शुरू करने के लिए ऊपर Google Platform-Tools की प्रतीक्षा है।',
    connectDiscoveryHint:
      'सक्रिय रहने पर हर 2 सेकंड में adb devices -l स्वतः जाँचा जाता है। दोहरे USB + Wi-Fi फ़ोन सीरियल (छिपा हुआ) से स्वतः मर्ज होकर USB केबल को प्राथमिकता देते हैं।',
    connectSimPollingNotice:
      'Tauri सिम्युलेटर पोलिंग (crates/sim): शून्य वास्तविक हार्डवेयर के साथ हर 2 सेकंड में SimTransport::default() की जांच।',
    connectLivePollingNotice:
      'लाइव ADB पोलिंग (हर 2 सेकंड): स्थानीय adb devices -l (USB + Wi-Fi) व adb mdns services जाँचा गया।',
    connectSelectedStatusLabel: 'चयनित डिवाइस स्थिति:',
    connectNoDevicesHint:
      'अभी कोई डिवाइस नहीं मिला। USB डेटा केबल जोड़कर Allow टैप करें, या नीचे Wi-Fi से पेयर करें। Windows पर आवश्यकता हो तो निर्माता का USB ड्राइवर इंस्टॉल करें।',
    connectDeviceMeta: 'मॉडल: {model} · उत्पाद: {product}',
    connectSelectedButton: 'चयनित',
    connectSelectButton: 'चुनें',
    connectNoMdnsHint: 'कोई mDNS सेवा सूचीबद्ध नहीं है।',
    connectFastbootProductLabel: 'फ़ास्टबूट उत्पाद (S2)',
    connectFastbootUnlockedLabel: 'अनलॉक',
    connectFastbootSlotLabel: 'वर्तमान स्लॉट',
    connectFastbootArbLabel: 'एंटी-रोलबैक (S6)',
    connectFastbootSerialLabel: 'शोधित USB सीरियल',
    connectLinuxUdevTitle: 'Linux USB अनुमति आवश्यक (no permissions)',
    connectLinuxUdevSubtitle:
      'udev नियम व plugdev सदस्यता जोड़ें, लॉग आउट/इन करें, फिर ADB पुनः शुरू करें:',
    connectGuideSummary: 'USB और कनेक्शन स्थिति मार्गदर्शिका',
    connectGuideNothingLabel: 'कुछ नहीं मिला:',
    connectGuideNothingBody:
      'डेटा केबल और दूसरा पोर्ट आज़माएँ; Windows पर निर्माता का USB ड्राइवर इंस्टॉल करें (कभी चुपचाप इंस्टॉल नहीं होता)।',
    connectGuideUnauthorizedLabel: 'unauthorized / authorizing:',
    connectGuideUnauthorizedBody:
      'फ़ोन अनलॉक करें और USB डिबगिंग संवाद पर Allow टैप करें।',
    connectGuideNoPermsLabel: 'no permissions (Linux):',
    connectGuideNoPermsBody:
      'sudo apt install -y android-sdk-platform-tools-common और sudo usermod -aG plugdev "$USER" चलाएँ, फिर री-लॉगिन कर adb kill-server && adb devices चलाएँ।',
    connectGuideOfflineLabel: 'offline:',
    connectGuideOfflineBody: 'USB केबल फिर से जोड़ें या USB debugging बंद कर चालू करें।',
    connectGuideRecoveryLabel: 'recovery / sideload:',
    connectGuideRecoveryBody:
      'मोड केवल स्थिति दर्शाता है और बूटेड Android के रूप में स्कैन नहीं होता।',
    connectReportEmptyPrompt:
      'गोपनीयता-शोधित संगतता सारांश और JSON / Markdown निर्यात देखने के लिए ऊपर जुड़ा हुआ डिवाइस चुनें और चयनित डिवाइस स्कैन करें पर क्लिक करें।',
    connectSimScanNotice:
      'Tauri सिम्युलेटर स्कैन (crates/sim): केवल सिम्युलेटेड डिवाइस — hardware_verified false है।',
    connectLiveScanNotice:
      'लाइव हार्डवेयर ADB स्कैन: पूर्णतः रीड-ऑनली कमांड चले और सीरियल शोधित किए गए।',
    connectHardwareVerifiedPill: 'हार्डवेयर सत्यापित: {value}',
    connectReadOnlyVerifiedPill: 'रीड-ऑनली सत्यापित: {value}',
    connectCommandsExecutedPill: 'निष्पादित कमांड: {count}',
    connectRedactedPill: 'शोधित: {value}',
    connectVerdictLabel: 'निर्णय',
    connectVerdictReasonLabel: 'निर्णय कारण',
    connectCodenameLabel: 'कोडनेम',
    connectModelLabel: 'मॉडल',
    connectSkuLabel: 'SKU',
    connectAndroidPatchLabel: 'Android / सुरक्षा पैच',
    connectBootloaderUnlockedLabel: 'बूटलोडर अनलॉक',
    connectBatterySlotsLabel: 'बैटरी / A/B स्लॉट',
    connectTargetRedactedLabel: 'लक्ष्य (शोधित)',
    connectPairingMethodLabel: 'पेयरिंग विधि',
    connectNextCtaPrefix: 'अगला कदम: इसके लिए आधिकारिक बिल्ड देखें',
    connectNextCtaSuffix: 'या ऑफ़लाइन स्थानीय ROM फ़ाइल की जांच करें।',
    connectDownloadJsonButton: 'JSON डाउनलोड करें',
    connectDownloadMarkdownButton: 'Markdown डाउनलोड करें',
    connectCopyMarkdownButton: 'Markdown कॉपी करें',
    connectShareSerialsPill: 'सीरियल व IMEI: शोधित',
    connectShareNetworkPill: 'LAN IP व होम पथ: साफ़',
    connectShareKeysPill: 'निजी कुंजियाँ: कोई नहीं',
    connectMarkdownPreviewTab: 'Markdown पूर्वावलोकन',
    connectJsonPreviewTab: 'JSON पूर्वावलोकन',
    connectUsbStep1:
      'फ़ोन की Settings -> About phone खोलें (Build number 7 बार टैप करें), फिर Developer options -> USB debugging चालू करें।',
    connectUsbStep2:
      'फ़ोन को USB डेटा केबल से जोड़ें (केवल चार्जिंग केबल ADB नहीं दिखातीं)।',
    connectUsbStep3:
      'फ़ोन अनलॉक कर Allow USB debugging? संवाद पर Allow टैप करें। USB और Wi-Fi दोनों जुड़े होने पर Scout डुप्लिकेट प्रविष्टियाँ मर्ज कर USB को प्राथमिकता देता है।',
    connectScoutLimitFlashTitle:
      'रीड-ऑनली USB केबल व Wi-Fi खोज आज काम करती है; फ़्लैशिंग नहीं:',
    connectScoutLimitFlashBody:
      'USB केबल या Wi-Fi पर ADB स्कैन और रीड-ऑनली USB फ़ास्टबूट प्रोब आज काम करते हैं। डिफ़ॉल्ट व Nightly बिल्ड में डिवाइस लेखन कंपाइल से बाहर है (केवल --features test-flash टेस्ट बिल्ड; अभी 0 फ़ोन फ़्लैश हुए; ADR D-010 के तहत केवल USB)।',
    connectScoutLimitReadOnlyTitle: 'शून्य राइट कमांड, कोई adb tcpip नहीं व शोधित सीरियल:',
    connectScoutLimitReadOnlyBody:
      'Scout केवल अनुमति-सूचीबद्ध रीड-ऑनली -s कमांड चलाता है, डिवाइस को कभी adb tcpip पर नहीं बदलता और सीरियल, IMEI, खाते व MAC हटाता है।',
    connectSimulatorActiveNotice: 'डेवलपर मोड: सिम्युलेटर ट्रांसपोर्ट (crates/sim) सक्रिय है।',
    connectPairQrHelp:
      'Android पर: Developer options -> Wireless debugging -> Pair device with QR code।',
    connectPreviewQrNotice:
      'ऑफ़लाइन पूर्वावलोकन (Tauri के बाहर): Tauri IPC के बिना पूर्वावलोकन QR दिखाया गया है।',
    connectQrServiceLabel: 'सेवा:',
    connectQrUriLabel: 'URI:',
    connectPairCodeHelp:
      'Developer options -> Wireless debugging -> Pair device with pairing code।',
    connectPairCodeSimSuffix: 'सिम्युलेटर मान {endpoint} और कोड {code} उपयोग करता है।',
    connectPairingEndpointLabel: 'पेयरिंग IP:port',
    connectPairingCodeInputLabel: '6-अंकीय पेयरिंग कोड',
    connectConnectEndpointLabel: 'कनेक्ट IP:port (वैकल्पिक)',
    connectAutoMdnsPlaceholder: 'mDNS द्वारा स्वतः',
    connectSimPairingNotice:
      'Tauri सिम्युलेटर पेयरिंग (crates/sim): केवल SimulatedPhone से पेयर हुआ।',
    connectLivePairingNotice:
      'लाइव वायरलेस ADB पेयरिंग: रीड-ऑनली Scout ट्रांसपोर्ट पर पेयर व कनेक्ट हुआ।',
    connectPairedEndpointLabel: 'पेयर किया गया एंडपॉइंट',
    connectConnectedEndpointLabel: 'कनेक्टेड एंडपॉइंट',
    connectNotConnectedYet: 'अभी कनेक्ट नहीं हुआ',
    connectRedactedTargetLabel: 'शोधित लक्ष्य',
    sourcesDevPublisherKeyLabel:
      'वैकल्पिक देव-ओवरराइड पब्लिशर कुंजी (64 हेक्स वर्ण; रिलीज़ में अस्वीकृत)',
    sourcesDownloadVerifyStep3Button: 'डाउनलोड कर चरण 3 से जाँचें',
    sourcesCodenamePill: 'कोडनेम: {codename}',
    sourcesDiscoveredBuildsPill: 'खोजे गए बिल्ड: {count}',
    sourcesUnavailableSourcesPill: 'अनुपलब्ध स्रोत: {count}',
    sourcesUnavailableBadge: 'अनुपलब्ध',
    sourcesUnavailableReasonPrefix: 'स्रोत अनुपलब्ध (कभी "कोई ROM नहीं" नहीं दिखाया जाता):',
    sourcesOfficialInstallerPill: 'आधिकारिक इंस्टॉलर लिंक',
    sourcesInstallerUrlLabel: 'इंस्टॉलर URL:',
    sourcesBuildsCountLabel: '{count} बिल्ड',
    sourcesCachedSuffix: '· कैश्ड',
    sourcesZeroBuildsHint:
      'अपस्ट्रीम फ़ीड ने {codename} के लिए 0 बिल्ड के साथ स्पष्ट उत्तर दिया।',
    sourcesAndroidBadge: 'Android {version}',
    sourcesShaNotProvided: 'फ़ीड में उपलब्ध नहीं',
    sourcesUseHashButton: 'Drop & Check में हैश भरें',
    sourcesDownloadingHashingButton: 'डाउनलोड व हैशिंग जारी...',
    sourcesDownloadInspectButton: 'डाउनलोड व जांचें',
    sourcesAuxHeading: 'सहयोगी रिकवरी / बूट इमेज ({count})',
    sourcesUseAuxHashButton: 'सहायक हैश भरें',
    sourcesDownloadingFileButton: '{filename} डाउनलोड हो रहा है...',
    dropCheckMalwareDisclaimer:
      'फ़ाइल जांच यह दिखा सकती है कि फ़ाइल आपके फ़ोन के लिए बनी है और प्रकाशित हैश से मेल खाती है। यह किसी अज्ञात ROM के मैलवेयर-मुक्त होने की गारंटी नहीं दे सकती।',
    dropCheckOfflineManualPill: 'केवल ऑफ़लाइन मैनुअल कोडनेम',
    dropCheckStagedShaLabel: 'स्टेज किया गया SHA-256:',
    dropCheckWarningsHeading: 'चेतावनियाँ',
    dropCheckCompanionPillPrefix: 'सह-फ़ाइल:',
    dropCheckGsiInspectionOnlyPill: 'केवल निरीक्षण — GSI फ़्लैशिंग अक्षम (ADR 0016)',
    step5BlockedGsiNotice:
      'M5 हार्डवेयर गेट से पहले GSI इमेज केवल निरीक्षण हेतु हैं — ADR 0016 / R4 के अनुसार फ़्लैशिंग अक्षम है।',
    oracleDescription:
      'ऑफ़लाइन Ed25519-हस्ताक्षरित रजिस्ट्री बंडल को केवल संकलित पिन की गई उत्पादन सार्वजनिक कुंजियों (नियम S1, S2, S3, S11) के विरुद्ध सत्यापित करता है। उत्पादन बिल्ड में बिना पिन की कुंजियाँ अस्वीकृत होती हैं; देव-कुंजी कभी Supported नहीं दे सकती।',
    oracleDevKeyLabel: 'देव-ओवरराइड सत्यापन कुंजी (Unverified देता है, कभी Supported नहीं)',
    oracleSignatureErrorPrefix: 'हस्ताक्षर जांच Fail-Closed रही (अहस्ताक्षरित पर डाउनग्रेड नहीं):',
    oracleVerdictPill: 'निर्णय: {kind}',
    oracleRegistrySignatureLabel: 'रजिस्ट्री हस्ताक्षर:',
    oracleRegistryVerifiedLabel: 'सत्यापित',
    oracleRegistryUnverifiedLabel: 'असत्यापित (Fail-Closed)',
    oracleTrustTierLabel: 'ट्रस्ट स्तर:',
    oracleTrustTierPinned: 'पिन की गई उत्पादन कुंजी',
    oracleTrustTierUnpinned: 'कस्टम कुंजी (बिना पिन)',
    oracleTierABadge: 'टियर A — हार्डवेयर प्रमाणित (गाइडेड अनुमत)',
    oracleTierBBadge: 'टियर B — प्रयोगात्मक / अप्रमाणित (R4 के तहत केवल निर्णय; केवल टेस्ट बिल्ड)',
    oracleWhyLabel: 'कारण:',
    oraclePrerequisitesHeading: 'आवश्यक पूर्व-शर्तें ({count})',
    oracleMatchedRecipeHeading: 'मिलान हुई सत्यापित रेसिपी',
    oracleCodenameLabel: 'कोडनेम',
    oracleModelsLabel: 'मॉडल',
    oracleSkusLabel: 'SKU',
    oracleAnySkuLabel: 'कोई भी',
    oracleDeviceFamilyLabel: 'डिवाइस परिवार',
    oracleUnlockMethodLabel: 'अनलॉक विधि',
    oracleUnlockPolicyLabel: 'अनलॉक नीति',
    oracleTypedActionsLabel: 'टाइप्ड क्रियाएँ (S11)',
    oracleMatchedRomsHeading: 'सत्यापित रेसिपी ROM ({count})',
    oracleRomMinArbLabel: 'न्यूनतम ARB: {arb}',
    oracleRomNoArbLabel: 'न्यूनतम ARB: कोई नहीं',
    oracleEvidenceHeading: 'निर्णय साक्ष्य ({count})',
    oracleNextStepsHeading: 'अगले कदम',
    oracleSafetyNotesHeading: 'सुरक्षा गारंटी',
    oracleStep5R4TierBNotice:
      'नियम R4 (टियर B / अप्रमाणित): यह निर्णय वास्तविक हार्डवेयर फ़्लैशिंग को प्रमाणित नहीं करता; डिफ़ॉल्ट व Nightly बिल्ड में लेखन अक्षम रहता है (चरण 5 केवल ड्राई-रन प्रीफ़्लाइट या test-flash परीक्षण चलाता है)।',
    oracleStep5R4TierANotice:
      'नियम R4 (टियर A प्रमाणित): हार्डवेयर प्रमाणीकरण दर्ज है; अधिकृत बिल्ड में चरण 5 निष्पादन तक डिफ़ॉल्ट व Nightly बिल्ड रीड-ऑनली रहते हैं।',
    publicPageDescription:
      'बिना पहचानकर्ता लीक किए कोडनेम के अनुसार पहचान, ब्रांड अनलॉक स्थिति और भरोसा अस्वीकरण दर्शाने वाला गोपनीयता-शोधित Markdown सारांश पृष्ठ (06_STARTUP_PLAN.md) बनाता है।',
    vaultVerifyDescription:
      'डिस्क पर स्पष्ट गैर-सिमलिंक फ़ाइल हैंडल को स्ट्रीम कर हैश करता है (ऑडिटेड sha2)।',
    planRehearsalHeading: 'फ़्लैश प्लान पूर्वाभ्यास (शून्य लेखन — v0.4 पूर्वावलोकन)',
    planRehearsalDescription:
      'आपके स्कैन किए गए डिवाइस और हस्ताक्षरित रजिस्ट्री बंडल पर क्रमबद्ध प्लानर चरणों व R4/S3/S4/S5/S12 सुरक्षा द्वारों का पूर्वाभ्यास करता है — 0 डिवाइस लेखन और शून्य USB सबप्रोसेस।',
    planRehearsalZeroWritesPill: '{count} डिवाइस लेखन निष्पादित',
    planRehearsalStockShaLabel: 'स्टॉक रीस्टोर SHA-256 (64-अक्षर हेक्स, S4)',
    planRehearsalRomShaLabel: 'ROM आर्काइव SHA-256 (64-अक्षर हेक्स, S3)',
    planRehearsalUseMatchedRomButton: 'चयनित सत्यापित ROM SHA-256 भरें',
    planRehearsalConsentLabel:
      'मैं समझता/समझती हूँ कि बूटलोडर अनलॉक करने और कस्टम ROM फ़्लैश करने से फ़ोन के सभी ऐप्स, सेटिंग्स व उपयोगकर्ता फ़ाइलें मिट जाती हैं, और RomPilot केवल मीडिया/साझा फ़ाइलों का बैकअप लेता है (S12)।',
    planRehearsalRunButton: 'फ़्लैश प्लान पूर्वाभ्यास चलाएँ (0 लेखन)',
    planRehearsalRunningButton: 'प्लान पूर्वाभ्यास जारी…',
    planRehearsalRefusedPrefix: 'प्लान अस्वीकृत (फ़ेल-क्लोज़्ड):',
    planRehearsalStepsHeading: 'क्रमबद्ध प्लान चरण ({count}) — कोडनेम {codename}',
    planRehearsalDestructivePill: 'विनाशकारी',
    planRehearsalNonDestructivePill: 'गैर-विनाशकारी',
    planRehearsalUserActionPill: 'उपयोगकर्ता पुष्टि आवश्यक',
    vaultMediaHeading: 'डिवाइस मीडिया बैकअप, सत्यापन और पुनर्स्थापना (v0.3 Vault)',
    vaultMediaDescription:
      'adb pull द्वारा /sdcard/ के साझा फ़ोल्डर केवल-पठन रूप में खींचता है और स्थानीय रूप से SHA-256 manifest.json बनाता है (0 डिवाइस लेखन)।',
    vaultBackupRootLabel: 'स्थानीय बैकअप रूट निर्देशिका (पूर्ण पथ)',
    vaultTargetSerialLabel: 'लक्ष्य ADB सीरियल (वैकल्पिक)',
    vaultFoldersGroupLabel: 'साझा मीडिया फ़ोल्डर (/sdcard/)',
    vaultBackupRunButton: 'डिवाइस मीडिया बैकअप लें (केवल-पठन पुल)',
    vaultBackupRunningButton: 'मीडिया खींचा और हैश किया जा रहा है…',
    vaultVerifyManifestButton: 'बैकअप मैनिफ़ेस्ट सत्यापित करें (SHA-256)',
    vaultBackupResultSummary:
      'सत्यापित मैनिफ़ेस्ट सहेजा गया: {files} फ़ाइल(एँ), कुल {size}, {writes} डिवाइस लेखन निष्पादित, ऐप डेटा शामिल: नहीं।',
    vaultBackupAbsentFoldersNotice: 'डिवाइस पर अनुपस्थित फ़ोल्डर (साफ़ छोड़े गए): {folders}',
    vaultRestoreSectionHeading: 'सत्यापित बैकअप फ़ोन पर पुनर्स्थापित करें',
    vaultRestoreDisabledR2Notice:
      'नियम R2: डिफ़ॉल्ट और Nightly बिल्ड में डिवाइस लेखन अक्षम है (real_flash_enabled: false)। /sdcard/ पर मीडिया पुनर्स्थापना केवल --features test-flash बिल्ड में सक्षम होती है।',
    vaultRestoreConfirmLabel:
      'संलग्न परीक्षण फ़ोन के /sdcard/ पर SHA-256 सत्यापित मीडिया फ़ाइलें रीडबैक सत्यापन के साथ भेजने की पुष्टि करें।',
    vaultRestoreButton: 'सत्यापित बैकअप फ़ोन पर पुनर्स्थापित करें',
    vaultRestoreRunningButton: 'पुनर्स्थापना और रीडबैक सत्यापन जारी…',
    vaultRestoreSuccessNotice: '/sdcard/ पर {count} सत्यापित मीडिया फ़ाइल(एँ) पुनर्स्थापित की गईं। {note}',
    familyPixelLabel: 'Google Pixel',
    familyMotorolaLabel: 'Motorola',
    familyOnePlusGlobalLabel: 'OnePlus Global',
    familyXiaomiLabel: 'Xiaomi (Global)',
    diagAutoUploadPill: 'auto_upload: {value}',
    diagScrubbedPill: 'शोधित: {value}',
    incidentSeverityP0Option: 'P0 — गंभीर / बूट विफल / स्टॉक रिकवरी',
    incidentSeverityP1Option: 'P1 — अवरुद्ध क्रिया / अखंडता विफलता',
    incidentSeverityP2Option: 'P2 — गैर-विनाशकारी UX / दस्तावेज़ स्पष्टीकरण',
    incidentStateUnknownOption: 'अज्ञात / कनेक्ट नहीं है',
    incidentStateFastbootOption: 'फ़ास्टबूट / बूटलोडर',
    incidentStateRecoveryOption: 'रिकवरी',
    incidentStateBootLoopOption: 'बूट लूप',
    incidentStateBlackScreenOption: 'काली स्क्रीन',
    incidentStateBootsProblemsOption: 'समस्याओं के साथ बूट होता है',
    incidentStateUsbAdbOption: 'ADB ऑनलाइन (USB)',
    incidentSymptomPlaceholder: 'जैसे verify_boot चरण पर डिवाइस रुक गया',
    incidentFreezeRecommendedLabel: 'रेसिपी फ़्रीज़ अनुशंसित: {value}',
    incidentFreezeYesP0: 'हाँ (P0)',
    incidentOfflineOnlyLabel: 'offline_only: {value}',
    localMetricsFilesCheckedLabel: 'जाँची गई फ़ाइलें (North Star)',
    localMetricsTrustBreakdownLabel: 'ट्रस्ट विभाजन',
    localMetricsScansCodenamesLabel: 'स्कैन व कोडनेम',
    localMetricsScansSummary: '{codenames} कोडनेम पर {scans} स्कैन',
    localMetricsPrivacyPostureLabel: 'गोपनीयता स्थिति',
    step5StockRestoresPill: 'स्टॉक रिस्टोर: {done}/5',
    step5GuidedInstallsPill: 'गाइडेड इंस्टॉल: {done}',
    step5ExpertUnlockedPill: 'एक्सपर्ट L1: अनलॉक',
    step5ExpertLockedPill: 'एक्सपर्ट L1: लॉक (5 स्टॉक + 1 गाइडेड आवश्यक)',
    step5ReadinessAriaLabel: 'चरण 5 तैयारी प्रगति',
    step5ReadinessScan: '1. स्कैन: {value}',
    step5ReadinessFastboot: '2. फ़ास्टबूट: {value}',
    step5ReadinessDropCheck: '3. फ़ाइल जाँच: {value}',
    step5ReadinessPreflight: '4. 8-जाँच प्रीफ़्लाइट: {value}',
    step5ReadinessStreak: '5. स्ट्रीक गेट: {done}/5 स्टॉक',
    step5StatusPending: 'लंबित',
    step5StatusProbed: 'जाँचा गया',
    step5StatusPassed: 'उत्तीर्ण',
    step5StatusRunDryRun: 'ड्राई-रन चलाएँ',
    step5ScannedProfileLabel: 'स्कैन किया गया Android प्रोफ़ाइल',
    step5ScannedProfileNone: 'कोई नहीं (चरण 1 USB स्कैन चलाएँ)',
    step5FastbootProbeLabel: 'USB फ़ास्टबूट प्रोब',
    step5FastbootProbeNone: 'अभी जांच नहीं हुई',
    step5DropCheckTrustLabel: 'चरण 3 Drop & Check भरोसा',
    step5DropCheckTrustNone: 'इस सत्र में कोई फ़ाइल नहीं जाँची गई',
    step5ExpectedCodenameLabel: 'अपेक्षित कोडनेम',
    step5ExpectedModelLabel: 'अपेक्षित मॉडल',
    step5ExpectedSkuLabel: 'अपेक्षित SKU (वैकल्पिक)',
    step5StockDirLabel: 'सत्यापित स्टॉक रिस्टोर फ़ोल्डर (S4, पूर्ण पथ)',
    step5TargetSerialLabel: 'लक्ष्य USB डिवाइस सीरियल (वैकल्पिक ओवरराइड)',
    step5RomDirLabel: 'ROM फ़ोल्डर (गाइडेड L2/L3)',
    step5RomPathLabel: 'स्थानीय ROM आर्काइव पथ (L2/L3 या L1)',
    step5RomProjectLabel: 'ROM प्रोजेक्ट',
    step5RomVersionLabel: 'ROM संस्करण',
    step5MotorolaKeyLabel: 'Motorola 20-अक्षर अनलॉक कुंजी (कभी लॉग नहीं होती)',
    step5AllowAdbRebootLabel: 'बूटलोडर / रिकवरी में नियंत्रित ADB रीबूट की अनुमति दें',
    step5UnlockConfirmedLabel:
      'फ़ोन पर वॉल्यूम/पावर बटन से अनलॉक पुष्टि स्वीकार की गई',
    step5ExpertSummary:
      'एक्सपर्ट लेन (L1 केवल फिट, अज्ञात स्रोत) सुरक्षा द्वार — 5/5 स्टॉक रिस्टोर + 1 गाइडेड इंस्टॉल तक बंद',
    step5ExpertPartitionRules:
      'एक्सपर्ट लेन महत्वपूर्ण पार्टीशन (bootloader, radio, modem, xbl, abl, tz, hyp, devcfg, persist, efs) अवरुद्ध करता है, पहले से अनलॉक बूटलोडर व डिस्क पर सत्यापित S4 स्टॉक मांगता है और बूट विफल होने पर Lifeline से स्टॉक पर लौटता है।',
    step5ExpertPhraseLabel: 'सटीक पुष्टिकरण वाक्य लिखें:',
    step5ExpertPartitionsLabel: 'वैकल्पिक गैर-महत्वपूर्ण पार्टीशन (अल्पविराम से अलग, S8 लागू)',
    step5AllChecksPassedPill: 'सभी 8 जाँचें उत्तीर्ण',
    step5PreflightBlockedPill: 'प्रीफ़्लाइट अवरुद्ध',
    step5HostDiskFreePill: 'होस्ट डिस्क खाली: {size}',
    step5WakeLockPill: 'वेक लॉक: {mechanism}',
    step5ZeroWritesPill: 'शून्य लेखन निष्पादित: {value}',
    step5NoPlannedCommandsHint:
      'अभी कोई राइट कमांड योजनाबद्ध नहीं है (हस्ताक्षरित बंडल + स्टॉक/ROM पहचान मिलान सत्यापित करें)।',
    step5InterruptSafePill: 'विघ्न-सुरक्षित',
    step5NonInterruptSafePill: 'गैर-विघ्न-सुरक्षित',
    step5DeviceWritePill: 'डिवाइस लेखन',
    step5OutcomeLabel: 'परिणाम:',
    step5RecoveredToStockNote: ' · स्टॉक रिकवरी स्वच्छता से सत्यापित',
    step5UnlockGuidanceNote: ' · फ़ोन पर बूटलोडर अनलॉक निर्देश का पालन करें',
    step5GuideAlignedNote:
      'docs/guides/v0.5-lifeline-recovery.md और docs/archive/next/05_REAL_FLASH.md के अनुरूप ताकि दूसरा व्यक्ति भी केवल इस गाइड से रिकवरी पूरी कर सके।',
    previewHonestyLabel: 'प्रीव्यू, केवल रीड-ऑनली',
    previewTestBuildLabel: 'टेस्ट बिल्ड सक्रिय',
    deviceChipReady: '{model}, तैयार',
    deviceChipNone: 'कोई फ़ोन नहीं',
    toolsChipReady: 'टूल तैयार',
    toolsChipSetup: 'टूल सेटअप',
    settingsButtonLabel: 'सेटिंग्स',
    settingsMenuLabel: 'ऐप सेटिंग्स मेनू',
    themeGroupLabel: 'रूप (थीम)',
    themeSystem: 'ऑटो',
    themeDark: 'डार्क',
    themeLight: 'लाइट',
    developerModeShortLabel: 'डेवलपर मोड',
    developerModeMenuHint: 'उन्नत में सिम्युलेटर दिखाएँ',
    aboutButtonLabel: 'परिचय और तकनीकी स्थिति',
    aboutDialogTitle: 'RomPilot परिचय और तकनीकी स्थिति',
    aboutVersionLabel: 'ऐप संस्करण',
    aboutBuildModeLabel: 'बिल्ड मोड',
    aboutKeyStatusLabel: 'हस्ताक्षर कुंजियाँ',
    aboutSimulatorStatusLabel: 'सिम्युलेटर टूल',
    toolsDialogTitle: 'Android SDK Platform-Tools',
    closeButtonLabel: 'बंद करें',
    navAdvancedTab: 'उन्नत',
    advancedFlashHeading: 'डिवाइस फ़्लैश प्रीव्यू',
    advancedFlashUnavailableNotice: 'इस प्रीव्यू में इंस्टॉल सुविधा उपलब्ध नहीं है।',
    advancedSimHeading: 'डेवलपर सिम्युलेटर',
    wizardInlineStepCounter: '{total} में से चरण {current}',
    wizardInlineStep1: 'Android टूल इंस्टॉल करें',
    wizardInlineStep1Hint: 'नीचे Google Android SDK शर्तें स्वीकार करें ताकि यह कंप्यूटर फ़ोन को सुरक्षित पढ़ सके।',
    wizardInlineStep2: 'अपना फ़ोन जोड़ें',
    wizardInlineStep2Hint: 'USB केबल लगाएँ, Wi-Fi से जोड़ें या रिपोर्ट आयात करें।',
    wizardInlineStep3: 'अपने फ़ोन का स्कैन करें',
    wizardInlineStep3Hint: 'मॉडल और अनलॉक स्थिति देखने के लिए रीड-ऑनली स्कैन चलाएँ।',
    wizardInlineStep4: 'अपना निर्णय देखें',
    wizardInlineStep4Hint: 'अपने फ़ोन की संगतता देखने या फ़ाइल जाँचने के लिए निर्णय खोलें।',
    wizardInlineReadyTitle: 'सेटअप पूर्ण',
  },
  es: {
    appSubtitle: 'v{version} Vista previa — Explorador de teléfono de solo lectura (descubrimiento por cable USB y Wi-Fi ADB, sonda Fastboot y comprobaciones SHA-256)',
    languageLabel: 'Idioma / Language:',
    languageEnglish: 'English',
    languageHindi: 'हिन्दी',
    languageSpanish: 'Español',
    developerModeToggleLabel: 'Modo de desarrollador (solo simulador — desactivado por defecto)',
    developerModeOffNotice: 'Flujo seguro de usuario final: descubrimiento de solo lectura, comprobaciones locales de paquetes firmados y verificación SHA-256 de artefactos únicamente. Las escrituras al dispositivo están compiladas fuera de las compilaciones predeterminadas y Nightly (solo compilaciones de prueba con --features test-flash; 0 teléfonos flasheados hasta ahora).',
    activeModeLabel: 'Transporte activo:',
    modeSimulator: 'Simulador (crates/sim)',
    modeLive: 'Cable USB / Wi-Fi ADB en vivo (solo lectura)',
    liveModeNoticePrefix: 'Modo en vivo de solo lectura activo: los dispositivos USB y Wi-Fi se consultan cada 2 segundos mediante las platform-tools resueltas (sin adb tcpip, sin controladores silenciosos). Los análisis siempre apuntan a un solo dispositivo con -s.',
    platformToolsHeading: 'Herramientas Android (Google SDK Platform-Tools)',
    platformToolsLicenseLabel:
      'Acepto los términos de la licencia del Android SDK de Google para instalar herramientas Android.',
    platformToolsInstallButton: 'Instalar herramientas Android',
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
    gaRunButton: 'Ejecutar suite de preparación GA del simulador',
    gaRunningButton: 'Ejecutando suite GA del simulador...',
    gaUpdaterHeading: 'Verificador sin conexión de actualización automática firmada y paquete del registro (claves fijadas)',
    gaUpdaterManifestLabel: 'JSON del manifiesto de actualización firmado (rompilot.update.v1) o JSON del paquete del registro',
    gaUpdaterKeyLabel: 'Clave Ed25519 de anulación de desarrollo opcional (64 caracteres hex; rechazada en versiones de lanzamiento)',
    gaUpdaterCheckButton: 'Verificar manifiesto de actualización firmado',
    gaUpdaterCheckingButton: 'Verificando manifiesto de actualización...',
    gaRegistryCheckButton: 'Comprobar compatibilidad con el registro 1.0.0',
    gaRegistryCheckingButton: 'Comprobando compatibilidad del registro...',
    navConnectTab: 'Teléfono',
    navSourcesTab: 'ROMs',
    navDropCheckTab: 'Archivos',
    navVerifyTab: 'Resultado',
    navDiagnosticsTab: 'Ayuda',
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
    platformToolsShowDetailsButton: 'Rutas y hash',
    platformToolsHideDetailsButton: 'Ocultar rutas',
    topbarPreAlphaBadge: 'v{version} Vista previa',
    topbarProbeBadge: 'Sonda USB / Wi-Fi ADB y Fastboot de solo lectura',
    topbarFlashDisabledBadge: 'Escrituras deshabilitadas (seguro para Nightly)',
    topbarFlashTestBadge: 'Compilación de flasheo de prueba (test-flash)',
    workspaceNavLabel: 'Navegación del espacio de trabajo de RomPilot',
    wizardTitle: 'Comprobación guiada inicial',
    wizardSubtitle: 'Sigue estos 4 puntos de control seguros de solo lectura en orden, o salta directamente a cualquier pestaña.',
    wizardProgressCount: 'Paso {done} de {total} completado',
    wizardStep1Title: '1. Licencia de herramientas Android',
    wizardStep1Hint: 'Acepta los términos del SDK de Android para preparar las herramientas.',
    wizardStep2Title: '2. Conectar el teléfono',
    wizardStep2Hint: 'Conéctalo por cable USB, Wi-Fi o importa un informe.',
    wizardStep3Title: '3. Análisis de solo lectura',
    wizardStep3Hint: 'Captura el codename redactado, el parche y el estado de desbloqueo.',
    wizardStep4Title: '4. Comprobar resultado',
    wizardStep4Hint: 'Revisa qué funciona en tu teléfono o comprueba un archivo.',
    wizardStatusDone: 'Hecho',
    wizardStatusPending: 'Siguiente',
    wizardJumpNextButton: 'Abrir resultado',
    wizardOpenStepButton: 'Ir al paso {step}',
    wizardHideButton: 'Ocultar guía',
    wizardShowButton: 'Mostrar guía ({done}/{total})',
    wizardAllDoneNotice: 'Teléfono escaneado y resultado listo. Ya puedes comprobar archivos o explorar ROMs oficiales.',
    platformToolsInstalledBadge: 'Herramientas Android ({revision}): listas',
    platformToolsNotInstalledBadge: 'Herramientas Android ({revision}): sin instalar',
    platformToolsTestFlashBadge: 'Compilación de prueba activa',
    platformToolsReleaseKeysLabel: 'Claves de lanzamiento:',
    platformToolsKeysPinned: 'Fijadas',
    platformToolsKeysUnprovisioned: 'Sin provisionar (verificación bloqueada)',
    platformToolsRecheckButton: 'Comprobar de nuevo',
    platformToolsRefreshStatusButton: 'Actualizar estado',
    platformToolsTermsLinkPrefix: 'Revisar los términos del Android SDK de Google',
    platformToolsUnprovisionedSummary: 'Aún no hay claves de firma oficiales (la lista de compatibilidad sigue sin verificar)',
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
    yesLabel: 'Sí',
    noLabel: 'No',
    unavailableLabel: 'No disponible',
    naLabel: 'N/D',
    cleanLabel: 'Limpio',
    noneLabel: 'Ninguno',
    platformToolsAcceptFirstError:
      'Acepta primero los términos de la licencia del Android SDK de Google antes de descargar platform-tools.',
    platformToolsRuntimeError:
      'Descargar y verificar Google Platform-Tools requiere el entorno de ejecución de escritorio Tauri.',
    platformToolsSimulatorLabel: 'Simulador:',
    platformToolsSimulatorEnabled: 'Habilitado (dev-sim)',
    platformToolsSimulatorDisabled: 'Fuera de compilación (seguro para lanzamiento)',
    platformToolsWritesLabel: 'Escrituras al dispositivo:',
    platformToolsUnprovisionedDetail:
      'Las claves públicas de producción para el registro y las actualizaciones aguardan la ceremonia de claves sin conexión del propietario del repositorio (docs/security/key-ceremony.md + crates/signer). La verificación de paquetes del registro falla cerrada (UnknownDevice) hasta que se compilen las claves fijadas.',
    platformToolsLicenseVerifiedLabel:
      'Verificado bajo android-sdk-license (solo rutas absolutas canónicas)',
    platformToolsAdbBinaryLabel: 'Binario adb',
    platformToolsFastbootBinaryLabel: 'Binario fastboot',
    platformToolsAdbShaLabel: 'SHA-256 de adb',
    connectPreviewNotice:
      'Vista previa sin conexión (fuera de Tauri): Tauri IPC no está disponible en un navegador independiente; no se escaneó ningún teléfono real.',
    connectImportedReportNotice:
      'Informe importado del dispositivo (rompilot.scout.v1): los campos de Android autoinformados se limpiaron de nuevo y se evaluaron en modo de fallo cerrado (hardware_verified es false; nunca habilita el flasheo).',
    connectWaitingToolsNote:
      'Esperando arriba a Google Platform-Tools para iniciar la consulta automática cada 2 segundos por USB y Wi-Fi.',
    connectDiscoveryHint:
      'Consultando automáticamente adb devices -l cada 2 segundos mientras está activo. Los teléfonos conectados por USB + Wi-Fi se fusionan automáticamente por número de serie (oculto), priorizando el cable USB.',
    connectSimPollingNotice:
      'Consulta del simulador Tauri (crates/sim): consultando SimTransport::default() cada 2 s sin hardware real.',
    connectLivePollingNotice:
      'Consulta ADB en vivo (cada 2 s): se consultaron adb devices -l local (USB + Wi-Fi) y adb mdns services.',
    connectSelectedStatusLabel: 'Estado del dispositivo seleccionado:',
    connectNoDevicesHint:
      'Aún no se detectó nada. Conecta un cable de datos USB y toca Permitir, o empareja por Wi-Fi abajo. En Windows, instala el controlador USB del fabricante si es necesario.',
    connectDeviceMeta: 'Modelo: {model} · Producto: {product}',
    connectSelectedButton: 'Seleccionado',
    connectSelectButton: 'Seleccionar',
    connectNoMdnsHint: 'No hay servicios mDNS listados.',
    connectFastbootProductLabel: 'Producto Fastboot (S2)',
    connectFastbootUnlockedLabel: 'Desbloqueado',
    connectFastbootSlotLabel: 'Ranura actual',
    connectFastbootArbLabel: 'Anti-rollback (S6)',
    connectFastbootSerialLabel: 'Serie USB redactado',
    connectLinuxUdevTitle: 'Permiso USB de Linux requerido (no permissions)',
    connectLinuxUdevSubtitle:
      'Agrega reglas udev y membresía de plugdev, cierra sesión e inicia de nuevo, y luego reinicia ADB:',
    connectGuideSummary: 'Guía de USB y estado de conexión',
    connectGuideNothingLabel: 'No se detecta nada:',
    connectGuideNothingBody:
      'prueba otro cable de datos y otro puerto; en Windows, instala el controlador USB del fabricante (nunca se instala en silencio).',
    connectGuideUnauthorizedLabel: 'unauthorized / authorizing:',
    connectGuideUnauthorizedBody:
      'desbloquea el teléfono y toca Permitir en el aviso de depuración USB.',
    connectGuideNoPermsLabel: 'no permissions (Linux):',
    connectGuideNoPermsBody:
      'ejecuta sudo apt install -y android-sdk-platform-tools-common, sudo usermod -aG plugdev "$USER", vuelve a iniciar sesión y ejecuta adb kill-server && adb devices.',
    connectGuideOfflineLabel: 'offline:',
    connectGuideOfflineBody:
      'vuelve a conectar el cable USB o desactiva y activa la depuración USB.',
    connectGuideRecoveryLabel: 'recovery / sideload:',
    connectGuideRecoveryBody:
      'el modo se muestra solo como estado y nunca se escanea como Android iniciado.',
    connectReportEmptyPrompt:
      'Selecciona un dispositivo conectado arriba y haz clic en Escanear dispositivo seleccionado para inspeccionar el resumen redactado de compatibilidad y las exportaciones JSON / Markdown.',
    connectSimScanNotice:
      'Análisis del simulador Tauri (crates/sim): solo dispositivo simulado — hardware_verified es false.',
    connectLiveScanNotice:
      'Análisis ADB de hardware en vivo: se ejecutaron comandos estrictamente de solo lectura y se redactaron los números de serie.',
    connectHardwareVerifiedPill: 'Hardware verificado: {value}',
    connectReadOnlyVerifiedPill: 'Solo lectura verificada: {value}',
    connectCommandsExecutedPill: 'Comandos ejecutados: {count}',
    connectRedactedPill: 'Redactado: {value}',
    connectVerdictLabel: 'Veredicto',
    connectVerdictReasonLabel: 'Motivo del veredicto',
    connectCodenameLabel: 'Codename',
    connectModelLabel: 'Modelo',
    connectSkuLabel: 'SKU',
    connectAndroidPatchLabel: 'Android / Parche de seguridad',
    connectBootloaderUnlockedLabel: 'Gestor de arranque desbloqueado',
    connectBatterySlotsLabel: 'Batería / Ranuras A/B',
    connectTargetRedactedLabel: 'Objetivo (redactado)',
    connectPairingMethodLabel: 'Método de emparejamiento',
    connectNextCtaPrefix: 'Siguiente: obtén compilaciones oficiales para',
    connectNextCtaSuffix: 'o verifica un archivo ROM local sin conexión.',
    connectDownloadJsonButton: 'Descargar JSON',
    connectDownloadMarkdownButton: 'Descargar Markdown',
    connectCopyMarkdownButton: 'Copiar Markdown',
    connectShareSerialsPill: 'Números de serie e IMEI: redactados',
    connectShareNetworkPill: 'IP de LAN y rutas locales: eliminadas',
    connectShareKeysPill: 'Claves privadas: ninguna',
    connectMarkdownPreviewTab: 'Vista previa Markdown',
    connectJsonPreviewTab: 'Vista previa JSON',
    connectUsbStep1:
      'Abre Ajustes -> Información del teléfono (toca Número de compilación 7 veces) y activa Opciones de desarrollador -> Depuración USB.',
    connectUsbStep2:
      'Conecta el teléfono con un cable de datos USB (los cables solo de carga no exponen ADB).',
    connectUsbStep3:
      'Desbloquea el teléfono y toca Permitir en el aviso ¿Permitir depuración USB?. Si está conectado por USB y Wi-Fi, Scout fusiona las entradas duplicadas automáticamente y prioriza USB.',
    connectScoutLimitFlashTitle:
      'El descubrimiento por cable USB y Wi-Fi de solo lectura funciona hoy; el flasheo no:',
    connectScoutLimitFlashBody:
      'Los análisis ADB por cable USB o Wi-Fi y las sondas Fastboot USB de solo lectura funcionan hoy. Las escrituras al dispositivo están compiladas fuera de las compilaciones predeterminadas y Nightly (solo compilaciones de prueba --features test-flash; 0 teléfonos flasheados hasta ahora; solo USB por ADR D-010).',
    connectScoutLimitReadOnlyTitle:
      'Cero comandos de escritura, sin adb tcpip y números de serie redactados:',
    connectScoutLimitReadOnlyBody:
      'Scout solo ejecuta consultas -s de solo lectura permitidas, nunca cambia dispositivos a adb tcpip y elimina números de serie, IMEI, cuentas y direcciones MAC.',
    connectSimulatorActiveNotice:
      'Modo de desarrollador: el transporte del simulador (crates/sim) está activo.',
    connectPairQrHelp:
      'En Android: Opciones de desarrollador -> Depuración inalámbrica -> Emparejar dispositivo con código QR.',
    connectPreviewQrNotice:
      'Vista previa sin conexión (fuera de Tauri): se muestra QR de vista previa sin Tauri IPC.',
    connectQrServiceLabel: 'Servicio:',
    connectQrUriLabel: 'URI:',
    connectPairCodeHelp:
      'Opciones de desarrollador -> Depuración inalámbrica -> Emparejar dispositivo con código de emparejamiento.',
    connectPairCodeSimSuffix:
      'La plantilla del simulador usa {endpoint} y código {code}.',
    connectPairingEndpointLabel: 'IP:puerto de emparejamiento',
    connectPairingCodeInputLabel: 'Código de emparejamiento de 6 dígitos',
    connectConnectEndpointLabel: 'IP:puerto de conexión (opcional)',
    connectAutoMdnsPlaceholder: 'automático por mDNS',
    connectSimPairingNotice:
      'Emparejamiento del simulador Tauri (crates/sim): emparejado solo contra SimulatedPhone.',
    connectLivePairingNotice:
      'Emparejamiento ADB inalámbrico en vivo: emparejado y conectado por transporte Scout de solo lectura.',
    connectPairedEndpointLabel: 'Extremo emparejado',
    connectConnectedEndpointLabel: 'Extremo conectado',
    connectNotConnectedYet: 'Aún no conectado',
    connectRedactedTargetLabel: 'Objetivo redactado',
    sourcesDevPublisherKeyLabel:
      'Clave de editor de anulación de desarrollo opcional (64 caracteres hex; rechazada en versiones de lanzamiento)',
    sourcesDownloadVerifyStep3Button: 'Descargar y verificar en el Paso 3',
    sourcesCodenamePill: 'Codename: {codename}',
    sourcesDiscoveredBuildsPill: 'Compilaciones encontradas: {count}',
    sourcesUnavailableSourcesPill: 'Fuentes no disponibles: {count}',
    sourcesUnavailableBadge: 'No disponible',
    sourcesUnavailableReasonPrefix: 'Fuente no disponible (nunca se muestra como «sin ROM»):',
    sourcesOfficialInstallerPill: 'Enlace del instalador oficial',
    sourcesInstallerUrlLabel: 'URL del instalador:',
    sourcesBuildsCountLabel: '{count} compilación(es)',
    sourcesCachedSuffix: '· en caché',
    sourcesZeroBuildsHint:
      'El feed oficial respondió limpiamente con 0 compilaciones listadas para {codename}.',
    sourcesAndroidBadge: 'Android {version}',
    sourcesShaNotProvided: 'No provisto en el feed',
    sourcesUseHashButton: 'Usar hash en Soltar y comprobar',
    sourcesDownloadingHashingButton: 'Descargando y calculando hash...',
    sourcesDownloadInspectButton: 'Descargar e inspeccionar',
    sourcesAuxHeading: 'Imágenes complementarias de recuperación / arranque ({count})',
    sourcesUseAuxHashButton: 'Usar hash auxiliar',
    sourcesDownloadingFileButton: 'Descargando {filename}...',
    dropCheckMalwareDisclaimer:
      'Una comprobación de archivo puede mostrar que un archivo dice ser para tu teléfono y coincide con un hash publicado. No puede demostrar que una ROM desconocida esté libre de malware.',
    dropCheckOfflineManualPill: 'Solo codename manual sin conexión',
    dropCheckStagedShaLabel: 'SHA-256 preparado:',
    dropCheckWarningsHeading: 'Advertencias',
    dropCheckCompanionPillPrefix: 'Complemento:',
    dropCheckGsiInspectionOnlyPill: 'Solo inspección — flasheo GSI deshabilitado (ADR 0016)',
    step5BlockedGsiNotice:
      'Las imágenes GSI son solo de inspección antes de las puertas de hardware M5 — flasheo deshabilitado según ADR 0016 / R4.',
    oracleDescription:
      'Verifica un paquete de registro sin conexión firmado con Ed25519 exclusivamente contra las claves públicas de producción fijadas y compiladas (invariantes S1, S2, S3, S11). Las claves sin fijar se rechazan en compilaciones de producción; las anulaciones de desarrollo nunca pueden devolver Supported.',
    oracleDevKeyLabel: 'Clave de verificación de anulación de desarrollo (devuelve Unverified, nunca Supported)',
    oracleSignatureErrorPrefix:
      'La verificación de firma falló cerrada (sin degradación a sin firmar):',
    oracleVerdictPill: 'Veredicto: {kind}',
    oracleRegistrySignatureLabel: 'Firma del registro:',
    oracleRegistryVerifiedLabel: 'Verificada',
    oracleRegistryUnverifiedLabel: 'Sin verificar (fallo cerrado)',
    oracleTrustTierLabel: 'Nivel de confianza:',
    oracleTrustTierPinned: 'Clave de producción fijada',
    oracleTrustTierUnpinned: 'Clave personalizada (sin fijar)',
    oracleTierABadge: 'Nivel A — Atestado en hardware (guiado permitido)',
    oracleTierBBadge:
      'Nivel B — Experimental / sin atestar (solo veredicto según R4; solo compilación de prueba)',
    oracleWhyLabel: 'Por qué:',
    oraclePrerequisitesHeading: 'Prerrequisitos obligatorios ({count})',
    oracleMatchedRecipeHeading: 'Receta verificada coincidente',
    oracleCodenameLabel: 'Codename',
    oracleModelsLabel: 'Modelos',
    oracleSkusLabel: 'SKU',
    oracleAnySkuLabel: 'Cualquiera',
    oracleDeviceFamilyLabel: 'Familia del dispositivo',
    oracleUnlockMethodLabel: 'Método de desbloqueo',
    oracleUnlockPolicyLabel: 'Política de desbloqueo',
    oracleTypedActionsLabel: 'Acciones tipadas (S11)',
    oracleMatchedRomsHeading: 'ROMs de la receta verificada ({count})',
    oracleRomMinArbLabel: 'ARB mín.: {arb}',
    oracleRomNoArbLabel: 'ARB mín.: ninguno',
    oracleEvidenceHeading: 'Evidencia del veredicto ({count})',
    oracleNextStepsHeading: 'Siguientes pasos',
    oracleSafetyNotesHeading: 'Garantías de seguridad',
    oracleStep5R4TierBNotice:
      'Regla R4 (Nivel B / sin atestar): este veredicto no atesta el flasheo en hardware real; las compilaciones predeterminadas y Nightly mantienen las escrituras deshabilitadas (el Paso 5 solo ejecuta precomprobación en seco o pruebas test-flash).',
    oracleStep5R4TierANotice:
      'Regla R4 (Nivel A atestado): atestación de hardware registrada; las compilaciones predeterminadas y Nightly siguen siendo de solo lectura hasta ejecutar el Paso 5 en una compilación autorizada.',
    publicPageDescription:
      'Genera una página de resumen en Markdown redactada por codename (06_STARTUP_PLAN.md) que muestra identidad, postura de desbloqueo de marca y avisos de confianza sin filtrar identificadores.',
    vaultVerifyDescription:
      'Lee y calcula el hash de un descriptor de archivo explícito y sin enlaces simbólicos en disco (sha2 auditado).',
    planRehearsalHeading: 'Ensayar plan de flasheo (cero escrituras — vista previa v0.4)',
    planRehearsalDescription:
      'Simula los pasos ordenados del planificador y las puertas de seguridad R4/S3/S4/S5/S12 sobre tu dispositivo escaneado y el registro firmado con 0 escrituras en el dispositivo y cero subprocesos USB.',
    planRehearsalZeroWritesPill: '{count} escrituras ejecutadas en el dispositivo',
    planRehearsalStockShaLabel: 'SHA-256 de restauración de stock (hex de 64 caracteres, S4)',
    planRehearsalRomShaLabel: 'SHA-256 del archivo ROM (hex de 64 caracteres, S3)',
    planRehearsalUseMatchedRomButton: 'Usar SHA-256 de la ROM verificada seleccionada',
    planRehearsalConsentLabel:
      'Entiendo que desbloquear el gestor de arranque y flashear una ROM personalizada borra todas las aplicaciones, ajustes y archivos del usuario en este teléfono, y que RomPilot solo respalda archivos multimedia y compartidos (S12).',
    planRehearsalRunButton: 'Ensayar plan de flasheo (0 escrituras)',
    planRehearsalRunningButton: 'Ensayando plan…',
    planRehearsalRefusedPrefix: 'Plan rechazado (fallo cerrado):',
    planRehearsalStepsHeading: 'Pasos ordenados del plan ({count}) — Codename {codename}',
    planRehearsalDestructivePill: 'Destructivo',
    planRehearsalNonDestructivePill: 'No destructivo',
    planRehearsalUserActionPill: 'Requiere confirmación del usuario',
    vaultMediaHeading: 'Respaldo, verificación y restauración multimedia del dispositivo (Vault v0.3)',
    vaultMediaDescription:
      'Extrae carpetas compartidas de /sdcard/ en solo lectura mediante adb pull y genera un archivo manifest.json con SHA-256 en local (0 escrituras en el dispositivo).',
    vaultBackupRootLabel: 'Directorio raíz de respaldo local (ruta absoluta)',
    vaultTargetSerialLabel: 'Número de serie ADB objetivo (opcional)',
    vaultFoldersGroupLabel: 'Carpetas multimedia compartidas (/sdcard/)',
    vaultBackupRunButton: 'Respaldar multimedia del dispositivo (extracción de solo lectura)',
    vaultBackupRunningButton: 'Extrayendo y calculando hashes…',
    vaultVerifyManifestButton: 'Verificar manifiesto de respaldo (SHA-256)',
    vaultBackupResultSummary:
      'Manifiesto verificado guardado: {files} archivo(s), {size} en total, {writes} escrituras en el dispositivo, datos de apps incluidos: no.',
    vaultBackupAbsentFoldersNotice: 'Carpetas ausentes en el dispositivo (omitidas limpiamente): {folders}',
    vaultRestoreSectionHeading: 'Restaurar respaldo verificado al teléfono',
    vaultRestoreDisabledR2Notice:
      'Regla R2: Las escrituras en el dispositivo están deshabilitadas en compilaciones predeterminadas y Nightly (real_flash_enabled: false). La restauración multimedia en /sdcard/ solo está habilitada en compilaciones --features test-flash.',
    vaultRestoreConfirmLabel:
      'Confirma el envío de los archivos multimedia verificados con SHA-256 de vuelta a /sdcard/ en el teléfono de prueba conectado con verificación de lectura posterior.',
    vaultRestoreButton: 'Restaurar respaldo verificado al teléfono',
    vaultRestoreRunningButton: 'Restaurando y verificando lectura…',
    vaultRestoreSuccessNotice: 'Se restauraron {count} archivo(s) multimedia verificado(s) en /sdcard/. {note}',
    familyPixelLabel: 'Google Pixel',
    familyMotorolaLabel: 'Motorola',
    familyOnePlusGlobalLabel: 'OnePlus Global',
    familyXiaomiLabel: 'Xiaomi (Global)',
    diagAutoUploadPill: 'auto_upload: {value}',
    diagScrubbedPill: 'redactado: {value}',
    incidentSeverityP0Option: 'P0 — Crítico / fallo de arranque / recuperación de stock',
    incidentSeverityP1Option: 'P1 — Acción bloqueada / aborto de integridad',
    incidentSeverityP2Option: 'P2 — UX no destructiva / aclaración de documentación',
    incidentStateUnknownOption: 'Desconocido / no conectado',
    incidentStateFastbootOption: 'Fastboot / gestor de arranque',
    incidentStateRecoveryOption: 'Recovery',
    incidentStateBootLoopOption: 'Bucle de arranque',
    incidentStateBlackScreenOption: 'Pantalla negra',
    incidentStateBootsProblemsOption: 'Arranca con problemas',
    incidentStateUsbAdbOption: 'ADB en línea (USB)',
    incidentSymptomPlaceholder: 'p. ej., El dispositivo se detuvo durante el paso verify_boot',
    incidentFreezeRecommendedLabel: 'Congelación de receta recomendada: {value}',
    incidentFreezeYesP0: 'Sí (P0)',
    incidentOfflineOnlyLabel: 'offline_only: {value}',
    localMetricsFilesCheckedLabel: 'Archivos comprobados (Estrella Polar)',
    localMetricsTrustBreakdownLabel: 'Desglose de confianza',
    localMetricsScansCodenamesLabel: 'Escaneos y codenames',
    localMetricsScansSummary: '{scans} escaneo(s) en {codenames} codename(s)',
    localMetricsPrivacyPostureLabel: 'Postura de privacidad',
    step5StockRestoresPill: 'Restauraciones de stock: {done}/5',
    step5GuidedInstallsPill: 'Instalaciones guiadas: {done}',
    step5ExpertUnlockedPill: 'Experto L1: desbloqueado',
    step5ExpertLockedPill: 'Experto L1: bloqueado (requiere 5 de stock + 1 guiada)',
    step5ReadinessAriaLabel: 'Progreso de preparación del Paso 5',
    step5ReadinessScan: '1. Escaneo: {value}',
    step5ReadinessFastboot: '2. Fastboot: {value}',
    step5ReadinessDropCheck: '3. Soltar y comprobar: {value}',
    step5ReadinessPreflight: '4. Precomprobación de 8 puntos: {value}',
    step5ReadinessStreak: '5. Puerta de racha: {done}/5 de stock',
    step5StatusPending: 'Pendiente',
    step5StatusProbed: 'Sondeado',
    step5StatusPassed: 'Superado',
    step5StatusRunDryRun: 'Ejecutar simulación',
    step5ScannedProfileLabel: 'Perfil Android escaneado',
    step5ScannedProfileNone: 'Ninguno (ejecuta el escaneo USB del Paso 1)',
    step5FastbootProbeLabel: 'Sonda Fastboot USB',
    step5FastbootProbeNone: 'Aún no sondeado',
    step5DropCheckTrustLabel: 'Confianza de Soltar y comprobar del Paso 3',
    step5DropCheckTrustNone: 'No hay ninguna ROM inspeccionada en esta sesión',
    step5ExpectedCodenameLabel: 'Codename esperado',
    step5ExpectedModelLabel: 'Modelo esperado',
    step5ExpectedSkuLabel: 'SKU esperado (opcional)',
    step5StockDirLabel: 'Directorio de restauración de stock verificado (S4, ruta absoluta)',
    step5TargetSerialLabel: 'Serie USB del dispositivo objetivo (anulación opcional)',
    step5RomDirLabel: 'Directorio de ROM (guiado L2/L3)',
    step5RomPathLabel: 'Ruta del archivo local de ROM (L2/L3 o L1)',
    step5RomProjectLabel: 'Proyecto de ROM',
    step5RomVersionLabel: 'Versión de ROM',
    step5MotorolaKeyLabel: 'Clave de desbloqueo Motorola de 20 caracteres (nunca se registra)',
    step5AllowAdbRebootLabel: 'Permitir reinicio ADB controlado a bootloader / recovery',
    step5UnlockConfirmedLabel:
      'Confirmación física de desbloqueo en el dispositivo (volumen/encendido) reconocida',
    step5ExpertSummary:
      'Puerta de seguridad de la vía experta (L1 que encaja, origen desconocido) — bloqueada hasta 5/5 restauraciones de stock + 1 instalación guiada',
    step5ExpertPartitionRules:
      'La vía experta bloquea particiones críticas (bootloader, radio, modem, xbl, abl, tz, hyp, devcfg, persist, efs), exige un gestor de arranque ya desbloqueado además de stock S4 verificado en disco, y revierte a stock mediante Lifeline si falla el arranque.',
    step5ExpertPhraseLabel: 'Escribe la frase exacta de confirmación:',
    step5ExpertPartitionsLabel: 'Particiones no críticas opcionales (separadas por comas, S8 aplicado)',
    step5AllChecksPassedPill: 'Todas las 8 comprobaciones superadas',
    step5PreflightBlockedPill: 'Precomprobación bloqueada',
    step5HostDiskFreePill: 'Espacio libre en disco anfitrión: {size}',
    step5WakeLockPill: 'Bloqueo de suspensión: {mechanism}',
    step5ZeroWritesPill: 'Cero escrituras ejecutadas: {value}',
    step5NoPlannedCommandsHint:
      'Aún no hay comandos de escritura planificados (verifica paquete firmado + coincidencia de identidad de stock/ROM).',
    step5InterruptSafePill: 'Seguro ante interrupción',
    step5NonInterruptSafePill: 'No seguro ante interrupción',
    step5DeviceWritePill: 'Escritura en dispositivo',
    step5OutcomeLabel: 'Resultado:',
    step5RecoveredToStockNote: ' · Recuperación de stock verificada limpiamente',
    step5UnlockGuidanceNote: ' · Sigue el aviso de desbloqueo del gestor de arranque en el dispositivo',
    step5GuideAlignedNote:
      'Alineado con docs/guides/v0.5-lifeline-recovery.md y docs/archive/next/05_REAL_FLASH.md para que una segunda persona pueda completar la recuperación usando solo esta guía.',
    previewHonestyLabel: 'Vista previa, solo lectura',
    previewTestBuildLabel: 'Compilación de prueba activa',
    deviceChipReady: '{model}, listo',
    deviceChipNone: 'Sin teléfono',
    toolsChipReady: 'Herramientas listas',
    toolsChipSetup: 'Configurar herramientas',
    settingsButtonLabel: 'Ajustes',
    settingsMenuLabel: 'Menú de ajustes de la aplicación',
    themeGroupLabel: 'Apariencia',
    themeSystem: 'Automático',
    themeDark: 'Oscuro',
    themeLight: 'Claro',
    developerModeShortLabel: 'Modo desarrollador',
    developerModeMenuHint: 'Mostrar simulador en Avanzado',
    aboutButtonLabel: 'Acerca de y estado técnico',
    aboutDialogTitle: 'Acerca de RomPilot y estado técnico',
    aboutVersionLabel: 'Versión',
    aboutBuildModeLabel: 'Modo de compilación',
    aboutKeyStatusLabel: 'Claves de firma',
    aboutSimulatorStatusLabel: 'Simulador',
    toolsDialogTitle: 'Android SDK Platform-Tools',
    closeButtonLabel: 'Cerrar',
    navAdvancedTab: 'Avanzado',
    advancedFlashHeading: 'Vista previa de flasheo',
    advancedFlashUnavailableNotice: 'La instalación no está disponible en esta vista previa.',
    advancedSimHeading: 'Simulador de desarrollador',
    wizardInlineStepCounter: 'Paso {current} de {total}',
    wizardInlineStep1: 'Instalar herramientas Android',
    wizardInlineStep1Hint: 'Acepta los términos de Google Android SDK abajo para inspeccionar tu teléfono.',
    wizardInlineStep2: 'Conectar tu teléfono',
    wizardInlineStep2Hint: 'Conecta por USB, empareja por Wi-Fi o importa un informe.',
    wizardInlineStep3: 'Escanear tu teléfono',
    wizardInlineStep3Hint: 'Ejecuta un análisis de solo lectura para ver modelo y estado de desbloqueo.',
    wizardInlineStep4: 'Comprobar tu resultado',
    wizardInlineStep4Hint: 'Abre Resultado para ver la compatibilidad o comprobar un archivo.',
    wizardInlineReadyTitle: 'Configuración completa',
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
