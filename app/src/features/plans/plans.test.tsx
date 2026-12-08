// Plans — where "AI proposes, a human decides" becomes visible.

import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { PlansView, nextWaiting, proposedBy, statusOf } from "./PlansView";
import type { Plan, Step } from "../actions/types";

function step(over: Partial<Step> & { id: string }): Step {
  return {
    index: 1, tool: "response.block_ip", args: {}, description: "stop traffic",
    technical: "response.block_ip {}", category: "network_block",
    effect: "destructive", reversible: true, gate: "confirm",
    state: "awaiting_confirm", ...over,
  } as Step;
}

function plan(over: Partial<Plan> = {}): Plan {
  return {
    id: "plan-1", title: "Block it", goal: "", created: "2026-10-15T09:00:00Z",
    requested_by: { type: "operator", id: "operator:llama", display: "Operator", model: "llama-3.1-8b" },
    source: "copilot_draft", profile: "routine-maintenance", state: "proposed",
    agent_id: "a", steps: [step({ id: "s1" })], ...over,
  } as Plan;
}

describe("statusOf", () => {
  it("is derived, and names the worst thing that is true", () => {
    expect(statusOf(plan()).label).toBe("Awaiting you");
    expect(statusOf(plan({ steps: [step({ id: "s1", state: "failed" })] })).label)
      .toBe("Failed step");
    expect(statusOf(plan({ steps: [step({ id: "s1", state: "denied" })] })).label)
      .toBe("Denied");
    expect(statusOf(plan({ state: "cancelled" })).label).toBe("Cancelled");
    expect(statusOf(plan({ state: "completed", steps: [step({ id: "s1", state: "succeeded" })] })).label)
      .toBe("Done");
  });

  it("a failed step outranks a waiting one", () => {
    // Both are true at once on a paused plan; the failure is the one the user
    // has to deal with first.
    const p = plan({
      steps: [step({ id: "s1", state: "failed" }), step({ id: "s2" })],
    });
    expect(statusOf(p).label).toBe("Failed step");
  });
});

describe("proposedBy", () => {
  it("says AI FIRST and names the model", () => {
    // P3 turns on a person knowing which it is before they agree to anything.
    expect(proposedBy(plan())).toBe("AI proposed this · Operator · llama-3.1-8b");
  });

  it("a human's own plan is not dressed up as one", () => {
    const p = plan({
      requested_by: { type: "human", id: "human:ek", display: "ek" },
    });
    expect(proposedBy(p)).toBe("You asked for this · ek");
  });
});

describe("nextWaiting", () => {
  it("is the FIRST step awaiting a human, not any later one", () => {
    const p = plan({
      steps: [
        step({ id: "s1", state: "succeeded" }),
        step({ id: "s2" }),
        step({ id: "s3" }),
      ],
    });
    expect(nextWaiting(p)?.id).toBe("s2");
    expect(nextWaiting(plan({ steps: [step({ id: "s1", state: "succeeded" })] }))).toBeNull();
  });
});

describe("PlansView", () => {
  it("lists the plans with their status, and shows the first in detail", () => {
    render(<PlansView plans={[plan(), plan({ id: "plan-2", title: "Other" })]}
                      selectedId={null} onSelect={vi.fn()} />);
    expect(screen.getByTestId("plan-plan-1")).toBeInTheDocument();
    expect(screen.getByTestId("plan-plan-2")).toBeInTheDocument();
    expect(screen.getAllByText("Awaiting you").length).toBeGreaterThan(0);
    expect(screen.getByTestId("plan-detail")).toBeInTheDocument();
  });

  it("marks a destructive step as destructive", () => {
    render(<PlansView plans={[plan()]} selectedId="plan-1" onSelect={vi.fn()} />);
    expect(screen.getByText("DESTRUCTIVE")).toBeInTheDocument();
  });

  it("shows the exact command, which is what the user is agreeing to", () => {
    render(<PlansView plans={[plan()]} selectedId="plan-1" onSelect={vi.fn()} />);
    expect(screen.getByText(/response\.block_ip/)).toBeInTheDocument();
  });

  it("offers Run next step ONLY when a step is waiting and a write path exists", async () => {
    const onRunNext = vi.fn();
    const { rerender } = render(
      <PlansView plans={[plan()]} selectedId="plan-1" onSelect={vi.fn()} onRunNext={onRunNext} />,
    );
    await userEvent.click(screen.getByTestId("run-next"));
    expect(onRunNext).toHaveBeenCalledWith(expect.objectContaining({ id: "plan-1" }),
                                           expect.objectContaining({ id: "s1" }));

    // Nothing waiting: no button, rather than one that does nothing.
    rerender(
      <PlansView
        plans={[plan({ steps: [step({ id: "s1", state: "succeeded" })] })]}
        selectedId="plan-1" onSelect={vi.fn()} onRunNext={onRunNext}
      />,
    );
    expect(screen.queryByTestId("run-next")).toBeNull();

    // No write path connected: no button either. A control that cannot do
    // what it says is worse than its absence.
    rerender(<PlansView plans={[plan()]} selectedId="plan-1" onSelect={vi.fn()} />);
    expect(screen.queryByTestId("run-next")).toBeNull();
  });

  it("a failed step shows the Agent's own reason", () => {
    render(
      <PlansView
        plans={[plan({
          steps: [step({ id: "s1", state: "failed",
                         error: { code: "CONFLICT", message: "that is the default gateway" } })],
        })]}
        selectedId="plan-1" onSelect={vi.fn()}
      />,
    );
    expect(screen.getByText(/CONFLICT: that is the default gateway/)).toBeInTheDocument();
  });

  it("says every action is logged, and where it is up to", () => {
    render(
      <PlansView
        plans={[plan({ steps: [step({ id: "s1", state: "succeeded" }), step({ id: "s2" })] })]}
        selectedId="plan-1" onSelect={vi.fn()}
      />,
    );
    expect(screen.getByText(/Step 2 of 2 · every action is logged to the audit log/))
      .toBeInTheDocument();
  });

  it("reports a read failure instead of claiming nothing is outstanding", () => {
    render(<PlansView plans={[]} selectedId={null} onSelect={vi.fn()}
                      error="No Agent is connected." />);
    expect(screen.getByTestId("plans-error").textContent).toContain("No Agent");
  });

  it("with no plans and no error, says so plainly", () => {
    render(<PlansView plans={[]} selectedId={null} onSelect={vi.fn()} />);
    expect(screen.getByTestId("empty-rows").textContent).toBe("No plans yet.");
  });
});
