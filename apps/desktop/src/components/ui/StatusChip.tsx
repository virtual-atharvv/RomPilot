import type { ReactNode } from 'react';
import type { UiTone } from './Banner';

export interface StatusChipProps {
  tone?: UiTone;
  icon?: ReactNode;
  className?: string;
  title?: string;
  children: ReactNode;
}

const CHIP_CLASS: Record<UiTone, string> = {
  neutral: 'status-chip status-chip-neutral',
  verdigris: 'status-chip status-chip-verdigris',
  brass: 'status-chip status-chip-brass',
  oxblood: 'status-chip status-chip-oxblood',
};

/** Restrained status indicator pill adhering to strict WCAG contrast tokens. */
export function StatusChip({
  tone = 'neutral',
  icon,
  className,
  title,
  children,
}: StatusChipProps) {
  return (
    <span className={[CHIP_CLASS[tone], className].filter(Boolean).join(' ')} title={title}>
      {icon}
      <span>{children}</span>
    </span>
  );
}
