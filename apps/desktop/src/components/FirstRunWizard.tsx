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

/** Sequential one-step-at-a-time onboarding bar rendered strictly inside Phone. */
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
  const step2Done = step1Done && (phoneConnected || scanCompleted);
  const step3Done = step2Done && scanCompleted;
  const step4Done = step3Done && verdictCompleted;

  const steps: WizardStepItem[] = [
    {
      number: 1,
      title: t(locale, 'wizardInlineStep1'),
      hint: t(locale, 'wizardInlineStep1Hint'),
      done: step1Done,
      targetTab: 'phone',
    },
    {
      number: 2,
      title: t(locale, 'wizardInlineStep2'),
      hint: t(locale, 'wizardInlineStep2Hint'),
      done: step2Done,
      targetTab: 'phone',
    },
    {
      number: 3,
      title: t(locale, 'wizardInlineStep3'),
      hint: t(locale, 'wizardInlineStep3Hint'),
      done: step3Done,
      targetTab: 'phone',
    },
    {
      number: 4,
      title: t(locale, 'wizardInlineStep4'),
      hint: t(locale, 'wizardInlineStep4Hint'),
      done: step4Done,
      targetTab: 'verdict',
    },
  ];

  const completedCount = steps.filter((step) => step.done).length;
  const nextPendingStep = steps.find((step) => !step.done) ?? null;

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
      <div className="wizard-inline-row">
        <div className="wizard-inline-summary">
          <div className="actions-row" style={{ marginTop: 0 }}>
            <span className={nextPendingStep ? 'status-chip status-chip-brass' : 'status-chip status-chip-verdigris'}>
              {nextPendingStep ? <ShieldCheckIcon size={13} /> : <CheckCircleIcon size={13} />}
              <span>
                {nextPendingStep
                  ? formatI18n(locale, 'wizardInlineStepCounter', {
                      current: nextPendingStep.number,
                      total: steps.length,
                    })
                  : t(locale, 'wizardInlineReadyTitle')}
              </span>
            </span>
            <h2 id="first-run-wizard-heading" className="wizard-step-label" style={{ margin: 0 }}>
              {nextPendingStep ? nextPendingStep.title : t(locale, 'wizardTitle')}
            </h2>
          </div>
          <p className="panel-hint" style={{ margin: 0 }}>
            {nextPendingStep ? nextPendingStep.hint : t(locale, 'wizardAllDoneNotice')}
          </p>
        </div>

        <div className="actions-row" style={{ marginTop: 0 }}>
          {nextPendingStep?.number === 4 && (
            <button
              type="button"
              className="primary-button button-sm"
              onClick={() => onNavigateTab('verdict')}
            >
              {t(locale, 'wizardJumpNextButton')}
            </button>
          )}
          <button
            type="button"
            className="secondary-button button-sm"
            onClick={() => onToggleCollapse(true)}
          >
            {t(locale, 'wizardHideButton')}
          </button>
        </div>
      </div>

      <div className="wizard-progress-track" aria-hidden="true">
        {steps.map((step) => {
          const isCurrent = nextPendingStep?.number === step.number;
          const segClass = step.done
            ? 'wizard-progress-segment wizard-progress-segment-done'
            : isCurrent
              ? 'wizard-progress-segment wizard-progress-segment-active'
              : 'wizard-progress-segment';
          return <div key={step.number} className={segClass} />;
        })}
      </div>
    </section>
  );
}
