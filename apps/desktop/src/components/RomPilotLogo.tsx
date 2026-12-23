export type CompassNeedleDirection = 'rest' | 'verdigris' | 'brass' | 'oxblood';

export interface RomPilotLogoProps {
  size?: number;
  direction?: CompassNeedleDirection;
  className?: string;
  decorative?: boolean;
  label?: string;
}

const DIRECTION_DEG: Record<CompassNeedleDirection, number> = {
  rest: 35,
  verdigris: 180, // swings Verdigris (180 deg flip puts green tip straight up)
  brass: 45,
  oxblood: 0, // Red / Oxblood tip straight up for blocked/refused verdicts
};

/** Inline compass emblem derived directly from assets/logo.svg with optional verdict settle angle. */
export function RomPilotLogo({
  size = 36,
  direction = 'rest',
  className,
  decorative = true,
  label = 'RomPilot compass emblem',
}: RomPilotLogoProps) {
  const angle = DIRECTION_DEG[direction];
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 256 256"
      width={size}
      height={size}
      className={className}
      role={decorative ? undefined : 'img'}
      aria-label={decorative ? undefined : label}
      aria-hidden={decorative ? true : undefined}
    >
      <rect width="256" height="256" rx="56" fill="#100E14" />
      <g transform="translate(128 128) scale(.94) translate(-128 -128)">
        <circle cx="128" cy="128" r="112" fill="none" stroke="#C49B52" strokeWidth="7" />
        <line x1="128.0" y1="38.0" x2="128.0" y2="22.0" stroke="#C49B52" strokeWidth="4" />
        <line x1="154.1" y1="30.4" x2="155.4" y2="25.6" stroke="#C49B52" strokeWidth="2" />
        <line x1="177.0" y1="43.1" x2="181.0" y2="36.2" stroke="#C49B52" strokeWidth="2" />
        <line x1="199.4" y1="56.6" x2="203.0" y2="53.0" stroke="#C49B52" strokeWidth="2" />
        <line x1="212.9" y1="79.0" x2="219.8" y2="75.0" stroke="#C49B52" strokeWidth="2" />
        <line x1="225.6" y1="101.9" x2="230.4" y2="100.6" stroke="#C49B52" strokeWidth="2" />
        <line x1="218.0" y1="128.0" x2="234.0" y2="128.0" stroke="#C49B52" strokeWidth="4" />
        <line x1="225.6" y1="154.1" x2="230.4" y2="155.4" stroke="#C49B52" strokeWidth="2" />
        <line x1="212.9" y1="177.0" x2="219.8" y2="181.0" stroke="#C49B52" strokeWidth="2" />
        <line x1="199.4" y1="199.4" x2="203.0" y2="203.0" stroke="#C49B52" strokeWidth="2" />
        <line x1="177.0" y1="212.9" x2="181.0" y2="219.8" stroke="#C49B52" strokeWidth="2" />
        <line x1="154.1" y1="225.6" x2="155.4" y2="230.4" stroke="#C49B52" strokeWidth="2" />
        <line x1="128.0" y1="218.0" x2="128.0" y2="234.0" stroke="#C49B52" strokeWidth="4" />
        <line x1="101.9" y1="225.6" x2="100.6" y2="230.4" stroke="#C49B52" strokeWidth="2" />
        <line x1="79.0" y1="212.9" x2="75.0" y2="219.8" stroke="#C49B52" strokeWidth="2" />
        <line x1="56.6" y1="199.4" x2="53.0" y2="203.0" stroke="#C49B52" strokeWidth="2" />
        <line x1="43.1" y1="177.0" x2="36.2" y2="181.0" stroke="#C49B52" strokeWidth="2" />
        <line x1="30.4" y1="154.1" x2="25.6" y2="155.4" stroke="#C49B52" strokeWidth="2" />
        <line x1="38.0" y1="128.0" x2="22.0" y2="128.0" stroke="#C49B52" strokeWidth="4" />
        <line x1="30.4" y1="101.9" x2="25.6" y2="100.6" stroke="#C49B52" strokeWidth="2" />
        <line x1="43.1" y1="79.0" x2="36.2" y2="75.0" stroke="#C49B52" strokeWidth="2" />
        <line x1="56.6" y1="56.6" x2="53.0" y2="53.0" stroke="#C49B52" strokeWidth="2" />
        <line x1="79.0" y1="43.1" x2="75.0" y2="36.2" stroke="#C49B52" strokeWidth="2" />
        <line x1="101.9" y1="30.4" x2="100.6" y2="25.6" stroke="#C49B52" strokeWidth="2" />
        <rect
          x="90"
          y="56"
          width="76"
          height="144"
          rx="17"
          fill="#100E14"
          stroke="#EDE3CC"
          strokeWidth="7"
        />
        <line
          x1="117"
          y1="70"
          x2="139"
          y2="70"
          stroke="#EDE3CC"
          strokeWidth="5"
          strokeLinecap="round"
        />
        <g transform="translate(128 130)">
          <g className="rompilot-needle" style={{ transform: `rotate(${angle}deg)` }}>
            <path d="M0 -55 L14 0 L-14 0 Z" fill="#B0414F" />
            <path d="M0 55 L14 0 L-14 0 Z" fill="#5FA790" />
            <circle r="8" fill="#C49B52" />
            <circle r="3" fill="#100E14" />
          </g>
        </g>
      </g>
    </svg>
  );
}
