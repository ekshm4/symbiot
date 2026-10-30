// The disconnected overlay — connection-health behaviour 3: "While offline,
// views showing that Agent's data display the disconnected overlay and the
// last-updated time."
//
// This is the component the whole spec is for. A screen that keeps showing the
// last values it received, laid out exactly as it was while the link was live,
// is worse than a screen showing nothing: the user reads a process list, a
// connection count, a "no threats" line, and acts on it believing it describes
// the machine right now. So the overlay does three things, and all three are
// tested for their absence while the link is up:
//
//   1. it says the connection is gone, naming the machine;
//   2. it says when the data on screen was last refreshed, both as a clock
//      time and in words, because "20:14" means nothing without knowing it is
//      four hours ago;
//   3. it marks the content underneath as stale in the DOM, so a sibling view
//      cannot present the same values as current.
//
// It never hides the content. Last-known data, clearly labelled as old, is
// what someone needs to diagnose why a machine went away.

import type { ReactNode } from "react";
import { exactTime, relativeTime } from "../../user-layer/plain/format";
import type { LinkState } from "../types";

export interface StaleOverlayProps {
  state: LinkState;
  /** REMOTE: rendered as text only (P5). */
  machineName: string;
  /** When the DATA was last refreshed — not when a ping last succeeded. */
  lastUpdateMs: number | null;
  nowMs: number;
  children?: ReactNode;
}

/**
 * The plain-language sentence. `reconnecting` uses the wording from the
 * product spec's plain-language layer verbatim; `offline` says the retrying is
 * still going, because "offline" on its own reads as "give up and refresh".
 */
export function staleSentence(
  state: LinkState,
  machineName: string,
  lastUpdateMs: number | null,
  nowMs: number,
): string | null {
  if (state === "online") return null;
  const when =
    lastUpdateMs === null
      ? "no data received yet"
      : `last update ${exactTime(new Date(lastUpdateMs).toISOString())}, ` +
        `${relativeTime(new Date(lastUpdateMs).toISOString(), nowMs)}`;
  return state === "reconnecting"
    ? `Lost connection to ${machineName}. Reconnecting… (${when})`
    : `${machineName} is offline. Still retrying. Everything below is the last ` +
      `data received — not what is happening now (${when}).`;
}

export function StaleOverlay({
  state, machineName, lastUpdateMs, nowMs, children,
}: StaleOverlayProps) {
  const sentence = staleSentence(state, machineName, lastUpdateMs, nowMs);

  if (sentence === null) {
    // Online: the content is rendered with no banner and no stale marker at
    // all, rather than a banner reading "live". A marker that is always
    // present is a marker nobody reads.
    return <div data-testid="agent-data" data-stale="false">{children}</div>;
  }

  return (
    <div data-testid="stale-overlay" data-state={state}>
      <p
        // role="status" and not "alert": this is a condition, not an event, and
        // it can be true for hours. An alert role would re-interrupt a screen
        // reader on every re-render.
        role="status"
        className="t-body"
        data-testid="stale-banner"
        style={{
          margin: 0,
          display: "flex",
          gap: "var(--sp-2)",
          alignItems: "center",
          padding: "var(--sp-2) var(--sp-3)",
          borderRadius: "var(--r-md)",
          border: `1px solid ${state === "offline" ? "var(--hot)" : "var(--warn)"}`,
          background: state === "offline" ? "var(--hot-bg)" : "var(--warn-bg)",
          color: state === "offline" ? "var(--hot)" : "var(--warn)",
        }}
      >
        <span aria-hidden="true">⚠</span>
        <span style={{ color: "var(--ink)" }}>{sentence}</span>
      </p>
      <div
        data-testid="agent-data"
        data-stale="true"
        // Dimmed, not hidden. The values are still the best information
        // available about why the machine went away.
        style={{ opacity: 0.6, marginTop: "var(--sp-2)" }}
      >
        {children}
      </div>
    </div>
  );
}
