// `01-frontend/03-user-layer/alert-cards`, behaviours 2, 3, 4 and 5.
//
// The card's job is the three questions from `plain-language-guide.md`: what
// happened, why it matters, what to do — in that order, with one button for
// the third. Everything technical is one click away in the details view and
// never removed (P7).

import { useCallback, useRef, useState } from "react";
import { Button, EmptyState } from "../../../ui/components";
import { RiskBadge } from "../../../ui/primitives";
import { riskLevel } from "../risk/risk";
import { relativeTime, exactTime } from "../plain/format";
import type { Alert, AiExplainer, SuggestedAction, ViewMode } from "../types";

/** motion-and-states.md §1, the "No AI model" row. Verbatim. */
export const NO_MODEL_TEXT =
  "No AI model added yet. Symbiot works without one — add a model anytime in Settings → AI.";

export interface AlertCardProps {
  alert: Alert;
  /** The helpers take a clock rather than reading one (plain-summaries 5). */
  nowMs: number;
  /** Behaviour 2: the machine the alert came from. */
  machineName: string;
  /** Behaviour 1: only shown in aggregated (multi-machine) mode. */
  showMachine?: boolean;
  ai: AiExplainer;
  /**
   * Behaviour 3. The card PROPOSES; it never executes. Absent means the
   * primary button is not rendered at all, rather than rendered dead.
   */
  onProposeAction?: (action: SuggestedAction) => void;
  /** Behaviour 5. */
  onNotAProblem?: (alert: Alert) => void;
  /** Opens the details view (details-view behaviour 1). */
  onOpenDetails?: (alert: Alert) => void;
  /** Where "add a model" goes when AI is unavailable (behaviour 4). */
  onOpenAiSettings?: () => void;
  view?: ViewMode;
}

type ExplainState =
  | { kind: "idle" }
  | { kind: "no-model" }
  | { kind: "streaming"; text: string }
  | { kind: "error"; message: string };

export function AlertCard({
  alert, nowMs, machineName, showMachine = false, ai,
  onProposeAction, onNotAProblem, onOpenDetails, onOpenAiSettings, view = "simple",
}: AlertCardProps) {
  const [explain, setExplain] = useState<ExplainState>({ kind: "idle" });
  // Guards against a second click starting a second stream into the same card,
  // which would interleave two explanations into one paragraph.
  const streaming = useRef(false);

  const level = riskLevel(alert.alert.severity);
  const primary = alert.suggested_actions?.[0];
  const groupCount = alert.group?.count ?? 1;

  const onExplain = useCallback(async () => {
    // Behaviour 4: "when AI is unavailable, Explain shows the no-model empty
    // state link instead". §5 of app-feature-interface says callers check
    // `available()` and never throw.
    if (!ai.available()) {
      setExplain({ kind: "no-model" });
      return;
    }
    if (streaming.current) return;
    streaming.current = true;
    setExplain({ kind: "streaming", text: "" });
    try {
      for await (const chunk of ai.explain({ alert })) {
        if (chunk.type === "text") {
          setExplain((s) =>
            s.kind === "streaming" ? { kind: "streaming", text: s.text + chunk.text } : s,
          );
        } else if (chunk.type === "error") {
          setExplain({ kind: "error", message: chunk.message });
          return;
        }
      }
    } catch (e) {
      // An AI failure must not take the card — and with it the alert and its
      // primary action — off the screen.
      setExplain({ kind: "error", message: e instanceof Error ? e.message : String(e) });
    } finally {
      streaming.current = false;
    }
  }, [ai, alert]);

  return (
    <article
      data-testid="alert-card"
      data-alert-id={alert.alert.id}
      style={{
        display: "grid", gap: "var(--sp-3)", padding: "var(--sp-4)",
        background: "var(--srf)", border: "1px solid var(--ln)",
        borderRadius: "var(--r-md)",
      }}
    >
      <header style={{ display: "flex", alignItems: "center", gap: "var(--sp-3)" }}>
        <RiskBadge level={level} />
        {/* Behaviour 2: "×<group.count> when > 1". At 1 it says nothing — "×1"
            on every card would make a repeat indistinguishable at a glance. */}
        {groupCount > 1 ? (
          <span className="t-label" data-testid="group-count" style={{ color: "var(--warn)" }}>
            ×{groupCount}
          </span>
        ) : null}
        <span style={{ flex: 1 }} />
        {showMachine ? (
          <span className="t-meta" data-testid="machine-name" style={{ color: "var(--mut)" }}>
            {machineName}
          </span>
        ) : null}
        <span
          className="t-meta"
          data-testid="alert-time"
          title={exactTime(alert.alert.updated)}
          style={{ color: "var(--dim)" }}
        >
          {relativeTime(alert.alert.updated, nowMs)}
        </span>
      </header>

      {/* The three questions, in the guide's order. P5: all three are text
          children, so captured content in a filled template cannot be markup. */}
      <p className="t-h3" data-testid="summary-what" style={{ color: "var(--ink)", margin: 0 }}>
        {alert.summary.what}
      </p>
      <p className="t-body" data-testid="summary-why" style={{ color: "var(--mut)", margin: 0 }}>
        {alert.summary.why}
      </p>
      <p className="t-body" data-testid="summary-todo" style={{ color: "var(--ink)", margin: 0 }}>
        {alert.summary.todo}
      </p>

      {view === "pro" ? (
        <p className="t-code" data-testid="technical-title" style={{ color: "var(--dim)", margin: 0 }}>
          {alert.technical.title}
        </p>
      ) : null}

      <footer style={{ display: "flex", gap: "var(--sp-2)", flexWrap: "wrap" }}>
        {primary !== undefined && onProposeAction !== undefined ? (
          <Button variant="filled" tone="hot" onClick={() => onProposeAction(primary)}>
            {primary.label}
          </Button>
        ) : null}
        {/* Behaviour: Explain and Not a problem are ALWAYS available. */}
        <Button onClick={() => void onExplain()}>Explain</Button>
        <Button onClick={onNotAProblem ? () => onNotAProblem(alert) : undefined}>
          Not a problem
        </Button>
        {onOpenDetails !== undefined ? (
          <Button onClick={() => onOpenDetails(alert)}>Details</Button>
        ) : null}
      </footer>

      {explain.kind === "no-model" ? (
        <div data-testid="no-model">
          <EmptyState title="No AI model added yet">
            <p className="t-body" style={{ color: "var(--mut)", margin: 0 }}>{NO_MODEL_TEXT}</p>
            {onOpenAiSettings !== undefined ? (
              <Button onClick={onOpenAiSettings}>Add a model</Button>
            ) : null}
          </EmptyState>
        </div>
      ) : null}

      {explain.kind === "streaming" ? (
        // P5 and P3: the model's words are rendered as TEXT and propose
        // nothing. Nothing here executes, and nothing here is markup.
        <p
          className="t-body"
          data-testid="explanation"
          aria-live="polite"
          style={{ color: "var(--mut)", margin: 0, whiteSpace: "pre-wrap" }}
        >
          {explain.text}
        </p>
      ) : null}

      {explain.kind === "error" ? (
        <p className="t-meta" data-testid="explain-error" style={{ color: "var(--hot)", margin: 0 }}>
          Explain failed — {explain.message}. The alert and its actions are unaffected.
        </p>
      ) : null}
    </article>
  );
}
