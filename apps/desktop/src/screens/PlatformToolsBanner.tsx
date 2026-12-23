import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { CheckCircleIcon, CopyIcon, ExternalLinkIcon, WrenchIcon } from '../components/Icons';
import { Banner } from '../components/ui';
import { formatI18n, t, type UiLocale } from '../i18n';
import {
  copyTextToClipboard,
  defaultPreviewPlatformToolsStatus,
  hasTauriRuntime,
  toErrorMessage,
} from '../preview';
import type { PlatformToolsStatus } from '../types';

export interface PlatformToolsBannerProps {
  locale: UiLocale;
  status?: PlatformToolsStatus;
  onStatusChange?: (status: PlatformToolsStatus) => void;
  embeddedInDialog?: boolean;
}

/** Focused Android SDK Platform-Tools installer and verifier card. */
export function PlatformToolsBanner({
  locale,
  status: controlledStatus,
  onStatusChange,
  embeddedInDialog = false,
}: PlatformToolsBannerProps) {
  const [internalStatus, setInternalStatus] = useState<PlatformToolsStatus>(
    () => controlledStatus ?? defaultPreviewPlatformToolsStatus(),
  );
  const status = controlledStatus ?? internalStatus;

  const [licenseAcceptedInput, setLicenseAcceptedInput] = useState(false);
  const licenseAccepted = status.license_accepted || licenseAcceptedInput;
  const [isInstalling, setIsInstalling] = useState(false);
  const [showToolDetails, setShowToolDetails] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [copyStatus, setCopyStatus] = useState<string | null>(null);

  useEffect(() => {
    if (controlledStatus || !hasTauriRuntime()) {
      return;
    }
    let active = true;
    void invoke<PlatformToolsStatus>('get_platform_tools_status')
      .then((nextStatus) => {
        if (active && nextStatus && typeof nextStatus.revision === 'string') {
          setInternalStatus(nextStatus);
          onStatusChange?.(nextStatus);
        }
      })
      .catch(() => {});
    return () => {
      active = false;
    };
  }, [controlledStatus, onStatusChange]);

  function applyStatus(nextStatus: PlatformToolsStatus) {
    setInternalStatus(nextStatus);
    onStatusChange?.(nextStatus);
  }

  async function handleRefreshStatus() {
    setError(null);
    setCopyStatus(null);
    if (!hasTauriRuntime()) {
      applyStatus(defaultPreviewPlatformToolsStatus());
      return;
    }
    try {
      const nextStatus = await invoke<PlatformToolsStatus>('get_platform_tools_status');
      applyStatus(nextStatus);
      if (nextStatus.license_accepted) {
        setLicenseAcceptedInput(true);
      }
    } catch (err: unknown) {
      setError(`Platform-tools check failed: ${toErrorMessage(err)}`);
    }
  }

  async function handleInstallPlatformTools() {
    setError(null);
    if (!licenseAccepted) {
      setError(t(locale, 'platformToolsAcceptFirstError'));
      return;
    }
    if (!hasTauriRuntime()) {
      setError(t(locale, 'platformToolsRuntimeError'));
      return;
    }
    setIsInstalling(true);
    try {
      const nextStatus = await invoke<PlatformToolsStatus>('install_platform_tools', {
        licenseAccepted: true,
      });
      applyStatus(nextStatus);
      setShowToolDetails(true);
    } catch (err: unknown) {
      setError(`Platform-tools install failed: ${toErrorMessage(err)}`);
    } finally {
      setIsInstalling(false);
    }
  }

  return (
    <section
      className={embeddedInDialog ? '' : 'card'}
      aria-labelledby={embeddedInDialog ? undefined : 'platform-tools-heading'}
    >
      {!embeddedInDialog && (
        <div className="section-header-row">
          <h2 id="platform-tools-heading">
            <WrenchIcon size={17} />
            <span>{t(locale, 'platformToolsHeading')}</span>
          </h2>
          <span className={status.installed ? 'status-chip status-chip-verdigris' : 'status-chip status-chip-brass'}>
            {status.installed ? <CheckCircleIcon size={13} /> : <WrenchIcon size={13} />}
            <span>
              {formatI18n(
                locale,
                status.installed ? 'platformToolsInstalledBadge' : 'platformToolsNotInstalledBadge',
                { revision: status.revision },
              )}
            </span>
          </span>
        </div>
      )}

      {status.installed ? (
        <div className="subblock" style={{ marginTop: embeddedInDialog ? 0 : undefined }}>
          <Banner tone="verdigris" icon={<CheckCircleIcon size={16} />}>
            <div className="section-header-row" style={{ marginBottom: 0 }}>
              <span>
                {formatI18n(locale, 'platformToolsInstalledBadge', { revision: status.revision })}
              </span>
              <div className="actions-row" style={{ marginTop: 0 }}>
                <button
                  type="button"
                  className="secondary-button button-sm"
                  aria-expanded={showToolDetails}
                  onClick={() => setShowToolDetails((prev) => !prev)}
                >
                  {showToolDetails
                    ? t(locale, 'platformToolsHideDetailsButton')
                    : t(locale, 'platformToolsShowDetailsButton')}
                </button>
                <button
                  type="button"
                  className="secondary-button button-sm"
                  onClick={() => void handleRefreshStatus()}
                  disabled={isInstalling}
                >
                  {t(locale, 'platformToolsRecheckButton')}
                </button>
              </div>
            </div>
          </Banner>

          {showToolDetails && (
            <dl className="scan-grid">
              <div className="scan-field">
                <dt>{t(locale, 'platformToolsAdbBinaryLabel')}</dt>
                <dd>
                  <code>{status.adb_path ?? t(locale, 'unavailableLabel')}</code>
                </dd>
              </div>
              <div className="scan-field">
                <dt>{t(locale, 'platformToolsFastbootBinaryLabel')}</dt>
                <dd>
                  <code>{status.fastboot_path ?? t(locale, 'unavailableLabel')}</code>
                </dd>
              </div>
              <div className="scan-field">
                <dt>{t(locale, 'platformToolsAdbShaLabel')}</dt>
                <dd>
                  <div className="build-sha-row">
                    <code className="hash-code">
                      {status.adb_sha256 ?? t(locale, 'unavailableLabel')}
                    </code>
                    {status.adb_sha256 && (
                      <button
                        type="button"
                        className="secondary-button button-sm"
                        onClick={() =>
                          void copyTextToClipboard(
                            status.adb_sha256 ?? '',
                            'adb SHA-256',
                            setCopyStatus,
                          )
                        }
                      >
                        <CopyIcon size={12} />
                        <span>{t(locale, 'copyLabel')}</span>
                      </button>
                    )}
                  </div>
                </dd>
              </div>
            </dl>
          )}
          {copyStatus && <p className="panel-hint" style={{ marginBottom: 0 }}>{copyStatus}</p>}
        </div>
      ) : (
        <div className="subblock" style={{ marginTop: embeddedInDialog ? 0 : undefined }}>
          <p className="panel-hint" style={{ marginTop: 0 }}>
            {status.license_notice}{' '}
            <a href={status.license_terms_url} target="_blank" rel="noreferrer noopener">
              {t(locale, 'platformToolsTermsLinkPrefix')} ({status.license_terms_url}){' '}
              <ExternalLinkIcon size={12} style={{ verticalAlign: 'text-bottom' }} />
            </a>
            .
          </p>

          <label className="settings-check-row" style={{ marginTop: 'var(--space-2)' }}>
            <input
              type="checkbox"
              checked={licenseAccepted}
              onChange={(e) => setLicenseAcceptedInput(e.target.checked)}
            />
            <span>{t(locale, 'platformToolsLicenseLabel')}</span>
          </label>

          <div className="actions-row">
            <button
              type="button"
              className="primary-button"
              onClick={() => void handleInstallPlatformTools()}
              disabled={isInstalling || !licenseAccepted}
            >
              {isInstalling
                ? t(locale, 'platformToolsInstallingButton')
                : t(locale, 'platformToolsInstallButton')}
            </button>
            <button
              type="button"
              className="secondary-button"
              onClick={() => void handleRefreshStatus()}
              disabled={isInstalling}
            >
              {t(locale, 'platformToolsRefreshStatusButton')}
            </button>
          </div>
        </div>
      )}

      {error && (
        <Banner tone="oxblood" role="alert" className="subblock">
          {error}
        </Banner>
      )}
    </section>
  );
}
