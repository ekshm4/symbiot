// The redesign's top bar: wordmark, machine switcher, command search, Ask,
// alerts bell, window controls.
//
// It replaces the tab strip the old title bar carried — navigation moved to
// the sidebar — and keeps everything the old one was responsible for:
// `data-tauri-drag-region` on the container and the spacers (never on the
// buttons, or they would drag instead of click), the window controls, and the
// close-to-tray branch.
//
// `ResizeBorders` stays in `TitleBar.tsx`: it is about the frameless window,
// not about this bar, and nothing in the redesign changes it.

import type { ReactNode } from "react";
import { IconButton } from "../ui/components";
import {
  IconAlerts, IconAsk, IconChevron, IconClose, IconLogo, IconMaximize,
  IconMinimize, IconSearch,
} from "../ui/icons";
import type { WindowApi } from "./windowApi";

export interface TopBarProps {
  api: WindowApi;
  closeToTray: boolean;
  /** The machine this window is showing, e.g. "this machine · laptop". */
  machine?: string;
  onOpenCommands?: () => void;
  onAsk?: () => void;
  /** Unread alerts. 0 or absent renders no count, never a "0" chip. */
  alertCount?: number;
  onOpenAlerts?: () => void;
  /** Anything a host wants between the search and the window controls. */
  statusSlot?: ReactNode;
}

export function TopBar({
  api, closeToTray, machine, onOpenCommands, onAsk, alertCount = 0,
  onOpenAlerts, statusSlot,
}: TopBarProps) {
  return (
    <header
      data-tauri-drag-region
      data-testid="titlebar"
      className="chrome chrome-top"
      onDoubleClick={() => void api.toggleMaximize()}
      style={{
        height: "var(--titlebar-h)",
        display: "flex",
        alignItems: "center",
        gap: "var(--sp-3)",
        padding: "0 var(--sp-2) 0 var(--sp-3)",
        userSelect: "none",
        flex: "none",
        position: "relative",
        zIndex: 5,
      }}
    >
      <span
        className="t-label vibrant"
        style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)" }}
      >
        <span style={{ color: "var(--brand)" }}>
          <IconLogo size={14} />
        </span>
        SYMBIOT
      </span>

      {machine ? <MachinePill machine={machine} /> : null}

      {/* The drag spacers sit either side of the search, which is centred. */}
      <div data-tauri-drag-region style={{ flex: 1, height: "100%", minWidth: 0 }} />

      {onOpenCommands ? <CommandSearch onOpen={onOpenCommands} /> : null}

      <div data-tauri-drag-region style={{ flex: 1, height: "100%", minWidth: 0 }} />

      {statusSlot}

      {onAsk ? (
        <button
          type="button"
          className="t-body press"
          data-testid="ask"
          onClick={onAsk}
          style={{
            display: "flex",
            alignItems: "center",
            gap: "var(--sp-2)",
            height: "var(--hit-min)",
            padding: "0 var(--sp-3)",
            border: "1px solid var(--ln)",
            borderRadius: "var(--r-md)",
            background: "var(--neutral-bg)",
            color: "var(--ink)",
            cursor: "pointer",
            fontWeight: 500,
          }}
        >
          <span style={{ color: "var(--brand)", display: "flex" }}>
            <IconAsk size={15} />
          </span>
          Ask
        </button>
      ) : null}

      {onOpenAlerts ? (
        <button
          type="button"
          className="press"
          data-testid="alerts-bell"
          onClick={onOpenAlerts}
          // The count is IN the name, so a screen reader hears "Alerts, 3
          // need you" rather than "Alerts" with a number it cannot see.
          aria-label={
            alertCount > 0 ? `Alerts, ${alertCount} need you` : "Alerts, none open"
          }
          style={{
            position: "relative",
            display: "grid",
            placeItems: "center",
            width: "var(--hit-min)",
            height: "var(--hit-min)",
            border: "none",
            borderRadius: "var(--r-md)",
            background: "transparent",
            color: "var(--mut)",
            cursor: "pointer",
          }}
        >
          <IconAlerts size={17} />
          {alertCount > 0 ? (
            <span
              aria-hidden="true"
              className="t-meta"
              style={{
                position: "absolute",
                top: 1,
                right: 1,
                minWidth: "0.95rem",
                height: "0.95rem",
                padding: "0 3px",
                borderRadius: "var(--r-pill)",
                background: "var(--hot)",
                color: "var(--on-accent)",
                fontSize: "0.625rem",
                lineHeight: "0.95rem",
                fontWeight: 600,
                textAlign: "center",
                fontVariantNumeric: "tabular-nums",
              }}
            >
              {alertCount > 9 ? "9+" : alertCount}
            </span>
          ) : null}
        </button>
      ) : null}

      <div style={{ display: "flex", gap: 2, marginLeft: "var(--sp-1)" }}>
        {/* Each has an accessible label, enforced by IconButton's types. */}
        <IconButton label="Minimize" icon={<IconMinimize size={16} />}
                    onClick={() => void api.minimize()} />
        <IconButton label="Maximize" icon={<IconMaximize size={14} />}
                    onClick={() => void api.toggleMaximize()} />
        {/* "Close" in both branches: `window-and-titlebar` behaviour 3 names
            it that, and whether it hides or quits is what the button does,
            not what it is called. A name that changes under the user is a
            name a screen-reader user cannot learn. */}
        <IconButton
          label="Close"
          icon={<IconClose size={16} />}
          tone="hot"
          onClick={() => void api.close({ closeToTray })}
        />
      </div>
    </header>
  );
}

function MachinePill({ machine }: { machine: string }) {
  return (
    <span
      className="t-body"
      data-testid="machine"
      style={{
        display: "flex",
        alignItems: "center",
        gap: "var(--sp-2)",
        height: "var(--hit-min)",
        padding: "0 var(--sp-3)",
        borderRadius: "var(--r-pill)",
        background: "var(--neutral-bg)",
        color: "var(--ink)",
        maxWidth: "14rem",
      }}
    >
      <span
        aria-hidden="true"
        style={{
          width: 6, height: 6, borderRadius: "var(--r-round)",
          background: "var(--brand)", flex: "none",
        }}
      />
      <span style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
        {machine}
      </span>
      <span style={{ color: "var(--dim)", display: "flex" }}>
        <IconChevron size={14} />
      </span>
    </span>
  );
}

function CommandSearch({ onOpen }: { onOpen: () => void }) {
  return (
    <button
      type="button"
      className="t-body press"
      data-testid="command-search"
      onClick={onOpen}
      // A button, not an input: it opens the palette, and an input here would
      // promise typing that goes somewhere it does not.
      style={{
        display: "flex",
        alignItems: "center",
        gap: "var(--sp-2)",
        width: "min(22rem, 40vw)",
        height: "var(--hit-min)",
        padding: "0 var(--sp-2) 0 var(--sp-3)",
        border: "1px solid var(--ln)",
        borderRadius: "var(--r-md)",
        background: "var(--srf)",
        color: "var(--dim)",
        cursor: "pointer",
        textAlign: "left",
      }}
    >
      <IconSearch size={15} />
      <span style={{ flex: 1, minWidth: 0, overflow: "hidden", whiteSpace: "nowrap" }}>
        Search actions, views, events…
      </span>
      <kbd
        className="t-meta"
        style={{
          padding: "1px var(--sp-1)",
          border: "1px solid var(--ln)",
          borderRadius: "var(--r-sm)",
          color: "var(--dim)",
          fontSize: "0.6875rem",
        }}
      >
        Ctrl K
      </kbd>
    </button>
  );
}
