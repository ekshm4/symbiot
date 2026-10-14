// `01-frontend/01-ui-shell/window-and-titlebar`, behaviours 2, 3, 4 and 6.
// (1 and 5 are window lifecycle, in windowApi.ts and the shell host.)

import type { ReactNode } from "react";
import { IconButton } from "../ui/components";
import type { ResizeEdge, WindowApi } from "./windowApi";

const EDGES: { edge: ResizeEdge; style: React.CSSProperties }[] = [
  { edge: "North", style: { top: 0, left: 6, right: 6, height: 6, cursor: "ns-resize" } },
  { edge: "South", style: { bottom: 0, left: 6, right: 6, height: 6, cursor: "ns-resize" } },
  { edge: "West", style: { left: 0, top: 6, bottom: 6, width: 6, cursor: "ew-resize" } },
  { edge: "East", style: { right: 0, top: 6, bottom: 6, width: 6, cursor: "ew-resize" } },
  { edge: "NorthWest", style: { top: 0, left: 0, width: 6, height: 6, cursor: "nwse-resize" } },
  { edge: "NorthEast", style: { top: 0, right: 0, width: 6, height: 6, cursor: "nesw-resize" } },
  { edge: "SouthWest", style: { bottom: 0, left: 0, width: 6, height: 6, cursor: "nesw-resize" } },
  { edge: "SouthEast", style: { bottom: 0, right: 0, width: 6, height: 6, cursor: "nwse-resize" } },
];

/**
 * Behaviour 4: a 6 px invisible resize border on every edge and corner, because
 * a frameless window on Linux has no system edges at all. Without these the
 * window cannot be resized by the mouse.
 */
export function ResizeBorders({ api }: { api: WindowApi }) {
  return (
    <>
      {EDGES.map(({ edge, style }) => (
        <div
          key={edge}
          data-testid={`resize-${edge}`}
          aria-hidden="true"
          onMouseDown={() => void api.startResizeDragging(edge)}
          style={{ position: "fixed", zIndex: 10, ...style }}
        />
      ))}
    </>
  );
}

export interface TitleBarProps {
  api: WindowApi;
  closeToTray: boolean;
  /** Behaviour 6: slots other specs fill — project switcher, tabs, status. */
  projectSlot?: ReactNode;
  tabsSlot?: ReactNode;
  statusSlot?: ReactNode;
}

export function TitleBar({
  api, closeToTray, projectSlot, tabsSlot, statusSlot,
}: TitleBarProps) {
  return (
    <header
      // Behaviour 2: 38 px high, and empty areas are drag regions. The
      // attribute is what Tauri looks for; it is on the container and on the
      // spacers, not on the buttons, or the buttons would drag instead of click.
      data-tauri-drag-region
      data-testid="titlebar"
      onDoubleClick={() => void api.toggleMaximize()}
      // `chrome chrome-top`: a translucent material with content scrolling
      // under it, not an opaque strip. The background, the blur and the top
      // edge all live in tokens.css, so the reduced-transparency and
      // high-contrast fallbacks reach them — an inline background would be
      // unreachable by a media query and would stay translucent for a user
      // who asked it not to be.
      className="chrome chrome-top"
      style={{
        height: "var(--titlebar-h)",
        display: "flex",
        alignItems: "center",
        gap: "var(--sp-3)",
        padding: "0 var(--sp-2)",
        userSelect: "none",
        position: "absolute",
        top: 0,
        left: 0,
        right: 0,
        zIndex: 5,
      }}
    >
      {/* Behaviour 6: the wordmark, then the slots. */}
      {/* `vibrant`: text on a translucent layer has no fixed background to
          contrast with, so it takes the weight and tracking bump rather than
          a flat colour. The wordmark keeps its own wider track. */}
      <span className="t-label vibrant" style={{ letterSpacing: "0.25em" }}>
        SYMBIOT
      </span>
      {projectSlot}
      <nav style={{ display: "flex", minWidth: 0 }}>{tabsSlot}</nav>
      <div data-tauri-drag-region style={{ flex: 1, height: "100%" }} />
      {statusSlot}
      <div style={{ display: "flex", gap: 2 }}>
        {/* Behaviour 3: each has an accessible label, enforced by IconButton. */}
        <IconButton label="Minimize" icon="—" onClick={() => void api.minimize()} />
        <IconButton label="Maximize or restore" icon="▢"
                    onClick={() => void api.toggleMaximize()} />
        <IconButton label="Close" icon="✕" tone="hot"
                    onClick={() => void api.close({ closeToTray })} />
      </div>
    </header>
  );
}
