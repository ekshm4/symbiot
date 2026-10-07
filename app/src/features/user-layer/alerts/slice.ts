// `01-frontend/03-user-layer/alert-cards` behaviours 1 and 6, plus the
// `alerts` slice `tech.md` names (selectors `openAlerts`, `countsByRisk`).
//
// The reducers are pure and live here rather than inside the component because
// the sort order, the dedup and "which alerts are NEW" are the parts that can
// be quietly wrong: a render test sees three cards either way.

import type { SliceDef } from "../../../state/store";
import type { Alert, AlertStatus } from "../types";
import { countsByRisk, openAlerts, riskLevel, type RiskCounts } from "../risk/risk";

export interface AlertsState {
  byId: Readonly<Record<string, Alert>>;
  /** Ids in inbox order (behaviour 1), recomputed on every ingest. */
  order: readonly string[];
  /**
   * Ids this App has already seen. Behaviour 6 notifies for NEW ACT NOW
   * alerts, and without a seen-set the first batch after a restart would fire
   * a desktop notification for every alert still open — which is how an App
   * teaches someone to switch its notifications off.
   */
  seen: Readonly<Record<string, true>>;
}

export const initialAlertsState: AlertsState = { byId: {}, order: [], seen: {} };

/**
 * Behaviour 1: "sorted by severity desc then `alert.updated` desc".
 *
 * The id is the final tiebreak so the order is total. Without it, two alerts
 * updated in the same millisecond would swap places on unrelated re-renders,
 * and a list that reshuffles under the cursor is how someone clicks the wrong
 * alert.
 */
export function inboxOrder(alerts: readonly Alert[]): Alert[] {
  return [...alerts].sort(
    (a, b) =>
      b.alert.severity - a.alert.severity ||
      b.alert.updated.localeCompare(a.alert.updated) ||
      a.alert.id.localeCompare(b.alert.id),
  );
}

export interface IngestResult {
  next: AlertsState;
  /**
   * Behaviour 6's trigger: ACT NOW alerts this App had not seen before. An
   * alert whose `group.count` went up is NOT new — it is the same alert the
   * user already decided about.
   */
  newActNow: Alert[];
}

/** Apply a batch from `alerts.subscribe` (or a first `alerts.query` page). */
export function ingest(s: AlertsState, batch: readonly Alert[]): IngestResult {
  if (batch.length === 0) return { next: s, newActNow: [] };

  const byId = { ...s.byId };
  const seen = { ...s.seen };
  const newActNow: Alert[] = [];

  for (const a of batch) {
    const id = a.alert.id;
    if (seen[id] !== true && riskLevel(a.alert.severity) === "ACT NOW") {
      newActNow.push(a);
    }
    seen[id] = true;
    byId[id] = a;
  }

  return {
    next: { byId, seen, order: inboxOrder(Object.values(byId)).map((a) => a.alert.id) },
    newActNow,
  };
}

/**
 * Behaviour 5's state change. The App does not own alert status — the Agent
 * does, via `alerts.set_status` — so this records what the Agent confirmed; it
 * is not a local override that could disagree with the store on reconnect.
 */
export function withStatus(s: AlertsState, id: string, status: AlertStatus): AlertsState {
  const current = s.byId[id];
  if (current === undefined) return s;
  const updated: Alert = { ...current, alert: { ...current.alert, status } };
  const byId = { ...s.byId, [id]: updated };
  return { ...s, byId, order: inboxOrder(Object.values(byId)).map((a) => a.alert.id) };
}

// ---------------------------------------------------------------- selectors

/** The inbox: open alerts only, in behaviour 1's order. */
export function selectOpenAlerts(s: AlertsState): Alert[] {
  return openAlerts(s.order.map((id) => s.byId[id]));
}

/** risk-levels behaviour 4's numbers, over the open alerts only. */
export function selectCountsByRisk(s: AlertsState): RiskCounts {
  return countsByRisk(selectOpenAlerts(s));
}

/**
 * The slice this section contributes to the root store
 * (`ui-state-architecture`). It is EXPORTED, not mounted here: the store is
 * created by the shell, and a feature that mounts itself cannot be tested
 * twice in one process.
 */
export const alertsSlice: SliceDef<AlertsState> = {
  name: "alerts",
  feature: "user-layer",
  initial: initialAlertsState,
  selectors: {
    openAlerts: selectOpenAlerts,
    countsByRisk: selectCountsByRisk,
  },
};
