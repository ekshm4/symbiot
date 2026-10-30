// Test-only Agent fake for this section.
//
// `app/src/testkit`'s `FakeAgentClient` deliberately REJECTS `plan()`,
// `confirm()` and `cancel()` — "never fake a capability", and the plan
// lifecycle was not in increment 0. Every spec in this section needs them, so
// they are implemented here, the way `features/user-layer/testAgent.ts`
// implements the alert subscription the testkit refuses.
//
// It holds to the testkit's one rule: never fake a capability. In particular
// it does not pretend to confirm — it enforces the gates action-schema §5 and
// §6 describe, and it records every call it received, so a test can assert
// that NOTHING reached `actions.confirm` except the click it made. A fake that
// resolved `ok` for every confirm would make the P3 tests in this section
// pass while proving nothing.

import { act } from "@testing-library/react";
import { sealChain, verifyChain } from "./chain";
import type {
  Actor, ActionsAgent, AuditQuery, AuditRecord, ChainStatus, ConfirmChannel,
  Plan, PlanDraft, PlanResult, Step, StepSelector,
} from "./types";
import type { Page, ToolResult } from "../../contracts/types";

export interface ConfirmCall {
  planId: string;
  sel: StepSelector;
  by: Actor;
  channel: ConfirmChannel;
}

export interface FakeActionsAgent extends ActionsAgent {
  /** Deliver a plan update, as `actions.push` would. */
  pushPlan(plan: Plan): void;
  /** Replace the plan `get`/`subscribe` serve, without notifying. */
  setPlan(plan: Plan): void;
  /** Replace the audit log. Records are sealed as handed — seal them first. */
  setAudit(records: readonly AuditRecord[]): void;
  /** Every `actions.confirm` this fake received. Empty is the P3 assertion. */
  readonly confirms: ConfirmCall[];
  /** Every method call, by name, in order. The read-only proof reads this. */
  readonly calls: string[];
  /** Calls that would change something on the machine or in the log. */
  readonly writes: string[];
}

export interface FakeActionsAgentOptions {
  plan?: Plan;
  audit?: readonly AuditRecord[];
  /** What `actions.plan` answers. Default: accept, as `proposed`. */
  planResult?: PlanResult | ((draft: PlanDraft, by: Actor) => PlanResult);
  /** What the dry run answers. Default: a NOT_FOUND, like the testkit. */
  dryRun?: ToolResult<{ summary: string }>;
  /** Override verification, to stand in for an Agent that cannot verify. */
  verify?: ChainStatus;
  hostname?: string;
  role?: "owner" | "viewer";
  id?: string;
}

/**
 * Method names that only ever read.
 *
 * `writes` is everything NOT on this list, which is the right way round: a
 * method added to the fake later counts as a write until somebody looks at it.
 * The audit viewer's `read_only` test asserts `writes` is empty after every
 * control in the view has been operated, so a new mutating method would fail
 * that test instead of slipping past it.
 */
const READ_METHODS: readonly string[] = [
  "get", "subscribePlans", "auditQuery", "auditVerify", "dryRun",
];

export function fakeActionsAgent(
  opts: FakeActionsAgentOptions = {},
): FakeActionsAgent {
  let plan: Plan | null = opts.plan ?? null;
  let audit: AuditRecord[] = [...(opts.audit ?? [])];
  const confirms: ConfirmCall[] = [];
  const calls: string[] = [];
  const writes: string[] = [];
  const subs = new Set<(p: Plan) => void>();

  const note = (name: string) => {
    calls.push(name);
    if (!READ_METHODS.includes(name)) writes.push(name);
  };

  const current = (planId: string): Plan => {
    if (!plan || plan.id !== planId) throw new Error(`no plan ${planId}`);
    return plan;
  };

  const push = (next: Plan): Plan => {
    plan = next;
    for (const cb of subs) cb(next);
    return next;
  };

  const agent: FakeActionsAgent = {
    id: opts.id ?? "7c0e",
    info: { hostname: opts.hostname ?? "ek-laptop", role: opts.role ?? "owner" },

    async plan(draft, by) {
      note("plan");
      if (typeof opts.planResult === "function") return opts.planResult(draft, by);
      if (opts.planResult) return opts.planResult;
      const steps: Step[] = draft.steps.map((s, i) => ({
        ...s, id: `s${i + 1}`, index: i + 1,
        effect: "write", reversible: true, gate: "confirm",
        state: i === 0 ? "awaiting_confirm" : "pending",
      }));
      const made: Plan = {
        id: "01J3PLANFROMDRAFT0000001", title: draft.title, goal: draft.goal,
        created: "2026-10-05T12:00:00.000000Z", requested_by: by,
        source: draft.source, profile: draft.profile ?? "routine-maintenance",
        state: "proposed", steps, agent_id: agent.id,
      };
      plan = made;
      return { ok: true, plan: made };
    },

    async confirm(planId, sel, by, channel) {
      note("confirm");
      confirms.push({ planId, sel, by, channel });
      const p = current(planId);
      const bulk = "all_remaining_non_destructive" in sel;
      const at = "2026-10-05T12:00:30.000000Z";
      const steps = p.steps.map((s) => {
        const hit = bulk
          // The Agent applies the same exclusion the App's button does. If the
          // fake confirmed destructive steps here, `bulk_safe_only` would pass
          // against a server that does the opposite of what the UI promises.
          ? s.gate === "confirm" && s.effect !== "destructive" &&
            (s.state === "awaiting_confirm" || s.state === "pending")
          : s.id === sel.step_id;
        if (!hit) return s;
        const confirmed: Step = {
          ...s, state: "confirmed", confirmation: { by, at, channel },
        };
        return confirmed;
      });
      return push({ ...p, steps });
    },

    async cancel(planId, _by) {
      note("cancel");
      return push({ ...current(planId), state: "cancelled" });
    },
    async pause(planId, _by) {
      note("pause");
      return push({ ...current(planId), state: "paused" });
    },
    async resume(planId, _by) {
      note("resume");
      return push({ ...current(planId), state: "running" });
    },
    async retryStep(planId, stepId, _by) {
      note("retryStep");
      const p = current(planId);
      return push({
        ...p,
        steps: p.steps.map((s) => (s.id === stepId ? { ...s, state: "running" } : s)),
        state: "running",
      });
    },
    async skipStep(planId, stepId, _by) {
      note("skipStep");
      const p = current(planId);
      return push({
        ...p,
        steps: p.steps.map((s) => (s.id === stepId ? { ...s, state: "skipped" } : s)),
      });
    },

    async get(planId) {
      note("get");
      return plan && plan.id === planId ? plan : null;
    },

    async list() {
      note("list");
      // The one plan this fake holds, or none. A fake that invented a second
      // would have the Plans screen pass against a list nothing produced.
      return plan ? [plan] : [];
    },

    subscribePlans(onPlan) {
      note("subscribePlans");
      subs.add(onPlan);
      return () => subs.delete(onPlan);
    },

    async dryRun(tool, _args) {
      note("dryRun");
      // No canned result means the test did not expect a preview of this tool.
      // Resolving `ok` with an empty summary is what teaches a dialog to show
      // a reassuring blank where the Agent said nothing.
      return opts.dryRun ?? {
        ok: false,
        error: {
          code: "NOT_FOUND", retryable: false,
          message: `no canned dry run for ${tool}`,
        },
      };
    },

    async auditQuery(q: AuditQuery): Promise<Page<AuditRecord>> {
      note("auditQuery");
      const matched = audit.filter((r) => matches(r, q));
      const limit = q.limit ?? 100;
      const from = q.cursor ? Number(q.cursor) : 0;
      const items = matched.slice(from, from + limit);
      const nextAt = from + items.length;
      return {
        items,
        cursor: nextAt < matched.length ? String(nextAt) : null,
        total: matched.length,
        truncated: nextAt < matched.length,
      };
    },

    async auditVerify() {
      note("auditVerify");
      return opts.verify ?? verifyChain(audit);
    },

    pushPlan(next) {
      act(() => {
        push(next);
      });
    },
    setPlan(next) {
      plan = next;
    },
    setAudit(records) {
      audit = [...records];
    },
    get confirms() {
      return confirms;
    },
    get calls() {
      return calls;
    },
    get writes() {
      return writes;
    },
  };

  if (opts.audit === undefined) audit = [];
  return agent;
}

function matches(rec: AuditRecord, q: AuditQuery): boolean {
  if (q.actor_type && rec.actor.type !== q.actor_type) return false;
  if (q.kind && rec.kind !== q.kind) return false;
  if (q.time) {
    if (rec.at < q.time.from || rec.at > q.time.to) return false;
  }
  if (q.text) {
    const hay = `${rec.subject} ${rec.actor.display} ${JSON.stringify(rec.detail)}`;
    if (!hay.toLowerCase().includes(q.text.toLowerCase())) return false;
  }
  return true;
}

/** A sealed log of `n` records, for the paging test. */
export function bigAuditLog(n: number): AuditRecord[] {
  const out: AuditRecord[] = [];
  for (let i = 0; i < n; i += 1) {
    out.push({
      id: `01J3B${String(i).padStart(4, "0")}`,
      at: new Date(Date.parse("2026-10-05T00:00:00Z") + i * 1000).toISOString(),
      actor: { type: "human", id: "app:ek-laptop", display: "Ek" },
      kind: "ToolCall", subject: `health_probes.disk_usage #${i}`,
      input: {}, outcome: { kind: "ok" }, detail: {},
      prev_hash: "", hash: "",
    });
  }
  return sealChain(out);
}
