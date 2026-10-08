// The live alert feed: `alerts.subscribe` (alert-cards behaviour 1) wired to
// the pure reducers in `slice.ts`, plus behaviour 6's desktop notification.
//
// It is a hook rather than a component so that both the inbox and the overall
// status line (risk-levels behaviour 4) can be live from the same subscription
// instead of opening two.

import { useEffect, useRef, useState } from "react";
import type { AgentClient } from "../../../contracts/types";
import type { Alert, DesktopNotifier } from "../types";
import { ingest, initialAlertsState, type AlertsState } from "./slice";

export interface AlertFeedOptions {
  /**
   * Behaviour 6. Absent means no notifications at all — the App must work
   * when the shell has no notifier, and must not pretend it notified.
   */
  notifier?: DesktopNotifier;
  /** Alerts already on screen (e.g. from `alerts.query`) before the stream. */
  initial?: readonly Alert[];
}

/**
 * Behaviour 6: "New ACT NOW alerts raise a desktop notification (if
 * permitted) with `summary.what` only."
 *
 * `summary.what` ONLY is a privacy rule, not a brevity rule: `summary.why` and
 * `technical.title` name file paths, IPs and ports, and a notification body is
 * rendered by the desktop environment on a lock screen, where it is visible to
 * anyone standing at the machine.
 */
export function notifyNewActNow(
  notifier: DesktopNotifier | undefined,
  alerts: readonly Alert[],
): number {
  if (notifier === undefined || alerts.length === 0) return 0;
  if (!notifier.permitted()) return 0;
  for (const a of alerts) {
    notifier.notify({ title: "Symbiot", body: a.summary.what });
  }
  return alerts.length;
}

export interface AlertFeed {
  state: AlertsState;
  /** Dropped count from the subscription (tool-api.md §4). */
  dropped: number;
  /**
   * True when the Agent REFUSED an alert subscription — it has no alert tools.
   * Separate from an empty state on purpose: "no alerts" says this machine is
   * clear, and saying that when nothing is looking is a reassuring lie.
   */
  unsupported: boolean;
}

export function useAlertFeed(
  agent: AgentClient | null,
  opts: AlertFeedOptions = {},
): AlertFeed {
  const { notifier, initial } = opts;

  // The first batch establishes the baseline: `ingest` marks those ids seen,
  // so behaviour 6 fires only for alerts that arrive afterwards.
  const [state, setState] = useState<AlertsState>(
    () => ingest(initialAlertsState, initial ?? []).next,
  );
  const [dropped, setDropped] = useState(0);

  // Held in a ref so a new notifier identity does not tear down and re-open
  // the subscription, which would replay the stream and re-notify.
  const notifierRef = useRef(notifier);
  notifierRef.current = notifier;

  // The state is mirrored in a ref so the batch handler can fold it OUTSIDE a
  // setState updater. Notifying from inside an updater would fire twice under
  // StrictMode's double invocation — a bug that never shows up in a test and
  // always shows up on a user's desktop.
  const stateRef = useRef(state);

  // An Agent that does not serve alerts is a normal state, not an error.
  // Increment 0's Agent has no alert tools at all and its fake REFUSES
  // `subscribe("alerts", ...)` by throwing NOT_FOUND — and a throw inside an
  // effect unmounts the tree, so the whole screen went blank instead of
  // showing an inbox. Caught here, at the one place every caller routes
  // through, rather than in each host.
  const [unsupported, setUnsupported] = useState(false);

  useEffect(() => {
    if (agent === null) return;
    try {
      const stop = agent.subscribe("alerts", null, (items, droppedCount) => {
        const { next, newActNow } = ingest(stateRef.current, items as Alert[]);
        stateRef.current = next;
        setDropped(droppedCount);
        setState(next);
        notifyNewActNow(notifierRef.current, newActNow);
      });
      setUnsupported(false);
      return stop;
    } catch {
      // Reported, not swallowed into an empty inbox: "no alerts" and "this
      // Agent cannot tell you about alerts" are different sentences, and
      // showing the first for the second is a reassuring lie.
      setUnsupported(true);
      return;
    }
  }, [agent]);

  return { state, dropped, unsupported };
}
