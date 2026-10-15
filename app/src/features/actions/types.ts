// Types this section consumes that `app/src/contracts/types.ts` does not carry
// yet.
//
// `app-feature-interface.md` §3 says the contract types are GENERATED into
// `app/src/contracts/types.ts`. Increment 0 hand-wrote only the event / tool /
// status subset of that file, and this section does not own it, so the plan,
// step, actor and audit-record shapes live here instead — the same arrangement
// `features/user-layer/types.ts` made for the alert shape.
//
// When the generator catches up, DELETE the plan and audit types below and
// import them from `contracts/types`. Two copies of one contract type is
// exactly how the App ends up rendering a plan the Agent can no longer
// produce, and in this section that means rendering a confirm dialog that
// describes something other than what will run.

import type {
  ActionCategory, ActorType, Page, ToolEffect, ToolResult,
} from "../../contracts/types";

export type { ActionCategory, ActorType, ToolEffect };

// ---------------------------------------------------------------- action-schema.md §4

/**
 * Who asked. `model` is present only for AI actors, which is what makes
 * `ai_provenance` renderable at all: P3 says AI proposes and humans confirm,
 * so a plan whose requester is an AI actor must be visibly marked as one
 * before anybody is asked to consent to it.
 */
export interface Actor {
  type: ActorType;
  id: string;
  display: string;
  model?: string;
}

/** The AI actor types. A plan from one of these is a PROPOSAL, never a fact. */
export const AI_ACTOR_TYPES: readonly ActorType[] = [
  "copilot", "operator", "coding_agent", "remote_operator",
];

export function isAiActor(actor: Actor): boolean {
  return AI_ACTOR_TYPES.includes(actor.type);
}

/** The actor types a confirmation may be attributed to (P3). */
export const HUMAN_ACTOR_TYPES: readonly ActorType[] = ["human", "remote_human"];

export function isHumanActor(actor: Actor): boolean {
  return HUMAN_ACTOR_TYPES.includes(actor.type);
}

// ---------------------------------------------------------------- action-schema.md §2

export type StepGate = "auto" | "confirm" | "denied";

export type StepState =
  | "pending" | "awaiting_confirm" | "confirmed" | "running" | "succeeded"
  | "failed" | "skipped" | "cancelled" | "denied";

/** action-schema.md §6: a confirmation records WHO, WHEN and THROUGH WHAT. */
export type ConfirmChannel = "app" | "cli" | "remote_app";

export interface Confirmation {
  by: Actor;
  at: string;
  channel: ConfirmChannel;
}

export interface Step {
  id: string;
  index: number;
  tool: string;
  args: object;
  /** Plain: "delete 6 images — frees 4.2 GB". Attacker-influenced text (P5). */
  description: string;
  /** The exact tool call, shown in Pro view. Also attacker-influenced (P5). */
  technical: string;
  category: ActionCategory;
  /** Copied from the tool; "may only be raised, never lowered". */
  effect: ToolEffect;
  reversible: boolean;
  undo?: { tool: string; args: object };
  gate: StepGate;
  state: StepState;
  confirmation?: Confirmation;
  result?: { exit_code?: number; duration_ms?: number; summary?: string };
  error?: { code: string; message: string };
  dry_run_result?: { summary: string };
  /**
   * `tool-schema.md` §1's `dry_run`, copied onto the step by the Agent.
   *
   * The Preview button is offered only when this is true (confirm-dialogs
   * behaviour 3). Offering it unconditionally would mean a Preview that
   * sometimes answers "preview unavailable", and a preview people have learnt
   * to distrust is worse than none: they stop pressing it on the steps where
   * it would have told them something.
   */
  dry_run_supported?: boolean;
  /** Why an AI proposed this step, and what it read (confirm-dialogs 4). */
  provenance?: StepProvenance;
  /** The plain diff explanation D-026 requires in Simple mode. */
  diff?: { path: string; added: number; removed: number; plain: string };
}

/**
 * The AI's reasoning, plus every piece of captured content it cited.
 *
 * `cited` is listed separately from `reasoning` because P5 applies to it
 * differently: the reasoning is the model's own words, while a citation is a
 * quotation of data an attacker may have written. Both render as text; the
 * citation additionally renders under "from captured data (untrusted)" so the
 * reader knows the quoted sentence is evidence and not advice.
 */
export interface StepProvenance {
  reasoning: string;
  cited: { label: string; value: string }[];
}

// ---------------------------------------------------------------- action-schema.md §1

export type PlanState =
  | "draft" | "proposed" | "running" | "paused" | "completed" | "failed"
  | "cancelled";

export type PlanSource =
  | "user_request" | "alert" | "rule" | "copilot_draft" | "operator" | "canvas"
  | "remote";

export interface Plan {
  id: string;
  title: string;
  /** The original request, shown in quotes in the header (plan-view 2). */
  goal: string;
  created: string;
  requested_by: Actor;
  source: PlanSource;
  alert_id?: string;
  profile: string;
  state: PlanState;
  steps: Step[];
  /** D-012: a second model's review, shown above the steps (plan-view 6). */
  reviewed_by_model?: string;
  review_summary?: string;
  /** Present once the plan finishes: "complete — 4.2 GB freed". */
  report?: string;
  /** Which Agent this plan runs on; shown when more than one is connected. */
  agent_id: string;
}

/** What `actions.plan` is given. The Agent computes gates and ids. */
export interface PlanDraft {
  title: string;
  goal: string;
  source: PlanSource;
  profile?: string;
  alert_id?: string;
  steps: Pick<Step, "tool" | "args" | "description" | "technical" | "category">[];
}

/**
 * `actions.plan`'s answer. action-schema §6.1: "any `denied` step → plan
 * rejected with the denied step named". A denial is therefore a FIRST-CLASS
 * result, not an exception — the requester has to be told which step was
 * refused and why so they can route around it, and an error that only says
 * "denied" leaves them guessing.
 */
export type PlanResult =
  | { ok: true; plan: Plan }
  | { ok: false; denied: { step: Step; reason: string } };

/** `actions.confirm`'s selector (action-schema §6.3). */
export type StepSelector =
  | { step_id: string }
  | { all_remaining_non_destructive: true };

// ---------------------------------------------------------------- audit

/** `AuditRecord.kind` from `agent-internal-interfaces.md`. */
export const AUDIT_KINDS = [
  "ToolCall", "PlanChange", "Confirm", "ConfigChange", "Pairing", "AiActivity",
  "System",
] as const;

export type AuditKind = (typeof AUDIT_KINDS)[number];

export type AuditOutcome =
  | { kind: "ok" }
  | { kind: "denied"; code: string }
  | { kind: "failed"; code: string };

/**
 * `agent-internal-interfaces.md`'s `AuditRecord`, with the two 32-byte hashes
 * as hex strings because that is what crosses JSON-RPC.
 *
 * `subject`, `input` and `detail` all carry redacted content that originated
 * outside Symbiot — a filename, a process argument, a DNS question. P5 applies
 * to every one of them.
 */
export interface AuditRecord {
  id: string;
  at: string;
  actor: Actor;
  kind: AuditKind;
  subject: string;
  input: unknown;
  outcome: AuditOutcome;
  detail: unknown;
  prev_hash: string;
  hash: string;
}

/**
 * `AuditLog::verify_chain`'s `ChainStatus`.
 *
 * `checked` exists so the App can tell "every record verified" apart from
 * "there were no records". A ✓ shown over an empty log is a tick that proves
 * nothing, and a verifier whose only answer is ✓ is worse than no verifier:
 * it is a false assurance about the one log that is supposed to be evidence.
 */
export type ChainStatus =
  | { ok: true; checked: number }
  | { ok: false; checked: number; broken_id: string; reason: ChainBreak };

/** Which half of the chain failed: the record's own hash, or its back-link. */
export type ChainBreak = "content" | "link";

export interface AuditQuery {
  actor_type?: ActorType | null;
  kind?: AuditKind | null;
  time?: { from: string; to: string } | null;
  text?: string | null;
  limit?: number;
  cursor?: string | null;
}

// ---------------------------------------------------------------- agent surface

/**
 * The slice of an Agent this section talks to.
 *
 * `AgentClient` in `contracts/types.ts` carries only `tools.call`, the event
 * query and the subscription; the `actions.*` and `audit.*` JSON-RPC methods
 * in `tool-api.md` §1 are not on it yet. This interface names them so this
 * section can be built and tested now, and is deliberately NARROW: it is the
 * whole list of Agent capabilities this section is allowed to reach for, and a
 * method that is not here cannot be called from a view by accident.
 *
 * There is no `auditAppend`, `auditUpdate` or `auditDelete`, and there is
 * nowhere to add one, because `tool-api.md` says of `audit.query`:
 * "read-only; no delete/edit method exists". `audit-viewer` behaviour 4 ("no
 * edit or delete controls") is then a property of the type, not of the layout.
 */
export interface ActionsAgent {
  readonly id: string;
  readonly info: { hostname: string; role: "owner" | "viewer" };
  /** `actions.plan` */
  plan(draft: PlanDraft, by: Actor): Promise<PlanResult>;
  /** `actions.confirm`. Reached only through `confirmStep`, never directly. */
  confirm(planId: string, sel: StepSelector, by: Actor, channel: ConfirmChannel):
    Promise<Plan>;
  /** `actions.cancel` · `pause` · `resume` · `retry_step` · `skip_step` */
  cancel(planId: string, by: Actor): Promise<Plan>;
  pause(planId: string, by: Actor): Promise<Plan>;
  resume(planId: string, by: Actor): Promise<Plan>;
  retryStep(planId: string, stepId: string, by: Actor): Promise<Plan>;
  skipStep(planId: string, stepId: string, by: Actor): Promise<Plan>;
  /** `actions.get` */
  get(planId: string): Promise<Plan | null>;
  /**
   * `actions.list` — every plan the Agent is holding.
   *
   * The Plans screen needs it and nothing else does: a plan arrives at every
   * other screen as the answer to something the user just did, while Plans
   * is the one place that asks "what is outstanding".
   */
  list(): Promise<Plan[]>;
  /** `actions.subscribe`: live plan updates (`actions.push`). */
  subscribePlans(onPlan: (plan: Plan) => void): () => void;
  /** `tools.call` with `dry_run`, for the Preview button. */
  dryRun(tool: string, args: object): Promise<ToolResult<{ summary: string }>>;
  /** `audit.query` */
  auditQuery(q: AuditQuery): Promise<Page<AuditRecord>>;
  /** `audit.verify` */
  auditVerify(): Promise<ChainStatus>;
}

/** Simple vs Pro, as `features/user-layer/types.ts` defines it. */
export type ViewMode = "simple" | "pro";

/** Enough of `AgentDirectory` to name the machine a plan runs on. */
export interface AgentNames {
  /** Every connected Agent, by id. */
  list(): { id: string; name: string }[];
}

/** Where Export writes. The host owns the save dialog; this is its handle. */
export interface SaveDialog {
  save(suggestedName: string, contents: string): Promise<void>;
}
