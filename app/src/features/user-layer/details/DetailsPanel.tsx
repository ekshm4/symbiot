// `01-frontend/03-user-layer/details-view`, behaviours 1-6.
//
// This is the view that makes P7 true: everything the detector saw, named
// exactly (plain-language-guide §9 — "the technical layer uses real terms
// exactly and precisely. Plain ≠ vague"). Nothing here is softened, and
// nothing is omitted — including the fact that a field was redacted.

import { useCallback, useEffect, useState } from "react";
import { Button } from "../../../ui/components";
import type { AgentClient, SymbiotEvent } from "../../../contracts/types";
import type { Alert, ViewMode } from "../types";
import { exactTime } from "../plain/format";
import { FieldTree } from "./FieldTree";
import { formatLineage, lineageOf } from "./lineage";

/**
 * `mitre.lookup` returns "name and tactics for a list of IDs; unknown IDs
 * return `null` entries" (03-agent/03-event-pipeline/mitre-tagging behaviour
 * 3). No frozen contract pins the wire shape, so this is the App's assumption:
 * `entries` parallel to the ids asked for. Flagged rather than guessed
 * silently — if the Agent lands on a different shape, this adapter is the one
 * place that changes.
 */
export interface MitreEntry {
  id: string;
  name: string;
  tactics?: string[];
}
export interface MitreLookupOutput {
  entries: (MitreEntry | null)[];
}

export interface DetailsPanelProps {
  alert: Alert;
  /** Used for `mitre.lookup` (behaviour 1) and nothing else here. */
  agent: AgentClient | null;
  /**
   * Behaviour 3's evidence events, already fetched by the caller via
   * `events.query`. Absent means "not loaded yet"; an empty array means the
   * Agent returned none, which is a different thing and reads differently.
   */
  evidence?: readonly SymbiotEvent[];
  /** Behaviour 3: "links to open each". */
  onOpenEvent?: (event: SymbiotEvent) => void;
  /**
   * Behaviour 5. Injected rather than reaching for `navigator.clipboard`,
   * which does not exist in a test environment and is permission-gated in a
   * webview — a copy button that silently does nothing is worse than no
   * button.
   */
  onCopy?: (text: string) => void;
  /** Behaviours 4 and 6. */
  view?: ViewMode;
  onClose?: () => void;
}

export function DetailsPanel({
  alert, agent, evidence, onOpenEvent, onCopy, view = "simple", onClose,
}: DetailsPanelProps) {
  const pro = view === "pro";
  const techniques = alert.mitre?.techniques ?? [];
  const [names, setNames] = useState<Record<string, MitreEntry | null>>({});

  useEffect(() => {
    if (agent === null || techniques.length === 0) return;
    let live = true;
    void (async () => {
      const res = await agent.call<MitreLookupOutput>("mitre.lookup", { ids: techniques });
      if (!live || !res.ok) return;
      const next: Record<string, MitreEntry | null> = {};
      techniques.forEach((id, i) => {
        next[id] = res.output.entries[i] ?? null;
      });
      setNames(next);
    })();
    return () => {
      live = false;
    };
    // `techniques` is a fresh array each render; its contents are what matter.
  }, [agent, techniques.join(",")]);

  const lineage = lineageOf(alert.evidence.primary);

  const copy = useCallback(() => {
    // Behaviour 5: "copies the alert and primary event (already redacted)".
    // The alert carries its own copy of the primary event; both are already
    // masked by the Agent, so this is a verbatim copy of what is on screen —
    // no re-fetch, which could return an unredacted payload from somewhere.
    onCopy?.(
      JSON.stringify({ alert, event: alert.evidence.primary }, null, 2),
    );
  }, [alert, onCopy]);

  return (
    <aside
      data-testid="details-panel"
      aria-label="Alert details"
      style={{
        display: "grid", gap: "var(--sp-4)", padding: "var(--sp-4)",
        background: "var(--srf)", borderLeft: "1px solid var(--ln)",
      }}
    >
      <header style={{ display: "flex", alignItems: "flex-start", gap: "var(--sp-3)" }}>
        <h2 className="t-code" data-testid="technical-title"
            style={{ color: "var(--ink)", margin: 0 }}>
          {alert.technical.title}
        </h2>
        <span style={{ flex: 1 }} />
        {onCopy !== undefined ? <Button onClick={copy}>Copy JSON</Button> : null}
        {onClose !== undefined ? <Button onClick={onClose}>Close</Button> : null}
      </header>

      {/* Behaviour 1: the detector, stated exactly. A rule shows id and
          version; an ML detector also shows its score against its threshold,
          because a score without the threshold it was compared to is
          unverifiable. */}
      <section data-testid="detector" style={{ display: "grid", gap: "var(--sp-1)" }}>
        <span className="t-label" style={{ color: "var(--mut)" }}>DETECTOR</span>
        <span className="t-code" data-testid="detector-id" style={{ color: "var(--ink)" }}>
          {alert.detector.type} · {alert.detector.id} {alert.detector.version}
        </span>
        {alert.ml !== undefined ? (
          <span className="t-code" data-testid="detector-score" style={{ color: "var(--ink)" }}>
            score {alert.ml.score} · threshold {alert.ml.threshold}
          </span>
        ) : null}
      </section>

      {techniques.length > 0 ? (
        <section data-testid="mitre" style={{ display: "grid", gap: "var(--sp-1)" }}>
          <span className="t-label" style={{ color: "var(--mut)" }}>MITRE ATT&CK</span>
          {techniques.map((id) => {
            const entry = names[id];
            return (
              <span key={id} className="t-code" data-testid="mitre-technique" data-id={id}
                    style={{ color: "var(--ink)" }}>
                {/* An id whose name has not arrived (or is unknown to the
                    Agent) is shown as the bare id. Inventing a name here
                    would be the details view fabricating evidence. */}
                {entry ? `${id} — ${entry.name}` : id}
              </span>
            );
          })}
          {(alert.mitre?.tactics ?? []).length > 0 ? (
            <span className="t-meta" data-testid="mitre-tactics" style={{ color: "var(--mut)" }}>
              tactics: {(alert.mitre?.tactics ?? []).join(", ")}
            </span>
          ) : null}
        </section>
      ) : null}

      {lineage.length > 0 ? (
        <section data-testid="lineage" style={{ display: "grid", gap: "var(--sp-1)" }}>
          <span className="t-label" style={{ color: "var(--mut)" }}>PROCESS LINEAGE</span>
          <span className="t-code" data-testid="lineage-chain" style={{ color: "var(--ink)" }}>
            {formatLineage(lineage, pro)}
          </span>
        </section>
      ) : null}

      <section data-testid="primary-event" style={{ display: "grid", gap: "var(--sp-2)" }}>
        <span className="t-label" style={{ color: "var(--mut)" }}>PRIMARY EVENT</span>
        <FieldTree
          value={alert.evidence.primary}
          redactions={alert.evidence.primary.symbiot.redactions}
          defaultExpanded={pro}
        />
      </section>

      <section data-testid="evidence" style={{ display: "grid", gap: "var(--sp-2)" }}>
        <span className="t-label" style={{ color: "var(--mut)" }}>
          EVIDENCE · {alert.evidence.event_ids.length} EVENTS
        </span>
        {evidence === undefined ? (
          <span className="t-meta" data-testid="evidence-loading" style={{ color: "var(--mut)" }}>
            loading evidence…
          </span>
        ) : evidence.length === 0 ? (
          // The "evidence missing (retention)" state the spec lists. Saying
          // why matters: an empty list reads as a broken query otherwise.
          <span className="t-meta" data-testid="evidence-missing" style={{ color: "var(--warn)" }}>
            No evidence events are in storage — they may have passed the
            retention window.
          </span>
        ) : (
          <ol data-testid="evidence-list"
              style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: 1 }}>
            {/* Behaviour 3: newest first. Sorted here rather than trusting the
                query's order, because `events.query` defaults to desc but the
                caller may have asked for anything. */}
            {[...evidence]
              .sort((a, b) => b["@timestamp"].localeCompare(a["@timestamp"]))
              .map((e) => (
                <li key={e.event.id}>
                  <button
                    type="button"
                    data-testid="evidence-row"
                    data-event-id={e.event.id}
                    onClick={() => onOpenEvent?.(e)}
                    className="t-code"
                    style={{
                      display: "flex", gap: "var(--sp-3)", width: "100%",
                      minHeight: "var(--hit-min)", textAlign: "left",
                      background: "transparent", border: "1px solid transparent",
                      color: "var(--ink)", cursor: "pointer",
                    }}
                  >
                    <span style={{ color: "var(--dim)" }}>{exactTime(e["@timestamp"])}</span>
                    <span style={{ color: "var(--mut)" }}>{e.event.category}</span>
                    <span>{e.event.action}</span>
                  </button>
                </li>
              ))}
          </ol>
        )}
      </section>
    </aside>
  );
}
