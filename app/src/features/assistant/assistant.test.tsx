// The Assistant drawer.
//
// Its whole behaviour with no model configured is to say so. These tests are
// about that, and about the two promises it carries: suggests only, and
// nothing leaves the machine.

import { describe, expect, it, vi } from "vitest";
import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { EXIT_MS } from "../../ui/motion";
import { AssistantPanel, DEFAULT_SUGGESTIONS, suggestionsFor } from "./AssistantPanel";
import type { AiExplainer, Alert } from "../user-layer/types";

const NO_MODEL: AiExplainer = {
  available: () => false,
  explain: async function* () { /* nothing: no model */ },
};
const WITH_MODEL: AiExplainer = {
  available: () => true,
  explain: async function* () { yield { text: "hello" } as never; },
};

function alert(id: string, risk: "ACT NOW" | "WATCH" | "FYI", what: string): Alert {
  return {
    schema: { version: "1.0" },
    alert: {
      id, created: "", updated: "", status: "open",
      severity: risk === "ACT NOW" ? 5 : risk === "WATCH" ? 3 : 1,
      risk_label: risk, category: "other", confidence: "medium",
    },
    detector: { type: "rule", id: "r", version: "1" },
    summary: { what, why: "", todo: "" },
    technical: { title: "" },
    evidence: { event_ids: [], primary: {} as never },
    suggested_actions: [],
    agent: { id: "a" },
  } as Alert;
}

describe("suggestionsFor", () => {
  it("fits the screen the user is on", () => {
    // "Why is Sofia flagged?" is useless on the audit log, which is why these
    // differ per page rather than being one list.
    expect(suggestionsFor("home")).toContain("What needs me today?");
    expect(suggestionsFor("plans")).toContain("How do I undo this?");
    expect(suggestionsFor("audit")).toEqual(DEFAULT_SUGGESTIONS);
  });
});

describe("with no model", () => {
  const open = (ai = NO_MODEL, alerts: Alert[] = []) =>
    render(
      <AssistantPanel page="home" ai={ai} alerts={alerts} context={[]}
                      onClose={vi.fn()} />,
    );

  it("says so, and says what still works without one", () => {
    // A stub that answered would be invented prose in the one place the App
    // promises it does not invent; a disabled box with no explanation is a
    // feature the user assumes is broken.
    open();
    expect(screen.getByTestId("model-badge").textContent).toContain("NO MODEL CONFIGURED");
    expect(screen.getByTestId("assistant-no-model").textContent)
      .toContain("cannot answer");
    expect(screen.getByTestId("assistant-no-model").textContent)
      .toMatch(/capture, the rules, the alerts and the plans/);
  });

  it("offers no composer and no suggestions, rather than dead ones", () => {
    open();
    expect(screen.queryByTestId("assistant-input")).toBeNull();
    expect(screen.queryByText("What needs me today?")).toBeNull();
  });

  it("still says it only ever suggests", () => {
    // D-017 and P3: it may draft a plan and may never run one. A reader has
    // to know that before acting on anything it says — model or no model.
    open();
    expect(screen.getByTestId("suggests-only").textContent).toBe("Copilot · suggests only");
  });
});

describe("with a model", () => {
  it("offers the screen's own suggestions, and fills the composer", async () => {
    render(
      <AssistantPanel page="plans" ai={WITH_MODEL} alerts={[]} context={[]}
                      onAsk={async () => "an answer"} onClose={vi.fn()} />,
    );
    expect(screen.getByTestId("model-badge").textContent).toContain("LOCAL");
    await userEvent.click(screen.getByText("How do I undo this?"));
    expect(screen.getByTestId("assistant-input")).toHaveValue("How do I undo this?");
  });
});

describe("asking", () => {
  it("shows the question, then the answer", async () => {
    render(
      <AssistantPanel page="home" ai={WITH_MODEL} alerts={[]} context={[]}
                      onAsk={async (q) => `you asked: ${q}`} onClose={vi.fn()} />,
    );
    await userEvent.type(screen.getByTestId("assistant-input"), "what is open?");
    await userEvent.click(screen.getByTestId("assistant-send"));
    const turns = screen.getByTestId("assistant-transcript").textContent ?? "";
    expect(turns).toContain("what is open?");
    expect(turns).toContain("you asked: what is open?");
  });

  it("a failure says what the endpoint said", async () => {
    // "Something went wrong" leaves a user unable to tell a wrong address
    // from a model that is still loading.
    render(
      <AssistantPanel
        page="home" ai={WITH_MODEL} alerts={[]} context={[]} onClose={vi.fn()}
        onAsk={async () => { throw new Error("No answer after 60 seconds."); }}
      />,
    );
    await userEvent.type(screen.getByTestId("assistant-input"), "hello");
    await userEvent.click(screen.getByTestId("assistant-send"));
    expect(screen.getByTestId("assistant-failed").textContent)
      .toBe("No answer after 60 seconds.");
  });

  it("a configured model with no way to reach it offers no composer", () => {
    render(
      <AssistantPanel page="home" ai={WITH_MODEL} alerts={[]} context={[]}
                      onClose={vi.fn()} />,
    );
    expect(screen.queryByTestId("assistant-input")).toBeNull();
  });
});

describe("Needs you", () => {
  it("counts and lists only what wants attention, never the FYIs", async () => {
    render(
      <AssistantPanel
        page="home" ai={NO_MODEL}
        alerts={[
          alert("a1", "ACT NOW", "updater ran from /tmp"),
          alert("a2", "WATCH", "port 8080 is open"),
          alert("a3", "FYI", "a package was updated"),
        ]}
        context={[]} onClose={vi.fn()}
      />,
    );
    expect(screen.getByTestId("assistant-tab-needs").textContent).toContain("2");
    await userEvent.click(screen.getByTestId("assistant-tab-needs"));
    expect(screen.getByText("updater ran from /tmp")).toBeTruthy();
    expect(screen.getByText("port 8080 is open")).toBeTruthy();
    // An FYI in a list headed "Needs you" is the thing that teaches people to
    // stop reading it.
    expect(screen.queryByText("a package was updated")).toBeNull();
  });

  it("an empty inbox says nothing needs you, not nothing happened", async () => {
    render(
      <AssistantPanel page="home" ai={NO_MODEL} alerts={[]} context={[]}
                      onClose={vi.fn()} />,
    );
    await userEvent.click(screen.getByTestId("assistant-tab-needs"));
    expect(screen.getByTestId("needs-empty").textContent).toBe("Nothing needs you right now.");
  });
});

describe("the drawer", () => {
  it("shows what it is looking at", () => {
    render(
      <AssistantPanel
        page="globe" ai={NO_MODEL} alerts={[]}
        context={[{ kind: "screen", label: "Globe" }, { kind: "machine", label: "laptop" }]}
        onClose={vi.fn()}
      />,
    );
    expect(screen.getByTestId("context-screen").textContent).toBe("Globe");
    expect(screen.getByTestId("context-machine").textContent).toBe("laptop");
  });

  it("closes, and leaves the way it came", async () => {
    // §7: the drawer plays its exit before it unmounts, so `onClose` fires
    // after `EXIT_MS` — not on the pointer going down. A test that asserted
    // the immediate call would pass only with motion disabled.
    vi.useFakeTimers();
    try {
      const onClose = vi.fn();
      render(
        <AssistantPanel page="home" ai={NO_MODEL} alerts={[]} context={[]} onClose={onClose} />,
      );
      act(() => {
        screen.getByTestId("assistant-close").click();
      });
      expect(onClose).not.toHaveBeenCalled();
      act(() => {
        vi.advanceTimersByTime(EXIT_MS);
      });
      expect(onClose).toHaveBeenCalledTimes(1);
    } finally {
      vi.useRealTimers();
    }
  });
});
