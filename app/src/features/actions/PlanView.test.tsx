// `plan-view` behaviours 1-8, plus the P3 block at the bottom of this file.
//
// Every "it is shown" assertion here has a matching "it is ABSENT when it
// should be". A test that only ever looks for a string passes against a view
// that shows that string unconditionally, which is the same vacuous pass as a
// check that reports success having observed nothing.

import { describe, expect, it, vi } from "vitest";
import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import {
  ADOPT, CANCEL, LivePlanView, NO_PLAN_TEXT, PAUSE, PlanView, RESUME, RETRY,
  REVIEW_HEADING, RUN_NEXT, SKIP,
} from "./PlanView";
import { createActionUI, adoptDraft, NotAProposerError } from "./ActionUI";
import { confirmStep, ConfirmRefusedError } from "./confirm";
import { userGesture, NotAUserGestureError, type UserGesture } from "./gesture";
import {
  AUDIT_FOOTER, CONFIRM_NOTICE, COPILOT_DRAFT, DESTRUCTIVE_TAG,
} from "./format";
import { fakeActionsAgent } from "./testAgent";
import {
  COPILOT, EK, OPERATOR, RULE_ACTOR, dockerCleanupPlan, mkStep, planOf,
  withStepState,
} from "./fixtures";
import type { AgentNames, Plan, Step } from "./types";

const agents = (...names: [string, string][]): AgentNames => ({
  list: () => names.map(([id, name]) => ({ id, name })),
});

const ONE_MACHINE = agents(["7c0e", "ek-laptop"]);
const TWO_MACHINES = agents(["7c0e", "ek-laptop"], ["9f21", "mail-vps"]);

/** Every source file of this feature (not its tests). */
function actionsSourceFiles(dir = __dirname, out: string[] = []): string[] {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) actionsSourceFiles(p, out);
    else if (/\.tsx?$/.test(p) && !/\.test\./.test(p)) out.push(p);
  }
  return out;
}

/**
 * A file's code with comments removed.
 *
 * The scans below look for APIs that must not be USED. Several files in this
 * section discuss those APIs by name in prose — the whole point of the
 * comments is to say why they are forbidden — and a scan that counted prose
 * would be a scan nobody could keep green.
 */
/** The refusal a promise rejected with, or a failure if it resolved. */
async function refusalOf(p: Promise<unknown>): Promise<ConfirmRefusedError> {
  try {
    await p;
  } catch (err) {
    if (err instanceof ConfirmRefusedError) return err;
    throw err;
  }
  throw new Error("expected the confirm to be refused, but it resolved");
}

function codeOf(file: string): string {
  return readFileSync(file, "utf8")
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .replace(/^[^\n]*?\/\/.*$/gm, (line) => line.slice(0, line.indexOf("//")));
}

// ---------------------------------------------------------------------------
describe("propose_and_denials", () => {
  const draft = {
    title: "Free up disk space, safely",
    goal: "clean up docker images older than 30 days",
    source: "user_request" as const,
    steps: [{
      tool: "container_watch.remove_images", args: { ids: ["a"] },
      description: "delete 6 images", technical: "remove_images{…}",
      category: "file_delete" as const,
    }],
  };

  it("submits through AgentClient.plan and opens the plan it got back", async () => {
    const agent = fakeActionsAgent();
    const ui = createActionUI({ agent });
    const result = await ui.propose(draft, EK);

    expect(result.ok).toBe(true);
    expect(agent.calls).toContain("plan");
    // Opened, not merely stored: the view renders it with no further call.
    render(<LivePlanView ui={ui} agent={agent} by={EK} agents={ONE_MACHINE} />);
    expect(screen.getByTestId("plan-goal").textContent).toContain(draft.goal);
    ui.dispose();
  });

  it("shows the denied step and the reason when the whole plan is rejected", async () => {
    const denied: Step = mkStep("s1", {
      description: "block 185.220.101.4 at the firewall",
      category: "firewall_change", gate: "denied", state: "denied",
    });
    const agent = fakeActionsAgent({
      planResult: {
        ok: false,
        denied: { step: denied, reason: "firewall_change is denied by routine-maintenance" },
      },
    });
    const ui = createActionUI({ agent });
    const result = await ui.propose(draft, EK);
    expect(result.ok).toBe(false);
    if (result.ok) throw new Error("expected a denial");

    render(
      <PlanView agent={agent} plan={null} by={EK} denial={result.denied}
                agents={ONE_MACHINE} />,
    );
    // action-schema §6.1: the denied step is NAMED, with the reason.
    expect(screen.getByTestId("denied-step").textContent)
      .toContain("block 185.220.101.4 at the firewall");
    expect(screen.getByTestId("denied-reason").textContent)
      .toContain("denied by routine-maintenance");
    ui.dispose();
  });

  it("does NOT store or open a denied plan, so nothing in it is confirmable", async () => {
    const denied: Step = mkStep("s1", { gate: "denied", state: "denied" });
    const agent = fakeActionsAgent({
      planResult: { ok: false, denied: { step: denied, reason: "denied by profile" } },
    });
    const ui = createActionUI({ agent });
    await ui.propose(draft, EK);

    // The guard against "a denial is just a plan with a flag": the slice is
    // empty, so there is no plan for RUN NEXT STEP to act on.
    expect(ui.state().order).toEqual([]);
    expect(ui.state().openKey).toBeNull();
    render(<LivePlanView ui={ui} agent={agent} by={EK} agents={ONE_MACHINE} />);
    expect(screen.getByText(NO_PLAN_TEXT)).toBeInTheDocument();
    expect(screen.queryByTestId("plan-view")).toBeNull();
    ui.dispose();
  });

  it("shows no denial banner when the plan was accepted", async () => {
    const agent = fakeActionsAgent();
    const ui = createActionUI({ agent });
    await ui.propose(draft, EK);
    render(<LivePlanView ui={ui} agent={agent} by={EK} agents={ONE_MACHINE} />);
    expect(screen.queryByTestId("plan-denied")).toBeNull();
    expect(screen.queryByTestId("denied-step")).toBeNull();
    ui.dispose();
  });

  it("proposeTool submits one step and keeps the caller's own description", async () => {
    const agent = fakeActionsAgent();
    const ui = createActionUI({ agent });
    const result = await ui.proposeTool({
      tool: "firewall.block_ip", args: { ip: "185.220.101.4" },
      description: "block 185.220.101.4", technical: "firewall.block_ip{…}",
      category: "firewall_change",
    }, EK);
    if (!result.ok) throw new Error("expected acceptance");
    expect(result.plan.steps).toHaveLength(1);
    expect(result.plan.steps[0].description).toBe("block 185.220.101.4");
    ui.dispose();
  });
});

// ---------------------------------------------------------------------------
describe("header_content", () => {
  it("quotes the goal and names requester, profile and progress", () => {
    const plan = dockerCleanupPlan();
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK}
                     agents={ONE_MACHINE} />);

    expect(screen.getByTestId("plan-goal").textContent)
      .toBe("“clean up docker images older than 30 days”");
    expect(screen.getByTestId("plan-requester").textContent).toBe("You");
    expect(screen.getByTestId("plan-profile").textContent).toBe("routine-maintenance");
    // s1 has succeeded, so the plan is on step 2 of 4.
    expect(screen.getByTestId("plan-progress").textContent)
      .toBe(`step 2 of 4 · ${CONFIRM_NOTICE}`);
  });

  it("names the model for an AI requester and not for a human one", () => {
    const ai = dockerCleanupPlan({ requested_by: OPERATOR, source: "operator" });
    const { unmount } = render(
      <PlanView agent={fakeActionsAgent({ plan: ai })} plan={ai} by={EK} />,
    );
    expect(screen.getByTestId("plan-requester").textContent)
      .toBe("Operator · anthropic/claude-sonnet-4");
    unmount();

    const mine = dockerCleanupPlan();
    render(<PlanView agent={fakeActionsAgent({ plan: mine })} plan={mine} by={EK} />);
    const line = screen.getByTestId("plan-requester").textContent ?? "";
    expect(line).toBe("You");
    // The guard against a header that always prints a model: it must not.
    expect(line).not.toContain("claude");
    expect(line).not.toContain("/");
  });

  it("names a rule requester by its id", () => {
    const plan = dockerCleanupPlan({ requested_by: RULE_ACTOR, source: "rule" });
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK} />);
    expect(screen.getByTestId("plan-requester").textContent).toBe("Rule docker-hygiene");
  });

  it("counts progress from what has finished, not from the step list length", () => {
    const fresh = planOf([
      mkStep("s1", { state: "pending" }), mkStep("s2", { state: "pending" }),
      mkStep("s3", { state: "pending" }),
    ]);
    const { unmount } = render(
      <PlanView agent={fakeActionsAgent({ plan: fresh })} plan={fresh} by={EK} />,
    );
    expect(screen.getByTestId("plan-progress").textContent).toContain("step 1 of 3");
    unmount();

    const nearly = planOf([
      mkStep("s1", { state: "succeeded" }), mkStep("s2", { state: "succeeded" }),
      mkStep("s3", { state: "awaiting_confirm" }),
    ]);
    render(<PlanView agent={fakeActionsAgent({ plan: nearly })} plan={nearly} by={EK} />);
    expect(screen.getByTestId("plan-progress").textContent).toContain("step 3 of 3");
  });

  it("renders a hostile goal as text, never as markup (P5)", () => {
    const hostile = `<img src=x onerror="alert(1)">`;
    const plan = dockerCleanupPlan({ goal: hostile });
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK} />);
    const el = screen.getByTestId("plan-goal");
    expect(el.textContent).toContain(hostile);
    expect(el.querySelector("img")).toBeNull();
    expect(document.querySelector("img")).toBeNull();
  });
});

// ---------------------------------------------------------------------------
describe("step_rows", () => {
  it("shows index, plain description and state for every step", () => {
    const plan = dockerCleanupPlan();
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK} />);
    const rows = screen.getAllByTestId("step-row");
    expect(rows).toHaveLength(4);
    expect(rows.map((r) => within(r).getByTestId("step-index").textContent))
      .toEqual(["1", "2", "3", "4"]);
    expect(within(rows[1]).getByTestId("step-description").textContent)
      .toBe("delete 6 images — frees 4.2 GB");
    expect(rows.map((r) => r.getAttribute("data-step-state")))
      .toEqual(["succeeded", "awaiting_confirm", "pending", "pending"]);
    expect(rows.map((r) => within(r).getByTestId("step-state").textContent))
      .toEqual(["done", "needs you", "waiting", "waiting"]);
  });

  it("tags ONLY the destructive step", () => {
    const plan = dockerCleanupPlan();
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK} />);
    const tagged = screen.getAllByTestId("step-row")
      .filter((r) => within(r).queryByTestId("step-destructive") !== null);
    expect(tagged).toHaveLength(1);
    expect(tagged[0].getAttribute("data-step-id")).toBe("s2");
    expect(within(tagged[0]).getByTestId("step-destructive").textContent)
      .toBe(DESTRUCTIVE_TAG);
  });

  it("shows the technical line in Pro and hides it in Simple", () => {
    const plan = dockerCleanupPlan();
    const { unmount } = render(
      <PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK} mode="pro" />,
    );
    expect(screen.getAllByTestId("step-technical")[1].textContent)
      .toBe("container_watch.remove_images{ids:[…6 ids…]}");
    unmount();

    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK} mode="simple" />);
    expect(screen.queryAllByTestId("step-technical")).toEqual([]);
  });

  it("renders a hostile step description and technical line as text (P5)", () => {
    const hostile = `<script>alert(1)</script>`;
    const plan = planOf([mkStep("s1", { description: hostile, technical: hostile })]);
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK} mode="pro" />);
    expect(screen.getByTestId("step-description").textContent).toBe(hostile);
    expect(screen.getByTestId("step-technical").textContent).toBe(hostile);
    expect(document.querySelector("script")).toBeNull();
  });

  it("offers retry and skip only on a failed step", async () => {
    const failed = planOf([
      mkStep("s1", {
        state: "failed", error: { code: "MODULE_FAILED", message: "docker socket is gone" },
      }),
      mkStep("s2", { state: "pending" }),
    ], { state: "paused" });
    const agent = fakeActionsAgent({ plan: failed });
    render(<PlanView agent={agent} plan={failed} by={EK} />);

    expect(screen.getByTestId("step-error").textContent)
      .toContain("MODULE_FAILED: docker socket is gone");
    expect(screen.getAllByRole("button", { name: RETRY })).toHaveLength(1);
    expect(screen.getAllByRole("button", { name: SKIP })).toHaveLength(1);

    await userEvent.click(screen.getByRole("button", { name: RETRY }));
    expect(agent.calls).toContain("retryStep");
  });

  it("offers neither retry nor skip when nothing has failed", () => {
    const plan = dockerCleanupPlan();
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK} />);
    expect(screen.queryByRole("button", { name: RETRY })).toBeNull();
    expect(screen.queryByRole("button", { name: SKIP })).toBeNull();
    expect(screen.queryByTestId("step-error")).toBeNull();
  });
});

// ---------------------------------------------------------------------------
describe("controls", () => {
  const safePlan = () =>
    planOf([
      mkStep("s1", { state: "awaiting_confirm", effect: "write" }),
      mkStep("s2", { state: "pending", effect: "write" }),
    ]);

  it("RUN NEXT STEP confirms the next awaiting SAFE step directly", async () => {
    const plan = safePlan();
    const agent = fakeActionsAgent({ plan });
    render(<PlanView agent={agent} plan={plan} by={EK} />);

    await userEvent.click(screen.getByRole("button", { name: RUN_NEXT }));
    await waitFor(() => expect(agent.confirms).toHaveLength(1));
    expect(agent.confirms[0]).toMatchObject({
      planId: plan.id, sel: { step_id: "s1" }, channel: "app",
    });
    expect(agent.confirms[0].by).toEqual(EK);
  });

  it("RUN NEXT STEP opens the dialog instead when the next step is destructive", async () => {
    const plan = dockerCleanupPlan();
    const agent = fakeActionsAgent({ plan });
    render(<PlanView agent={agent} plan={plan} by={EK} />);

    await userEvent.click(screen.getByRole("button", { name: RUN_NEXT }));
    expect(await screen.findByTestId("confirm-dialog")).toBeInTheDocument();
    // The click that opened the dialog must NOT also have confirmed.
    expect(agent.confirms).toEqual([]);
  });

  it("PAUSE, RESUME and CANCEL map to their Agent methods", async () => {
    const plan = safePlan();
    const agent = fakeActionsAgent({ plan });
    const { unmount } = render(<PlanView agent={agent} plan={plan} by={EK} />);
    await userEvent.click(screen.getByRole("button", { name: PAUSE }));
    await waitFor(() => expect(agent.calls).toContain("pause"));
    unmount();

    const paused = { ...safePlan(), state: "paused" as const };
    const agent2 = fakeActionsAgent({ plan: paused });
    const { unmount: u2 } = render(<PlanView agent={agent2} plan={paused} by={EK} />);
    // The same control resumes when the plan is paused, so a paused plan is
    // not a dead end with a greyed-out PAUSE and no way forward.
    await userEvent.click(screen.getByRole("button", { name: RESUME }));
    await waitFor(() => expect(agent2.calls).toContain("resume"));
    expect(agent2.calls).not.toContain("pause");
    u2();

    const agent3 = fakeActionsAgent({ plan: safePlan() });
    render(<PlanView agent={agent3} plan={safePlan()} by={EK} />);
    await userEvent.click(screen.getByRole("button", { name: CANCEL }));
    await waitFor(() => expect(agent3.calls).toContain("cancel"));
  });

  it("disables RUN NEXT STEP when no step is waiting", () => {
    const done = planOf([mkStep("s1", { state: "succeeded" })], { state: "completed" });
    render(<PlanView agent={fakeActionsAgent({ plan: done })} plan={done} by={EK} />);
    expect(screen.getByRole("button", { name: RUN_NEXT })).toBeDisabled();
  });

  it("the audit footer links to the audit viewer", async () => {
    const plan = dockerCleanupPlan();
    const onOpenAudit = vi.fn();
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK}
                     onOpenAudit={onOpenAudit} />);
    await userEvent.click(screen.getByRole("button", { name: AUDIT_FOOTER }));
    expect(onOpenAudit).toHaveBeenCalledTimes(1);
  });
});

// ---------------------------------------------------------------------------
describe("copilot_adopt", () => {
  const draftPlan = () =>
    dockerCleanupPlan({
      source: "copilot_draft", state: "draft", requested_by: COPILOT,
    });

  it("marks a Copilot draft and offers Adopt", async () => {
    const plan = draftPlan();
    const onAdopt = vi.fn();
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK}
                     onAdopt={onAdopt} />);
    expect(screen.getByTestId("copilot-draft").textContent).toContain(COPILOT_DRAFT);
    await userEvent.click(screen.getByRole("button", { name: ADOPT }));
    expect(onAdopt).toHaveBeenCalledWith(plan);
  });

  it("shows no draft badge on a plan the person asked for themselves", () => {
    const plan = dockerCleanupPlan();
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK} />);
    expect(screen.queryByTestId("copilot-draft")).toBeNull();
    expect(screen.queryByRole("button", { name: ADOPT })).toBeNull();
  });

  it("adopting re-submits the plan as the HUMAN, keeping the steps", async () => {
    const plan = draftPlan();
    const agent = fakeActionsAgent({ plan });
    const ui = createActionUI({ agent });
    const result = await adoptDraft(ui, plan, EK);
    if (!result.ok) throw new Error("expected acceptance");

    // D-030: Copilot suggests only. The adopted plan is the person's.
    expect(result.plan.requested_by).toEqual(EK);
    expect(result.plan.source).toBe("user_request");
    expect(result.plan.steps.map((s) => s.description))
      .toEqual(plan.steps.map((s) => s.description));
    // And it is a NEW plan, so the draft's own record of who thought of it
    // survives — erasing that is erasing the only evidence an AI was involved.
    expect(result.plan.id).not.toBe(plan.id);
    ui.dispose();
  });

  it("refuses to adopt on an AI's behalf (P3)", async () => {
    const plan = draftPlan();
    const agent = fakeActionsAgent({ plan });
    const ui = createActionUI({ agent });
    expect(() => adoptDraft(ui, plan, COPILOT)).toThrow(NotAProposerError);
    expect(agent.calls).not.toContain("plan");
    ui.dispose();
  });
});

// ---------------------------------------------------------------------------
describe("plan_review_shown", () => {
  it("shows the second model's review above the steps", () => {
    const plan = dockerCleanupPlan({
      reviewed_by_model: "ollama/qwen2.5:14b",
      review_summary: "Step 2 is irreversible; the image list looks correct.",
    });
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK} />);

    const review = screen.getByTestId("plan-review");
    expect(screen.getByTestId("review-model").textContent)
      .toBe(`${REVIEW_HEADING} ollama/qwen2.5:14b`);
    expect(screen.getByTestId("review-summary").textContent)
      .toContain("Step 2 is irreversible");

    // "above the steps" is the behaviour, so assert the document order.
    const steps = screen.getByTestId("plan-steps");
    expect(review.compareDocumentPosition(steps) & Node.DOCUMENT_POSITION_FOLLOWING)
      .toBeTruthy();
  });

  it("shows nothing when no second model reviewed the plan", () => {
    const plan = dockerCleanupPlan();
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK} />);
    expect(screen.queryByTestId("plan-review")).toBeNull();
    expect(screen.queryByTestId("review-model")).toBeNull();
  });

  it("renders a hostile review summary as text (P5)", () => {
    const hostile = `</p><img src=x onerror="alert(1)">`;
    const plan = dockerCleanupPlan({
      reviewed_by_model: "m", review_summary: hostile,
    });
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK} />);
    expect(screen.getByTestId("review-summary").textContent).toBe(hostile);
    expect(document.querySelector("img")).toBeNull();
  });
});

// ---------------------------------------------------------------------------
describe("completion_report", () => {
  it("shows the report line and the audit footer once the plan completes", () => {
    const plan = dockerCleanupPlan({
      state: "completed", report: "complete — 4.2 GB freed",
      steps: dockerCleanupPlan().steps.map((s) => ({ ...s, state: "succeeded" as const })),
    });
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK} />);
    expect(screen.getByTestId("plan-report").textContent).toBe("complete — 4.2 GB freed");
    expect(screen.getByTestId("plan-footer").textContent).toContain(AUDIT_FOOTER);
  });

  it("shows no report line while the plan is still running", () => {
    const plan = dockerCleanupPlan();
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK} />);
    expect(screen.queryByTestId("plan-report")).toBeNull();
    // The footer is always there — every action is logged whether or not the
    // plan finished, and the link is how someone checks that.
    expect(screen.getByTestId("plan-footer")).toBeInTheDocument();
  });

  it("the report arrives over the live subscription without a re-render by hand", async () => {
    const plan = dockerCleanupPlan();
    const agent = fakeActionsAgent({ plan });
    const ui = createActionUI({ agent });
    await ui.open(plan.id);
    render(<LivePlanView ui={ui} agent={agent} by={EK} />);
    expect(screen.queryByTestId("plan-report")).toBeNull();

    agent.pushPlan({ ...plan, state: "completed", report: "complete — 4.2 GB freed" });
    await waitFor(() =>
      expect(screen.getByTestId("plan-report").textContent).toBe("complete — 4.2 GB freed"),
    );
    ui.dispose();
  });
});

// ---------------------------------------------------------------------------
describe("target_machine_shown", () => {
  it("names the machine when more than one Agent is connected", () => {
    const plan = dockerCleanupPlan({ agent_id: "9f21" });
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK}
                     agents={TWO_MACHINES} />);
    expect(screen.getByTestId("plan-machine").textContent).toBe("on mail-vps");
  });

  it("does NOT name it when only one Agent is connected", () => {
    const plan = dockerCleanupPlan();
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK}
                     agents={ONE_MACHINE} />);
    expect(screen.queryByTestId("plan-machine")).toBeNull();
    expect(screen.getByTestId("plan-header").textContent).not.toContain("ek-laptop");
  });

  it("falls back to the agent id rather than showing the wrong machine", () => {
    // A plan for an Agent this App has no name for must not borrow another
    // machine's name: "on ek-laptop" over work queued for the mail server is
    // how someone confirms a deletion on the wrong computer.
    const plan = dockerCleanupPlan({ agent_id: "unknown-id" });
    render(<PlanView agent={fakeActionsAgent({ plan })} plan={plan} by={EK}
                     agents={TWO_MACHINES} />);
    expect(screen.getByTestId("plan-machine").textContent).toBe("on unknown-id");
  });
});

// ---------------------------------------------------------------------------
// P3: AI PROPOSES, HUMANS CONFIRM.
//
// This section is the confirm. The assertions below are the ones that make
// that structural rather than aspirational: nothing reaches `actions.confirm`
// without a person acting in the UI, and the one module that can reach it is
// the one `confirm-dialogs/tech.md` names.
describe("p3_only_a_person_confirms", () => {
  it("no plan arriving over the wire confirms anything, however it changes", async () => {
    const plan = dockerCleanupPlan();
    const agent = fakeActionsAgent({ plan });
    const ui = createActionUI({ agent });
    await ui.open(plan.id);
    const { unmount } = render(
      <LivePlanView ui={ui} agent={agent} by={EK} agents={ONE_MACHINE} />,
    );

    // Every shape of update an Agent, an AI or a rule could push.
    agent.pushPlan(withStepState(plan, "s2", "awaiting_confirm"));
    agent.pushPlan({ ...plan, state: "paused" });
    agent.pushPlan({ ...plan, requested_by: OPERATOR, source: "operator" });
    agent.pushPlan({ ...plan, state: "running" });
    agent.pushPlan(withStepState(plan, "s2", "pending"));
    // And whatever a timer or a queued microtask might have been waiting for.
    await act(async () => {
      await Promise.resolve();
      await new Promise((r) => setTimeout(r, 0));
    });

    expect(agent.confirms).toEqual([]);
    // The non-vacuity half: one click DOES confirm, so the count above is
    // zero because nothing confirmed, not because confirming never works.
    unmount();
    const safe = planOf([mkStep("s1", { state: "awaiting_confirm", effect: "write" })]);
    const agent2 = fakeActionsAgent({ plan: safe });
    render(<PlanView agent={agent2} plan={safe} by={EK} />);
    await userEvent.click(screen.getByRole("button", { name: RUN_NEXT }));
    await waitFor(() => expect(agent2.confirms).toHaveLength(1));
    ui.dispose();
  });

  it("a confirm without a human gesture is refused, and never reaches the Agent", async () => {
    const plan = dockerCleanupPlan();
    const agent = fakeActionsAgent({ plan });
    const step = plan.steps[1];

    // The path a tool handler or a bridge would take: no gesture at all.
    const refused = await refusalOf(
      confirmStep(agent, {
        plan, step, by: EK, gesture: undefined as unknown as UserGesture,
      }),
    );
    expect(refused.reason).toBe("no_human_gesture");
    expect(agent.confirms).toEqual([]);

    // And a gesture cannot be forged from something that is not a gesture: a
    // postMessage is the realistic hostile path into a webview.
    expect(() => userGesture({ type: "message" })).toThrow(NotAUserGestureError);
    expect(() => userGesture({ type: "load" })).toThrow(NotAUserGestureError);
  });

  it("an AI actor may not confirm, even holding a real gesture (P3)", async () => {
    const plan = dockerCleanupPlan({ requested_by: OPERATOR, source: "operator" });
    const agent = fakeActionsAgent({ plan });
    const refused = await refusalOf(
      confirmStep(agent, {
        plan, step: plan.steps[1], by: OPERATOR,
        gesture: userGesture({ type: "click" }),
      }),
    );
    expect(refused.reason).toBe("not_human");
    expect(agent.confirms).toEqual([]);

    // Non-vacuity: the same call by a person is accepted.
    const ok = await confirmStep(agent, {
      plan, step: plan.steps[1], by: EK, gesture: userGesture({ type: "click" }),
    });
    expect(ok.steps[1].confirmation?.by).toEqual(EK);
  });

  it("only confirm.ts reaches actions.confirm, and only the two views reach it", () => {
    const offenders: string[] = [];
    for (const file of actionsSourceFiles()) {
      const code = codeOf(file);
      const base = file.split("/").pop() ?? file;
      // `agent.confirm(` is the Agent method itself.
      if (/\bagent\s*\.\s*confirm\s*\(/.test(code) && base !== "confirm.ts") {
        offenders.push(`${base} calls agent.confirm`);
      }
      // `confirmStep` / `confirmAllRemainingSafe` are the gated entry points.
      if (/\bconfirm(Step|AllRemainingSafe)\s*\(/.test(code) &&
          !["confirm.ts", "ConfirmDialog.tsx", "PlanView.tsx"].includes(base)) {
        offenders.push(`${base} calls the confirm gate`);
      }
    }
    expect(offenders).toEqual([]);

    // The guard against a scan that passes because it found nothing: the
    // files that SHOULD contain these calls do.
    const byName = new Map(actionsSourceFiles().map((f) => [f.split("/").pop(), f]));
    expect(codeOf(byName.get("confirm.ts")!)).toMatch(/agent\s*\.\s*confirm\s*\(/);
    expect(codeOf(byName.get("ConfirmDialog.tsx")!)).toMatch(/confirmStep\s*\(/);
    expect(codeOf(byName.get("PlanView.tsx")!)).toMatch(/confirmStep\s*\(/);
  });

  it("the barrel does not export the confirm path to other sections", () => {
    const barrel = readFileSync(join(__dirname, "index.tsx"), "utf8");
    const exported = barrel
      .replace(/\/\*[\s\S]*?\*\//g, "")
      .replace(/^[^\n]*?\/\/.*$/gm, (l) => l.slice(0, l.indexOf("//")));
    for (const name of ["confirmStep", "confirmAllRemainingSafe", "userGesture"]) {
      expect(exported).not.toContain(name);
    }
    // Non-vacuity: the barrel is not empty and does export what it promises.
    expect(exported).toContain("createActionUI");
    expect(exported).toContain("PlanView");
  });

  it("no file in this feature reaches for innerHTML in any form (P5)", () => {
    // The code half of P5. React escapes text children, so the only way to
    // lose the property is to opt out of it — which is what these APIs are.
    const offenders: string[] = [];
    for (const file of actionsSourceFiles()) {
      const code = codeOf(file);
      for (const bad of ["dangerouslySetInnerHTML", "innerHTML", "outerHTML",
                         "insertAdjacentHTML", "document.write", "eval("]) {
        if (code.includes(bad)) offenders.push(`${file}: ${bad}`);
      }
    }
    expect(offenders).toEqual([]);
  });

  it("stripping comments did not strip the code with them", () => {
    // Without this, every scan above would pass on an empty string.
    const dialog = join(__dirname, "ConfirmDialog.tsx");
    const code = codeOf(dialog);
    expect(code).toContain("ConfirmDialog");
    expect(code).toContain("confirmStep");
    expect(code.length).toBeGreaterThan(2000);

    // And it does remove prose: `Provenance.tsx`'s header names the very API
    // the scan above forbids, and the scan has to not see it.
    const prov = join(__dirname, "Provenance.tsx");
    expect(readFileSync(prov, "utf8")).toContain("dangerouslySetInnerHTML");
    expect(codeOf(prov)).not.toContain("dangerouslySetInnerHTML");
    expect(codeOf(prov)).toContain("Provenance");
  });
});

// A type-level reminder that `Plan` is what the view consumes; if the contract
// type changes shape, this file stops compiling rather than silently drifting.
const _planShape: Plan = dockerCleanupPlan();
void _planShape;
