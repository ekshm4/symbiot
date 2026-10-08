// The Plan View — `plan-view`, the prototype's AGENT panel.
//
// It shows every plan the same way whoever asked for it: a plan from the AI
// renders in the same rows, with the same gates, as a plan the person typed.
// What differs is the requester line and the provenance block, and that is
// deliberate — P3 is about the reader being able to TELL, not about AI plans
// being hidden somewhere else.
//
// Nothing here confirms anything on its own. The only calls to `confirm.ts`
// are inside `onClick` handlers on design-system buttons; the subscription
// callback, the effect that loads the plan and every reducer in `slice.ts`
// have no path to one. `PlanView.test.tsx`'s P3 block asserts that by driving
// the live subscription, the timers and the microtask queue and showing the
// confirm count is still zero.

import { useEffect, useState, useSyncExternalStore } from "react";
import { Button, EmptyState, Pill, type Tone } from "../../ui/components";
import { Panel } from "../../ui/primitives";
import type { ActionUI } from "./ActionUI";
import { selectActivePlan } from "./slice";
import { ConfirmDialog } from "./ConfirmDialog";
import { Provenance } from "./Provenance";
import {
  bulkConfirmOffered, bulkSafeSteps, confirmAllRemainingSafe, confirmStep,
  isDestructive, nextAwaitingStep,
} from "./confirm";
import { userGesture } from "./gesture";
import {
  AUDIT_FOOTER, CONFIRM_NOTICE, COPILOT_DRAFT, DESTRUCTIVE_TAG, PANEL_TITLE,
  requesterLine, stepProgress,
} from "./format";
import { isAiActor } from "./types";
import type {
  ActionsAgent, Actor, AgentNames, Plan, Step, StepState, ViewMode,
} from "./types";

export const RUN_NEXT = "RUN NEXT STEP";
export const PAUSE = "PAUSE";
export const RESUME = "RESUME";
export const CANCEL = "CANCEL";
export const RETRY = "RETRY STEP";
export const SKIP = "SKIP STEP";
export const ADOPT = "Adopt";
export const REVIEW_HEADING = "Reviewed by";
export const NO_PLAN_TEXT = "No plan is open.";
export const DENIED_HEADING = "This plan was not accepted";
export const TARGET_LABEL = "on";

/** The state visual per `design/motion-and-states.md`, as a tone + word. */
const STATE_TONE: Record<StepState, Tone> = {
  pending: "neutral",
  awaiting_confirm: "warn",
  confirmed: "info",
  running: "info",
  succeeded: "ok",
  failed: "hot",
  skipped: "neutral",
  cancelled: "neutral",
  denied: "hot",
};

const STATE_WORD: Record<StepState, string> = {
  pending: "waiting",
  awaiting_confirm: "needs you",
  confirmed: "confirmed",
  running: "running",
  succeeded: "done",
  failed: "failed",
  skipped: "skipped",
  cancelled: "cancelled",
  denied: "denied",
};

/** What `actions.plan` refused, for behaviour 1's denial case. */
export interface PlanDenial {
  step: Step;
  reason: string;
}

export interface PlanViewProps {
  agent: ActionsAgent;
  /** The open plan, or null. */
  plan: Plan | null;
  /** The person using the App; the only actor that may confirm (P3). */
  by: Actor;
  mode?: ViewMode;
  /**
   * The whole-plan denial from `actions.plan`, if the last proposal was
   * refused. Shown INSTEAD of a plan, because a denied plan does not exist on
   * the Agent and nothing in it can be confirmed.
   */
  denial?: PlanDenial | null;
  /** Used to decide whether the machine name is worth showing (behaviour 8). */
  agents?: AgentNames;
  /** behaviour 5: re-submit a Copilot draft as this person's own plan. */
  onAdopt?: (draft: Plan) => void;
  /** behaviour 7: the footer links to the audit viewer. */
  onOpenAudit?: () => void;
  onError?: (err: unknown) => void;
}

export function PlanView({
  agent, plan, by, mode = "simple", denial, agents, onAdopt, onOpenAudit,
  onError,
}: PlanViewProps) {
  const [dialogStepId, setDialogStepId] = useState<string | null>(null);

  // Close the dialog if the step it was asking about stopped waiting — the
  // Agent may have cancelled the plan, or another channel (the CLI, a remote
  // App) may have confirmed it. Leaving the dialog up would invite a second
  // confirmation of something already done.
  useEffect(() => {
    if (!dialogStepId) return;
    const step = plan?.steps.find((s) => s.id === dialogStepId);
    if (!step || (step.state !== "awaiting_confirm" && step.state !== "pending")) {
      setDialogStepId(null);
    }
  }, [plan, dialogStepId]);

  if (denial) {
    return (
      <Panel title={PANEL_TITLE}>
        <div data-testid="plan-denied" style={{ display: "grid", gap: "var(--sp-2)" }}>
          <h3 className="t-h3" style={{ margin: 0, color: "var(--hot)" }}>
            {DENIED_HEADING}
          </h3>
          {/* action-schema §6.1: the denied step is NAMED, so the requester can
              route around it. "Denied" on its own leaves them guessing which
              of four steps the profile objected to. */}
          <p className="t-body" data-testid="denied-step" style={{ margin: 0, color: "var(--ink)" }}>
            {`step ${denial.step.index} · ${denial.step.description}`}
          </p>
          <p className="t-body" data-testid="denied-reason" style={{ margin: 0, color: "var(--mut)" }}>
            {denial.reason}
          </p>
        </div>
      </Panel>
    );
  }

  if (!plan) {
    return (
      <Panel title={PANEL_TITLE}>
        <EmptyState title={NO_PLAN_TEXT} />
      </Panel>
    );
  }

  const next = nextAwaitingStep(plan);
  const dialogStep = dialogStepId
    ? plan.steps.find((s) => s.id === dialogStepId) ?? null
    : null;
  const draft = plan.source === "copilot_draft";
  // behaviour 8: the machine name earns its place only when there is more than
  // one. On a single-Agent install it is noise, and noise is what makes people
  // stop reading the line that matters.
  const machine = (agents?.list().length ?? 1) > 1
    ? agents?.list().find((a) => a.id === plan.agent_id)?.name ?? plan.agent_id
    : null;

  const act = (fn: () => Promise<Plan>) => {
    void fn().catch((err: unknown) => onError?.(err));
  };

  /**
   * behaviour 4: "RUN NEXT STEP confirms the next awaiting step (opening the
   * confirm dialog for destructive steps)".
   *
   * A destructive step therefore never confirms from this button, no matter
   * how it was pressed — it opens the dialog, which has its own focus and
   * keyboard rules (P2).
   */
  const onRunNext = () => {
    if (!next) return;
    if (isDestructive(next)) {
      setDialogStepId(next.id);
      return;
    }
    act(() =>
      confirmStep(agent, {
        plan, step: next, by, gesture: userGesture({ type: "click" }),
      }),
    );
  };

  const onBulk = () =>
    act(async () =>
      (await confirmAllRemainingSafe(agent, {
        plan, by, gesture: userGesture({ type: "click" }),
      })).plan,
    );

  return (
    <Panel title={PANEL_TITLE}>
      <div
        data-testid="plan-view"
        data-plan-id={plan.id}
        data-plan-state={plan.state}
        style={{ display: "grid", gap: "var(--sp-3)" }}
      >
        {/* ---------------------------------------------------- header (2) */}
        <header data-testid="plan-header" style={{ display: "grid", gap: "var(--sp-1)" }}>
          {/* The goal is quoted because it is the person's own words, or the
              AI's — not Symbiot's summary of them. P5: rendered as text. */}
          <h3 className="t-h3" data-testid="plan-goal" style={{ margin: 0, color: "var(--ink)" }}>
            {`“${plan.goal}”`}
          </h3>
          <p className="t-label" style={{ margin: 0, color: "var(--mut)" }}>
            <span data-testid="plan-requester">{requesterLine(plan.requested_by)}</span>
            {" · "}
            <span data-testid="plan-profile">{plan.profile}</span>
            {machine ? (
              <>
                {" · "}
                <span data-testid="plan-machine">{`${TARGET_LABEL} ${machine}`}</span>
              </>
            ) : null}
          </p>
          <p className="t-label" data-testid="plan-progress" style={{ margin: 0, color: "var(--mut)" }}>
            {`${stepProgress(plan)} · ${CONFIRM_NOTICE}`}
          </p>
        </header>

        {/* -------------------------------------------- Copilot draft (5) */}
        {draft ? (
          <div
            data-testid="copilot-draft"
            style={{
              display: "flex", alignItems: "center", gap: "var(--sp-3)",
              flexWrap: "wrap", padding: "var(--sp-2)",
              borderRadius: "var(--r-md)", background: "var(--warn-bg)",
              border: "1px solid var(--ln)",
            }}
          >
            <span className="t-label" style={{ color: "var(--warn)" }}>{COPILOT_DRAFT}</span>
            {/* Adopting re-submits the plan as the human's own (D-030:
                Copilot "suggests only"). It does not flip a flag on the draft,
                because that would erase who thought of it. */}
            <Button onClick={() => onAdopt?.(plan)} tone="ok" variant="filled">
              {ADOPT}
            </Button>
          </div>
        ) : null}

        {/* --------------------------------------- second model review (6) */}
        {plan.reviewed_by_model ? (
          <section data-testid="plan-review" style={{ display: "grid", gap: "var(--sp-1)" }}>
            <p className="t-label" data-testid="review-model" style={{ margin: 0, color: "var(--info)" }}>
              {`${REVIEW_HEADING} ${plan.reviewed_by_model}`}
            </p>
            {plan.review_summary ? (
              <p className="t-body" data-testid="review-summary" style={{ margin: 0, color: "var(--ink)" }}>
                {plan.review_summary}
              </p>
            ) : null}
          </section>
        ) : null}

        {/* ------------------------------------------------- step rows (3) */}
        <ol
          data-testid="plan-steps"
          style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-2)" }}
        >
          {plan.steps.map((step) => (
            <li
              key={step.id}
              data-testid="step-row"
              data-step-id={step.id}
              data-step-state={step.state}
              data-effect={step.effect}
              style={{
                display: "grid", gap: "var(--sp-1)", padding: "var(--sp-2)",
                borderRadius: "var(--r-md)",
                border: `1px solid ${isDestructive(step) ? "var(--hot)" : "var(--ln)"}`,
                background: isDestructive(step) ? "var(--hot-bg)" : "transparent",
              }}
            >
              <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)", flexWrap: "wrap" }}>
                <span className="t-label" data-testid="step-index" style={{ color: "var(--mut)" }}>
                  {String(step.index)}
                </span>
                <span className="t-body" data-testid="step-description" style={{ color: "var(--ink)" }}>
                  {step.description}
                </span>
                <Pill tone={STATE_TONE[step.state]} pulsing={step.state === "running"}>
                  <span data-testid="step-state">{STATE_WORD[step.state]}</span>
                </Pill>
                {isDestructive(step) ? (
                  <Pill tone="hot">
                    <span data-testid="step-destructive">{DESTRUCTIVE_TAG}</span>
                  </Pill>
                ) : null}
              </div>

              {/* Pro view only (behaviour 3). P5: the technical line is the
                  tool's own rendering of arguments that may have come from a
                  filename an attacker chose, so it is text. */}
              {mode === "pro" ? (
                <code className="t-code" data-testid="step-technical"
                      style={{ color: "var(--mut)", wordBreak: "break-all" }}>
                  {step.technical}
                </code>
              ) : null}

              {step.error ? (
                <p className="t-meta" data-testid="step-error" style={{ margin: 0, color: "var(--hot)" }}>
                  {`${step.error.code}: ${step.error.message}`}
                </p>
              ) : null}

              {/* A failed step pauses the plan and waits for a human
                  (action-schema §6.4): retry, skip or cancel. */}
              {step.state === "failed" ? (
                <div style={{ display: "flex", gap: "var(--sp-2)" }}>
                  <Button onClick={() => act(() => agent.retryStep(plan.id, step.id, by))}>
                    {RETRY}
                  </Button>
                  <Button onClick={() => act(() => agent.skipStep(plan.id, step.id, by))}>
                    {SKIP}
                  </Button>
                </div>
              ) : null}

              {/* P3 in the list as well as the dialog: a reader scanning the
                  steps can see which ones an AI thought of. */}
              {step.provenance && isAiActor(plan.requested_by) ? (
                <Provenance proposedBy={plan.requested_by} provenance={step.provenance} />
              ) : null}
            </li>
          ))}
        </ol>

        {/* --------------------------------------------------- controls (4) */}
        <div style={{ display: "flex", gap: "var(--sp-2)", flexWrap: "wrap" }}>
          <span data-slot="run-next">
            <Button onClick={onRunNext} tone="ok" variant="filled" disabled={!next}>
              {RUN_NEXT}
            </Button>
          </span>
          <span data-slot="pause">
            <Button
              onClick={() =>
                act(() =>
                  plan.state === "paused"
                    ? agent.resume(plan.id, by)
                    : agent.pause(plan.id, by),
                )
              }
              disabled={plan.state !== "running" && plan.state !== "paused"}
            >
              {plan.state === "paused" ? RESUME : PAUSE}
            </Button>
          </span>
          <span data-slot="cancel">
            <Button onClick={() => act(() => agent.cancel(plan.id, by))} tone="hot">
              {CANCEL}
            </Button>
          </span>
          {bulkConfirmOffered(plan) ? (
            <span data-slot="bulk" data-covers={bulkSafeSteps(plan).map((s) => s.id).join(",")}>
              <Button onClick={onBulk} tone="ok">
                {`Confirm all remaining safe steps (${bulkSafeSteps(plan).length})`}
              </Button>
            </span>
          ) : null}
        </div>

        {/* ----------------------------------------- completion report (7) */}
        {plan.report ? (
          <p className="t-body-lg" data-testid="plan-report" style={{ margin: 0, color: "var(--ok)" }}>
            {plan.report}
          </p>
        ) : null}

        <footer data-testid="plan-footer">
          <Button onClick={() => onOpenAudit?.()} tone="info">
            {AUDIT_FOOTER}
          </Button>
        </footer>

        {dialogStep ? (
          <ConfirmDialog
            agent={agent}
            plan={plan}
            step={dialogStep}
            by={by}
            mode={mode}
            onClose={() => setDialogStepId(null)}
            onError={onError}
          />
        ) : null}
      </div>
    </Panel>
  );
}

/**
 * `PlanView` wired to a live `ActionUI` — the plan-view goal "Live updates".
 *
 * The subscription lives in `ActionUI`, not here, so a plan that changes while
 * this view is unmounted is already current when it comes back. What this
 * component adds is the re-render.
 *
 * It is also the shape the P3 test drives: pushing plan updates through
 * `actions.push` re-renders this view each time, and the Agent's confirm count
 * stays at zero — a plan arriving over the wire has no gesture and no path to
 * `confirm.ts`.
 */
export interface LivePlanViewProps extends Omit<PlanViewProps, "plan"> {
  ui: ActionUI;
}

export function LivePlanView({ ui, ...rest }: LivePlanViewProps) {
  const plan = useSyncExternalStore(
    ui.onChange,
    () => selectActivePlan(ui.state()),
    () => selectActivePlan(ui.state()),
  );
  return <PlanView {...rest} plan={plan} />;
}
