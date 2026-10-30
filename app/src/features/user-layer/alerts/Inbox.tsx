// alert-cards behaviours 1, 6 and 7 — the inbox.

import type { AgentClient } from "../../../contracts/types";
import { EmptyState } from "../../../ui/components";
import type { Alert, AiExplainer, DesktopNotifier, SuggestedAction, ViewMode } from "../types";
import { AlertCard } from "./Card";
import { useAlertFeed } from "./feed";
import { inboxOrder, selectOpenAlerts } from "./slice";

/** Behaviour 7, verbatim. */
export const EMPTY_INBOX_TEXT =
  "All clear. Symbiot is watching — nothing needs you right now.";

export interface InboxProps {
  /** Already filtered to the active machine by the caller, or aggregated. */
  alerts: readonly Alert[];
  nowMs: number;
  ai: AiExplainer;
  /** Behaviour 1: in aggregated mode each card is tagged by machine. */
  aggregated?: boolean;
  /** agent id -> machine name, for the tag. */
  machineNames?: Readonly<Record<string, string>>;
  onProposeAction?: (alert: Alert, action: SuggestedAction) => void;
  onNotAProblem?: (alert: Alert) => void;
  onOpenDetails?: (alert: Alert) => void;
  onOpenAiSettings?: () => void;
  view?: ViewMode;
}

export function Inbox({
  alerts, nowMs, ai, aggregated = false, machineNames = {},
  onProposeAction, onNotAProblem, onOpenDetails, onOpenAiSettings, view = "simple",
}: InboxProps) {
  // Behaviour 1: the order is applied HERE as well as in the slice, because
  // the inbox must be sorted whether its alerts came from the live feed or
  // from a one-off `alerts.query` page.
  const ordered = inboxOrder(alerts.filter((a) => a.alert.status === "open"));

  if (ordered.length === 0) {
    return (
      <div data-testid="inbox-empty">
        <EmptyState title={EMPTY_INBOX_TEXT} />
      </div>
    );
  }

  return (
    <ol
      data-testid="inbox"
      aria-label="Open alerts"
      style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-3)" }}
    >
      {ordered.map((alert) => (
        <li key={alert.alert.id}>
          <AlertCard
            alert={alert}
            nowMs={nowMs}
            machineName={machineNames[alert.agent.id] ?? alert.agent.id}
            showMachine={aggregated}
            ai={ai}
            view={view}
            onProposeAction={
              onProposeAction ? (action) => onProposeAction(alert, action) : undefined
            }
            onNotAProblem={onNotAProblem}
            onOpenDetails={onOpenDetails}
            onOpenAiSettings={onOpenAiSettings}
          />
        </li>
      ))}
    </ol>
  );
}

export interface LiveInboxProps extends Omit<InboxProps, "alerts"> {
  agent: AgentClient | null;
  /** From the first `alerts.query`; also the baseline for behaviour 6. */
  initial?: readonly Alert[];
  /** Behaviour 6. Absent means no desktop notifications. */
  notifier?: DesktopNotifier;
}

/**
 * The inbox wired to `alerts.subscribe`, which is also where behaviour 6's
 * notification happens: the feed knows which alerts are NEW, and the card
 * does not.
 */
export function LiveInbox({ agent, initial, notifier, ...rest }: LiveInboxProps) {
  const { state } = useAlertFeed(agent, { initial, notifier });
  return <Inbox {...rest} alerts={selectOpenAlerts(state)} />;
}
