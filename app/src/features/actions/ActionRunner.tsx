// What happens between a screen proposing something and the machine doing it.
//
// `ActionUi.proposeTool` was a port with only a recording implementation: a
// screen handed over a proposal and nothing was on the other end, so "Block
// it" and "Not a problem" were buttons that did nothing. This is the other
// end — the piece that turns a proposal into a plan, shows the confirm dialog
// for the step that needs it, and reports what actually happened.
//
// It owns no rules. The gate was decided by the Agent, `confirm.ts` is what
// refuses a non-human confirmer, and `ConfirmDialog` is what makes the moment
// of consent deliberate. This is the wiring between them, and it keeps P3
// structural: a screen still has `proposeTool` and nothing else, so it has no
// execute path to misuse.

import { useCallback, useState, type ReactNode } from "react";
import { Toast } from "../../ui/primitives";
import { ConfirmDialog } from "./ConfirmDialog";
import { nextAwaitingStep } from "./confirm";
import { isRpcError } from "./socketAgent";
import type { ActionsAgent, Actor, Plan, PlanSource, ViewMode } from "./types";
import type { ActionUi, ToolProposal } from "../../services/actionui";

/** How a proposal's origin maps onto `plan.source` (action-schema §1). */
const SOURCE_OF: Record<NonNullable<ToolProposal["proposedBy"]>, PlanSource> = {
  user: "user_request",
  ai: "copilot_draft",
  rule: "rule",
  operator: "operator",
};

/**
 * What the runner is showing. `outcome` is deliberately kept after the dialog
 * closes: a confirmation that vanishes leaving no trace is indistinguishable
 * from one that did nothing, and for `response.block_ip` the outcome carries
 * the part the user most needs — that the rule was computed and NOT applied.
 */
type State =
  | { kind: "idle" }
  | { kind: "planning"; describe: string }
  | { kind: "confirming"; plan: Plan }
  | { kind: "denied"; reason: string; step: string }
  | { kind: "outcome"; tone: "ok" | "warn"; text: string }
  | { kind: "error"; text: string };

export interface ActionRunner {
  /** Hand to any screen that proposes. */
  ui: ActionUi;
  /** Render next to the screen; null when there is nothing to show. */
  overlay: ReactNode;
}

/**
 * Describe what a finished plan actually did, in the user's terms.
 *
 * The honest case this exists for: `response.block_ip` succeeds as a step
 * while applying nothing, because computing an `nft` rule needs no privilege
 * and running it does. "Blocked" would be the one answer a user cannot check
 * for themselves, so the summary says which it was.
 */
export function outcomeOf(plan: Plan): { tone: "ok" | "warn"; text: string } {
  const failed = plan.steps.filter((s) => s.state === "failed");
  if (failed.length > 0) {
    const f = failed[0];
    return {
      tone: "warn",
      text: `${f.description || f.tool} did not happen: ${
        f.error?.message ?? f.error?.code ?? "no reason given"
      }`,
    };
  }
  const ran = plan.steps.filter((s) => s.state === "succeeded");
  if (ran.length === 0) {
    return { tone: "warn", text: "Nothing ran." };
  }
  // `applied: false` travels in the step result's summary, which the Agent
  // fills with its reason. Showing it as a warning rather than a success is
  // the point: the step worked, the change did not land.
  const notApplied = ran.find((s) => s.result?.summary?.includes("not"));
  if (notApplied) {
    return {
      tone: "warn",
      text: `${notApplied.description || notApplied.tool} — ${notApplied.result?.summary}`,
    };
  }
  return {
    tone: "ok",
    text: ran.length === 1
      ? `Done: ${ran[0].description || ran[0].tool}`
      : `Done: ${ran.length} steps`,
  };
}

export function useActionRunner(
  agent: ActionsAgent | null,
  opts: { mode?: ViewMode } = {},
): ActionRunner {
  const [state, setState] = useState<State>({ kind: "idle" });

  const proposeTool = useCallback(
    (p: ToolProposal) => {
      if (!agent) {
        // No Agent means no plan and no pretending. The screen's button stays
        // live so the user learns why rather than watching nothing happen.
        setState({
          kind: "error",
          text: "No Agent is connected, so nothing can be changed.",
        });
        return;
      }
      const describe = p.describe ?? p.tool;
      setState({ kind: "planning", describe });
      void (async () => {
        try {
          const r = await agent.plan(
            {
              title: describe,
              // The user's own words when the screen gave them; never
              // invented. An empty goal renders as no quoted line, while a
              // made-up one would be quoted and attributed to the user.
              goal: "",
              source: SOURCE_OF[p.proposedBy ?? "user"] ?? "user_request",
              steps: [
                {
                  tool: p.tool,
                  args: p.args ?? {},
                  // The Agent computes all three from its registry. These are
                  // the port's required fields, not what gets shown.
                  description: describe,
                  technical: p.tool,
                  category: "read",
                },
              ],
            },
            // The adapter does not send this: the Agent uses the actor the
            // client declared at `system.hello`, so the App cannot name its
            // own requester.
            { type: "human", id: "human", display: "you" } as Actor,
          );
          if (!r.ok) {
            setState({
              kind: "denied",
              reason: r.denied.reason,
              step: r.denied.step.description || r.denied.step.tool,
            });
            return;
          }
          // A plan with nothing left to confirm already ran — its gates were
          // all `auto`. Reporting the outcome is the whole answer.
          if (!nextAwaitingStep(r.plan)) {
            setState({ kind: "outcome", ...outcomeOf(r.plan) });
            return;
          }
          setState({ kind: "confirming", plan: r.plan });
        } catch (e) {
          setState({
            kind: "error",
            text: isRpcError(e)
              ? `${e.message} (${e.code})`
              : "The Agent could not be reached.",
          });
        }
      })();
    },
    [agent],
  );

  const dismiss = useCallback(() => setState({ kind: "idle" }), []);

  let overlay: ReactNode = null;
  if (state.kind === "planning") {
    overlay = (
      <div data-testid="action-planning">
        <Toast kind="info">Preparing: {state.describe}</Toast>
      </div>
    );
  } else if (state.kind === "confirming" && agent) {
    const step = nextAwaitingStep(state.plan);
    overlay = step ? (
      <ConfirmDialog
        agent={agent}
        plan={state.plan}
        step={step}
        // The plan's OWN requester, as the Agent recorded it. Not a value the
        // App chose: "Asked by:" has to say who the Agent will attribute this
        // to, or the line is decoration.
        by={state.plan.requested_by}
        mode={opts.mode}
        onClose={dismiss}
        onConfirmed={(next) => {
          // Another gated step means another dialog; otherwise report.
          if (nextAwaitingStep(next)) setState({ kind: "confirming", plan: next });
          else setState({ kind: "outcome", ...outcomeOf(next) });
        }}
        onError={(err) =>
          setState({
            kind: "error",
            text: isRpcError(err)
              ? `${err.message} (${err.code})`
              : "The confirmation was refused.",
          })
        }
      />
    ) : null;
  } else if (state.kind === "denied") {
    overlay = (
      <div data-testid="action-denied">
        <Toast kind="warn" onDismiss={dismiss}>
          {state.step} is not allowed: {state.reason}
        </Toast>
      </div>
    );
  } else if (state.kind === "outcome") {
    overlay = (
      <div data-testid="action-outcome">
        <Toast kind={state.tone === "ok" ? "ok" : "warn"} onDismiss={dismiss}>
          {state.text}
        </Toast>
      </div>
    );
  } else if (state.kind === "error") {
    overlay = (
      <div data-testid="action-error">
        <Toast kind="error" onDismiss={dismiss}>
          {state.text}
        </Toast>
      </div>
    );
  }

  return { ui: { proposeTool }, overlay };
}
