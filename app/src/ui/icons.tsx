// The icon set, as inline SVG.
//
// No icon library: the design uses a plain 1.5px line set at 16–18px, which
// is a few hundred bytes of path data each. A dependency for that would be a
// dependency to audit, update and ship for the sake of shapes that do not
// change — and `pick-ui-library`'s own advice is to not install one until a
// few lines stop being enough.
//
// Every icon is `currentColor` and inherits its size from the `size` prop, so
// a caller colours it by colouring the text around it. None of them carry a
// title or a role: an icon beside a label is decoration, and announcing it
// again is noise for a screen reader. An ICON-ONLY control takes its name
// from the button (`IconButton` requires a label, in TypeScript).

export interface IconProps {
  size?: number;
  /** Stroke width. 1.5 is the design's line; 2 reads better below 14px. */
  weight?: number;
}

function svg(path: React.ReactNode, { size = 16, weight = 1.5 }: IconProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={weight}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      focusable="false"
      style={{ display: "block", flex: "none" }}
    >
      {path}
    </svg>
  );
}

export const IconHome = (p: IconProps = {}) =>
  svg(<><path d="M3 10.5 12 3l9 7.5" /><path d="M5 9.5V21h14V9.5" /></>, p);

export const IconGlobe = (p: IconProps = {}) =>
  svg(
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M3 12h18" />
      <path d="M12 3a15 15 0 0 1 0 18a15 15 0 0 1 0-18Z" />
    </>,
    p,
  );

export const IconTree = (p: IconProps = {}) =>
  svg(
    <>
      <path d="M4 5h4" /><path d="M4 12h4" /><path d="M4 19h4" />
      <path d="M12 5h8" /><path d="M12 12h8" /><path d="M12 19h8" />
    </>,
    p,
  );

export const IconCore = (p: IconProps = {}) =>
  svg(
    <>
      <circle cx="12" cy="12" r="3.2" />
      <rect x="5" y="5" width="14" height="14" rx="2.5" />
    </>,
    p,
  );

export const IconRiver = (p: IconProps = {}) =>
  svg(
    <>
      <path d="M3 7c3 0 3 2.5 6 2.5S15 7 18 7s3 2.5 3 2.5" />
      <path d="M3 14c3 0 3 2.5 6 2.5s6-2.5 9-2.5 3 2.5 3 2.5" />
    </>,
    p,
  );

export const IconStream = (p: IconProps = {}) =>
  svg(<path d="M3 12h4l2.5-6 4 13 2.5-7H21" />, p);

export const IconPlans = (p: IconProps = {}) =>
  svg(
    <>
      <path d="M4 6h3" /><path d="M4 12h3" /><path d="M4 18h3" />
      <path d="M11 6h9" /><path d="M11 12h9" /><path d="M11 18h9" />
    </>,
    p,
  );

export const IconRules = (p: IconProps = {}) =>
  svg(
    <>
      <path d="M12 3l7 3v6c0 4.2-2.9 7.8-7 9-4.1-1.2-7-4.8-7-9V6l7-3Z" />
      <path d="m9 12 2 2 4-4" />
    </>,
    p,
  );

export const IconAudit = (p: IconProps = {}) =>
  svg(
    <>
      <path d="M6 3h8l4 4v14H6z" />
      <path d="M14 3v4h4" />
      <path d="M9 13h6" /><path d="M9 17h4" />
    </>,
    p,
  );

export const IconAlerts = (p: IconProps = {}) =>
  svg(
    <>
      <path d="M12 3a6 6 0 0 0-6 6c0 5-2 6-2 6h16s-2-1-2-6a6 6 0 0 0-6-6Z" />
      <path d="M10.5 20a1.8 1.8 0 0 0 3 0" />
    </>,
    p,
  );

export const IconSearch = (p: IconProps = {}) =>
  svg(<><circle cx="11" cy="11" r="6.5" /><path d="m16 16 4.5 4.5" /></>, p);

export const IconAsk = (p: IconProps = {}) =>
  svg(
    <>
      <path d="M12 3.5 13.6 8l4.4 1.6-4.4 1.6L12 15.7l-1.6-4.5L6 9.6 10.4 8 12 3.5Z" />
      <path d="M18.5 15.5 19.2 17.5l2 .7-2 .7-.7 2-.7-2-2-.7 2-.7.7-2Z" />
    </>,
    p,
  );

export const IconChevron = (p: IconProps = {}) => svg(<path d="m7 10 5 5 5-5" />, p);

export const IconChevronLeft = (p: IconProps = {}) => svg(<path d="m14 7-5 5 5 5" />, p);

export const IconShield = (p: IconProps = {}) =>
  svg(<path d="M12 3l7 3v6c0 4.2-2.9 7.8-7 9-4.1-1.2-7-4.8-7-9V6l7-3Z" />, p);

export const IconAlertCircle = (p: IconProps = {}) =>
  svg(
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 7.5v5" /><path d="M12 16.2v.3" />
    </>,
    p,
  );

export const IconLock = (p: IconProps = {}) =>
  svg(
    <>
      <rect x="5" y="11" width="14" height="9" rx="2" />
      <path d="M8 11V8a4 4 0 0 1 8 0v3" />
    </>,
    p,
  );

export const IconMoon = (p: IconProps = {}) =>
  svg(<path d="M20 14.5A8.5 8.5 0 0 1 9.5 4a8.5 8.5 0 1 0 10.5 10.5Z" />, p);

export const IconSun = (p: IconProps = {}) =>
  svg(
    <>
      <circle cx="12" cy="12" r="4" />
      <path d="M12 2v2.5" /><path d="M12 19.5V22" />
      <path d="M2 12h2.5" /><path d="M19.5 12H22" />
      <path d="m4.9 4.9 1.8 1.8" /><path d="m17.3 17.3 1.8 1.8" />
      <path d="m19.1 4.9-1.8 1.8" /><path d="m6.7 17.3-1.8 1.8" />
    </>,
    p,
  );

export const IconClose = (p: IconProps = {}) =>
  svg(<><path d="m6 6 12 12" /><path d="m18 6-12 12" /></>, p);

export const IconMinimize = (p: IconProps = {}) => svg(<path d="M5 12h14" />, p);

export const IconMaximize = (p: IconProps = {}) =>
  svg(<rect x="5" y="5" width="14" height="14" rx="1.5" />, p);

/** The wordmark's diamond. Filled, so it reads as a mark and not an outline. */
export const IconLogo = ({ size = 16 }: { size?: number } = {}) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    aria-hidden="true"
    focusable="false"
    style={{ display: "block", flex: "none" }}
  >
    <path d="M12 2 20 12 12 22 4 12Z" fill="currentColor" />
  </svg>
);

/** Every view id the sidebar knows an icon for. */
export const VIEW_ICONS: Record<string, (p?: IconProps) => React.ReactNode> = {
  home: IconHome,
  globe: IconGlobe,
  services: IconTree,
  core: IconCore,
  river: IconRiver,
  stream: IconStream,
  alerts: IconAlerts,
  plans: IconPlans,
  rules: IconRules,
  audit: IconAudit,
};
