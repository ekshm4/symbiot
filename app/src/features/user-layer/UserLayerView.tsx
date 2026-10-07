// The user layer's main screen: the alert inbox, the live event stream and the
// shared details panel.
//
// The details panel is OWNED HERE rather than by either list, because
// `details-view/tech.md` makes it "a shared panel reused by event stream and
// feature views via a command `open-details`". Both lists emit the intent; one
// place decides what is open. Two panels, one per list, is how you end up with
// two different "selected" states and a stale one on screen.

import { useCallback, useState } from "react";
import type { AgentClient, SymbiotEvent } from "../../contracts/types";
import { EventStreamView } from "../event-stream/EventStreamView";
import { Inbox } from "./alerts/Inbox";
import { useAlertFeed } from "./alerts/feed";
import { selectCountsByRisk, selectOpenAlerts } from "./alerts/slice";
import { DetailsPanel } from "./details/DetailsPanel";
import { OverallStatus } from "./risk/OverallStatus";
import type { Alert, AiExplainer, DesktopNotifier, SuggestedAction, ViewMode } from "./types";
import { mkEventOnlyAlert } from "./details/eventAlert";

export interface UserLayerViewProps {
  agent: AgentClient | null;
  nowMs: number;
  ai: AiExplainer;
  notifier?: DesktopNotifier;
  initialAlerts?: readonly Alert[];
  view?: ViewMode;
  eventRateSec?: number;
  eventsToday?: number;
  machineNames?: Readonly<Record<string, string>>;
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
  onProposeAction, onNotAProblem, onOpenAiSettings, onCopy,
}: UserLayerViewProps) {
  const [open, setOpen] = useState<Alert | null>(null);

  // ONE `alerts.subscribe` for the whole screen. The status line and the inbox
  // read the same fold, so they cannot disagree about how many alerts are
  // open, and behaviour 6 cannot notify twice for one alert.
  const { state } = useAlertFeed(agent, { initial: initialAlerts, notifier });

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
      <div style={{ display: "grid", gap: "var(--sp-4)", padding: "var(--sp-4)", overflow: "auto" }}>
        <OverallStatus counts={selectCountsByRisk(state)} />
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
        {agent !== null ? (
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
