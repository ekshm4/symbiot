// Real alerts, from `alerts.query`.
//
// The inbox, the risk summary and the plain wording were all built against
// `alerts.subscribe`, which this Agent does not serve: it has no alert
// subscription kind, and alerts are not events, so they cannot ride the event
// stream's filter. Polling `alerts.query` is what it DOES serve, and the
// reducer in `slice.ts` is id-keyed and tracks a seen-set, so a poll folds in
// exactly like a pushed batch — the same alert arriving again replaces itself
// and does not re-notify.
//
// The cost of polling instead of a push is latency, and it is bounded by the
// interval. Said plainly rather than hidden: an ACT NOW alert can be up to
// `ALERT_POLL_MS` old before the desktop notification fires.

import type { Alert, AlertCategory, AlertConfidence, AlertSeverity, AlertStatus, RiskLabel } from "../types";
import { ALERT_CATEGORIES } from "../types";

/** Five seconds. An alert is not a live traffic view; the globe polls faster. */
export const ALERT_POLL_MS = 5_000;

/** One JSON-RPC call — the same transport shape `socketAgent.ts` takes. */
export type Rpc = (method: string, params: object) => Promise<unknown>;

const STATUSES: AlertStatus[] = [
  "open", "acknowledged", "resolved", "false_positive", "suppressed",
];
const CONFIDENCES: AlertConfidence[] = ["low", "medium", "high"];
const LABELS: RiskLabel[] = ["FYI", "WATCH", "ACT NOW"];

type Raw = Record<string, unknown>;

function obj(v: unknown): Raw {
  return typeof v === "object" && v !== null ? (v as Raw) : {};
}

function str(v: unknown): string {
  return typeof v === "string" ? v : "";
}

/**
 * Narrow one `alerts.query` item to an `Alert`, or `null`.
 *
 * `null` rather than a repaired object: an alert with no id cannot be
 * triaged, acknowledged or deduped, and a card for it would be a row that
 * does nothing when clicked. Dropping it is visible in the count; faking an
 * id is not.
 *
 * Everything else is narrowed to the contract's enums. An unrecognised value
 * does NOT become the safest one — `severity` out of range reads as 3 (the
 * middle), not 1, because a mis-parsed critical alert shown as "FYI" is the
 * one failure mode that gets someone hurt.
 */
export function toAlert(raw: unknown): Alert | null {
  const r = obj(raw);
  const a = obj(r.alert);
  const id = str(a.id);
  if (!id) return null;

  const sevRaw = typeof a.severity === "number" ? a.severity : NaN;
  const severity = (Number.isFinite(sevRaw) && sevRaw >= 1 && sevRaw <= 5
    ? Math.round(sevRaw)
    : 3) as AlertSeverity;

  const summary = obj(r.summary);
  const technical = obj(r.technical);
  const evidence = obj(r.evidence);
  const detector = obj(r.detector);
  const group = obj(r.group);

  return {
    schema: { version: str(obj(r.schema).version) || "1.0" },
    alert: {
      id,
      created: str(a.created),
      updated: str(a.updated) || str(a.created),
      status: STATUSES.includes(a.status as AlertStatus)
        ? (a.status as AlertStatus)
        : "open",
      severity,
      // Recomputed from severity rather than trusted, so a label that
      // disagrees with its own severity cannot colour the card one way while
      // the list sorts it another.
      risk_label: LABELS.includes(a.risk_label as RiskLabel)
        ? (a.risk_label as RiskLabel)
        : severity >= 4 ? "ACT NOW" : severity >= 2 ? "WATCH" : "FYI",
      category: (ALERT_CATEGORIES as readonly string[]).includes(str(a.category))
        ? (a.category as AlertCategory)
        : "other",
      confidence: CONFIDENCES.includes(a.confidence as AlertConfidence)
        ? (a.confidence as AlertConfidence)
        : "low",
    },
    detector: {
      type: detector.type === "ml" || detector.type === "module"
        ? detector.type
        : "rule",
      id: str(detector.id),
      version: str(detector.version),
    },
    ...(typeof obj(r.ml).score === "number"
      ? {
          ml: {
            score: obj(r.ml).score as number,
            threshold: (obj(r.ml).threshold as number) ?? 0,
          },
        }
      : {}),
    // P5: every one of these came from captured data by way of a rule
    // template. The cards render them as text.
    summary: {
      what: str(summary.what),
      why: str(summary.why),
      todo: str(summary.todo),
    },
    technical: {
      title: str(technical.title),
      ...(str(technical.detail) ? { detail: str(technical.detail) } : {}),
    },
    evidence: {
      event_ids: Array.isArray(evidence.event_ids)
        ? evidence.event_ids.filter((x): x is string => typeof x === "string")
        : [],
      primary: evidence.primary as Alert["evidence"]["primary"],
    },
    ...(Object.keys(obj(r.entities)).length > 0
      ? { entities: obj(r.entities) as Alert["entities"] }
      : {}),
    suggested_actions: Array.isArray(r.suggested_actions)
      ? r.suggested_actions
          .map(obj)
          .filter((s) => typeof s.tool === "string")
          .map((s) => ({
            tool: s.tool as string,
            args: obj(s.args),
            // A proposal with no label would render a nameless button. The
            // tool name is a worse label than the rule's own and a better
            // one than nothing.
            label: str(s.label) || (s.tool as string),
          }))
      : [],
    ...(str(group.key)
      ? {
          group: {
            key: str(group.key),
            count: typeof group.count === "number" ? group.count : 1,
          },
        }
      : {}),
    agent: { id: str(obj(r.agent).id) },
  } as Alert;
}

/**
 * Read the open alerts.
 *
 * Open only, by default: the inbox is a list of things to deal with, and one
 * that also holds everything ever resolved is one nobody reads.
 */
export async function queryAlerts(rpc: Rpc, limit = 100): Promise<Alert[]> {
  const reply = obj(await rpc("alerts.query", { status: "open", limit }));
  const items = Array.isArray(reply.items) ? reply.items : [];
  return items.map(toAlert).filter((a): a is Alert => a !== null);
}

/** The three decisions `alerts.set_status` takes. */
export type TriageAction = "ack" | "resolve" | "false-positive";

/**
 * Record a triage decision.
 *
 * The Agent owns alert status, so this returns the alert it sends BACK rather
 * than the one the caller hoped for — and `persisted: false` is passed on, not
 * swallowed: a decision that is only in the Agent's memory is one a restart
 * undoes, and the user has to be told which they got.
 *
 * `false-positive` is human-only and the Agent enforces it. A caller that is
 * not a human gets `DENIED_BY_ACTOR` back, which is the correct answer and
 * must reach the screen as itself.
 */
export async function setAlertStatus(
  rpc: Rpc, id: string, action: TriageAction,
): Promise<{ alert: Alert | null; persisted: boolean }> {
  const reply = obj(await rpc("alerts.set_status", { id, action }));
  return {
    alert: toAlert(reply.alert),
    persisted: reply.persisted === true,
  };
}
