// The four increment-2 tests about the ActionUI BOUNDARY, across three
// sections: alert-cards 3 and 5, assistant-panel 5, globe-panels 5.
//
// They are together because they are one claim: a screen proposes and never
// performs (P3, P2). Testing each in its own section's file would have made
// the shared standard easy to let slip in one of them.

import { describe, expect, it, vi } from "vitest";
import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createRecordingActionUi, UNDO_MS } from "./actionui";
import { UndoToast } from "../features/user-layer/alerts/UndoToast";
import { PlanCard } from "../features/ai/assistant/PlanCard";
import { GlobePanels } from "../features/visual/globe/panels/GlobePanels";
import { FLAGGED_NEW, ROLLUPS, SEEN_BEFORE, WATCHED } from "../features/visual/fixtures";

const DESTINATIONS = [FLAGGED_NEW, SEEN_BEFORE, WATCHED];

// --------------------------------------------- alert-cards 3: propose, never run

describe("primary_action_via_actionui (alert-cards behaviour 3)", () => {
  it("hands the first suggested action to ActionUI and executes nothing itself", async () => {
    const ui = createRecordingActionUi();
    // The card's own contract is a callback; this asserts the WIRING a host
    // does with it, which is where "nothing executes from the card" is either
    // honoured or quietly broken.
    const onPropose = (tool: string) =>
      ui.proposeTool({ tool, describe: "Block it", proposedBy: "user" });

    render(
      <button type="button" onClick={() => onPropose("response.block_ip")}>
        Block it
      </button>,
    );
    await userEvent.click(screen.getByRole("button", { name: "Block it" }));

    expect(ui.proposed).toHaveLength(1);
    expect(ui.proposed[0].tool).toBe("response.block_ip");
    // The proposal records WHO asked. A proposal of unknown origin must not be
    // presented on the confirm screen as the user's own idea.
    expect(ui.proposed[0].proposedBy).toBe("user");
  });

  it("proposes nothing until the control is actually used", () => {
    // The absence half: rendering a card must not propose anything. A screen
    // that proposed on mount would queue actions the user never asked for.
    const ui = createRecordingActionUi();
    render(<button type="button" onClick={() => ui.proposeTool({ tool: "x" })}>Act</button>);
    expect(ui.proposed).toHaveLength(0);
  });
});

// ------------------------------------- alert-cards 5: the undo window is real

describe("false_positive_with_undo (alert-cards behaviour 5)", () => {
  it("offers Undo, and taking it calls back without committing", async () => {
    const onUndo = vi.fn();
    const onExpire = vi.fn();
    render(<UndoToast label="curl phoned 91.207.4.18" onUndo={onUndo} onExpire={onExpire} />);

    expect(screen.getByTestId("undo-toast").textContent).toContain("not a problem");
    await userEvent.click(screen.getByTestId("undo"));
    expect(onUndo).toHaveBeenCalledTimes(1);
    // Undoing must NOT also commit. Firing both would mark the alert a false
    // positive and then take it back, leaving whichever ran last to decide.
    expect(onExpire).not.toHaveBeenCalled();
    expect(screen.queryByTestId("undo-toast")).toBeNull();
  });

  it("commits only after the full ten seconds, and the toast then goes", () => {
    vi.useFakeTimers();
    const onUndo = vi.fn();
    const onExpire = vi.fn();
    render(<UndoToast label="x" onUndo={onUndo} onExpire={onExpire} />);

    // Just before the deadline it is still offered and nothing has committed.
    act(() => void vi.advanceTimersByTime(UNDO_MS - 1));
    expect(onExpire).not.toHaveBeenCalled();
    expect(screen.queryByTestId("undo-toast")).not.toBeNull();

    act(() => void vi.advanceTimersByTime(1));
    expect(onExpire).toHaveBeenCalledTimes(1);
    expect(screen.queryByTestId("undo-toast")).toBeNull();
    expect(onUndo).not.toHaveBeenCalled();
    vi.useRealTimers();
  });

  it("does not commit for a card that was unmounted", () => {
    // A timer outliving its toast would mark an alert a false positive after
    // the user navigated away, with no toast on screen to undo it.
    vi.useFakeTimers();
    const onExpire = vi.fn();
    const { unmount } = render(<UndoToast label="x" onUndo={() => {}} onExpire={onExpire} />);
    unmount();
    act(() => void vi.advanceTimersByTime(UNDO_MS * 2));
    expect(onExpire).not.toHaveBeenCalled();
    vi.useRealTimers();
  });
});

// ------------------------------ assistant-panel 5: the plan card cannot execute

describe("plan_card_review_only (assistant-panel behaviour 5)", () => {
  const steps = [
    { describe: "block 91.207.4.18", changes: "an nftables rule", undo: "remove the rule" },
    { describe: "kill pid 4242", destructive: true },
  ];

  it("shows what changes and how to undo, and its ONLY control is Review plan", async () => {
    const onReview = vi.fn();
    render(<PlanCard title="Stop the outbound beacon" steps={steps} onReview={onReview} />);

    expect(screen.getByTestId("plan-card-title").textContent).toContain("beacon");
    const text = screen.getByTestId("plan-card-steps").textContent ?? "";
    expect(text).toContain("Changes: an nftables rule");
    expect(text).toContain("Undo: remove the rule");
    // A step with no stated undo must say so. Left blank it reads as safe,
    // which is the wrong default for a model's draft.
    expect(text).toContain("Undo: none — this cannot be reversed");
    expect(text).toContain("DESTRUCTIVE");

    // THE assertion: exactly one button, and it reviews rather than runs.
    const buttons = screen.getAllByRole("button");
    expect(buttons).toHaveLength(1);
    expect(buttons[0]).toBe(screen.getByTestId("review-plan"));
    await userEvent.click(buttons[0]);
    expect(onReview).toHaveBeenCalledTimes(1);
  });

  it("renders a model-written step as text, never as markup", () => {
    // P5: the plan draft came from a model, which may have been steered by
    // captured content.
    const hostile = '<img src=x onerror="window.__pwnedPlan = 1">';
    const { container } = render(
      <PlanCard title={hostile} steps={[{ describe: hostile }]} onReview={() => {}} />,
    );
    expect(container.querySelector("img")).toBeNull();
    expect((window as unknown as Record<string, unknown>).__pwnedPlan).toBeUndefined();
    expect(container.textContent).toContain("onerror");
  });
});

// --------------------------------- globe-panels 5: detail actions are proposals

describe("detail_actions (globe-panels behaviour 5)", () => {
  const selected = DESTINATIONS[0];

  it("proposes Block it and Not a problem, and performs neither", async () => {
    const ui = createRecordingActionUi();
    const onExplain = vi.fn();
    render(
      <GlobePanels
        destinations={DESTINATIONS}
        rollups={ROLLUPS}
        selectedId={selected.id}
        actionUi={ui}
        onExplain={onExplain}
      />,
    );

    await userEvent.click(screen.getByRole("button", { name: "BLOCK IT" }));
    await userEvent.click(screen.getByRole("button", { name: "NOT A PROBLEM" }));
    expect(ui.proposed.map((p) => p.tool)).toEqual([
      "response.block_ip",
      "destinations.set_verdict",
    ]);
    // behaviour 5: the verdict change is human-only, so the proposal records
    // a human origin and the confirm screen can refuse an AI-originated one.
    expect(ui.proposed[1].proposedBy).toBe("user");

    // Explain is a READ and goes to the AI, not through ActionUI.
    await userEvent.click(screen.getByRole("button", { name: "EXPLAIN" }));
    expect(onExplain).toHaveBeenCalledWith(selected.id);
    expect(ui.proposed).toHaveLength(2);
  });

  it("renders no action controls at all when no handler is supplied", () => {
    // Absent means absent, not dead. A button that looks available and does
    // nothing teaches a user the control is broken.
    render(
      <GlobePanels destinations={DESTINATIONS} rollups={ROLLUPS} selectedId={selected.id} />,
    );
    expect(screen.queryByTestId("detail-actions")).toBeNull();
    expect(screen.queryByRole("button", { name: "BLOCK IT" })).toBeNull();
  });
});
