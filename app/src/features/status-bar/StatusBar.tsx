// `01-frontend/01-ui-shell/status-bar`, behaviours 1, 2, 3, 6 and 7.
//
// 1: the pill shows CAPTURING (pulsing) or PAUSED (amber) from system.status;
//    clicking offers pause/resume, PROPOSED through ActionUI rather than called
//    directly — the App never performs a write itself.
// 2: latency reads "net <x> ms · proc <y> ms", updated AT MOST once a second.
// 3: the local-only badge, which must reflect reality — see `outbound` below.
// 6: the theme toggle cycles dark → light → system; the Pro toggle switches
//    `ui.view_mode`. Both go through ThemeService, never through CSS directly.
// 7: a disconnected Agent shows OFFLINE with reconnect status.

import { useEffect, useRef, useState } from "react";
import { Pill } from "../../ui/components";
import { LocalBadge } from "../../ui/primitives";
import { Toggle } from "../../ui/primitives";
import type { ThemeService } from "../../shell/ThemeService";
import type { AgentStatus, CaptureState } from "../../contracts/types";

/**
 * The facts behaviour 3's badge is allowed to speak from: which cloud models
 * are enabled and which remote Agents are connected, right now.
 */
export interface OutboundFacts {
  cloudModels: readonly string[];
  remoteAgents: readonly string[];
}

export interface StatusBarProps {
  /** null when no Agent is connected (behaviour 7). */
  status: AgentStatus | null;
  /** Reconnect text to show while offline, e.g. "reconnecting in 4 s". */
  reconnect?: string | null;
  /**
   * Behaviour 1: clicking OFFERS pause/resume. The App proposes; it does not
   * call the tool. Absent means the pill is not clickable.
   */
  onProposeCapture?: (next: "pause" | "resume") => void;
  /** Injectable for tests; defaults to 1000 ms per behaviour 2. */
  latencyIntervalMs?: number;
  /**
   * Behaviour 3. ABSENT means the host has not wired these facts yet, and then
   * NO badge is drawn — not a "nothing leaves this machine" one. Defaulting to
   * "local" would make the badge lie whenever a caller forgot to pass it, and
   * this is the one claim a user cannot check for themselves.
   */
  outbound?: OutboundFacts;
  /** Behaviour 6. Absent means the toggles are not shown. */
  theme?: ThemeService;
}

/** What the theme button says next, so the label names the action, not the state. */
const NEXT_THEME_LABEL = {
  dark: "Switch theme to light",
  light: "Switch theme to follow the system",
  system: "Switch theme to dark",
} as const;

type Shown = { net: number; proc: number };

export function StatusBar({
  status, reconnect, onProposeCapture, latencyIntervalMs = 1000, outbound, theme,
}: StatusBarProps) {
  const capture: CaptureState = status ? status.capture : "offline";

  // Re-render when the theme or view mode changes, so the toggles show what is
  // actually set rather than what was set when the bar first mounted.
  const [themeTick, setThemeTick] = useState(0);
  useEffect(() => {
    if (!theme) return;
    return theme.onChange(() => setThemeTick((n) => n + 1));
  }, [theme]);

  // Behaviour 2: "updated at most once per second". The status itself can
  // arrive far more often than that (system.push), so the DISPLAYED value is
  // throttled rather than the subscription — throttling the subscription would
  // also delay the capture pill, which must be immediate.
  const [shown, setShown] = useState<Shown | null>(
    status ? { net: status.latency.net_ms, proc: status.latency.proc_ms } : null,
  );
  const pending = useRef<Shown | null>(null);
  const timer = useRef<ReturnType<typeof setInterval> | null>(null);

  useEffect(() => {
    pending.current = status
      ? { net: status.latency.net_ms, proc: status.latency.proc_ms }
      : null;
    if (shown === null && pending.current !== null) setShown(pending.current);
  }, [status, shown]);

  useEffect(() => {
    timer.current = setInterval(() => {
      if (pending.current) setShown(pending.current);
    }, latencyIntervalMs);
    return () => {
      if (timer.current) clearInterval(timer.current);
    };
  }, [latencyIntervalMs]);

  const pill =
    capture === "capturing"
      ? { tone: "hot" as const, text: "CAPTURING", pulsing: true }
      : capture === "paused"
        ? { tone: "warn" as const, text: "PAUSED", pulsing: false }
        : { tone: "neutral" as const, text: "OFFLINE", pulsing: false };

  const clickable = status !== null && onProposeCapture !== undefined;

  return (
    <footer
      data-testid="statusbar"
      className="chrome chrome-bottom"
      style={{
        height: "var(--statusbar-h)",
        display: "flex",
        alignItems: "center",
        gap: "var(--sp-3)",
        padding: "0 var(--sp-3)",
        // A row in the shell's grid, spanning the full width UNDER the
        // sidebar — the redesign runs it edge to edge, because what it says
        // ("nothing leaves this machine") is true of the whole window and not
        // of the content pane.
        flex: "none",
        position: "relative",
        zIndex: 5,
      }}
    >
      <Pill
        tone={pill.tone}
        pulsing={pill.pulsing}
        // The pill's text is its STATE ("CAPTURING"), which is not what
        // clicking does. Left to the content, the accessible name would
        // announce the state and never the action, so the label names the
        // action explicitly.
        label={clickable
          ? capture === "capturing" ? "Pause capture" : "Resume capture"
          : undefined}
        title={clickable
          ? capture === "capturing" ? "Pause capture" : "Resume capture"
          : undefined}
        onClick={
          clickable
            ? () => onProposeCapture(capture === "capturing" ? "pause" : "resume")
            : undefined
        }
      >
        {pill.text}
      </Pill>

      {capture === "offline" ? (
        // Behaviour 7: say what is happening, not just that it is wrong.
        // `vibrant-mut`: the same secondary rank as `--mut`, but with the
        // contrast a translucent layer needs. The status bar's whole job is
        // being readable at a glance from the corner of the eye.
        <span className="t-meta vibrant-mut" data-testid="reconnect">
          {reconnect ?? "not connected"}
        </span>
      ) : (
        <span className="t-meta vibrant-mut" data-testid="latency">
          net {shown?.net ?? 0} ms · proc {shown?.proc ?? 0} ms
        </span>
      )}

      {/* Behaviour 3. Rendered only from supplied facts; see `outbound`. */}
      {outbound ? (
        <LocalBadge cloudModels={outbound.cloudModels}
                    remoteAgents={outbound.remoteAgents} />
      ) : null}

      {theme ? (
        // Behaviour 6. `themeTick` is read so the subscription above is not
        // dead code that lints away: it is what makes these two reflect a
        // change made from anywhere else, such as the settings screen.
        <div data-testid="toggles" data-tick={themeTick}
             style={{ marginLeft: "auto", display: "flex", gap: "var(--sp-2)",
                      alignItems: "center" }}>
          <button
            type="button"
            className="t-label vibrant-mut press"
            data-testid="theme-toggle"
            data-theme-pref={theme.theme()}
            aria-label={NEXT_THEME_LABEL[theme.theme()]}
            title={NEXT_THEME_LABEL[theme.theme()]}
            onClick={() => theme.cycleTheme()}
            style={{ minHeight: "var(--hit-min)", padding: "0 var(--sp-2)",
                     borderRadius: "var(--r-md)", border: "1px solid var(--ln)",
                     background: "transparent", cursor: "pointer" }}
          >
            {theme.theme().toUpperCase()}
          </button>
          <Toggle
            label="Pro view"
            checked={theme.viewMode() === "pro"}
            onChange={() => theme.toggleViewMode()}
          />
        </div>
      ) : null}
    </footer>
  );
}
