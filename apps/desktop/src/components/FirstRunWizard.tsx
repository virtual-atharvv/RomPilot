import type { WorkspaceTab } from '../App';
import { formatI18n, t, type UiLocale } from '../i18n';
import { CheckCircleIcon, ShieldCheckIcon } from './Icons';

export interface FirstRunWizardProps {
  locale: UiLocale;
  toolsInstalled: boolean;
  phoneConnected: boolean;
  scanCompleted: boolean;
  verdictCompleted: boolean;
  isCollapsed: boolean;
  onToggleCollapse: (collapsed: boolean) => void;
  onNavigateTab: (tab: WorkspaceTab) => void;
}

interface WizardStepItem {
  number: number;
  title: string;
  hint: string;
  done: boolean;
  targetTab: WorkspaceTab;
}

export function FirstRunWizard({
  locale,
  toolsInstalled,
  phoneConnected,
  scanCompleted,
  verdictCompleted,
  isCollapsed,
  onToggleCollapse,
  onNavigateTab,
}: FirstRunWizardProps) {
  const step1Done = toolsInstalled;
  const step2Done = phoneConnected || scanCompleted;
  const step3Done = scanCompleted;
  const step4Done = verdictCompleted;

  const steps: WizardStepItem[] = [
    {
      number: 1,
      title: t(locale, 'wizardStep1Title'),
      hint: t(locale, 'wizardStep1Hint'),
      done: step1Done,
      targetTab: 'connect',
    },
    {
      number: 2,
      title: t(locale, 'wizardStep2Title'),
      hint: t(locale, 'wizardStep2Hint'),
      done: step2Done,
      targetTab: 'connect',
    },
    {
      number: 3,
      title: t(locale, 'wizardStep3Title'),
      hint: t(locale, 'wizardStep3Hint'),
      done: step3Done,
      targetTab: 'connect',
    },
    {
      number: 4,
      title: t(locale, 'wizardStep4Title'),
      hint: t(locale, 'wizardStep4Hint'),
      done: step4Done,
      targetTab: 'verdict',
    },
  ];

  const completedCount = steps.filter((s) => s.done).length;
  const nextPendingStep = steps.find((s) => !s.done) ?? steps[steps.length - 1];

  if (isCollapsed) {
    return (
      <div className="wizard-collapsed-bar">
        <button
          type="button"
          className="secondary-button button-sm"
          onClick={() => onToggleCollapse(false)}
        >
          <ShieldCheckIcon size={14} />
          <span>
            {formatI18n(locale, 'wizardShowButton', {
              done: completedCount,
              total: steps.length,
            })}
          </span>
        </button>
      </div>
    );
  }

  return (
    <section className="card wizard-card" aria-labelledby="first-run-wizard-heading">
      <div className="section-header-row">
        <div>
          <h2 id="first-run-wizard-heading" style={{ marginBottom: '0.2rem' }}>
            <ShieldCheckIcon size={17} />
            <span>{t(locale, 'wizardTitle')}</span>
          </h2>
          <p className="panel-hint" style={{ margin: 0 }}>
            {t(locale, 'wizardSubtitle')}
          </p>
        </div>

        <div className="actions-row" style={{ marginTop: 0 }}>
          <span
            className={
              completedCount === steps.length ? 'pill pill-safe' : 'pill pill-warn'
            }
          >
            {completedCount === steps.length && <CheckCircleIcon size={12} />}
            <span>
              {formatI18n(locale, 'wizardProgressCount', {
                done: completedCount,
                total: steps.length,
              })}
            </span>
          </span>
          <button
            type="button"
            className="primary-button button-sm"
            onClick={() => onNavigateTab(nextPendingStep.targetTab)}
          >
            {t(locale, 'wizardJumpNextButton')}
          </button>
          <button
            type="button"
            className="secondary-button button-sm"
            onClick={() => onToggleCollapse(true)}
          >
            {t(locale, 'wizardHideButton')}
          </button>
        </div>
      </div>

      <ol className="wizard-grid">
        {steps.map((step) => {
          const isCurrentNext = !step.done && nextPendingStep.number === step.number;
          return (
            <li
              key={step.number}
              className={
                step.done
                  ? 'wizard-step wizard-step-done'
                  : isCurrentNext
                    ? 'wizard-step wizard-step-active'
                    : 'wizard-step'
              }
            >
              <div className="wizard-step-header">
                <strong>{step.title}</strong>
                <span className={step.done ? 'pill pill-safe' : 'pill'}>
                  {step.done && <CheckCircleIcon size={12} />}
                  <span>
                    {step.done ? t(locale, 'wizardStatusDone') : t(locale, 'wizardStatusPending')}
                  </span>
                </span>
              </div>
              <p className="panel-hint" style={{ margin: '0.35rem 0 0.55rem' }}>
                {step.hint}
              </p>
              <button
                type="button"
                className="secondary-button button-sm"
                onClick={() => onNavigateTab(step.targetTab)}
              >
                {formatI18n(locale, 'wizardOpenStepButton', { step: step.number })}
              </button>
            </li>
          );
        })}
      </ol>

      {completedCount === steps.length && (
        <p className="notice notice-live" style={{ marginTop: '0.7rem', marginBottom: 0 }}>
          {t(locale, 'wizardAllDoneNotice')}
        </p>
      )}
    </section>
  );
}
