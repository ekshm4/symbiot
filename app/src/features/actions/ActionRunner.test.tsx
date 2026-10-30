// The path from a button to a confirmed write.
//
// `GlobePanels` proposed through `ActionUi` and nothing was on the other end,
// so "Block it" and "Not a problem" were dead controls. These tests are about
// the three answers a user can get back — the dialog, a denial, an outcome —
// and about the one that matters most: a step that succeeded while applying
// nothing must not read as success.

import { describe, expect, it, vi } from "vitest";
import { act, render, screen } from "@testing-library/react";
import { useActionRunner, outcomeOf } from "./ActionRunner";
import type { ActionsAgent, Plan, PlanResult, Step } from "./types";

function step(over: Partial<Step> = {}): Step {
  return {
    id: "s1",
    index: 1,
    tool: "response.block_ip",
    args: { ip: "9.9.9.9" },
    description: "stop all traffic to and from 9.9.9.9 until it is unblocked",
    technical: 'response.block_ip {"ip":"9.9.9.9"}',
    category: "network_block",
    effect: "destructive",
    reversible: true,
    gate: "confirm",
    state: "awaiting_confirm",
    dry_run_supported: true,
    ...over,
  };
}

function plan(over: Partial<Plan> = {}): Plan {
  return {
    id: "plan-0001",
    title: "Block 9.9.9.9",
    goal: "",
    created: "2026-10-14T09:34:20Z",
    requested_by: { type: "human", id: "human:ek", display: "ek" },
    source: "user_request",
    profile: "routine-maintenance",
    state: "proposed",
    steps: [step()],
    agent_id: "a1",
    ...over,
  };
}

function fakeAgent(over: Partial<ActionsAgent> = {}): ActionsAgent {
  return {
    id: "a1",
    info: { hostname: "h", role: "owner" },
    plan: vi.fn(async (): Promise<PlanResult> => ({ ok: true, plan: plan() })),
    confirm: vi.fn(async () => plan()),
    cancel: vi.fn(async () => plan()),
    pause: vi.fn(async () => plan()),
    resume: vi.fn(async () => plan()),
    retryStep: vi.fn(async () => plan()),
    skipStep: vi.fn(async () => plan()),
    get: vi.fn(async () => plan()),
    list: vi.fn(async () => [plan()]),
    subscribePlans: () => () => {},
    dryRun: vi.fn(async () => ({
      ok: true as const, output: { summary: "would block 9.9.9.9" },
      duration_ms: 1, redactions: [],
    })),
    auditQuery: vi.fn(async () => ({ items: [], cursor: null })),
    auditVerify: vi.fn(async () => ({ ok: true as const, checked: 0 })),
    ...over,
  };
}

/** Mounts the runner and exposes `propose`, the way a screen would call it. */
function Harness({ agent }: { agent: ActionsAgent | null }) {
  const runner = useActionRunner(agent);
  return (
    <div>
      <button
        type="button"
        data-testid="propose"
        onClick={() =>
          runner.ui.proposeTool({
            tool: "response.block_ip",
            args: { ip: "9.9.9.9" },
            describe: "Block 9.9.9.9",
            proposedBy: "user",
          })
        }
      >
        propose
      </button>
      {runner.overlay}
    </div>
  );
}

async function propose() {
  await act(async () => {
    screen.getByTestId("propose").click();
  });
}

describe("proposing", () => {
  it("builds a plan and opens the confirm dialog on the waiting step", async () => {
    const agent = fakeAgent();
    render(<Harness agent={agent} />);
    await propose();

    expect(agent.plan).toHaveBeenCalledTimes(1);
    const draft = (agent.plan as ReturnType<typeof vi.fn>).mock.calls[0][0];
    expect(draft.steps[0]).toMatchObject({
      tool: "response.block_ip",
      args: { ip: "9.9.9.9" },
    });
    // The proposal's origin becomes `plan.source`, so an AI-originated plan
    // arrives at the dialog marked as one (P3).
    expect(draft.source).toBe("user_request");

    expect(screen.getByRole("dialog")).toBeTruthy();
    // The description shown is the AGENT's, which is what the plan carries.
    expect(screen.getByText(/stop all traffic/)).toBeTruthy();
  });

  it("an AI-originated proposal becomes a copilot_draft, not a user request", async () => {
    const agent = fakeAgent();
    function AiHarness() {
      const r = useActionRunner(agent);
      return (
        <div>
          <button type="button" data-testid="propose"
                  onClick={() => r.ui.proposeTool({ tool: "response.block_ip",
                                                    args: {}, proposedBy: "ai" })}>
            p
          </button>
          {r.overlay}
        </div>
      );
    }
    render(<AiHarness />);
    await propose();
    const draft = (agent.plan as ReturnType<typeof vi.fn>).mock.calls[0][0];
    expect(draft.source).toBe("copilot_draft");
  });

  it("never invents a goal", async () => {
    // `plan.goal` is rendered in quotes as the user's own words. A goal this
    // code made up would be quoted and attributed to them.
    const agent = fakeAgent();
    render(<Harness agent={agent} />);
    await propose();
    const draft = (agent.plan as ReturnType<typeof vi.fn>).mock.calls[0][0];
    expect(draft.goal).toBe("");
  });

  it("with no Agent it says so instead of swallowing the click", async () => {
    render(<Harness agent={null} />);
    await propose();
    expect(screen.getByTestId("action-error").textContent).toContain(
      "No Agent is connected",
    );
  });

  it("a denial names the step and the reason", async () => {
    const agent = fakeAgent({
      plan: vi.fn(async () => ({
        ok: false as const,
        denied: {
          step: step({ state: "denied", gate: "denied" }),
          reason: 'profile "read-only" denies network_block',
        },
      })),
    });
    render(<Harness agent={agent} />);
    await propose();

    const denied = screen.getByTestId("action-denied").textContent ?? "";
    expect(denied).toContain("stop all traffic");
    expect(denied).toContain("read-only");
    // No dialog: there is nothing to consent to.
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("a transport failure is reported with the Agent's own code", async () => {
    const agent = fakeAgent({
      plan: vi.fn(async () => {
        throw { code: "NOT_AUTHENTICATED", message: "system.hello must come first" };
      }),
    });
    render(<Harness agent={agent} />);
    await propose();
    const text = screen.getByTestId("action-error").textContent ?? "";
    expect(text).toContain("system.hello must come first");
    expect(text).toContain("NOT_AUTHENTICATED");
  });

  it("a plan that needed no confirmation reports its outcome, not a dialog", async () => {
    // Every gate was `auto`, so the Agent already ran it. Opening a dialog to
    // confirm something that has happened would be a lie about the order of
    // events.
    const agent = fakeAgent({
      plan: vi.fn(async () => ({
        ok: true as const,
        plan: plan({
          state: "completed",
          steps: [step({ gate: "auto", state: "succeeded",
                         description: "mark 1.2.3.4 as fine" })],
        }),
      })),
    });
    render(<Harness agent={agent} />);
    await propose();
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.getByTestId("action-outcome").textContent).toContain(
      "mark 1.2.3.4 as fine",
    );
  });
});

describe("outcomeOf", () => {
  it("a step that succeeded while applying NOTHING is a warning, not a success", () => {
    // The case this whole function exists for. `response.block_ip` computes
    // an nft rule and cannot run it without root, so the step succeeds and
    // the machine is unchanged. "Done" here would be the one answer a user
    // cannot check for themselves.
    const o = outcomeOf(
      plan({
        state: "completed",
        steps: [
          step({
            state: "succeeded",
            result: {
              summary:
                "symbiotd is not running with the privilege to change the firewall",
            },
          }),
        ],
      }),
    );
    expect(o.tone).toBe("warn");
    expect(o.text).toContain("privilege");
  });

  it("a real success says what was done", () => {
    const o = outcomeOf(
      plan({
        state: "completed",
        steps: [step({ state: "succeeded", description: "mark 1.2.3.4 as fine",
                       result: { summary: "marked" } })],
      }),
    );
    expect(o.tone).toBe("ok");
    expect(o.text).toContain("mark 1.2.3.4 as fine");
  });

  it("a failed step reports the Agent's reason, not a generic apology", () => {
    const o = outcomeOf(
      plan({
        state: "failed",
        steps: [
          step({
            state: "failed",
            error: {
              code: "CONFLICT",
              message: "that is the default gateway, and blocking it would cut off \
all network access",
            },
          }),
        ],
      }),
    );
    expect(o.tone).toBe("warn");
    expect(o.text).toContain("default gateway");
  });

  it("a plan where nothing ran says so", () => {
    expect(outcomeOf(plan()).text).toBe("Nothing ran.");
    expect(outcomeOf(plan()).tone).toBe("warn");
  });

  it("several steps are counted rather than listed", () => {
    const o = outcomeOf(
      plan({
        steps: [
          step({ id: "s1", state: "succeeded", result: { summary: "ok" } }),
          step({ id: "s2", state: "succeeded", result: { summary: "ok" } }),
        ],
      }),
    );
    expect(o.text).toBe("Done: 2 steps");
  });
});
