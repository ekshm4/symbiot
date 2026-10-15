// Plans — the screen where "AI proposes, a human decides" is visible.
//
// Ported from `design/prototype.js`'s plans page: the list on the left with a
// status chip on each card, the detail on the right with the kicker, the
// goal as the title, who proposed it, the step timeline with its command
// blocks, and the controls — Run next step, Pause, Cancel plan — over the
// line that says every action is logged.
//
// The plan data is real: `actions.list` and `actions.get`, and confirming
// goes through `confirmStep`, which is the only path to `actions.confirm` and
// the one that refuses a non-human confirmer. Nothing here decides anything;
// the gate was decided by the Agent before this screen saw the plan.

import { useMemo } from "react";
import { EmptyRows, Page, PageHeader } from "../../ui/page";
import { Icon } from "../../ui/icons";
import type { IconName } from "../../ui/icons";
import type { Plan, Step } from "../actions/types";

export interface PlansViewProps {
  plans: readonly Plan[];
  selectedId: string | null;
  onSelect: (id: string) => void;
  /** Confirm the next waiting step. Absent means no write path is connected. */
  onRunNext?: (plan: Plan, step: Step) => void;
  onCancel?: (plan: Plan) => void;
  error?: string | null;
}

/** The design's three statuses, derived from the plan rather than stored. */
export function statusOf(plan: Plan): { label: string; tone: "hot" | "warn" | "ok" | "mut" } {
  if (plan.state === "cancelled") return { label: "Cancelled", tone: "mut" };
  if (plan.steps.some((s) => s.state === "denied")) return { label: "Denied", tone: "mut" };
  if (plan.steps.some((s) => s.state === "failed")) return { label: "Failed step", tone: "warn" };
  if (plan.state === "completed") return { label: "Done", tone: "ok" };
  if (plan.steps.some((s) => s.state === "awaiting_confirm")) {
    return { label: "Awaiting you", tone: "hot" };
  }
  return { label: "Running", tone: "ok" };
}

/** The first step still waiting for a human, which is the one a run confirms. */
export function nextWaiting(plan: Plan): Step | null {
  return plan.steps.find((s) => s.state === "awaiting_confirm") ?? null;
}

const STEP_ICON: Record<string, IconName> = {
  succeeded: "CircleCheck",
  failed: "OctagonAlert",
  denied: "CircleSlash",
  skipped: "Minus",
  awaiting_confirm: "Pause",
  running: "Loader",
};

export function PlansView({
  plans, selectedId, onSelect, onRunNext, onCancel, error,
}: PlansViewProps) {
  const selected = useMemo(
    () => plans.find((p) => p.id === selectedId) ?? plans[0] ?? null,
    [plans, selectedId],
  );

  return (
    <Page testId="plans">
      <PageHeader
        title="Plans"
        description="Plan → confirm → execute. Nothing runs on its own."
      />

      {error ? (
        <p className="t-body" data-testid="plans-error" style={{ color: "var(--warn)" }}>
          {error}
        </p>
      ) : plans.length === 0 ? (
        <EmptyRows filtered={false} what="plans" />
      ) : (
        <div
          style={{
            display: "grid",
            gridTemplateColumns: "minmax(16rem, 20rem) minmax(0, 1fr)",
            gap: "var(--sp-5)",
            alignItems: "start",
          }}
        >
          <ul style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-2)" }}>
            {plans.map((p) => (
              <li key={p.id}>
                <PlanCard
                  plan={p}
                  selected={p.id === selected?.id}
                  onSelect={() => onSelect(p.id)}
                />
              </li>
            ))}
          </ul>

          {selected ? (
            <PlanDetail plan={selected} onRunNext={onRunNext} onCancel={onCancel} />
          ) : null}
        </div>
      )}
    </Page>
  );
}

function toneColor(tone: string): string {
  return tone === "hot" ? "var(--hot)"
    : tone === "warn" ? "var(--warn)"
      : tone === "ok" ? "var(--ok)" : "var(--mut)";
}

function toneBg(tone: string): string {
  return tone === "hot" ? "var(--hot-bg)"
    : tone === "warn" ? "var(--warn-bg)"
      : tone === "ok" ? "var(--ok-bg)" : "var(--neutral-bg)";
}

function PlanCard({
  plan, selected, onSelect,
}: {
  plan: Plan;
  selected: boolean;
  onSelect: () => void;
}) {
  const status = statusOf(plan);
  return (
    <button
      type="button"
      className="card press"
      data-testid={`plan-${plan.id}`}
      aria-pressed={selected}
      onClick={onSelect}
      style={{
        display: "grid", gap: "var(--sp-2)", width: "100%", textAlign: "left",
        border: "none", font: "inherit", cursor: "pointer", padding: "var(--sp-3)",
        outline: selected ? "1px solid var(--brand)" : undefined,
      }}
    >
      <span
        className="t-meta"
        style={{
          justifySelf: "start", padding: "1px var(--sp-2)",
          borderRadius: "var(--r-pill)",
          background: toneBg(status.tone), color: toneColor(status.tone),
        }}
      >
        {status.label}
      </span>
      <strong className="t-body" style={{ color: "var(--ink)" }}>
        {plan.title || plan.goal || plan.id}
      </strong>
      <span className="t-meta" style={{ color: "var(--dim)" }}>
        {proposedBy(plan)}
      </span>
    </button>
  );
}

/**
 * Who asked for this plan.
 *
 * An AI-proposed plan says so FIRST and names the model, because P3 turns on
 * a human knowing which it is before they agree to anything.
 */
export function proposedBy(plan: Plan): string {
  const a = plan.requested_by;
  const ai = a.type !== "human" && a.type !== "remote_human";
  const who = a.display || a.id || a.type;
  if (!ai) return `You asked for this · ${who}`;
  return `AI proposed this · ${who}${a.model ? ` · ${a.model}` : ""}`;
}

function PlanDetail({
  plan, onRunNext, onCancel,
}: {
  plan: Plan;
  onRunNext?: (plan: Plan, step: Step) => void;
  onCancel?: (plan: Plan) => void;
}) {
  const next = nextWaiting(plan);
  const done = plan.steps.filter((s) => s.state === "succeeded").length;

  return (
    <div data-testid="plan-detail" style={{ display: "grid", gap: "var(--sp-4)", minWidth: 0 }}>
      <div style={{ display: "grid", gap: "var(--sp-2)" }}>
        <span className="t-label" style={{ color: "var(--dim)" }}>
          PLAN · {plan.profile || "NO PROFILE"}
        </span>
        <h2 className="t-hero" style={{ margin: 0 }}>{plan.title || plan.goal}</h2>
        <span
          className="t-meta"
          data-testid="plan-by"
          style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)", color: "var(--mut)" }}
        >
          <Icon name="Sparkles" size={13} />
          {proposedBy(plan)}
        </span>
        {plan.goal && plan.goal !== plan.title ? (
          <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>“{plan.goal}”</p>
        ) : null}
      </div>

      <ol style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-3)" }}>
        {plan.steps.map((s) => (
          <li key={s.id} data-testid={`step-${s.id}`} style={{ display: "flex", gap: "var(--sp-3)" }}>
            <StepMark step={s} />
            <div style={{ display: "grid", gap: "var(--sp-2)", minWidth: 0, flex: 1 }}>
              <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)", flexWrap: "wrap" }}>
                <strong className="t-body" style={{ color: "var(--ink)" }}>
                  {/* P5: the description came from the Agent, derived from
                      captured data. It renders as text, never as markup. */}
                  {s.description || s.tool}
                </strong>
                {s.effect === "destructive" ? (
                  <span
                    className="t-meta"
                    style={{
                      padding: "1px var(--sp-2)", borderRadius: "var(--r-pill)",
                      background: "var(--hot-bg)", color: "var(--hot)",
                    }}
                  >
                    DESTRUCTIVE
                  </span>
                ) : null}
                <StepState step={s} />
              </div>
              {s.technical ? (
                <pre
                  className="t-code"
                  style={{
                    margin: 0, padding: "var(--sp-2) var(--sp-3)",
                    background: "var(--bg)", border: "1px solid var(--ln)",
                    borderRadius: "var(--r-md)", color: "var(--mut)",
                    overflowX: "auto", whiteSpace: "pre-wrap", wordBreak: "break-all",
                  }}
                >
                  $ {s.technical}
                </pre>
              ) : null}
              {s.error ? (
                <span className="t-meta" style={{ color: "var(--hot)" }}>
                  {s.error.code}: {s.error.message}
                </span>
              ) : null}
              {s.result?.summary ? (
                <span className="t-meta" style={{ color: "var(--dim)" }}>{s.result.summary}</span>
              ) : null}
            </div>
          </li>
        ))}
      </ol>

      <div style={{ display: "flex", gap: "var(--sp-2)", flexWrap: "wrap", alignItems: "center" }}>
        {next && onRunNext ? (
          <button
            type="button"
            className="t-body press"
            data-testid="run-next"
            onClick={() => onRunNext(plan, next)}
            style={{
              display: "flex", alignItems: "center", gap: "var(--sp-2)",
              height: "var(--control-lg)", padding: "0 var(--sp-4)",
              border: "none", borderRadius: "var(--r-md)",
              background: "var(--ok)", color: "var(--on-accent)",
              cursor: "pointer", fontWeight: 600,
            }}
          >
            <Icon name="Play" size={15} />
            Run next step
          </button>
        ) : null}
        {onCancel && plan.state !== "cancelled" && plan.state !== "completed" ? (
          <button
            type="button"
            className="t-body press"
            data-testid="cancel-plan"
            onClick={() => onCancel(plan)}
            style={{
              height: "var(--control-lg)", padding: "0 var(--sp-4)",
              border: "1px solid var(--hot)", borderRadius: "var(--r-md)",
              background: "transparent", color: "var(--hot)", cursor: "pointer",
            }}
          >
            Cancel plan
          </button>
        ) : null}
      </div>

      <p className="t-meta" style={{ margin: 0, color: "var(--dim)" }}>
        Step {Math.min(done + 1, plan.steps.length)} of {plan.steps.length} · every
        action is logged to the audit log
      </p>
    </div>
  );
}

function StepMark({ step }: { step: Step }) {
  const tone =
    step.state === "failed" || step.state === "denied" ? "var(--hot)"
      : step.state === "succeeded" ? "var(--ok)"
        : step.state === "awaiting_confirm" ? "var(--warn)" : "var(--dim)";
  return (
    <span
      aria-hidden="true"
      style={{
        flex: "none", width: 24, height: 24, borderRadius: "var(--r-round)",
        border: `1.5px solid ${tone}`, color: tone,
        display: "grid", placeItems: "center",
      }}
    >
      <Icon name={STEP_ICON[step.state] ?? "Minus"} size={13} />
    </span>
  );
}

function StepState({ step }: { step: Step }) {
  const label =
    step.state === "awaiting_confirm" ? "Awaiting you"
      : step.state === "succeeded" ? "Done"
        : step.state === "failed" ? "Failed"
          : step.state === "denied" ? "Denied"
            : step.state;
  const tone =
    step.state === "failed" || step.state === "denied" ? "hot"
      : step.state === "succeeded" ? "ok"
        : step.state === "awaiting_confirm" ? "warn" : "mut";
  return (
    <span
      className="t-meta"
      style={{
        padding: "1px var(--sp-2)", borderRadius: "var(--r-pill)",
        background: toneBg(tone), color: toneColor(tone),
      }}
    >
      {label}
    </span>
  );
}
