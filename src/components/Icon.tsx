import type { ReactNode } from "react";

/** Iconos disponibles en la interfaz. */
export type IconName =
  | "home"
  | "library"
  | "plugins"
  | "settings"
  | "search"
  | "play"
  | "pause"
  | "rewind"
  | "forward"
  | "close"
  | "star"
  | "refresh"
  | "sparkles"
  | "external"
  | "check"
  | "film"
  | "monitor"
  | "palette"
  | "download"
  | "upload"
  | "chevron-right"
  | "clock"
  | "globe";

const ICONS: Record<IconName, ReactNode> = {
  home: (
    <>
      <path d="M4 10.5 12 4l8 6.5" />
      <path d="M6 9.5V20h12V9.5" />
      <path d="M10 20v-5h4v5" />
    </>
  ),
  library: (
    <>
      <rect x="4" y="4" width="5" height="16" rx="1.5" />
      <rect x="11" y="4" width="5" height="16" rx="1.5" />
      <path d="m17.5 6 3.5 13.5" />
    </>
  ),
  plugins: (
    <>
      <rect x="4" y="4" width="7" height="7" rx="2" />
      <rect x="13" y="4" width="7" height="7" rx="2" />
      <rect x="4" y="13" width="7" height="7" rx="2" />
      <rect x="13" y="13" width="7" height="7" rx="2" />
    </>
  ),
  settings: (
    <>
      <path d="M5 7h14M5 12h14M5 17h14" />
      <circle cx="9" cy="7" r="2" />
      <circle cx="15" cy="12" r="2" />
      <circle cx="8" cy="17" r="2" />
    </>
  ),
  search: (
    <>
      <circle cx="11" cy="11" r="6" />
      <path d="m16 16 4 4" />
    </>
  ),
  play: <path d="m9.5 6.5 8.5 5.5-8.5 5.5z" />,
  pause: <path d="M9.5 6v12M14.5 6v12" />,
  rewind: (
    <>
      <path d="m10.5 6-7 6 7 6z" />
      <path d="m19 6-7 6 7 6z" />
    </>
  ),
  forward: (
    <>
      <path d="m13.5 6 7 6-7 6z" />
      <path d="m5 6 7 6-7 6z" />
    </>
  ),
  close: <path d="m6 6 12 12M18 6 6 18" />,
  star: <path d="m12 3.5 2.6 5.3 5.9.9-4.3 4.1 1 5.8-5.2-2.8-5.2 2.8 1-5.8L3.5 9.7l5.9-.9z" />,
  refresh: (
    <>
      <path d="M4 12a8 8 0 0 1 13.7-5.6L20 8.5" />
      <path d="M20 4v4.5h-4.5" />
      <path d="M20 12a8 8 0 0 1-13.7 5.6L4 15.5" />
      <path d="M4 20v-4.5h4.5" />
    </>
  ),
  sparkles: (
    <>
      <path d="M11 3.5 12.6 8l4.4 1.6L12.6 11 11 15.5 9.4 11 5 9.6 9.4 8z" />
      <path d="m18 14 .8 2.2 2.2.8-2.2.8-.8 2.2-.8-2.2-2.2-.8 2.2-.8z" />
    </>
  ),
  external: (
    <>
      <path d="M14 4h6v6" />
      <path d="M20 4 11 13" />
      <path d="M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5" />
    </>
  ),
  check: <path d="m5 12.5 4.5 4.5L19 7" />,
  film: (
    <>
      <rect x="3.5" y="4.5" width="17" height="15" rx="2" />
      <path d="M8 4.5v15M16 4.5v15M3.5 9.5h4.5M16 9.5h4.5M3.5 14.5h4.5M16 14.5h4.5" />
    </>
  ),
  monitor: (
    <>
      <rect x="3" y="4.5" width="18" height="12" rx="2" />
      <path d="M8 20h8M12 16.5V20" />
    </>
  ),
  palette: (
    <>
      <circle cx="12" cy="12" r="8.5" />
      <circle cx="9" cy="9" r="1" />
      <circle cx="15" cy="9" r="1" />
      <circle cx="12" cy="15" r="1" />
    </>
  ),
  download: (
    <>
      <path d="M12 4v11" />
      <path d="m7.5 10.5 4.5 4.5 4.5-4.5" />
      <path d="M5 19.5h14" />
    </>
  ),
  upload: (
    <>
      <path d="M12 20V9" />
      <path d="m7.5 13.5 4.5-4.5 4.5 4.5" />
      <path d="M5 4.5h14" />
    </>
  ),
  "chevron-right": <path d="m10 6 6 6-6 6" />,
  clock: (
    <>
      <circle cx="12" cy="12" r="8.5" />
      <path d="M12 7.5V12l3 2" />
    </>
  ),
  globe: (
    <>
      <circle cx="12" cy="12" r="8.5" />
      <path d="M3.5 12h17" />
      <path d="M12 3.5c2.5 2.3 3.8 5.2 3.8 8.5s-1.3 6.2-3.8 8.5c-2.5-2.3-3.8-5.2-3.8-8.5s1.3-6.2 3.8-8.5Z" />
    </>
  ),
};

interface IconProps {
  name: IconName;
  className?: string;
}

/** Icono de trazo que hereda el color del texto. */
export function Icon({ name, className = "h-4 w-4" }: IconProps) {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.6}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      focusable="false"
      className={className}
    >
      {ICONS[name]}
    </svg>
  );
}
