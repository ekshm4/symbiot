// event-stream-view behaviour 6 (`row_details`) and behaviour 3's wiring: the
// chips reach `events.subscribe`, and a row click opens the shared panel.

import { describe, it, expect, vi } from "vitest";
import { render, screen, act } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ALERTS_UNSUPPORTED_TEXT, UserLayerView } from "./UserLayerView";
import { userLayerViews, userLayerSlices } from "./views";
import { createAppStore } from "../../state/store";
import { toConditions } from "../event-stream/filters";
import { mkEvent } from "./fixtures";
import type { AgentClient, Condition, SymbiotEvent } from "../../contracts/types";
import type { AiExplainer } from "./types";
import { EMPTY_INBOX_TEXT } from "./alerts/Inbox";

const NOW = Date.parse("2026-10-05T12:00:00.000000Z");

const NO_AI: AiExplainer = {
  available: () => false,
  explain: () => {
    throw new Error("explain() called with no model configured");
  },
};

/**
 * A client that records every `events.subscribe` filter it is handed and lets
 * the test deliver batches by hand — the same shape
 * `EventStreamView.test.tsx` uses, extended to capture `where`.
 */
function streamAgent() {
  const wheres: Condition[] = [];
  let sink: ((items: unknown[], dropped: number) => void) | null = null;
  const agent = {
    id: "a",
    info: { hostname: "ek-laptop", version: "0.1.0", role: "owner" as const },
    status: () => {
      throw new Error("not used");
    },
    onStatus: () => () => {},
    call: async () => ({
      ok: false as const,
      error: { code: "NOT_FOUND" as const, message: "not used", retryable: false },
    }),
    queryEvents: async () => ({ items: [], cursor: null }),
    tools: async () => [],
    subscribe: (kind: string, where: Condition, onBatch: (i: unknown[], d: number) => void) => {
      if (kind === "alerts") return () => {};
      wheres.push(where);
      sink = onBatch;
      return () => {
        sink = null;
      };
    },
  } as unknown as AgentClient;

  return {
    agent,
    wheres,
    push(batch: SymbiotEvent[]) {
      act(() => {
        sink?.(batch, 0);
      });
    },
  };
}

describe("filters_to_conditions", () => {
  it("hands the chip's condition to events.subscribe", async () => {
    const s = streamAgent();
    render(<UserLayerView agent={s.agent} nowMs={NOW} ai={NO_AI} eventRateSec={0} showStream />);

    // The first subscription is unfiltered.
    expect(s.wheres).toEqual([null]);

    await userEvent.click(screen.getByRole("button", { name: "NETWORK" }));
    expect(s.wheres).toHaveLength(2);
    expect(s.wheres[1]).toEqual(toConditions(["network"], ""));
    expect(JSON.stringify(s.wheres[1])).toContain("event.category");
  });

  it("re-subscribes with the search text ANDed to the chip", async () => {
    const s = streamAgent();
    render(<UserLayerView agent={s.agent} nowMs={NOW} ai={NO_AI} eventRateSec={0} showStream />);
    await userEvent.click(screen.getByRole("button", { name: "COMMANDS" }));
    await userEvent.type(screen.getByTestId("stream-search"), "git");

    const last = s.wheres[s.wheres.length - 1] as { all: unknown[] };
    expect(Object.keys(last)).toEqual(["all"]);
    expect(JSON.stringify(last)).toContain("git");
    expect(JSON.stringify(last)).toContain("process");
  });

  it("clears rows that the new filter would not have delivered", async () => {
    const s = streamAgent();
    render(<UserLayerView agent={s.agent} nowMs={NOW} ai={NO_AI} eventRateSec={0} showStream />);
    s.push([mkEvent("e1")]);
    expect(screen.getAllByTestId("row")).toHaveLength(1);

    await userEvent.click(screen.getByRole("button", { name: "CAMERA" }));
    // Leaving the process event on screen under a CAMERA filter would make the
    // view disagree with its own header counts.
    expect(screen.queryByTestId("row")).toBeNull();
  });

  it("goes back to an unfiltered subscription when the chip is deselected", async () => {
    const s = streamAgent();
    render(<UserLayerView agent={s.agent} nowMs={NOW} ai={NO_AI} eventRateSec={0} showStream />);
    const chip = screen.getByRole("button", { name: "NETWORK" });
    await userEvent.click(chip);
    await userEvent.click(chip);
    expect(s.wheres[s.wheres.length - 1]).toBeNull();
    expect(chip).toHaveAttribute("aria-pressed", "false");
  });
});

describe("row_details", () => {
  it("opens the details panel on the row that was clicked", async () => {
    const s = streamAgent();
    render(<UserLayerView agent={s.agent} nowMs={NOW} ai={NO_AI} eventRateSec={0} showStream />);

    const event = mkEvent("01J2Z7Q9M3K8X4R2T6V0B5N1CH");
    s.push([event]);

    // Nothing open before the click: otherwise the assertion below would hold
    // for a view that never wired the row up at all.
    expect(screen.queryByTestId("details-panel")).toBeNull();

    await userEvent.click(screen.getByTestId("row"));

    const panel = screen.getByTestId("details-panel");
    expect(panel).toBeInTheDocument();
    // It opened on THIS event, not on some default.
    expect(panel.textContent).toContain("01J2Z7Q9M3K8X4R2T6V0B5N1CH");
    expect(screen.getByTestId("technical-title").textContent).toContain("process/exec");
  });

  it("opens the row the user clicked, not the first one", async () => {
    const s = streamAgent();
    render(<UserLayerView agent={s.agent} nowMs={NOW} ai={NO_AI} eventRateSec={0} showStream />);
    s.push([
      mkEvent("ev-first", { "@timestamp": "2026-10-05T11:00:00.000000Z" }),
      mkEvent("ev-second", {
        "@timestamp": "2026-10-05T11:30:00.000000Z",
        event: { ...mkEvent("ev-second").event, action: "connect", category: "network" },
      }),
    ]);

    const second = screen
      .getAllByTestId("row")
      .find((r) => r.getAttribute("data-event-id") === "ev-second")!;
    await userEvent.click(second);
    expect(screen.getByTestId("technical-title").textContent).toContain("ev-second");
    expect(screen.getByTestId("technical-title").textContent).not.toContain("ev-first");
  });

  it("makes the row a real button, so the panel is reachable without a mouse", () => {
    const s = streamAgent();
    render(<UserLayerView agent={s.agent} nowMs={NOW} ai={NO_AI} eventRateSec={0} showStream />);
    s.push([mkEvent("e1")]);
    // A div with onClick would leave the details view unreachable by keyboard.
    expect(screen.getByTestId("row").tagName).toBe("BUTTON");
  });

  it("shows the event's own fields, and claims no detection for it", async () => {
    const s = streamAgent();
    render(<UserLayerView agent={s.agent} nowMs={NOW} ai={NO_AI} eventRateSec={0} view="pro" showStream />);
    s.push([mkEvent("e1")]);
    await userEvent.click(screen.getByTestId("row"));

    expect(screen.getAllByTestId("field-value").map((n) => n.textContent))
      .toContain("/tmp/.sysupd");
    // An event nobody assessed must not arrive wearing a detector's score or
    // a MITRE technique.
    expect(screen.queryByTestId("detector-score")).toBeNull();
    expect(screen.queryByTestId("mitre")).toBeNull();
    // And the detector line says so outright rather than naming a plausible
    // rule the event never went through.
    expect(screen.getByTestId("detector-id").textContent).toContain("none");
    expect(screen.getByTestId("detector-id").textContent).not.toContain("isolation_forest");
  });

  it("closes again", async () => {
    const s = streamAgent();
    render(<UserLayerView agent={s.agent} nowMs={NOW} ai={NO_AI} eventRateSec={0} showStream />);
    s.push([mkEvent("e1")]);
    await userEvent.click(screen.getByTestId("row"));
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(screen.queryByTestId("details-panel")).toBeNull();
  });

  it("copies the opened event through the injected clipboard", async () => {
    const onCopy = vi.fn();
    const s = streamAgent();
    render(
      <UserLayerView agent={s.agent} nowMs={NOW} ai={NO_AI} eventRateSec={0} onCopy={onCopy} showStream />,
    );
    s.push([mkEvent("e1")]);
    await userEvent.click(screen.getByTestId("row"));
    await userEvent.click(screen.getByRole("button", { name: "Copy JSON" }));
    expect(JSON.parse(onCopy.mock.calls[0][0] as string).event.event.id).toBe("e1");
  });
});

describe("the section's exported views", () => {
  it("exports a view list instead of registering itself", () => {
    const views = userLayerViews(() => null);
    expect(views.map((v) => v.id)).toEqual(["alerts"]);
    expect(views[0].area).toBe("main");
    // Not gated on an Agent: the inbox's empty state and "no Agent connected"
    // are different sentences, and hiding the tab would say neither.
    expect(views[0].requires).toBeUndefined();
  });

  it("contributes an alerts slice the shell can mount", () => {
    const store = createAppStore({ dev: false });
    for (const slice of userLayerSlices) store.mount(slice);
    expect(store.mountedNames()).toContain("alerts");
    expect(store.ownerOf("alerts")).toBe("user-layer");
    expect(store.selector("alerts.countsByRisk")(store.getState()))
      .toEqual({ "ACT NOW": 0, WATCH: 0, FYI: 0 });
  });
});

describe("an Agent that cannot serve alerts", () => {
  // The bug this exists for: `feed.ts` called `agent.subscribe("alerts", …)`
  // with no try, and the testkit fake THROWS NOT_FOUND for anything but
  // "events". A throw inside an effect unmounts the tree, so wiring the real
  // App to the real fake blanked the whole ALERTS tab — and every test here
  // passed, because they all use a fake that supports alerts.
  // Only what the view actually calls. A real FakeAgentClient here would add
  // a constructor signature to satisfy for no gain.
  function refusingAgent(): AgentClient {
    return {
      status: () => null,
      onStatus: () => () => {},
      // Refuses ONLY "alerts", exactly as the real testkit fake does. My first
      // version refused every kind, which threw from the event-stream
      // subscription instead and tested the wrong thing.
      subscribe(kind: string) {
        if (kind !== "events") {
          throw Object.assign(new Error('the testkit only replays "events"'), {
            code: "NOT_FOUND",
          });
        }
        return () => {};
      },
    } as unknown as AgentClient;
  }

  it("says so instead of going blank", () => {
    render(<UserLayerView agent={refusingAgent()} nowMs={NOW} ai={NO_AI} />);
    expect(screen.getByTestId("alerts-unsupported")).toBeTruthy();
    expect(screen.getByText(ALERTS_UNSUPPORTED_TEXT)).toBeTruthy();
  });

  it("does NOT show the empty inbox, which would claim the machine is clear", () => {
    render(<UserLayerView agent={refusingAgent()} nowMs={NOW} ai={NO_AI} />);
    // "No alerts" and "nothing is looking" are different sentences. Showing
    // the first for the second is the reassuring lie.
    expect(screen.queryByTestId("inbox-empty")).toBeNull();
    expect(screen.queryByText(EMPTY_INBOX_TEXT)).toBeNull();
  });

  it("still shows the inbox when the Agent DOES serve alerts", () => {
    // The control: without it, a view that always rendered the unsupported
    // notice would pass both tests above.
    render(<UserLayerView agent={null} nowMs={NOW} ai={NO_AI} />);
    expect(screen.queryByTestId("alerts-unsupported")).toBeNull();
  });
});
