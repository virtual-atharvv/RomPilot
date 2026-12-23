import type { ReactNode } from 'react';

export interface DisclosureProps {
  summary: ReactNode;
  defaultOpen?: boolean;
  className?: string;
  children: ReactNode;
}

/** Standard collapsible details container styled with workbench tokens. */
export function Disclosure({
  summary,
  defaultOpen = false,
  className,
  children,
}: DisclosureProps) {
  return (
    <details
      className={['disclosure-card', className].filter(Boolean).join(' ')}
      open={defaultOpen}
    >
      <summary className="disclosure-summary">{summary}</summary>
      <div className="disclosure-body">{children}</div>
    </details>
  );
}
