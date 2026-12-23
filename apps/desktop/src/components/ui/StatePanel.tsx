import type { ReactNode } from 'react';

export type StatePanelKind = 'empty' | 'loading' | 'success' | 'error';

export interface StatePanelProps {
  kind: StatePanelKind;
  title: string;
  description?: string;
  icon?: ReactNode;
  action?: ReactNode;
  className?: string;
}

const KIND_CLASS: Record<StatePanelKind, string> = {
  empty: 'state-panel state-panel-empty',
  loading: 'state-panel state-panel-loading',
  success: 'state-panel state-panel-success',
  error: 'state-panel state-panel-error',
};

/** Consistent empty, loading, success, and error block layout across screens. */
export function StatePanel({
  kind,
  title,
  description,
  icon,
  action,
  className,
}: StatePanelProps) {
  return (
    <div
      className={[KIND_CLASS[kind], className].filter(Boolean).join(' ')}
      role={kind === 'error' ? 'alert' : kind === 'loading' ? 'status' : undefined}
    >
      {icon && <span className="state-panel-icon">{icon}</span>}
      <div className="state-panel-body">
        <strong className="state-panel-title">{title}</strong>
        {description && <p className="state-panel-description">{description}</p>}
      </div>
      {action && <div className="state-panel-action">{action}</div>}
    </div>
  );
}
