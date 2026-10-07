// The ports the AI engine is given — `02-backend/02-ai-engine`.
//
// This file is where P3 ("AI proposes, humans confirm") stops being a rule
// somebody has to remember and becomes the shape of the code. The engine is
// never handed an `AgentClient`; it is handed a `ReadToolPort`, whose `call`
// physically refuses anything whose descriptor effect is not `read`, and a
// `RecordPort`, which can only append an audit record. There is no port here
// that writes, confirms or executes, so a model that asks for one is asking a
// module that has no way to comply.
//
// Getting this wrong has a specific consequence: an engine holding a general
// tool client would turn one bad model turn — or one line of captured log text
// the model believed — into a real `process.kill` on this machine. A plan a
// human has to confirm is recoverable; an executed kill is not.
//
// `ai-runtime` behaviour 2 (`writes_become_plans`) is tested three ways against
// this file: the port refuses a write at runtime, the runtime converts the
// refused call into a `PlanDraft`, and a source scan of the runtime's whole
// import graph proves no write-capable API is even reachable from it.

import type {
  ActionCategory, ActorType, Redaction, ToolDescriptor, ToolEffect, ToolErrorCode,
} from "../../contracts/types";
import type { AiRole, Locality, ToolStrategy } from "../../features/ai/types";

/** What a tool call returned, in the one shape the engine needs. */
export type ToolOutcome =
  | { ok: true; output: unknown; duration_ms: number; redactions: readonly Redaction[] }
  | { ok: false; code: ToolErrorCode; message: string };

/**
 * Read-only access to the Agent's tools.
 *
 * `list` returns ONLY read-effect descriptors and `call` refuses everything
 * else with `DENIED_BY_ACTOR`. Both halves matter: a list-only filter would
 * still let a model name a write tool it saw elsewhere (in an alert's
 * `suggested_actions`, say, or in captured text), and a call-only check would
 * let a small model waste its whole context on tools it may not use.
 */
export interface ReadToolPort {
  list(): Promise<readonly ToolDescriptor[]>;
  call(name: string, args: object): Promise<ToolOutcome>;
}

/** What `ai.record` is given (operator-permissions §4 and §7). */
export interface AiRecordEntry {
  request_id: string;
  role: AiRole;
  actor: ActorType;
  model: string;
  locality: Locality;
  strategy: ToolStrategy;
  tools: readonly string[];
  tokens: { prompt: number; completion: number };
  /** How many redactions the privacy guard made before a cloud call (P6). */
  redactions: number;
  /** How many invalid tool calls were repaired (model-adapter behaviour 4). */
  repairs: number;
  /** Why the run ended, so a run stopped by a limit is visible in the audit. */
  stopped: StopReason;
  duration_ms: number;
}

export type StopReason =
  | "complete" | "cancelled" | "tool_call_limit" | "time_limit" | "error";

/**
 * Appends the AI activity record. It is deliberately not part of
 * `ReadToolPort`: `ai.record` is a write (an append to an audit log), and the
 * one write the engine is allowed must be visible as its own capability rather
 * than hidden inside a port named "read".
 */
export interface RecordPort {
  record(entry: AiRecordEntry): Promise<void>;
}

/**
 * Where a prompt audit goes when `ai.audit_prompts` is on (privacy-guard
 * behaviour 4). It is a port, not a file write, because the only correct
 * destination is this machine (P1) and a port makes "there is no network
 * sink here" something a test can assert.
 */
export interface PromptAuditPort {
  store(requestId: string, text: string): void;
}

// ------------------------------------------------------------------ plans
/**
 * One step of a plan the AI drafted. It carries the descriptor facts the
 * confirm dialog needs, because the dialog must not have to go and look them
 * up — and must not take the model's word for them.
 */
export interface PlanDraftStep {
  tool: string;
  args: object;
  effect: ToolEffect;
  category: ActionCategory;
  reversible: boolean;
  /** Plain words, from the descriptor's `title`, not from the model. */
  title: string;
  /**
   * `prompt-injection-defense` behaviour 3: true when this step's target
   * appears only inside content that was flagged as untrusted.
   */
  from_untrusted_data: boolean;
}

/**
 * A plan the AI proposes. `state` is the literal `"draft"` because
 * operator-permissions §1 allows Copilot draft plans only; there is no field
 * here that could make it anything else, and nothing in this section can
 * advance a draft — only `01-frontend/04-action-confirm-ui` can.
 */
export interface PlanDraft {
  state: "draft";
  actor: ActorType;
  role: AiRole;
  model: string;
  /** What the user asked, verbatim, so the dialog can show the actual request. */
  request: string;
  steps: readonly PlanDraftStep[];
  /** Behaviour 3's banner in the confirm dialog. */
  proposed_from_untrusted_data: boolean;
}
