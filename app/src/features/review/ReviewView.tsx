// Review & label.
//
// The design's screen labels detections so a model learns from them. This
// build has no model, so there is nothing to teach — but the decision itself
// is real: `alerts.set_status` records acknowledge, resolve and "not a
// problem" in the Agent, writes them through to its store, and appends an
// audit record for each.
//
// So this is the triage queue, with the design's three labels, and it says in
// one line that nothing learns from them yet. Labelling into a void that
// claims to be training would be the one dishonest thing this screen could do.

import { useState } from "react";
import { Page, PageHeader } from "../../ui/page";
import { Icon } from "../../ui/icons";
import { riskLevel } from "../user-layer/risk/risk";
import type { Alert } from "../user-layer/types";
import type { TriageAction } from "../user-layer/alerts/live";

export interface ReviewViewProps {
  alerts: readonly Alert[];
  /**
   * Record a decision. Absent means no write path is connected, and the queue
   * renders read-only rather than with buttons that do nothing.
   */
  onLabel?: (alert: Alert, action: TriageAction) => Promise<void>;
}

const LABELS: ReadonlyArray<[TriageAction, string, string]> = [
  ["ack", "Seen it", "Keeps it open, and records that you have looked."],
  ["resolve", "Dealt with", "Closes it. The thing it reported has been handled."],
  ["false-positive", "Not a problem", "Closes it as wrong. Only a human may say this."],
];

function tone(a: Alert): string {
  const r = riskLevel(a.alert.severity);
  return r === "ACT NOW" ? "var(--hot)" : r === "WATCH" ? "var(--warn)" : "var(--info)";
}

export function ReviewView({ alerts, onLabel }: ReviewViewProps) {
  const [busy, setBusy] = useState<string | null>(null);
  const [said, setSaid] = useState<Record<string, string>>({});

  const label = async (a: Alert, action: TriageAction) => {
    if (!onLabel) return;
    setBusy(a.alert.id);
    try {
      await onLabel(a, action);
      setSaid((s) => ({ ...s, [a.alert.id]: "Recorded." }));
    } catch (e) {
      // The Agent's own refusal, in its own words. `false-positive` from a
      // non-human comes back DENIED_BY_ACTOR, and that is the answer — not a
      // generic failure, and not a silent success.
      const err = e as { code?: string; message?: string };
      setSaid((s) => ({
        ...s,
        [a.alert.id]: `${err.message ?? "Could not record that"}${err.code ? ` (${err.code})` : ""}`,
      }));
    } finally {
      setBusy(null);
    }
  };

  return (
    <Page testId="review-view">
      <PageHeader
        title="Review & label"
        description="Say what each finding was. Every answer is recorded in the audit log."
      />

      <p className="t-meta" data-testid="review-no-model"
         style={{ margin: "0 0 var(--sp-4)", color: "var(--dim)" }}>
        {/* The design's reason for this screen is training data. Saying so
            keeps the labels honest work rather than a feeling of progress. */}
        Nothing learns from these labels in this build — there is no model.
        They are triage: the Agent records each decision, writes it to its
        store and appends an audit entry.
      </p>

      {alerts.length === 0 ? (
        <p className="t-body" data-testid="review-empty" style={{ color: "var(--mut)" }}>
          Nothing is waiting to be reviewed.
        </p>
      ) : (
        <ul style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-3)" }}>
          {alerts.map((a) => (
            <li
              key={a.alert.id}
              className="card"
              data-testid={`review-${a.alert.id}`}
              style={{ display: "grid", gap: "var(--sp-2)", padding: "var(--sp-4)" }}
            >
              <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)", flexWrap: "wrap" }}>
                <span
                  className="t-meta"
                  style={{
                    padding: "1px var(--sp-2)", borderRadius: "var(--r-pill)",
                    color: tone(a), border: `1px solid ${tone(a)}`,
                  }}
                >
                  {a.alert.risk_label}
                </span>
                <span className="t-meta" style={{ color: "var(--dim)" }}>
                  {a.detector.type === "rule" ? `rule ${a.detector.id}` : a.detector.type}
                </span>
              </div>
              {/* P5: the Agent's text, rendered as text. */}
              <strong className="t-body" style={{ color: "var(--ink)" }}>{a.summary.what}</strong>
              {a.summary.why ? (
                <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>{a.summary.why}</p>
              ) : null}

              <div style={{ display: "flex", gap: "var(--sp-2)", flexWrap: "wrap" }}>
                {LABELS.map(([action, text, hint]) => (
                  <button
                    key={action}
                    type="button"
                    className="t-body press"
                    data-testid={`label-${action}-${a.alert.id}`}
                    disabled={!onLabel || busy === a.alert.id}
                    title={hint}
                    onClick={() => void label(a, action)}
                    style={{
                      height: "var(--hit-min)", padding: "0 var(--sp-3)",
                      border: "1px solid var(--ln)", borderRadius: "var(--r-md)",
                      background: "transparent",
                      color: onLabel ? "var(--ink)" : "var(--dim)",
                      cursor: onLabel ? "pointer" : "not-allowed",
                    }}
                  >
                    {text}
                  </button>
                ))}
              </div>

              {said[a.alert.id] ? (
                <p className="t-meta" data-testid={`said-${a.alert.id}`}
                   style={{ margin: 0, color: "var(--mut)" }}>
                  {said[a.alert.id]}
                </p>
              ) : null}
            </li>
          ))}
        </ul>
      )}

      {!onLabel && alerts.length > 0 ? (
        <p className="t-meta" data-testid="review-readonly"
           style={{ margin: "var(--sp-3) 0 0", display: "flex", gap: "var(--sp-2)", color: "var(--dim)" }}>
          <Icon name="Lock" size={13} />
          No Agent is connected to record a decision, so the labels are shown
          and cannot be given.
        </p>
      ) : null}
    </Page>
  );
}
