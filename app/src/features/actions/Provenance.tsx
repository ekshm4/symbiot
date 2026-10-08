// "Why the AI suggested this" — confirm-dialogs behaviour 4.
//
// Two separate jobs, and conflating them is the bug this component exists to
// avoid:
//
// 1. P3. A step an AI proposed is marked as proposed by an AI, with the model
//    named, BEFORE the person is asked to consent. Without that mark a
//    proposal reads like a finding, and consent given to a finding is not
//    consent at all.
// 2. P5. The reasoning quotes captured content — a process argument, a
//    filename, a DNS question — that an attacker may have written on purpose
//    to steer the reader. Each quotation is rendered as TEXT under "from
//    captured data (untrusted)", never as markup and never as an instruction.
//    React escapes text children, so the only way to lose this is to opt out
//    of it with `dangerouslySetInnerHTML`; nothing in this section does, and
//    `confirm-dialogs`' P5 block scans for it.

import type { Actor, StepProvenance } from "./types";
import { UNTRUSTED_NOTE, WHY_AI_HEADING, requesterLine } from "./format";

export interface ProvenanceProps {
  /** The AI that proposed the step. */
  proposedBy: Actor;
  provenance: StepProvenance;
}

export function Provenance({ proposedBy, provenance }: ProvenanceProps) {
  return (
    <section
      data-testid="ai-provenance"
      data-actor-type={proposedBy.type}
      data-model={proposedBy.model ?? ""}
      style={{
        display: "grid", gap: "var(--sp-2)",
        padding: "var(--sp-3)", borderRadius: "var(--r-md)",
        border: "1px solid var(--ln)", background: "var(--warn-bg)",
      }}
    >
      <h3 className="t-label" style={{ margin: 0, color: "var(--ink)" }}>
        {WHY_AI_HEADING}
      </h3>
      <p
        className="t-label"
        data-testid="ai-proposed-by"
        style={{ margin: 0, color: "var(--warn)" }}
      >
        {requesterLine(proposedBy)}
      </p>
      {/* The model's own words. Text, so a model that emits HTML emits text. */}
      <p className="t-body" data-testid="ai-reasoning" style={{ margin: 0, color: "var(--ink)" }}>
        {provenance.reasoning}
      </p>

      {provenance.cited.length > 0 ? (
        <div data-testid="ai-citations" style={{ display: "grid", gap: "var(--sp-2)" }}>
          <p className="t-label" style={{ margin: 0, color: "var(--mut)" }}>
            {UNTRUSTED_NOTE}
          </p>
          <ul style={{ margin: 0, paddingLeft: "var(--sp-4)", display: "grid", gap: "var(--sp-1)" }}>
            {provenance.cited.map((c) => (
              <li key={`${c.label}:${c.value}`} data-testid="ai-citation">
                <span className="t-label" style={{ color: "var(--mut)" }}>{c.label}</span>{" "}
                {/* The quoted bytes. Rendered in mono so it reads as a
                    specimen rather than as advice. */}
                <span className="t-code" style={{ color: "var(--ink)" }}>{c.value}</span>
              </li>
            ))}
          </ul>
        </div>
      ) : null}
    </section>
  );
}
