// The `plans` slice — `plan-view/tech.md`: "Slice `plans` keyed by
// agent+plan id".
//
// Keying by agent AND plan id matters because two Agents can hand out plans
// with the same local ordinal and `target_machine_shown` exists precisely
// because more than one machine can be connected. A slice keyed by plan id
// alone would let a plan arriving from one laptop overwrite the open plan for
// another, and the view would then show one machine's steps under the other
// machine's name — a confirm dialog describing work on the wrong computer.
//
// The reducers are pure and live here rather than in the component because
// "which step is next" and "has this plan finished" are the parts that can be
// quietly wrong; a render test sees four step rows either way.

import type { SliceDef } from "../../state/store";
import type { Plan } from "./types";

export const ACTIONS_FEATURE_ID = "actions";

export interface PlansState {
  /** Plans by `<agent_id>:<plan.id>`. */
  byKey: Readonly<Record<string, Plan>>;
  /** Keys in arrival order, newest last. */
  order: readonly string[];
  /** The plan the Plan View shows, or null. */
  openKey: string | null;
}

export const initialPlansState: PlansState = {
  byKey: {}, order: [], openKey: null,
};

export function planKey(plan: Plan): string {
  return `${plan.agent_id}:${plan.id}`;
}

/**
 * Apply one plan from `actions.plan` or `actions.push`.
 *
 * An update REPLACES the stored plan rather than merging step by step: the
 * Agent owns plan state (action-schema: "03-agent/04 (executor, owner of
 * state)"), so a merge here could keep a step the Agent has since marked
 * denied, and the view would offer to confirm it.
 */
export function upsert(s: PlansState, plan: Plan): PlansState {
  const key = planKey(plan);
  const known = key in s.byKey;
  return {
    byKey: { ...s.byKey, [key]: plan },
    order: known ? s.order : [...s.order, key],
    openKey: s.openKey,
  };
}

export function open(s: PlansState, plan: Plan): PlansState {
  return { ...upsert(s, plan), openKey: planKey(plan) };
}

export function close(s: PlansState): PlansState {
  return { ...s, openKey: null };
}

/** Plans that are still live, i.e. a person may still be needed. */
export const OPEN_PLAN_STATES: readonly Plan["state"][] = [
  "draft", "proposed", "running", "paused",
];

export function selectOpenPlans(s: PlansState): Plan[] {
  return s.order
    .map((k) => s.byKey[k])
    .filter((p): p is Plan => Boolean(p) && OPEN_PLAN_STATES.includes(p.state));
}

export function selectActivePlan(s: PlansState): Plan | null {
  return s.openKey ? s.byKey[s.openKey] ?? null : null;
}

export const plansSlice: SliceDef<PlansState> = {
  name: "plans",
  feature: ACTIONS_FEATURE_ID,
  initial: initialPlansState,
  selectors: {
    openPlans: selectOpenPlans,
    activePlan: selectActivePlan,
  },
};
