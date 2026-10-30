// The confirm gateway: the ONLY place in the App that calls
// `actions.confirm`.
//
// `confirm-dialogs/tech.md` names this module's job — "Only module importing
// `AgentClient.confirm` (lint rule)" — and `SECTION.md` makes it an acceptance
// criterion: "No code path outside this section calls `AgentClient.confirm`".
// Narrowing it to one FILE rather than one section is what makes that
// checkable by reading one screenful instead of auditing a feature.
//
// Every entry point here demands a `UserGesture` (see `gesture.ts`). The
// consequence of relaxing that is an AI, a retry timer or a plan reducer
// confirming a destructive step that nobody agreed to.

import type {
  Actor, ConfirmChannel, ActionsAgent, Plan, Step, StepSelector,
} from "./types";
import { isHumanActor } from "./types";
import { isDeliberate, type UserGesture } from "./gesture";

/** The channel the App confirms through (action-schema §2 `confirmation`). */
export const APP_CHANNEL: ConfirmChannel = "app";

export class ConfirmRefusedError extends Error {
  constructor(readonly reason: ConfirmRefusal, message: string) {
    super(message);
    this.name = "ConfirmRefusedError";
  }
}

export type ConfirmRefusal =
  /** No gesture, or something that was not one. */
  | "no_human_gesture"
  /** A destructive step, confirmed by something other than a click (P2). */
  | "not_deliberate"
  /** The confirming actor is not a human (P3). */
  | "not_human"
  /** The step is not waiting for a confirmation. */
  | "not_awaiting"
  /** The profile or the Agent denied it; re-planning is the only way round. */
  | "denied";

/** A destructive step is one whose effect was raised to `destructive`. */
export function isDestructive(step: Step): boolean {
  return step.effect === "destructive";
}

/** Steps that still need a human: in order, so "next" means next. */
export function awaitingSteps(plan: Plan): Step[] {
  return plan.steps.filter(
    (s) => s.gate === "confirm" &&
      (s.state === "awaiting_confirm" || s.state === "pending"),
  );
}

/** The step "RUN NEXT STEP" acts on, or null when nothing is waiting. */
export function nextAwaitingStep(plan: Plan): Step | null {
  return awaitingSteps(plan).find((s) => s.state === "awaiting_confirm")
    ?? awaitingSteps(plan)[0] ?? null;
}

/**
 * The steps a bulk confirm covers: pending, gated, and NOT destructive.
 *
 * `confirm-dialogs` behaviour 5 and the spec's non-goal ("Bulk confirming
 * destructive steps") both say a destructive step is excluded. Excluded, not
 * warned about: a bulk confirm exists so a person can get through four
 * harmless steps at once, and the moment it can also sweep up a destructive
 * one it has become the careless click P2 forbids.
 */
export function bulkSafeSteps(plan: Plan): Step[] {
  return awaitingSteps(plan).filter((s) => !isDestructive(s));
}

/**
 * Behaviour 5: offered "only when ≥ 2 non-destructive steps are pending".
 *
 * One pending safe step is not a bulk; offering the control there would train
 * the reader that the button is the normal way to say yes, which is how it
 * ends up being pressed without reading.
 */
export const BULK_MIN_STEPS = 2;

export function bulkConfirmOffered(plan: Plan): boolean {
  return bulkSafeSteps(plan).length >= BULK_MIN_STEPS;
}

export interface ConfirmRequest {
  plan: Plan;
  step: Step;
  /** Who is confirming. Must be a human actor (P3). */
  by: Actor;
  /** Proof a person acted. There is no way to confirm without one. */
  gesture: UserGesture;
}

/**
 * Confirm ONE step.
 *
 * Checks, in order: a gesture exists, the actor is human, a destructive step
 * got a deliberate gesture, and the step is actually waiting. Each refusal
 * throws with a named reason rather than resolving, because a confirm that
 * quietly does nothing is indistinguishable from one that worked.
 */
export async function confirmStep(
  agent: ActionsAgent, req: ConfirmRequest,
): Promise<Plan> {
  guardHuman(req.by, req.gesture);
  if (isDestructive(req.step) && !isDeliberate(req.gesture)) {
    throw new ConfirmRefusedError(
      "not_deliberate",
      `step ${req.step.id} is destructive and needs a deliberate click, ` +
      `not "${req.gesture.type}" (P2)`,
    );
  }
  if (req.step.gate === "denied" || req.step.state === "denied") {
    throw new ConfirmRefusedError(
      "denied", `step ${req.step.id} is denied by the active profile`,
    );
  }
  if (req.step.state !== "awaiting_confirm" && req.step.state !== "pending") {
    throw new ConfirmRefusedError(
      "not_awaiting", `step ${req.step.id} is ${req.step.state}, not awaiting`,
    );
  }
  const sel: StepSelector = { step_id: req.step.id };
  return agent.confirm(req.plan.id, sel, req.by, APP_CHANNEL);
}

export interface BulkConfirmRequest {
  plan: Plan;
  by: Actor;
  gesture: UserGesture;
}

/**
 * Confirm every remaining NON-DESTRUCTIVE step.
 *
 * Sends `{all_remaining_non_destructive: true}` — the selector action-schema
 * §6.3 defines, so the Agent applies the same exclusion rather than trusting
 * a list of ids the App computed. `covered` is returned so the caller can say
 * what was confirmed, and so a test can assert which steps were in scope
 * without reading the Agent's mind.
 */
export async function confirmAllRemainingSafe(
  agent: ActionsAgent, req: BulkConfirmRequest,
): Promise<{ plan: Plan; covered: Step[] }> {
  guardHuman(req.by, req.gesture);
  const covered = bulkSafeSteps(req.plan);
  if (covered.length < BULK_MIN_STEPS) {
    throw new ConfirmRefusedError(
      "not_awaiting",
      `a bulk confirm needs at least ${BULK_MIN_STEPS} pending safe steps, ` +
      `found ${covered.length}`,
    );
  }
  const sel: StepSelector = { all_remaining_non_destructive: true };
  const plan = await agent.confirm(req.plan.id, sel, req.by, APP_CHANNEL);
  return { plan, covered };
}

function guardHuman(by: Actor, gesture: UserGesture | undefined): void {
  // `gesture` is non-optional in the types, so this branch is unreachable from
  // TypeScript. It is here for the caller that reaches this through untyped
  // JavaScript — a tool handler, a bridge, a future palette command — because
  // the type system stops at the compile boundary and this check does not.
  if (!gesture || typeof gesture.type !== "string") {
    throw new ConfirmRefusedError(
      "no_human_gesture",
      "a step may only be confirmed by a person acting in the UI (P3)",
    );
  }
  if (!isHumanActor(by)) {
    throw new ConfirmRefusedError(
      "not_human",
      `${by.type} may propose a plan but may not confirm one (P3, D-030)`,
    );
  }
}
