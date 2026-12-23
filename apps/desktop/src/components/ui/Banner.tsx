import type { ReactNode } from 'react';
import {
  AlertTriangleIcon,
  CheckCircleIcon,
  InfoCircleIcon,
  ShieldBanIcon,
} from '../Icons';

export type UiTone = 'neutral' | 'verdigris' | 'brass' | 'oxblood';

export interface BannerProps {
  tone?: UiTone;
  title?: string;
  icon?: ReactNode;
  role?: 'status' | 'alert';
  className?: string;
  children: ReactNode;
}

const DEFAULT_ICON: Record<UiTone, ReactNode> = {
  neutral: <InfoCircleIcon size={16} />,
  verdigris: <CheckCircleIcon size={16} />,
  brass: <AlertTriangleIcon size={16} />,
  oxblood: <ShieldBanIcon size={16} />,
};

const TONE_CLASS: Record<UiTone, string> = {
  neutral: 'ui-banner ui-banner-neutral',
  verdigris: 'ui-banner ui-banner-verdigris',
  brass: 'ui-banner ui-banner-brass',
  oxblood: 'ui-banner ui-banner-oxblood',
};

/** Accessible status banner pairing icon, structured text, and distinct surface border. */
export function Banner({
  tone = 'neutral',
  title,
  icon,
  role,
  className,
  children,
}: BannerProps) {
  const classes = [TONE_CLASS[tone], className].filter(Boolean).join(' ');
  return (
    <div className={classes} role={role}>
      <span className="ui-banner-icon">{icon ?? DEFAULT_ICON[tone]}</span>
      <div className="ui-banner-content">
        {title && <strong className="ui-banner-title">{title}</strong>}
        <div>{children}</div>
      </div>
    </div>
  );
}
