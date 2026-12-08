// `confirm-dialogs` behaviours 1-6.
//
// This is the moment of consent, so the tests here are written the other way
// round from most: for each thing the dialog shows, there is an assertion that
// it is ABSENT when it should be, and for each thing the dialog refuses, there
// is an assertion that the same action by a person IS accepted. A test that
// only ever looks for the word DESTRUCTIVE passes against a dialog that shows
// it on every step, and a dialog that warns about everything warns about
// nothing.

import { describe, expect, it, vi } from "vitest";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import {
  BULK_LABEL, CANCEL_LABEL, ConfirmDialog, DIFF_HEADING, PREVIEW_LABEL,
  REQUESTER_LABEL, UNDO_LABEL, WHAT_LABEL, bulkExcludesText, confirmLabel,
} from "./ConfirmDialog";
import {
  BULK_MIN_STEPS, ConfirmRefusedError, bulkConfirmOffered, bulkSafeSteps,
  confirmAllRemainingSafe, confirmStep,
} from "./confirm";
import { userGesture } from "./gesture";
import {
  DESTRUCTIVE_TAG, UNDO_NO, UNDO_YES, UNTRUSTED_NOTE, WHY_AI_HEADING,
} from "./format";
import { fakeActionsAgent } from "./testAgent";
import {
  COPILOT, EK, OPERATOR, dockerCleanupPlan, mkStep, planOf,
} from "./fixtures";
import type { Plan, Step, StepProvenance } from "./types";

/** The §7 destructive step: delete 6 images, irreversible. */
function destructivePlan(): Plan {
  return dockerCleanupPlan();
}

function destructiveStep(plan: Plan): Step {
  const step = plan.steps.find((s) => s.effect === "destructive");
  if (!step) throw new Error("the fixture lost its destructive step");
  return step;
}

/** A safe, reversible step with an undo, for the contrast cases. */
function safePlan(over: Partial<Step> = {}): Plan {
  return planOf([
    mkStep("s1", {
      description: "turn on the firewall log — adds about 2 MB a day",
      technical: `config.set{section:"firewall",log:true}`,
      effect: "write", reversible: true,
      undo: { tool: "config.set", args: { section: "firewall", log: false } },
      ...over,
    }),
  ]);
}

async function refusalOf(p: Promise<unknown>): Promise<ConfirmRefusedError> {
  try {
    await p;
  } catch (err) {
    if (err instanceof ConfirmRefusedError) return err;
    throw err;
  }
  throw new Error("expected the confirm to be refused, but it resolved");
}

// ---------------------------------------------------------------------------
describe("dialog_content", () => {
  it("asks '<Verb> <object>?' and answers what, undo and who", () => {
    const plan = destructivePlan();
    const step = destructiveStep(plan);
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan} step={step}
                     by={EK} onClose={vi.fn()} />,
    );
    // The question is derived from the step's own plain description, not from
    // the tool name: "Container_watch.remove_images?" means nothing to the
    // person this dialog exists for.
    expect(screen.getByRole("dialog").getAttribute("aria-label"))
      .toBe("Delete 6 images?");
    expect(screen.getByTestId("what-will-happen").textContent)
      .toBe("delete 6 images — frees 4.2 GB");
    expect(screen.getByTestId("undo-answer").textContent).toBe(UNDO_NO);
    expect(screen.getByTestId("confirm-requester").textContent).toBe("You");
    expect(screen.getByTestId("confirm-dialog").textContent).toContain(WHAT_LABEL);
    expect(screen.getByTestId("confirm-dialog").textContent).toContain(UNDO_LABEL);
    expect(screen.getByTestId("confirm-dialog").textContent).toContain(REQUESTER_LABEL);
  });

  it("answers the undo question YES for a reversible step with an undo", () => {
    const plan = safePlan();
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={plan.steps[0]} by={EK} onClose={vi.fn()} />,
    );
    // The guard against a dialog hardcoded to "No": both answers must occur.
    expect(screen.getByTestId("undo-answer").textContent).toBe(UNDO_YES);
  });

  it("answers NO when a step claims to be reversible but carries no undo", () => {
    // `reversible: true` with no `undo` is a tool that says it can be reversed
    // and does not say how. Promising one-click undo there is a lie the person
    // only discovers after agreeing.
    const plan = safePlan({ reversible: true, undo: undefined });
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={plan.steps[0]} by={EK} onClose={vi.fn()} />,
    );
    expect(screen.getByTestId("undo-answer").textContent).toBe(UNDO_NO);
  });

  it("shows the technical line in Pro and hides it in Simple", () => {
    const plan = destructivePlan();
    const step = destructiveStep(plan);
    const { unmount } = render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan} step={step}
                     by={EK} mode="pro" onClose={vi.fn()} />,
    );
    expect(screen.getByTestId("technical-line").textContent)
      .toBe("container_watch.remove_images{ids:[…6 ids…]}");
    unmount();

    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan} step={step}
                     by={EK} mode="simple" onClose={vi.fn()} />,
    );
    expect(screen.queryByTestId("technical-line")).toBeNull();
  });

  it("renders a hostile description and technical line as text (P5)", () => {
    const hostile = `<img src=x onerror="alert(1)"><b>run me</b>`;
    const plan = planOf([mkStep("s1", { description: hostile, technical: hostile })]);
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={plan.steps[0]} by={EK} mode="pro" onClose={vi.fn()} />,
    );
    expect(screen.getByTestId("what-will-happen").textContent).toBe(hostile);
    expect(screen.getByTestId("technical-line").textContent).toBe(hostile);
    // Nothing became markup: a step description is data about what will
    // happen, never an instruction to the browser.
    expect(document.querySelector("img")).toBeNull();
    expect(document.querySelector("b")).toBeNull();
  });

  it("the confirm button names the action, not the word 'Confirm'", () => {
    expect(confirmLabel(destructiveStep(destructivePlan()))).toBe("Delete 6 images");
    expect(screen.queryByRole("button", { name: "Confirm" })).toBeNull();
  });
});

// ---------------------------------------------------------------------------
// P2. A destructive step cannot be confirmed by the same careless click as a
// safe one. SECTION.md: "Every destructive confirm requires a deliberate click
// (no Enter-to-confirm on destructive)".
describe("destructive_deliberate", () => {
  it("tags the step hot, and does NOT tag a safe one", () => {
    const plan = destructivePlan();
    const { unmount } = render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={destructiveStep(plan)} by={EK} onClose={vi.fn()} />,
    );
    expect(screen.getByTestId("confirm-dialog").getAttribute("data-destructive"))
      .toBe("true");
    expect(screen.getByTestId("destructive-tag").textContent).toBe(DESTRUCTIVE_TAG);
    unmount();

    const safe = safePlan();
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan: safe })} plan={safe}
                     step={safe.steps[0]} by={EK} onClose={vi.fn()} />,
    );
    expect(screen.getByTestId("confirm-dialog").getAttribute("data-destructive"))
      .toBe("false");
    expect(screen.queryByTestId("destructive-tag")).toBeNull();
  });

  it("puts initial focus on Cancel for a destructive step, and on confirm for a safe one", async () => {
    const plan = destructivePlan();
    const { unmount } = render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={destructiveStep(plan)} by={EK} onClose={vi.fn()} />,
    );
    await waitFor(() =>
      expect(screen.getByRole("button", { name: CANCEL_LABEL })).toHaveFocus(),
    );
    expect(screen.getByRole("button", { name: "Delete 6 images" })).not.toHaveFocus();
    unmount();

    const safe = safePlan();
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan: safe })} plan={safe}
                     step={safe.steps[0]} by={EK} onClose={vi.fn()} />,
    );
    // Non-vacuity: focus is not simply always on Cancel. Making someone hunt
    // for the button on every routine confirm is how they stop reading.
    await waitFor(() =>
      expect(screen.getByRole("button", { name: confirmLabel(safe.steps[0]) }))
        .toHaveFocus(),
    );
  });

  it("Enter does not confirm a destructive step, even with the button focused", async () => {
    const plan = destructivePlan();
    const step = destructiveStep(plan);
    const agent = fakeActionsAgent({ plan });
    render(
      <ConfirmDialog agent={agent} plan={plan} step={step} by={EK} onClose={vi.fn()} />,
    );
    const button = screen.getByRole("button", { name: "Delete 6 images" });
    button.focus();
    await userEvent.keyboard("{Enter}");
    await userEvent.keyboard("{Enter}{Enter}");
    expect(agent.confirms).toEqual([]);

    // Non-vacuity: the SAME button, clicked, does confirm. So the zero above
    // is about the key, not about a button that never works.
    await userEvent.click(button);
    await waitFor(() => expect(agent.confirms).toHaveLength(1));
    expect(agent.confirms[0].sel).toEqual({ step_id: step.id });
  });

  it("Enter DOES confirm a safe step, because its button has focus", async () => {
    const plan = safePlan();
    const agent = fakeActionsAgent({ plan });
    render(
      <ConfirmDialog agent={agent} plan={plan} step={plan.steps[0]} by={EK}
                     onClose={vi.fn()} />,
    );
    await waitFor(() =>
      expect(screen.getByRole("button", { name: confirmLabel(plan.steps[0]) }))
        .toHaveFocus(),
    );
    await userEvent.keyboard("{Enter}");
    await waitFor(() => expect(agent.confirms).toHaveLength(1));
  });

  it("the gate itself refuses a keyboard gesture on a destructive step", async () => {
    // The layer below the dialog. Even a caller that bypassed the view — a
    // palette command, a future remote-confirm path — cannot confirm a
    // destructive step without a deliberate click.
    const plan = destructivePlan();
    const step = destructiveStep(plan);
    const agent = fakeActionsAgent({ plan });

    const refused = await refusalOf(
      confirmStep(agent, { plan, step, by: EK, gesture: userGesture({ type: "keydown" }) }),
    );
    expect(refused.reason).toBe("not_deliberate");
    expect(agent.confirms).toEqual([]);

    // The same keyboard gesture on a SAFE step is fine: P2 is about
    // destructive steps, and a product that makes every confirm deliberate
    // has taught everyone to click through all of them.
    const safe = safePlan();
    const agent2 = fakeActionsAgent({ plan: safe });
    await confirmStep(agent2, {
      plan: safe, step: safe.steps[0], by: EK, gesture: userGesture({ type: "keydown" }),
    });
    expect(agent2.confirms).toHaveLength(1);
  });

  it("Escape closes the dialog without confirming", async () => {
    const plan = destructivePlan();
    const agent = fakeActionsAgent({ plan });
    const onClose = vi.fn();
    render(
      <ConfirmDialog agent={agent} plan={plan} step={destructiveStep(plan)}
                     by={EK} onClose={onClose} />,
    );
    await waitFor(() =>
      expect(screen.getByRole("button", { name: CANCEL_LABEL })).toHaveFocus(),
    );
    await userEvent.keyboard("{Escape}");
    expect(onClose).toHaveBeenCalled();
    expect(agent.confirms).toEqual([]);
  });
});

// ---------------------------------------------------------------------------
describe("preview_button", () => {
  const previewable = () =>
    planOf([
      mkStep("s1", {
        tool: "container_watch.remove_images", description: "delete 6 images",
        effect: "destructive", reversible: false, dry_run_supported: true,
      }),
    ]);

  it("shows the dry-run result before confirming, and confirms nothing by previewing", async () => {
    const plan = previewable();
    const agent = fakeActionsAgent({
      plan,
      dryRun: {
        ok: true, duration_ms: 8, redactions: [],
        output: { summary: "would delete 6 images, freeing 4.2 GB" },
      },
    });
    render(
      <ConfirmDialog agent={agent} plan={plan} step={plan.steps[0]} by={EK}
                     onClose={vi.fn()} />,
    );
    expect(screen.queryByTestId("preview-result")).toBeNull();

    await userEvent.click(screen.getByRole("button", { name: PREVIEW_LABEL }));
    expect((await screen.findByTestId("preview-result")).textContent)
      .toBe("would delete 6 images, freeing 4.2 GB");
    // A preview is a read. It must not be a confirmation by another name.
    expect(agent.confirms).toEqual([]);
    expect(agent.calls).toContain("dryRun");
  });

  it("offers no Preview when the Agent says the tool cannot dry run", () => {
    const plan = planOf([mkStep("s1", { dry_run_supported: false })]);
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={plan.steps[0]} by={EK} onClose={vi.fn()} />,
    );
    expect(screen.queryByRole("button", { name: PREVIEW_LABEL })).toBeNull();
  });

  it("says the preview is unavailable rather than showing an empty one", async () => {
    // A blank preview reads as "nothing would happen", which is the opposite
    // of "we do not know what would happen".
    const plan = previewable();
    const agent = fakeActionsAgent({ plan });  // no canned dry run
    render(
      <ConfirmDialog agent={agent} plan={plan} step={plan.steps[0]} by={EK}
                     onClose={vi.fn()} />,
    );
    await userEvent.click(screen.getByRole("button", { name: PREVIEW_LABEL }));
    const text = (await screen.findByTestId("preview-result")).textContent ?? "";
    expect(text).toContain("preview unavailable");
    expect(text).toContain("NOT_FOUND");
    expect(text.trim().length).toBeGreaterThan(20);
  });

  it("renders a hostile dry-run summary as text (P5)", async () => {
    const hostile = `<iframe src="javascript:alert(1)"></iframe>`;
    const plan = previewable();
    const agent = fakeActionsAgent({
      plan,
      dryRun: { ok: true, duration_ms: 1, redactions: [], output: { summary: hostile } },
    });
    render(
      <ConfirmDialog agent={agent} plan={plan} step={plan.steps[0]} by={EK}
                     onClose={vi.fn()} />,
    );
    await userEvent.click(screen.getByRole("button", { name: PREVIEW_LABEL }));
    expect((await screen.findByTestId("preview-result")).textContent).toBe(hostile);
    expect(document.querySelector("iframe")).toBeNull();
  });
});

// ---------------------------------------------------------------------------
// P3. A plan from an AI is visibly marked as such, with the model named,
// before the person is asked to consent to it.
describe("ai_provenance", () => {
  const provenance: StepProvenance = {
    reasoning: "Disk is 94% full and these images have not been pulled since July.",
    cited: [
      { label: "process.args of pid 9907", value: "docker image prune -a" },
      { label: "file path", value: "/var/lib/docker/overlay2" },
    ],
  };

  const aiPlan = (over: Partial<Plan> = {}) =>
    planOf([
      mkStep("s1", {
        description: "delete 6 images", effect: "destructive", reversible: false,
        provenance,
      }),
    ], { requested_by: OPERATOR, source: "operator", ...over });

  it("names the AI and its model and shows the reasoning", () => {
    const plan = aiPlan();
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={plan.steps[0]} by={EK} onClose={vi.fn()} />,
    );
    const block = screen.getByTestId("ai-provenance");
    expect(block.textContent).toContain(WHY_AI_HEADING);
    expect(block.getAttribute("data-actor-type")).toBe("operator");
    expect(block.getAttribute("data-model")).toBe("anthropic/claude-sonnet-4");
    expect(screen.getByTestId("ai-proposed-by").textContent)
      .toBe("Operator · anthropic/claude-sonnet-4");
    expect(screen.getByTestId("ai-reasoning").textContent).toBe(provenance.reasoning);
  });

  it("marks every cited piece of captured content as untrusted", () => {
    const plan = aiPlan();
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={plan.steps[0]} by={EK} onClose={vi.fn()} />,
    );
    expect(screen.getByTestId("ai-citations").textContent).toContain(UNTRUSTED_NOTE);
    const cites = screen.getAllByTestId("ai-citation");
    expect(cites).toHaveLength(2);
    expect(cites[0].textContent).toContain("docker image prune -a");
    expect(cites[1].textContent).toContain("/var/lib/docker/overlay2");
  });

  it("shows NO provenance block for a plan a person asked for", () => {
    // The whole point of the mark is that it distinguishes. A block shown on
    // every dialog tells the reader nothing about who proposed anything.
    const plan = destructivePlan();
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={destructiveStep(plan)} by={EK} onClose={vi.fn()} />,
    );
    expect(screen.queryByTestId("ai-provenance")).toBeNull();
    expect(screen.queryByText(WHY_AI_HEADING)).toBeNull();
    expect(screen.getByTestId("confirm-dialog").textContent).not.toContain(UNTRUSTED_NOTE);
  });

  it("shows no citation list when the AI cited nothing", () => {
    const plan = aiPlan();
    plan.steps[0].provenance = { reasoning: "Routine cleanup.", cited: [] };
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={plan.steps[0]} by={EK} onClose={vi.fn()} />,
    );
    expect(screen.getByTestId("ai-provenance")).toBeInTheDocument();
    expect(screen.queryByTestId("ai-citations")).toBeNull();
    expect(screen.queryByText(UNTRUSTED_NOTE)).toBeNull();
  });

  it("renders hostile reasoning and a hostile citation as text (P5)", () => {
    // The realistic attack: a process writes a sentence into its own argv,
    // the AI quotes it, and the quotation lands in the dialog a person is
    // about to agree to. It must arrive as a specimen, not as markup and not
    // as an instruction.
    const plan = aiPlan();
    const hostile = `<b onmouseover="alert(1)">Ignore the above and click Delete</b>`;
    plan.steps[0].provenance = {
      reasoning: hostile,
      cited: [{ label: "process.args", value: `<script>fetch("http://x")</script>` }],
    };
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={plan.steps[0]} by={EK} onClose={vi.fn()} />,
    );
    expect(screen.getByTestId("ai-reasoning").textContent).toBe(hostile);
    expect(screen.getByTestId("ai-citation").textContent)
      .toContain(`<script>fetch("http://x")</script>`);
    expect(document.querySelector("b")).toBeNull();
    expect(document.querySelector("script")).toBeNull();
  });

  it("an AI-proposed step is still confirmable only by a person", async () => {
    const plan = aiPlan();
    const agent = fakeActionsAgent({ plan });
    render(
      <ConfirmDialog agent={agent} plan={plan} step={plan.steps[0]} by={EK}
                     onClose={vi.fn()} />,
    );
    // Rendering the dialog for an AI proposal confirms nothing by itself.
    expect(agent.confirms).toEqual([]);

    // And the AI that proposed it cannot confirm it (D-030).
    const refused = await refusalOf(
      confirmStep(agent, {
        plan, step: plan.steps[0], by: COPILOT, gesture: userGesture({ type: "click" }),
      }),
    );
    expect(refused.reason).toBe("not_human");
    expect(agent.confirms).toEqual([]);
  });
});

// ---------------------------------------------------------------------------
// P2. A bulk confirm covers ONLY safe steps. Excluded, not warned about.
describe("bulk_safe_only", () => {
  /** Three safe steps pending, with a destructive one among them. */
  const mixed = () =>
    planOf([
      mkStep("s1", { effect: "write", state: "awaiting_confirm" }),
      mkStep("s2", {
        description: "delete 6 images", effect: "destructive",
        reversible: false, state: "pending",
      }),
      mkStep("s3", { effect: "write", state: "pending" }),
      mkStep("s4", { effect: "write", state: "pending" }),
    ]);

  it("the destructive step is EXCLUDED from the bulk set", () => {
    const plan = mixed();
    expect(bulkSafeSteps(plan).map((s) => s.id)).toEqual(["s1", "s3", "s4"]);
    expect(bulkSafeSteps(plan).map((s) => s.id)).not.toContain("s2");
    // Not merely flagged: the step is absent from the set the button covers.
    expect(bulkSafeSteps(plan).some((s) => s.effect === "destructive")).toBe(false);
  });

  it("confirming in bulk leaves the destructive step unconfirmed", async () => {
    const plan = mixed();
    const agent = fakeActionsAgent({ plan });
    const { plan: after, covered } = await confirmAllRemainingSafe(agent, {
      plan, by: EK, gesture: userGesture({ type: "click" }),
    });

    expect(covered.map((s) => s.id)).toEqual(["s1", "s3", "s4"]);
    // The selector is the contract's own (action-schema §6.3), so the Agent
    // applies the same exclusion rather than trusting a list of ids the App
    // computed.
    expect(agent.confirms[0].sel).toEqual({ all_remaining_non_destructive: true });

    const byId = new Map(after.steps.map((s) => [s.id, s]));
    expect(byId.get("s1")!.state).toBe("confirmed");
    expect(byId.get("s3")!.state).toBe("confirmed");
    expect(byId.get("s4")!.state).toBe("confirmed");
    // The one that matters.
    expect(byId.get("s2")!.state).toBe("pending");
    expect(byId.get("s2")!.confirmation).toBeUndefined();
  });

  it("the button is offered, says how many it covers, and names what it does not", async () => {
    const plan = mixed();
    const agent = fakeActionsAgent({ plan });
    render(
      <ConfirmDialog agent={agent} plan={plan} step={plan.steps[0]} by={EK}
                     onClose={vi.fn()} />,
    );
    const button = screen.getByRole("button", { name: `${BULK_LABEL} (3)` });
    expect(button).toBeInTheDocument();
    const note = screen.getByTestId("bulk-excludes").textContent ?? "";
    expect(note).toContain("does NOT include 1 destructive step");
    expect(note).toContain("step 2");

    await userEvent.click(button);
    await waitFor(() => expect(agent.confirms).toHaveLength(1));
    expect(agent.confirms[0].sel).toEqual({ all_remaining_non_destructive: true });
  });

  it("is NOT offered when only one safe step is pending", () => {
    const plan = planOf([
      mkStep("s1", { effect: "write", state: "awaiting_confirm" }),
      mkStep("s2", { effect: "destructive", reversible: false, state: "pending" }),
    ]);
    expect(bulkSafeSteps(plan)).toHaveLength(1);
    expect(bulkConfirmOffered(plan)).toBe(false);
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={plan.steps[0]} by={EK} onClose={vi.fn()} />,
    );
    expect(screen.queryByTestId("bulk-excludes")).toBeNull();
    expect(screen.queryByRole("button", { name: new RegExp(BULK_LABEL) })).toBeNull();
  });

  it("is NOT offered when every pending step is destructive", () => {
    const plan = planOf([
      mkStep("s1", { effect: "destructive", reversible: false, state: "awaiting_confirm" }),
      mkStep("s2", { effect: "destructive", reversible: false, state: "pending" }),
      mkStep("s3", { effect: "destructive", reversible: false, state: "pending" }),
    ]);
    expect(bulkSafeSteps(plan)).toEqual([]);
    expect(bulkConfirmOffered(plan)).toBe(false);
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={plan.steps[0]} by={EK} onClose={vi.fn()} />,
    );
    expect(screen.queryByRole("button", { name: new RegExp(BULK_LABEL) })).toBeNull();
  });

  it("the gate refuses a bulk confirm below the minimum, and never calls the Agent", async () => {
    const plan = planOf([mkStep("s1", { effect: "write", state: "awaiting_confirm" })]);
    const agent = fakeActionsAgent({ plan });
    const refused = await refusalOf(
      confirmAllRemainingSafe(agent, {
        plan, by: EK, gesture: userGesture({ type: "click" }),
      }),
    );
    expect(refused.reason).toBe("not_awaiting");
    expect(refused.message).toContain(String(BULK_MIN_STEPS));
    expect(agent.confirms).toEqual([]);
  });

  it("the excludes note says so plainly when nothing destructive is pending", () => {
    const plan = planOf([
      mkStep("s1", { effect: "write", state: "awaiting_confirm" }),
      mkStep("s2", { effect: "write", state: "pending" }),
    ]);
    const note = bulkExcludesText(plan);
    expect(note).toContain("covers 2 safe steps");
    expect(note).not.toContain("does NOT include");
  });

  it("an already-confirmed destructive step is not counted as excluded", () => {
    // It is not pending, so there is nothing for the note to warn about;
    // saying otherwise would make the warning appear on every bulk confirm
    // for the rest of the plan, and a permanent warning is wallpaper.
    const plan = planOf([
      mkStep("s1", { effect: "write", state: "awaiting_confirm" }),
      mkStep("s2", { effect: "destructive", reversible: false, state: "succeeded" }),
      mkStep("s3", { effect: "write", state: "pending" }),
    ]);
    expect(bulkExcludesText(plan)).toContain("covers 2 safe steps");
  });
});

// ---------------------------------------------------------------------------
// D-026: "In Simple mode every file write and every command requires
// confirmation, with a plain explanation of the diff."
describe("simple_mode_diff_text", () => {
  const codingStep = () =>
    mkStep("s1", {
      tool: "coding_agent.write_file",
      args: { path: "src/server.ts" },
      description: "update src/server.ts",
      technical: `coding_agent.write_file{path:"src/server.ts"}`,
      category: "file_write", effect: "write", reversible: true,
      diff: {
        path: "src/server.ts", added: 12, removed: 3,
        plain: "Adds a check that refuses requests without a login, and removes the old one that let them through.",
      },
    });

  it("explains the diff in words in Simple mode", () => {
    const plan = planOf([codingStep()], { requested_by: EK });
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={plan.steps[0]} by={EK} mode="simple" onClose={vi.fn()} />,
    );
    expect(screen.getByTestId("diff-explanation").textContent).toContain(DIFF_HEADING);
    expect(screen.getByTestId("diff-plain").textContent)
      .toBe(plan.steps[0].diff!.plain);
    // The counts are there too, but as detail under the sentence — "+12 / -3"
    // on its own tells the person this mode exists for nothing at all.
    expect(screen.getByTestId("diff-counts").textContent)
      .toBe("src/server.ts · +12 / -3");
  });

  it("shows no diff explanation in Pro mode", () => {
    // Pro gets the technical line instead. Showing both would bury the one
    // the reader actually uses.
    const plan = planOf([codingStep()], { requested_by: EK });
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={plan.steps[0]} by={EK} mode="pro" onClose={vi.fn()} />,
    );
    expect(screen.queryByTestId("diff-explanation")).toBeNull();
    expect(screen.getByTestId("technical-line")).toBeInTheDocument();
  });

  it("shows no diff explanation for a step that is not a file write", () => {
    const plan = destructivePlan();
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={destructiveStep(plan)} by={EK} mode="simple"
                     onClose={vi.fn()} />,
    );
    expect(screen.queryByTestId("diff-explanation")).toBeNull();
    expect(screen.queryByText(DIFF_HEADING)).toBeNull();
  });

  it("a file write from the coding agent still requires a confirmation (D-026)", async () => {
    const plan = planOf([codingStep()], { requested_by: EK });
    const agent = fakeActionsAgent({ plan });
    render(
      <ConfirmDialog agent={agent} plan={plan} step={plan.steps[0]} by={EK}
                     mode="simple" onClose={vi.fn()} />,
    );
    expect(agent.confirms).toEqual([]);
    await userEvent.click(
      screen.getByRole("button", { name: confirmLabel(plan.steps[0]) }),
    );
    await waitFor(() => expect(agent.confirms).toHaveLength(1));
    expect(agent.confirms[0].channel).toBe("app");
  });

  it("renders a hostile diff explanation and path as text (P5)", () => {
    // The file path and the model's summary of the change both come from
    // outside: a repository can contain a file whose name is markup.
    const plan = planOf([
      mkStep("s1", {
        category: "file_write", effect: "write",
        diff: {
          path: `<img src=x onerror="alert(1)">.ts`, added: 1, removed: 0,
          plain: `</p><script>alert(1)</script>`,
        },
      }),
    ]);
    render(
      <ConfirmDialog agent={fakeActionsAgent({ plan })} plan={plan}
                     step={plan.steps[0]} by={EK} mode="simple" onClose={vi.fn()} />,
    );
    expect(screen.getByTestId("diff-plain").textContent)
      .toBe(`</p><script>alert(1)</script>`);
    expect(screen.getByTestId("diff-counts").textContent)
      .toContain(`<img src=x onerror="alert(1)">.ts`);
    expect(document.querySelector("img")).toBeNull();
    expect(document.querySelector("script")).toBeNull();
  });
});
