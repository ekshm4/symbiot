// `ActionUI` — the service `SECTION.md` promises to the rest of the App, and
// the only way anything outside this section can ask for a change to the
// machine.
//
// `SECTION.md`: "every Agent-changing action goes through `ActionUI` (never
// `confirm` directly)". So the interface below has `propose`, `open` and
// `proposeTool` and NOTHING ELSE. There is no `confirm` on it, and there is
// nowhere to put one: a section that wants a step confirmed has to render the
// Plan View and let a person press the button. An alert card with a "Block
// this IP" button therefore cannot block an IP — it can only propose one, and
// that is the difference between a security product and a loaded gun.
//
// `propose` RESOLVES on a denial rather than rejecting (action-schema §6.1:
// "any `denied` step → plan rejected with the denied step named"). A rejection
// would collapse "the firewall rule is not allowed under this profile" into
// the same catch block as "the socket closed", and the caller would show one
// unhelpful sentence for both.

import type {
  Actor, ActionsAgent, ActionCategory, Plan, PlanDraft, PlanResult, PlanSource,
} from "./types";
import { isHumanActor } from "./types";
import { open as openPlan, upsert, type PlansState } from "./slice";

/** A single tool call to propose, for callers that have no multi-step plan. */
export interface ToolProposal {
  tool: string;
  args: object;
  /** Plain description shown in the step row and the confirm dialog. */
  description: string;
  technical: string;
  category: ActionCategory;
  title?: string;
  goal?: string;
  source?: PlanSource;
}

/**
 * The service other sections hold. Read-only by construction: every method
 * either submits a PROPOSAL or navigates.
 */
export interface ActionUI {
  /** Submit a plan draft and open the Plan View on the result. */
  propose(draft: PlanDraft, by: Actor): Promise<PlanResult>;
  /** Submit one tool call as a one-step plan. */
  proposeTool(proposal: ToolProposal, by: Actor): Promise<PlanResult>;
  /** Show an existing plan, fetching it if this App has not seen it. */
  open(planId: string): Promise<Plan | null>;
  /** Current slice state, for the view. */
  state(): PlansState;
  /** Re-render notification. Returns an unsubscribe. */
  onChange(cb: () => void): () => void;
  /** Stop the live subscription. */
  dispose(): void;
}

export class NotAProposerError extends Error {
  constructor(readonly actorType: string) {
    super(
      `${actorType} may not submit a plan on another actor's behalf; ` +
      `pass the actor that actually asked (P3)`,
    );
    this.name = "NotAProposerError";
  }
}

export interface CreateActionUIOptions {
  agent: ActionsAgent;
  initial?: PlansState;
}

export function createActionUI({ agent, initial }: CreateActionUIOptions): ActionUI {
  let state: PlansState = initial ?? { byKey: {}, order: [], openKey: null };
  const cbs = new Set<() => void>();

  const commit = (next: PlansState) => {
    state = next;
    for (const cb of cbs) cb();
  };

  // Live updates (plan-view goal "Live updates"). Subscribing here rather than
  // in the component means a plan that changes while the view is closed is
  // already current when it is reopened, instead of showing a step as
  // `awaiting_confirm` that the Agent ran a minute ago.
  const stop = agent.subscribePlans((plan) => {
    commit(upsert(state, plan));
  });

  const submit = async (draft: PlanDraft, by: Actor): Promise<PlanResult> => {
    const result = await agent.plan(draft, by);
    // A denied plan is NOT stored or opened as a plan: it does not exist on
    // the Agent, so holding it in the slice would leave a confirmable-looking
    // plan in the list that no `actions.confirm` could ever act on.
    if (result.ok) commit(openPlan(state, result.plan));
    return result;
  };

  return {
    propose: submit,

    proposeTool(proposal, by) {
      const draft: PlanDraft = {
        title: proposal.title ?? proposal.description,
        goal: proposal.goal ?? proposal.description,
        source: proposal.source ?? "user_request",
        steps: [{
          tool: proposal.tool, args: proposal.args,
          description: proposal.description, technical: proposal.technical,
          category: proposal.category,
        }],
      };
      return submit(draft, by);
    },

    async open(planId) {
      const known = Object.values(state.byKey).find((p) => p.id === planId);
      const plan = known ?? (await agent.get(planId));
      if (!plan) return null;
      commit(openPlan(state, plan));
      return plan;
    },

    state: () => state,

    onChange(cb) {
      cbs.add(cb);
      return () => cbs.delete(cb);
    },

    dispose() {
      stop();
      cbs.clear();
    },
  };
}

/**
 * Re-submit a Copilot draft as the human's own plan (plan-view behaviour 5).
 *
 * Copilot "suggests only" (D-030), so adopting is not a state change on the
 * existing draft — it is a NEW plan whose `requested_by` is the person. The
 * original draft keeps Copilot as its requester, so the audit log still shows
 * who thought of it; `source` stays `copilot_draft` for the same reason.
 * Rewriting the draft in place would erase the fact that an AI wrote it, which
 * is the one fact `ai_provenance` exists to preserve.
 */
export function adoptDraft(
  ui: ActionUI, draft: Plan, by: Actor,
): Promise<PlanResult> {
  if (!isHumanActor(by)) throw new NotAProposerError(by.type);
  return ui.propose({
    title: draft.title,
    goal: draft.goal,
    source: "user_request",
    profile: draft.profile,
    alert_id: draft.alert_id,
    steps: draft.steps.map((s) => ({
      tool: s.tool, args: s.args, description: s.description,
      technical: s.technical, category: s.category,
    })),
  }, by);
}
