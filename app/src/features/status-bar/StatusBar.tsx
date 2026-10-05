// `01-frontend/01-ui-shell/status-bar`, behaviours 1, 2 and 7.
//
// 1: the pill shows CAPTURING (pulsing) or PAUSED (amber) from system.status;
//    clicking offers pause/resume, PROPOSED through ActionUI rather than called
//    directly — the App never performs a write itself.
// 2: latency reads "net <x> ms · proc <y> ms", updated AT MOST once a second.
// 7: a disconnected Agent shows OFFLINE with reconnect status.

import { useEffect, useRef, useState } from "react";
import { Pill } from "../../ui/components";
import type { AgentStatus, CaptureState } from "../../contracts/types";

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
}

type Shown = { net: number; proc: number };

export function StatusBar({
  status, reconnect, onProposeCapture, latencyIntervalMs = 1000,
}: StatusBarProps) {
  const capture: CaptureState = status ? status.capture : "offline";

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
      style={{
        height: "var(--statusbar-h)",
        display: "flex",
        alignItems: "center",
        gap: "var(--sp-3)",
        padding: "0 var(--sp-3)",
        borderTop: "1px solid var(--ln)",
        background: "var(--srf)",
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
        <span className="t-meta" data-testid="reconnect" style={{ color: "var(--mut)" }}>
          {reconnect ?? "not connected"}
        </span>
      ) : (
        <span className="t-meta" data-testid="latency" style={{ color: "var(--mut)" }}>
          net {shown?.net ?? 0} ms · proc {shown?.proc ?? 0} ms
        </span>
      )}
    </footer>
  );
}
