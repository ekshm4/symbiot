// The icon set — Lucide, as the design names it.
//
// `design/prototype.js` calls `I('House', 18, …)`, `I('ShieldCheck', …)` and
// so on: the design uses Lucide by name, and `_ds/readme.md` pins the shape —
// "Lucide path data (24px grid, 2px stroke, round caps, currentColor)".
//
// The paths below are GENERATED from `lucide-static` so they are the real
// shapes rather than my approximations of them. An earlier version of this
// file was hand-drawn at 1.5px, which looked close and was not the design.
// Regenerate with `tools/dev/gen-icons.py` when the set changes.
//
// They are inlined rather than imported from a package because the App ships
// offline inside Tauri: a runtime fetch is out (P1), and a build-time
// dependency for 46 shapes that do not change is a dependency to audit and
// update for no gain. 2154 icons ship in the package; 46 are used.
//
// Every icon inherits its colour from `currentColor` and its size from the
// `size` prop, so a caller colours one by colouring the text around it. None
// carries a title or a role: an icon beside a label is decoration, and
// announcing it twice is noise. An icon-only control takes its name from the
// button — `IconButton` requires a label, in TypeScript.

export interface IconProps {
  size?: number;
  /** Stroke width. 2 is Lucide's own and the design's. */
  weight?: number;
  /** Rendered into the `<svg>`; for the rare caller that needs a transform. */
  style?: React.CSSProperties;
}

/** Every Lucide icon this App draws, by the name the design calls it. */
export type IconName =
  | "Activity"
  | "ArrowLeft"
  | "ArrowUpRight"
  | "Ban"
  | "Bell"
  | "Blocks"
  | "Check"
  | "ChevronDown"
  | "ChevronRight"
  | "CircleCheck"
  | "CircleSlash"
  | "Copy"
  | "Cpu"
  | "ExternalLink"
  | "GitCompare"
  | "Globe"
  | "GraduationCap"
  | "House"
  | "Info"
  | "ListChecks"
  | "ListFilter"
  | "ListTree"
  | "Loader"
  | "Lock"
  | "Minus"
  | "OctagonAlert"
  | "PanelLeft"
  | "Pause"
  | "Play"
  | "Plus"
  | "Radar"
  | "RotateCcw"
  | "ScrollText"
  | "Settings"
  | "Search"
  | "ShieldCheck"
  | "Sparkles"
  | "Square"
  | "SquareTerminal"
  | "Tags"
  | "ThumbsDown"
  | "ThumbsUp"
  | "TriangleAlert"
  | "Waves"
  | "WifiOff"
  | "Workflow"
  | "X"
  ;

const PATHS: Record<IconName, string> = {
  Activity: `<path d="M22 12h-2.48a2 2 0 0 0-1.93 1.46l-2.35 8.36a.25.25 0 0 1-.48 0L9.24 2.18a.25.25 0 0 0-.48 0l-2.35 8.36A2 2 0 0 1 4.49 12H2" />`,
  ArrowLeft: `<path d="m12 19-7-7 7-7" /><path d="M19 12H5" />`,
  ArrowUpRight: `<path d="M7 7h10v10" /><path d="M7 17 17 7" />`,
  Ban: `<circle cx="12" cy="12" r="10" /><path d="M4.929 4.929 19.07 19.071" />`,
  Bell: `<path d="M10.268 21a2 2 0 0 0 3.464 0" /><path d="M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326" />`,
  Blocks: `<path d="M10 22V7a1 1 0 0 0-1-1H4a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-5a1 1 0 0 0-1-1H2" /><rect x="14" y="2" width="8" height="8" rx="1" />`,
  Check: `<path d="M20 6 9 17l-5-5" />`,
  ChevronDown: `<path d="m6 9 6 6 6-6" />`,
  ChevronRight: `<path d="m9 18 6-6-6-6" />`,
  CircleCheck: `<circle cx="12" cy="12" r="10" /><path d="m16 9-5.5 5.5L8 12" />`,
  CircleSlash: `<circle cx="12" cy="12" r="10" /><line x1="9" x2="15" y1="15" y2="9" />`,
  Copy: `<rect width="14" height="14" x="8" y="8" rx="2" ry="2" /><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" />`,
  Cpu: `<path d="M12 20v2" /><path d="M12 2v2" /><path d="M17 20v2" /><path d="M17 2v2" /><path d="M2 12h2" /><path d="M2 17h2" /><path d="M2 7h2" /><path d="M20 12h2" /><path d="M20 17h2" /><path d="M20 7h2" /><path d="M7 20v2" /><path d="M7 2v2" /><rect x="4" y="4" width="16" height="16" rx="2" /><rect x="8" y="8" width="8" height="8" rx="1" />`,
  ExternalLink: `<path d="M15 3h6v6" /><path d="M10 14 21 3" /><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />`,
  GitCompare: `<circle cx="18" cy="18" r="3" /><circle cx="6" cy="6" r="3" /><path d="M13 6h3a2 2 0 0 1 2 2v7" /><path d="M11 18H8a2 2 0 0 1-2-2V9" />`,
  Globe: `<circle cx="12" cy="12" r="10" /><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20" /><path d="M2 12h20" />`,
  GraduationCap: `<path d="M21.42 10.922a1 1 0 0 0-.019-1.838L12.83 5.18a2 2 0 0 0-1.66 0L2.6 9.08a1 1 0 0 0 0 1.832l8.57 3.908a2 2 0 0 0 1.66 0z" /><path d="M22 10v6" /><path d="M6 12.5V16a6 3 0 0 0 12 0v-3.5" />`,
  House: `<path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8" /><path d="M3 10a2 2 0 0 1 .709-1.528l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />`,
  Info: `<circle cx="12" cy="12" r="10" /><path d="M12 16v-4" /><path d="M12 8h.01" />`,
  ListChecks: `<path d="M13 5h8" /><path d="M13 12h8" /><path d="M13 19h8" /><path d="m3 17 2 2 4-4" /><path d="m3 7 2 2 4-4" />`,
  ListFilter: `<path d="M2 5h20" /><path d="M6 12h12" /><path d="M9 19h6" />`,
  ListTree: `<path d="M8 5h13" /><path d="M13 12h8" /><path d="M13 19h8" /><path d="M3 10a2 2 0 0 0 2 2h3" /><path d="M3 5v12a2 2 0 0 0 2 2h3" />`,
  Loader: `<path d="M12 2v4" /><path d="m16.2 7.8 2.9-2.9" /><path d="M18 12h4" /><path d="m16.2 16.2 2.9 2.9" /><path d="M12 18v4" /><path d="m4.9 19.1 2.9-2.9" /><path d="M2 12h4" /><path d="m4.9 4.9 2.9 2.9" />`,
  Lock: `<rect width="18" height="11" x="3" y="11" rx="2" ry="2" /><path d="M7 11V7a5 5 0 0 1 10 0v4" />`,
  Minus: `<path d="M5 12h14" />`,
  OctagonAlert: `<path d="M12 16h.01" /><path d="M12 8v4" /><path d="M15.312 2a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586l-4.688-4.688A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2z" />`,
  PanelLeft: `<rect width="18" height="18" x="3" y="3" rx="2" /><path d="M9 3v18" />`,
  Pause: `<rect x="14" y="3" width="5" height="18" rx="1" /><rect x="5" y="3" width="5" height="18" rx="1" />`,
  Play: `<path d="M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z" />`,
  Plus: `<path d="M5 12h14" /><path d="M12 5v14" />`,
  Radar: `<path d="M19.07 4.93A10 10 0 0 0 6.99 3.34" /><path d="M4 6h.01" /><path d="M2.29 9.62A10 10 0 1 0 21.31 8.35" /><path d="M16.24 7.76A6 6 0 1 0 8.23 16.67" /><path d="M12 18h.01" /><path d="M17.99 11.66A6 6 0 0 1 15.77 16.67" /><circle cx="12" cy="12" r="2" /><path d="m13.41 10.59 5.66-5.66" />`,
  RotateCcw: `<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" /><path d="M3 3v5h5" />`,
  ScrollText: `<path d="M15 12h-5" /><path d="M15 8h-5" /><path d="M19 17V5a2 2 0 0 0-2-2H4" /><path d="M8 21h12a2 2 0 0 0 2-2v-1a1 1 0 0 0-1-1H11a1 1 0 0 0-1 1v1a2 2 0 1 1-4 0V5a2 2 0 1 0-4 0v2a1 1 0 0 0 1 1h3" />`,
  Search: `<path d="m21 21-4.34-4.34" /><circle cx="11" cy="11" r="8" />`,
  ShieldCheck: `<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z" /><path d="m9 12 2 2 4-4" />`,
  Sparkles: `<path d="M11.017 2.814a1 1 0 0 1 1.966 0l1.051 5.558a2 2 0 0 0 1.594 1.594l5.558 1.051a1 1 0 0 1 0 1.966l-5.558 1.051a2 2 0 0 0-1.594 1.594l-1.051 5.558a1 1 0 0 1-1.966 0l-1.051-5.558a2 2 0 0 0-1.594-1.594l-5.558-1.051a1 1 0 0 1 0-1.966l5.558-1.051a2 2 0 0 0 1.594-1.594z" /><path d="M20 2v4" /><path d="M22 4h-4" /><circle cx="4" cy="20" r="2" />`,
  Square: `<rect width="18" height="18" x="3" y="3" rx="2" />`,
  SquareTerminal: `<path d="m7 11 2-2-2-2" /><path d="M11 13h4" /><rect width="18" height="18" x="3" y="3" rx="2" ry="2" />`,
  Settings: `<path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" /><circle cx="12" cy="12" r="3" />`,
  Tags: `<path d="M13.172 2a2 2 0 0 1 1.414.586l6.71 6.71a2.4 2.4 0 0 1 0 3.408l-4.592 4.592a2.4 2.4 0 0 1-3.408 0l-6.71-6.71A2 2 0 0 1 6 9.172V3a1 1 0 0 1 1-1z" /><path d="M2 7v6.172a2 2 0 0 0 .586 1.414l6.71 6.71a2.4 2.4 0 0 0 3.191.193" /><circle cx="10.5" cy="6.5" r=".5" fill="currentColor" />`,
  ThumbsDown: `<path d="M9 18.12 10 14H4.17a2 2 0 0 1-1.92-2.56l2.33-8A2 2 0 0 1 6.5 2H20a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-2.76a2 2 0 0 0-1.79 1.11L12 22a3.13 3.13 0 0 1-3-3.88Z" /><path d="M17 14V2" />`,
  ThumbsUp: `<path d="M15 5.88 14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h2.76a2 2 0 0 0 1.79-1.11L12 2a3.13 3.13 0 0 1 3 3.88Z" /><path d="M7 10v12" />`,
  TriangleAlert: `<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3" /><path d="M12 9v4" /><path d="M12 17h.01" />`,
  Waves: `<path d="M2 12q2.5 2 5 0t5 0 5 0 5 0" /><path d="M2 19q2.5 2 5 0t5 0 5 0 5 0" /><path d="M2 5q2.5 2 5 0t5 0 5 0 5 0" />`,
  WifiOff: `<path d="M12 20h.01" /><path d="M8.5 16.429a5 5 0 0 1 7 0" /><path d="M5 12.859a10 10 0 0 1 5.17-2.69" /><path d="M19 12.859a10 10 0 0 0-2.007-1.523" /><path d="M2 8.82a15 15 0 0 1 4.177-2.643" /><path d="M22 8.82a15 15 0 0 0-11.288-3.764" /><path d="m2 2 20 20" />`,
  Workflow: `<rect width="8" height="8" x="3" y="3" rx="2" /><path d="M7 11v4a2 2 0 0 0 2 2h4" /><rect width="8" height="8" x="13" y="13" rx="2" />`,
  X: `<path d="M18 6 6 18" /><path d="m6 6 12 12" />`,
};

/**
 * One icon, by name.
 *
 * A name is a string so the nav can carry the design's own
 * `['globe', 'Globe', 'Globe']` triples unchanged; the union type makes a
 * typo a compile error rather than an empty box.
 */
export function Icon({ name, size = 16, weight = 2, style }: IconProps & { name: IconName }) {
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
      style={{ display: "block", flex: "none", ...style }}
      dangerouslySetInnerHTML={{ __html: PATHS[name] }}
    />
  );
}

/**
 * The wordmark's diamond.
 *
 * Not Lucide: the design draws its own mark, a filled rhombus, and
 * `_ds/readme.md` is explicit that the source ships no logo. This is the
 * prototype's shape.
 */
export function IconLogo({ size = 16 }: { size?: number } = {}) {
  return (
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
}
