// The real `ActionsAgent`, over the Agent's JSON-RPC methods.
//
// `ConfirmDialog`, `PlanView` and the audit screens were all built against the
// `ActionsAgent` port and run today against fixtures. This is the adapter that
// points them at `symbiotd`: `actions.plan`, `actions.confirm`, `actions.get`,
// `actions.cancel`, `actions.retry_step`, `actions.skip_step` and
// `audit.query`, which are `tool-api.md` §1's names.
//
// It takes an `Rpc` function rather than an `AgentClient` on purpose. The
// client's `call` is `tools.call` and cannot reach a top-level method at all,
// and keeping the transport out means this file is testable against a function
// — which is also what makes the parsing below checkable at all, since the
// interesting part is what happens to a REAL Agent answer.
//
// What it never does: invent a field the Agent did not send. A plan is the
// thing a person is about to consent to, so a missing description renders as
// an empty line in the dialog rather than as a sentence this adapter made up.

import type {
  ActionCategory, ActorType, Page, ToolEffect, ToolResult,
} from "../../contracts/types";
import type {
  ActionsAgent, Actor, AuditQuery, AuditRecord, ChainStatus, ConfirmChannel,
  Plan, PlanDraft, PlanResult, PlanSource, PlanState, Step, StepGate,
  StepSelector, StepState,
} from "./types";

/** One JSON-RPC call. Rejects with `RpcError` on an error reply. */
export type Rpc = (method: string, params: object) => Promise<unknown>;

/**
 * The error shape the Agent sends: a numeric JSON-RPC code plus
 * `data.code` (`DENIED_BY_PROFILE`, `NOT_FOUND`, …) and, for a step failure,
 * `data.step`.
 */
export interface RpcError {
  code: string;
  message: string;
  step?: string;
}

export function isRpcError(e: unknown): e is RpcError {
  return (
    typeof e === "object" && e !== null &&
    typeof (e as RpcError).code === "string" &&
    typeof (e as RpcError).message === "string"
  );
}

/** The codes §6.1 calls a denial — a first-class result, not a failure. */
const DENIAL_CODES = ["DENIED_BY_PROFILE", "DENIED_BY_ACTOR"];

// ---------------------------------------------------------------- parsing
//
// Every field is read defensively and nothing is defaulted into a claim. The
// rule throughout: a value the Agent did not send becomes an empty string or
// `undefined`, never a plausible-looking substitute. An invented
// `description` would be text a person consents on the strength of.

const PLAN_STATES: PlanState[] = [
  "draft", "proposed", "running", "paused", "completed", "failed", "cancelled",
];
const STEP_STATES: StepState[] = [
  "pending", "awaiting_confirm", "confirmed", "running", "succeeded", "failed",
  "skipped", "cancelled", "denied",
];
const SOURCES: PlanSource[] = [
  "user_request", "alert", "rule", "copilot_draft", "operator", "canvas", "remote",
];
const GATES: StepGate[] = ["auto", "confirm", "denied"];
const EFFECTS: ToolEffect[] = ["read", "write", "destructive"];

function pick<T extends string>(allowed: readonly T[], v: unknown, fallback: T): T {
  return typeof v === "string" && (allowed as readonly string[]).includes(v)
    ? (v as T)
    : fallback;
}

function str(v: unknown): string {
  return typeof v === "string" ? v : "";
}

type Raw = Record<string, unknown>;

function asRaw(v: unknown): Raw {
  return typeof v === "object" && v !== null ? (v as Raw) : {};
}

/** §4's actor object. */
export function parseActor(v: unknown): Actor {
  const r = asRaw(v);
  const type = pick<ActorType>(
    ["human", "remote_human", "copilot", "operator", "coding_agent", "remote_operator",
     "rule", "module", "system"] as ActorType[],
    r.type,
    // An actor whose type the App does not recognise is treated as the
    // narrowest thing it could be, not the widest: `copilot` is the kind that
    // may not write, so an unknown actor is never shown as a human's own act.
    "copilot",
  );
  const id = str(r.id);
  return {
    type,
    id,
    display: str(r.display) || id || type,
    ...(typeof r.model === "string" ? { model: r.model } : {}),
  };
}

export function parseStep(v: unknown, fallbackIndex: number): Step {
  const r = asRaw(v);
  const err = asRaw(r.error);
  const res = asRaw(r.result);
  const dry = asRaw(r.dry_run_result);
  const undo = asRaw(r.undo);
  return {
    id: str(r.id),
    index: typeof r.index === "number" ? r.index : fallbackIndex,
    tool: str(r.tool),
    args: asRaw(r.args),
    // P5: both of these came from the Agent, derived from captured data.
    // They are rendered as text by the dialog, never as markup.
    description: str(r.description),
    technical: str(r.technical),
    category: pick<ActionCategory>(
      ["read", "file_write", "file_delete", "process_signal", "process_kill",
       "network_block", "network_unblock", "firewall_change", "package_change",
       "service_change", "user_change", "device_change", "policy_change",
       "config_change", "model_change", "capture_change", "shell_exec",
       "kill_switch"] as ActionCategory[],
      r.category,
      "read",
    ),
    // An unreadable effect is treated as `destructive`, the strictest
    // reading. Defaulting to `read` would present an unknown step as the
    // safest kind, which is the one mistake that cannot be recovered from.
    effect: pick<ToolEffect>(EFFECTS, r.effect, "destructive"),
    reversible: r.reversible === true,
    ...(typeof undo.tool === "string"
      ? { undo: { tool: undo.tool, args: asRaw(undo.args) } }
      : {}),
    // Same rule: an unreadable gate is `confirm`, so a step nobody can
    // classify still stops for a human.
    gate: pick<StepGate>(GATES, r.gate, "confirm"),
    state: pick<StepState>(STEP_STATES, r.state, "pending"),
    ...(typeof err.code === "string"
      ? { error: { code: err.code, message: str(err.message) } }
      : {}),
    ...(Object.keys(res).length > 0
      ? {
          result: {
            ...(typeof res.exit_code === "number" ? { exit_code: res.exit_code } : {}),
            ...(typeof res.duration_ms === "number"
              ? { duration_ms: res.duration_ms }
              : {}),
            // `would` is what a response tool calls its summary.
            summary: str(res.summary) || str(res.would) || undefined,
          },
        }
      : {}),
    ...(Object.keys(dry).length > 0
      ? { dry_run_result: { summary: str(dry.summary) || str(dry.would) } }
      : {}),
    dry_run_supported: r.dry_run_supported === true,
  };
}

export function parsePlan(v: unknown, agentId: string): Plan {
  const r = asRaw(v);
  const steps = Array.isArray(r.steps)
    ? r.steps.map((s, i) => parseStep(s, i + 1))
    : [];
  return {
    id: str(r.id),
    title: str(r.title),
    goal: str(r.goal),
    created: str(r.created),
    requested_by: parseActor(r.requested_by),
    source: pick<PlanSource>(SOURCES, r.source, "user_request"),
    ...(typeof r.alert_id === "string" ? { alert_id: r.alert_id } : {}),
    profile: str(r.profile),
    state: pick<PlanState>(PLAN_STATES, r.state, "proposed"),
    steps,
    ...(typeof r.reviewed_by_model === "string"
      ? { reviewed_by_model: r.reviewed_by_model }
      : {}),
    ...(typeof r.review_summary === "string"
      ? { review_summary: r.review_summary }
      : {}),
    ...(typeof r.report === "string" ? { report: r.report } : {}),
    // The Agent does not say which Agent it is in a plan — it has no reason
    // to — so the caller supplies it. The App shows it when more than one
    // Agent is connected.
    agent_id: agentId,
  };
}

/** `actions.plan` and `actions.confirm` answer `{plan, changes, ran}`. */
function planOf(reply: unknown, agentId: string): Plan {
  const r = asRaw(reply);
  // `actions.get` answers `{plan, results}`; both nest the plan under `plan`.
  return parsePlan(r.plan ?? r, agentId);
}

export interface ActionsAgentOptions {
  id: string;
  hostname: string;
  role: "owner" | "viewer";
}

export function createActionsAgent(rpc: Rpc, opts: ActionsAgentOptions): ActionsAgent {
  const agentId = opts.id;

  /** A method the Agent does not serve. Named, so a caller is not left guessing. */
  const unsupported = (method: string): never => {
    throw {
      code: "NOT_FOUND",
      message:
        `${method} is not served by this Agent yet. The plan can still be ` +
        `confirmed, cancelled, retried or skipped.`,
    } satisfies RpcError;
  };

  return {
    id: agentId,
    info: { hostname: opts.hostname, role: opts.role },

    async plan(draft: PlanDraft): Promise<PlanResult> {
      try {
        const reply = await rpc("actions.plan", {
          title: draft.title,
          goal: draft.goal,
          source: draft.source,
          ...(draft.alert_id ? { alert_id: draft.alert_id } : {}),
          // Only tool and args are sent. The Agent computes the description,
          // the technical line, the category and the effect from its own
          // registry — which is the right way round: a draft's description
          // may be stale, and when an AI wrote the draft it may be worse than
          // stale. What the dialog shows has to come from the Agent.
          steps: draft.steps.map((s) => ({ tool: s.tool, args: s.args })),
        });
        return { ok: true, plan: planOf(reply, agentId) };
      } catch (e) {
        // §6.1: a denial is a RESULT. The requester is told which step was
        // refused so they can route around it, rather than being handed an
        // exception that says "denied" and nothing else.
        if (isRpcError(e) && DENIAL_CODES.includes(e.code)) {
          const named = draft.steps.findIndex((_, i) => `s${i + 1}` === e.step);
          const at = named >= 0 ? named : 0;
          const s = draft.steps[at];
          return {
            ok: false,
            denied: {
              step: {
                id: e.step ?? `s${at + 1}`,
                index: at + 1,
                tool: s?.tool ?? "",
                args: s?.args ?? {},
                description: s?.description ?? "",
                technical: s?.technical ?? "",
                category: s?.category ?? "read",
                effect: "destructive",
                reversible: false,
                gate: "denied",
                state: "denied",
              },
              reason: e.message,
            },
          };
        }
        throw e;
      }
    },

    async confirm(
      planId: string,
      sel: StepSelector,
      _by: Actor,
      _channel: ConfirmChannel,
    ): Promise<Plan> {
      // The actor is NOT sent: the Agent uses the one the client declared at
      // `system.hello`, and it refuses a confirmation from anything but a
      // human. Letting a caller name its own confirmer per call would make
      // that check meaningless — the value would be chosen by the side being
      // checked.
      const reply = await rpc("actions.confirm", {
        plan: planId,
        ..."step_id" in sel
          ? { step: sel.step_id }
          : { all_non_destructive: true },
      });
      return planOf(reply, agentId);
    },

    async cancel(planId: string): Promise<Plan> {
      return planOf(await rpc("actions.cancel", { plan: planId }), agentId);
    },

    // `actions.pause` and `actions.resume` are in `tool-api.md` §1 and this
    // Agent does not implement them. Throwing names the gap; returning the
    // plan unchanged would look like a pause that silently did not happen.
    async pause(): Promise<Plan> {
      return unsupported("actions.pause");
    },
    async resume(): Promise<Plan> {
      return unsupported("actions.resume");
    },

    async retryStep(planId: string, stepId: string): Promise<Plan> {
      return planOf(
        await rpc("actions.retry_step", { plan: planId, step: stepId }),
        agentId,
      );
    },

    async skipStep(planId: string, stepId: string): Promise<Plan> {
      return planOf(
        await rpc("actions.skip_step", { plan: planId, step: stepId }),
        agentId,
      );
    },

    async list(): Promise<Plan[]> {
      const reply = asRaw(await rpc("actions.list", {}));
      const items = Array.isArray(reply.items) ? reply.items : [];
      return items.map((p) => parsePlan(p, agentId));
    },

    async get(planId: string): Promise<Plan | null> {
      try {
        return planOf(await rpc("actions.get", { plan: planId }), agentId);
      } catch (e) {
        // A plan the Agent has forgotten is `null`, not an error: the caller
        // asked whether it exists.
        if (isRpcError(e) && e.code === "NOT_FOUND") return null;
        throw e;
      }
    },

    // The Agent serves no `actions.subscribe` yet. The unsubscribe is real so
    // a caller's cleanup still works; nothing is ever delivered, which is why
    // `confirm` returns the updated plan — the dialog does not depend on a
    // push to show what happened.
    subscribePlans(): () => void {
      return () => {};
    },

    async dryRun(tool: string, args: object): Promise<ToolResult<{ summary: string }>> {
      // A preview IS a plan, with `dry_run` set. That is how the Agent
      // previews, and routing it through the same path means the preview
      // cannot diverge from what a real run would do.
      const reply = await rpc("actions.plan", {
        title: `Preview ${tool}`,
        goal: "",
        source: "user_request",
        dry_run: true,
        steps: [{ tool, args }],
      });
      const plan = planOf(reply, agentId);
      const step = plan.steps[0];
      if (!step || step.state === "denied") {
        return {
          ok: false,
          error: {
            code: "DENIED_BY_PROFILE",
            message: "the active profile does not allow previewing this",
            // Retryable only after the profile changes, which is not
            // something a retry does. `false` is the honest answer.
            retryable: false,
          },
        };
      }
      const summary = step.dry_run_result?.summary ?? "";
      if (summary) {
        return { ok: true, output: { summary }, duration_ms: 0, redactions: [] };
      }
      // No summary means this tool cannot be previewed. Saying so beats an
      // empty preview pane, which reads as "nothing will happen".
      //
      // `CONFLICT` because `ToolErrorCode` has no NOT_PREVIEWABLE and this is
      // the closest true statement: the request conflicts with what the tool
      // can do, rather than being malformed (INVALID_ARGS) or absent
      // (NOT_FOUND). The message names the actual reason.
      return {
        ok: false,
        error: {
          code: "CONFLICT",
          message: `${tool} cannot show a preview of what it would do`,
          retryable: false,
        },
      };
    },

    async auditQuery(q: AuditQuery): Promise<Page<AuditRecord>> {
      const limit = q.limit ?? 200;
      const reply = asRaw(
        await rpc("audit.query", {
          ...(q.time?.from ? { since: q.time.from } : {}),
          ...(q.time?.to ? { until: q.time.to } : {}),
          // The Agent filters on the actor TYPE, which is what the record
          // stores before the colon; `human` matches `human:ek`.
          ...(q.actor_type ? { actor: q.actor_type } : {}),
          ...(q.kind ? { kind: q.kind } : {}),
          limit,
        }),
      );
      let items = (Array.isArray(reply.items) ? reply.items : []) as AuditRecord[];
      if (q.text) {
        // The Agent has no free-text search, so this filters the window it
        // returned — NOT the whole log. That matters and is not hidden: with
        // a `limit` of 200 and a term that matches record 300, the answer is
        // empty. A caller wanting more raises the limit; silently dropping
        // `text` would be worse, since the list would look complete.
        const needle = q.text.toLowerCase();
        items = items.filter((r) =>
          JSON.stringify(r).toLowerCase().includes(needle),
        );
      }
      return {
        items,
        // The Agent returns the whole filtered window, so there is no cursor
        // to hand back. `null` is the honest answer; a fabricated one would
        // make a caller page forever.
        cursor: null,
      };
    },

    async auditVerify(): Promise<ChainStatus> {
      // The chain status travels WITH the records, so verifying is a query
      // that asks for one. A reader shown the log without it cannot tell a
      // sound log from a tampered one.
      const reply = asRaw(await rpc("audit.query", { limit: 1 }));
      const chain = asRaw(reply.chain);
      // `checked` is records VERIFIED, not records held. The App needs the
      // difference to avoid showing a tick over an empty log.
      const checked = typeof chain.checked === "number" ? chain.checked : 0;
      if (chain.ok === true) {
        return { ok: true, checked };
      }
      return {
        ok: false,
        checked,
        broken_id: str(chain.broken_at),
        // Which half failed. An unreadable answer is reported as a content
        // break: it is the narrower claim — "this record was altered" —
        // rather than "the chain was cut", which would implicate every
        // record after it.
        reason: chain.reason === "link" ? "link" : "content",
      };
    },
  };
}
