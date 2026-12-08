// Review & label.
//
// The screen records decisions into the Agent. These are about the two ways
// that can go wrong: a label that quietly went nowhere, and a refusal reported
// as anything other than the Agent's own words.

import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ReviewView } from "./ReviewView";
import type { Alert } from "../user-layer/types";

function alert(id: string, what: string, severity = 5): Alert {
  return {
    schema: { version: "1.0" },
    alert: {
      id, created: "", updated: "", status: "open", severity,
      risk_label: severity >= 4 ? "ACT NOW" : "WATCH",
      category: "anomaly", confidence: "high",
    },
    detector: { type: "rule", id: "R-101", version: "1" },
    summary: { what, why: "nothing else on this machine has talked to it", todo: "" },
    technical: { title: "" },
    evidence: { event_ids: [], primary: {} as never },
    suggested_actions: [],
    agent: { id: "a" },
  } as Alert;
}

describe("ReviewView", () => {
  it("says plainly that nothing learns from the labels yet", () => {
    // The design's reason for this screen is training data. Collecting labels
    // under that promise while nothing reads them is the one dishonest thing
    // it could do.
    render(<ReviewView alerts={[]} />);
    expect(screen.getByTestId("review-no-model").textContent)
      .toMatch(/Nothing learns from these labels/);
  });

  it("records a decision and says it was recorded", async () => {
    const onLabel = vi.fn(async () => {});
    render(<ReviewView alerts={[alert("a1", "node talked to 198.51.100.9")]} onLabel={onLabel} />);
    await userEvent.click(screen.getByTestId("label-resolve-a1"));
    expect(onLabel).toHaveBeenCalledWith(expect.objectContaining({
      alert: expect.objectContaining({ id: "a1" }),
    }), "resolve");
    expect(screen.getByTestId("said-a1").textContent).toBe("Recorded.");
  });

  it("a refusal reaches the screen in the Agent's own words", async () => {
    // `false-positive` is human-only and the Agent enforces it. The dev bridge
    // is an operator, so this is the answer a developer will actually see.
    const onLabel = vi.fn(async () => {
      throw { code: "DENIED_BY_ACTOR", message: "only a human may mark a false positive" };
    });
    render(<ReviewView alerts={[alert("a1", "x")]} onLabel={onLabel} />);
    await userEvent.click(screen.getByTestId("label-false-positive-a1"));
    const said = screen.getByTestId("said-a1").textContent ?? "";
    expect(said).toContain("only a human may mark a false positive");
    expect(said).toContain("DENIED_BY_ACTOR");
  });

  it("with no write path the labels are shown and disabled, not hidden", async () => {
    render(<ReviewView alerts={[alert("a1", "x")]} />);
    expect(screen.getByTestId("label-ack-a1")).toBeDisabled();
    expect(screen.getByTestId("review-readonly").textContent)
      .toMatch(/cannot be given/);
  });

  it("an empty queue says nothing is waiting", () => {
    render(<ReviewView alerts={[]} onLabel={vi.fn()} />);
    expect(screen.getByTestId("review-empty").textContent)
      .toBe("Nothing is waiting to be reviewed.");
  });

  it("shows the Agent's words, and which rule said them", () => {
    render(<ReviewView alerts={[alert("a1", "updater ran from /tmp")]} />);
    expect(screen.getByText("updater ran from /tmp")).toBeTruthy();
    expect(screen.getByText("rule R-101")).toBeTruthy();
  });
});
