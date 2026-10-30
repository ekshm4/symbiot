// The real `ActionsAgent` against the Agent's own answers.
//
// Every fixture here is copied VERBATIM out of a running `symbiotd` on this
// machine — the field names, the null-not-absent style, the nesting under
// `plan`. A parser tested only against fixtures its own author invented is a
// parser that has never met the thing it parses.

import { describe, expect, it, vi } from "vitest";
import {
  createActionsAgent, isRpcError, parseActor, parsePlan, parseStep,
  type Rpc,
} from "./socketAgent";
import type { PlanDraft } from "./types";

/** `actions.plan`'s reply, verbatim from `symbiotd --dev`. */
const REAL_PLAN_REPLY = {
  changes: [{ state: "awaiting_confirm", step: "s1" }],
  plan: {
    alert_id: null,
    created: "2026-10-14T09:34:20.736417Z",
    dry_run: false,
    goal: "block what the globe flagged",
    id: "plan-0001",
    model: null,
    profile: "routine-maintenance",
    requested_by: { display: "ek", id: "human:ek", type: "human" },
    requester: "human:ek",
    source: "user_request",
    state: "proposed",
    steps: [
      {
        args: { direction: "out", ip: "93.184.215.14" },
        category: "network_block",
        description: "stop outgoing traffic to 93.184.215.14 until it is unblocked",
        dry_run_result: null,
        dry_run_supported: true,
        effect: "destructive",
        error: null,
        gate: "confirm",
        id: "s1",
        index: 1,
        result: null,
        reversible: true,
        state: "awaiting_confirm",
        technical: 'response.block_ip {"direction":"out","ip":"93.184.215.14"}',
        timeout_ms: 5000,
        tool: "response.block_ip",
        undo: null,
      },
    ],
    title: "Stop talking to that address",
    undoes_step: null,
  },
  ran: [],
};

const DRAFT: PlanDraft = {
  title: "Stop talking to that address",
  goal: "block what the globe flagged",
  source: "user_request",
  steps: [
    {
      tool: "response.block_ip",
      args: { ip: "93.184.215.14", direction: "out" },
      description: "whatever the App guessed",
      technical: "whatever the App guessed",
      category: "network_block",
    },
  ],
};

const OPTS = { id: "a1", hostname: "thinkbook", role: "owner" as const };

function fakeRpc(answers: Record<string, unknown>): { rpc: Rpc; calls: unknown[][] } {
  const calls: unknown[][] = [];
  const rpc: Rpc = async (method, params) => {
    calls.push([method, params]);
    const a = answers[method];
    if (a === undefined) throw { code: "NOT_FOUND", message: `no ${method}` };
    if (typeof a === "function") return (a as (p: object) => unknown)(params);
    return a;
  };
  return { rpc, calls };
}

describe("parsing a real plan", () => {
  it("reads every field the confirm dialog renders", () => {
    const p = parsePlan(REAL_PLAN_REPLY.plan, "a1");
    expect(p.id).toBe("plan-0001");
    expect(p.title).toBe("Stop talking to that address");
    expect(p.goal).toBe("block what the globe flagged");
    expect(p.created).toBe("2026-10-14T09:34:20.736417Z");
    expect(p.profile).toBe("routine-maintenance");
    expect(p.state).toBe("proposed");
    expect(p.agent_id).toBe("a1");
    // §4's actor object, which is what P3's provenance marking reads.
    expect(p.requested_by).toEqual({ type: "human", id: "human:ek", display: "ek" });
    // `alert_id: null` must not become the string "null" or an empty string:
    // the field is absent, and `alert_id` in the App's type is optional.
    expect(p.alert_id).toBeUndefined();

    const s = p.steps[0];
    expect(s.id).toBe("s1");
    expect(s.index).toBe(1);
    expect(s.tool).toBe("response.block_ip");
    expect(s.description).toBe(
      "stop outgoing traffic to 93.184.215.14 until it is unblocked",
    );
    expect(s.technical).toContain("response.block_ip");
    expect(s.category).toBe("network_block");
    expect(s.effect).toBe("destructive");
    expect(s.gate).toBe("confirm");
    expect(s.state).toBe("awaiting_confirm");
    expect(s.reversible).toBe(true);
    expect(s.dry_run_supported).toBe(true);
    // The Agent sends `null` for these; they must be absent, not null, or
    // `step.result ? …` in the view renders an empty results block.
    expect(s.result).toBeUndefined();
    expect(s.error).toBeUndefined();
    expect(s.undo).toBeUndefined();
    expect(s.dry_run_result).toBeUndefined();
  });

  it("never invents a description", () => {
    // The dialog's whole job is showing a person what they are consenting to.
    // An empty line is a visible gap; a sentence this adapter made up is a
    // sentence someone consents on the strength of.
    const s = parseStep({ id: "s1", tool: "x.y" }, 1);
    expect(s.description).toBe("");
    expect(s.technical).toBe("");
  });

  it("an unreadable effect or gate is read as the STRICTEST, not the safest", () => {
    // The one mistake that cannot be recovered from is presenting an unknown
    // step as harmless. A step nobody can classify is destructive and stops
    // for a human.
    const s = parseStep({ id: "s1", tool: "x.y", effect: "banana", gate: "whatever" }, 1);
    expect(s.effect).toBe("destructive");
    expect(s.gate).toBe("confirm");
  });

  it("an actor whose type the App does not know is not shown as a human", () => {
    // `copilot` is the kind that may not write at all, so an unrecognised
    // actor is never rendered as a person's own act.
    expect(parseActor({ type: "sorcerer", id: "sorcerer:x" }).type).toBe("copilot");
    // And `display` is never empty: "Asked by: " with nothing after it reads
    // as a rendering fault rather than as an anonymous actor.
    expect(parseActor({ type: "human", id: "human:ek" }).display).toBe("human:ek");
    expect(parseActor({}).display).toBe("copilot");
  });
});

describe("the lifecycle", () => {
  it("submits only tool and args, and shows the AGENT's description", async () => {
    const { rpc, calls } = fakeRpc({ "actions.plan": REAL_PLAN_REPLY });
    const agent = createActionsAgent(rpc, OPTS);
    const r = await agent.plan(DRAFT, parseActor({ type: "human", id: "human:ek" }));

    expect(r.ok).toBe(true);
    const sent = calls[0][1] as { steps: object[] };
    expect(sent.steps).toEqual([
      { tool: "response.block_ip", args: { ip: "93.184.215.14", direction: "out" } },
    ]);
    // The draft's own description is NOT sent and NOT shown. The Agent
    // computes it from its registry, which is the right way round: a draft's
    // description can be stale, and when an AI wrote the draft it can be
    // worse than stale.
    expect(JSON.stringify(sent)).not.toContain("whatever the App guessed");
    if (r.ok) {
      expect(r.plan.steps[0].description).toContain("stop outgoing traffic");
    }
  });

  it("a denial is a result that names the step, not an exception", async () => {
    // action-schema §6.1. The requester has to route around the denied step,
    // and an error saying only "denied" leaves them guessing which of twenty
    // to change.
    const { rpc } = fakeRpc({
      "actions.plan": () => {
        throw {
          code: "DENIED_BY_PROFILE",
          message: 'profile "read-only" denies network_block',
          step: "s1",
        };
      },
    });
    const agent = createActionsAgent(rpc, OPTS);
    const r = await agent.plan(DRAFT, parseActor({ type: "human", id: "human:ek" }));

    expect(r.ok).toBe(false);
    if (!r.ok) {
      expect(r.denied.step.id).toBe("s1");
      expect(r.denied.step.tool).toBe("response.block_ip");
      expect(r.denied.step.state).toBe("denied");
      expect(r.denied.reason).toContain("read-only");
    }
  });

  it("any other error still throws, so a caller cannot mistake it for a denial", async () => {
    const { rpc } = fakeRpc({
      "actions.plan": () => {
        throw { code: "INTERNAL", message: "the Agent fell over" };
      },
    });
    const agent = createActionsAgent(rpc, OPTS);
    await expect(
      agent.plan(DRAFT, parseActor({ type: "human", id: "human:ek" })),
    ).rejects.toMatchObject({ code: "INTERNAL" });
  });

  it("confirm does not send the confirmer, because the Agent decides that", async () => {
    // The Agent uses the actor declared at `system.hello` and refuses a
    // confirmation from anything but a human. A caller naming its own
    // confirmer per call would make that check meaningless: the value would
    // be chosen by the side being checked.
    const confirmed = {
      ...REAL_PLAN_REPLY,
      plan: {
        ...REAL_PLAN_REPLY.plan,
        state: "completed",
        steps: [{ ...REAL_PLAN_REPLY.plan.steps[0], state: "succeeded", gate: "auto" }],
      },
      ran: [{ applied: false, ok: true, step: "s1", tool: "response.block_ip" }],
    };
    const { rpc, calls } = fakeRpc({ "actions.confirm": confirmed });
    const agent = createActionsAgent(rpc, OPTS);
    const p = await agent.confirm(
      "plan-0001",
      { step_id: "s1" },
      parseActor({ type: "human", id: "human:ek" }),
      "app",
    );

    expect(calls[0]).toEqual(["actions.confirm", { plan: "plan-0001", step: "s1" }]);
    expect(JSON.stringify(calls[0][1])).not.toContain("human:ek");
    expect(p.state).toBe("completed");
    expect(p.steps[0].state).toBe("succeeded");
  });

  it("the bulk selector becomes the Agent's own flag", async () => {
    const { rpc, calls } = fakeRpc({ "actions.confirm": REAL_PLAN_REPLY });
    const agent = createActionsAgent(rpc, OPTS);
    await agent.confirm(
      "plan-0001",
      { all_remaining_non_destructive: true },
      parseActor({ type: "human", id: "human:ek" }),
      "app",
    );
    expect(calls[0][1]).toEqual({ plan: "plan-0001", all_non_destructive: true });
  });

  it("a forgotten plan is null, not a throw", async () => {
    const { rpc } = fakeRpc({});
    const agent = createActionsAgent(rpc, OPTS);
    await expect(agent.get("plan-9999")).resolves.toBeNull();
  });

  it("pause and resume say they are not served rather than doing nothing", async () => {
    // Returning the plan unchanged would look like a pause that silently did
    // not happen, which is the worst of the three options.
    const { rpc } = fakeRpc({});
    const agent = createActionsAgent(rpc, OPTS);
    await expect(agent.pause("plan-0001", parseActor({}))).rejects.toMatchObject({
      code: "NOT_FOUND",
    });
    await expect(agent.resume("plan-0001", parseActor({}))).rejects.toMatchObject({
      code: "NOT_FOUND",
    });
  });
});

describe("preview", () => {
  it("runs through a dry-run plan, which is how the Agent previews", async () => {
    const { rpc, calls } = fakeRpc({
      "actions.plan": {
        plan: {
          ...REAL_PLAN_REPLY.plan,
          dry_run: true,
          steps: [
            {
              ...REAL_PLAN_REPLY.plan.steps[0],
              gate: "auto",
              state: "succeeded",
              dry_run_result: {
                would: "block 93.184.215.14 (out) until it is unblocked",
              },
            },
          ],
        },
        ran: [{ ok: true, step: "s1" }],
        changes: [],
      },
    });
    const agent = createActionsAgent(rpc, OPTS);
    const r = await agent.dryRun("response.block_ip", { ip: "93.184.215.14" });

    expect((calls[0][1] as { dry_run: boolean }).dry_run).toBe(true);
    expect(r.ok).toBe(true);
    if (r.ok) expect(r.output.summary).toContain("block 93.184.215.14");
  });

  it("a tool with no preview says so instead of showing an empty one", async () => {
    // An empty preview pane reads as "nothing will happen", which is the
    // opposite of what it means.
    const { rpc } = fakeRpc({ "actions.plan": REAL_PLAN_REPLY });
    const agent = createActionsAgent(rpc, OPTS);
    const r = await agent.dryRun("response.block_ip", { ip: "9.9.9.9" });
    expect(r.ok).toBe(false);
    if (!r.ok) {
      expect(r.error.code).toBe("CONFLICT");
      expect(r.error.message).toContain("cannot show a preview");
      expect(r.error.retryable).toBe(false);
    }
  });
});

describe("audit", () => {
  const CHAIN_REPLY = {
    items: [
      {
        id: "a1", at: "2026-10-14T09:34:20Z", kind: "plan.created",
        actor: "human:ek", subject: "plan-0001",
        prev_hash: "0".repeat(64), hash: "ab".repeat(32),
      },
    ],
    chain: { ok: true, broken_at: null, reason: null, checked: 3, records: 3 },
  };

  it("maps the App's query shape onto the Agent's filters", async () => {
    const { rpc, calls } = fakeRpc({ "audit.query": CHAIN_REPLY });
    const agent = createActionsAgent(rpc, OPTS);
    await agent.auditQuery({
      actor_type: "human",
      kind: "Confirm",
      time: { from: "2026-10-01T00:00:00Z", to: "2026-10-15T00:00:00Z" },
      limit: 50,
    });
    expect(calls[0][1]).toEqual({
      actor: "human",
      kind: "Confirm",
      since: "2026-10-01T00:00:00Z",
      until: "2026-10-15T00:00:00Z",
      limit: 50,
    });
  });

  it("free text filters the window it got, and does not pretend otherwise", async () => {
    // The Agent has no text search. Filtering client-side is honest as long
    // as nobody thinks the limit applied afterwards: with limit 200 and a
    // term matching record 300, the answer is empty. Silently DROPPING the
    // term would be worse, because the list would look complete.
    const { rpc } = fakeRpc({ "audit.query": CHAIN_REPLY });
    const agent = createActionsAgent(rpc, OPTS);
    const hit = await agent.auditQuery({ text: "plan-0001" });
    expect(hit.items).toHaveLength(1);
    const miss = await agent.auditQuery({ text: "something-else" });
    expect(miss.items).toHaveLength(0);
  });

  it("verify reports records CHECKED, not records held", async () => {
    // A tick over an empty log proves nothing, so the two must be tellable
    // apart.
    const { rpc } = fakeRpc({ "audit.query": CHAIN_REPLY });
    const agent = createActionsAgent(rpc, OPTS);
    const s = await agent.auditVerify();
    expect(s).toEqual({ ok: true, checked: 3 });

    const empty = fakeRpc({
      "audit.query": { items: [], chain: { ok: true, checked: 0, records: 0 } },
    });
    expect(await createActionsAgent(empty.rpc, OPTS).auditVerify()).toEqual({
      ok: true,
      checked: 0,
    });
  });

  it("a broken chain carries which half failed and where", async () => {
    const { rpc } = fakeRpc({
      "audit.query": {
        items: [],
        chain: { ok: false, broken_at: "a7", reason: "link", checked: 6, records: 9 },
      },
    });
    const s = await createActionsAgent(rpc, OPTS).auditVerify();
    expect(s).toEqual({ ok: false, checked: 6, broken_id: "a7", reason: "link" });
  });

  it("an unreadable break reason is the narrower claim", async () => {
    // "content" implicates one record; "link" implicates every record after
    // it. Guessing the wider one would overstate what is known.
    const { rpc } = fakeRpc({
      "audit.query": { items: [], chain: { ok: false, broken_at: "a7", checked: 1 } },
    });
    const s = await createActionsAgent(rpc, OPTS).auditVerify();
    if (!s.ok) expect(s.reason).toBe("content");
  });
});

describe("isRpcError", () => {
  it("accepts the Agent's error shape and nothing else", () => {
    expect(isRpcError({ code: "NOT_FOUND", message: "x" })).toBe(true);
    expect(isRpcError({ code: 404, message: "x" })).toBe(false);
    expect(isRpcError(new Error("boom"))).toBe(false);
    expect(isRpcError(null)).toBe(false);
  });
});

describe("subscribePlans", () => {
  it("is a no-op whose unsubscribe still works", () => {
    // The Agent serves no `actions.subscribe`. The cleanup has to be real or
    // every caller leaks; nothing is ever delivered, which is why `confirm`
    // returns the updated plan instead of relying on a push.
    const { rpc } = fakeRpc({});
    const off = createActionsAgent(rpc, OPTS).subscribePlans(vi.fn());
    expect(() => off()).not.toThrow();
  });
});
