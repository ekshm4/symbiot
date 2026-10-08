// assistant-panel behaviour 5: when the envelope carries a plan draft, the
// panel shows a plan card whose ONLY action is "Review plan".
//
// This is the P3 boundary at its narrowest. The model has just written
// something that looks like an instruction, and the panel is the surface the
// user is already looking at — so the one thing this card must not have is a
// way to run it. It renders what will change and how to undo, and the single
// control opens Plan View, where a human confirms.
//
// `assistant.test.tsx` enforces the structural half: a source scan over
// `features/ai/**` fails on the literal strings `AgentClient`, `ActionUI`,
// `proposeTool`, `.confirm(` and `agent.call`. That is why this card takes an
// `onReview` callback and names none of those types — it cannot reach an
// execute path even by accident.

import type { ReactNode } from "react";
import { Panel, RiskBadge } from "../../../ui/primitives";

export interface PlanDraftStep {
  describe: string;
  /** What this step changes, in the user's words. */
  changes?: string;
  /** How it is undone. A step with no stated undo is shown as irreversible
   *  rather than silently looking safe. */
  undo?: string;
  destructive?: boolean;
}

export interface PlanDraftCardProps {
  title: string;
  steps: readonly PlanDraftStep[];
  /** Opens Plan View. The ONLY action on this card. */
  onReview: () => void;
}

export function PlanCard({ title, steps, onReview }: PlanDraftCardProps) {
  const risky = steps.some((s) => s.destructive);
  return (
    <div data-testid="plan-card">
      <Panel title="Proposed plan">
        <div className="t-h3" data-testid="plan-card-title">{title}</div>
        {risky ? <RiskBadge level="ACT NOW" /> : null}
        <ol data-testid="plan-card-steps">
          {steps.map((s, i) => (
            <li key={i}>
              <span>{s.describe}</span>
              {s.destructive ? <span className="t-label"> DESTRUCTIVE</span> : null}
              {/* What it changes and how to undo it, per behaviour 5. A step
                  with no stated undo says so: "reversible" left blank reads
                  as safe, which is the wrong default for a model's draft. */}
              <div className="t-body" style={{ color: "var(--mut)" }}>
                {s.changes ? `Changes: ${s.changes}` : "Changes: not stated"}
              </div>
              <div className="t-body" style={{ color: "var(--mut)" }}>
                {s.undo ? `Undo: ${s.undo}` : "Undo: none — this cannot be reversed"}
              </div>
            </li>
          ))}
        </ol>
        <button
          type="button"
          data-testid="review-plan"
          className="t-label"
          onClick={onReview}
          style={{
            minHeight: "var(--hit-min)",
            padding: "0 var(--sp-4)",
            borderRadius: "var(--r-md)",
            border: "1px solid var(--ln)",
            background: "transparent",
            color: "var(--ok)",
            cursor: "pointer",
          }}
        >
          Review plan
        </button>
      </Panel>
    </div>
  );
}

/** Re-exported so a consumer need not reach into this module's file path. */
export type { ReactNode };
