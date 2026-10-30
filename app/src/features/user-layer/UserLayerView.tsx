// The user layer's main screen: the alert inbox, the live event stream and the
// shared details panel.
//
// The details panel is OWNED HERE rather than by either list, because
// `details-view/tech.md` makes it "a shared panel reused by event stream and
// feature views via a command `open-details`". Both lists emit the intent; one
// place decides what is open. Two panels, one per list, is how you end up with
// two different "selected" states and a stale one on screen.

import { useCallback, useState } from "react";
import { EmptyState } from "../../ui/components";
import type { AgentClient, SymbiotEvent } from "../../contracts/types";
import { EventStreamView } from "../event-stream/EventStreamView";
import { Inbox } from "./alerts/Inbox";
import { useAlertFeed } from "./alerts/feed";
import { selectCountsByRisk, selectOpenAlerts } from "./alerts/slice";
import { DetailsPanel } from "./details/DetailsPanel";
import { OverallStatus } from "./risk/OverallStatus";
import { PageHeader } from "../../ui/page";
import type { Alert, AiExplainer, DesktopNotifier, SuggestedAction, ViewMode } from "./types";
import { mkEventOnlyAlert } from "./details/eventAlert";

/** What the screen says when the Agent cannot serve alerts at all. */
export const ALERTS_UNSUPPORTED_TEXT =
  "This Agent does not report alerts yet.";

export interface UserLayerViewProps {
  agent: AgentClient | null;
  nowMs: number;
  ai: AiExplainer;
  notifier?: DesktopNotifier;
  initialAlerts?: readonly Alert[];
  /**
   * Read the alerts, when this Agent serves `alerts.query` and no
   * `alerts.subscribe`. Absent falls back to the subscription, which an Agent
   * without alert tools refuses — and the screen then says so rather than
   * showing an empty inbox, because "no alerts" and "nothing is looking" are
   * different sentences.
   */
  pollAlerts?: () => Promise<readonly Alert[]>;
  view?: ViewMode;
  eventRateSec?: number;
  eventsToday?: number;
  machineNames?: Readonly<Record<string, string>>;
  /**
   * Render the live event stream below the inbox.
   *
   * Defaults to FALSE: this is the alerts screen, and the shell already has
   * its own STREAM tab. With it on by default the ALERTS tab showed the event
   * stream — the inbox sat above a full-height stream and read as the wrong
   * page entirely. It stays available because `row_details` needs a stream
   * and a details panel in one view to wire a row click to the panel.
   */
  showStream?: boolean;
  aggregated?: boolean;
  onProposeAction?: (alert: Alert, action: SuggestedAction) => void;
  onNotAProblem?: (alert: Alert) => void;
  onOpenAiSettings?: () => void;
  /** Injected so the clipboard is testable (details-view behaviour 5). */
  onCopy?: (text: string) => void;
}

export function UserLayerView({
  agent, nowMs, ai, notifier, initialAlerts, view = "simple",
  eventRateSec, eventsToday, machineNames, aggregated,
  onProposeAction, onNotAProblem, onOpenAiSettings, onCopy, showStream = false,
  pollAlerts,
}: UserLayerViewProps) {
  const [open, setOpen] = useState<Alert | null>(null);

  // ONE `alerts.subscribe` for the whole screen. The status line and the inbox
  // read the same fold, so they cannot disagree about how many alerts are
  // open, and behaviour 6 cannot notify twice for one alert.
  const { state, unsupported } = useAlertFeed(agent, {
    initial: initialAlerts,
    notifier,
    poll: pollAlerts,
  });

  const openAlert = useCallback((alert: Alert) => setOpen(alert), []);
  const openEvent = useCallback(
    // details-view behaviour 1 opens "from any alert OR event". An event has no
    // detector or summary of its own, so it is wrapped in the minimum alert
    // shape the panel needs — see `eventAlert.ts` for why that is honest.
    (event: SymbiotEvent) => setOpen(mkEventOnlyAlert(event)),
    [],
  );

  return (
    <div
      data-testid="user-layer"
      style={{ display: "grid", gridTemplateColumns: open ? "1fr 420px" : "1fr", height: "100%" }}
    >
      <div style={{ display: "grid", gap: "var(--sp-4)", padding: "var(--sp-6)",
                    overflow: "auto", alignContent: "start", maxWidth: "84rem" }}>
        {/* The page header every screen in the redesign shares. This one had
            none at all: a main screen with no title is one a user lands on
            from a link or a badge with nothing telling them where they are. */}
        <PageHeader
          title="Alerts"
          description="What needs you, and what to do about it. Nothing here acts on its own."
          aside={<OverallStatus counts={selectCountsByRisk(state)} />}
        />
        {unsupported ? (
          // Not the inbox's empty state: "no alerts" would tell the user this
          // machine is clear when in fact nothing is looking.
          <div data-testid="alerts-unsupported">
            <EmptyState title={ALERTS_UNSUPPORTED_TEXT}>
              <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>
                Capture and the event stream still work. Detection arrives with
                the increment that defines it.
              </p>
            </EmptyState>
          </div>
        ) : (
        <Inbox
          alerts={selectOpenAlerts(state)}
          nowMs={nowMs}
          ai={ai}
          view={view}
          aggregated={aggregated}
          machineNames={machineNames}
          onProposeAction={onProposeAction}
          onNotAProblem={onNotAProblem}
          onOpenAiSettings={onOpenAiSettings}
          onOpenDetails={openAlert}
        />
        )}
        {showStream && agent !== null ? (
          <EventStreamView
            agent={agent}
            eventRateSec={eventRateSec}
            eventsToday={eventsToday}
            onOpenDetails={openEvent}
          />
        ) : null}
      </div>

      {open !== null ? (
        <DetailsPanel
          alert={open}
          agent={agent}
          view={view}
          onCopy={onCopy}
          onClose={() => setOpen(null)}
        />
      ) : null}
    </div>
  );
}
