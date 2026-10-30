// River.
//
// The screen is a drawing of timestamps, so these tests are about placement:
// a dot where the event happened, a lane because events arrived on it, and an
// alert that cannot be placed being said out loud rather than dropped.

import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import { RiverView } from "./RiverView";
import { rateLabel, riverModel, WINDOW_MS } from "./lanes";
import type { EventCategory, SymbiotEvent } from "../../contracts/types";
import type { Alert } from "../user-layer/types";

const NOW = Date.parse("2026-10-15T12:00:00.000Z");

function ev(id: string, category: EventCategory, agoMs: number,
            over: Partial<SymbiotEvent> = {}): SymbiotEvent {
  return {
    schema: { version: "1.0" },
    "@timestamp": new Date(NOW - agoMs).toISOString(),
    event: {
      id, ingested: new Date(NOW - agoMs).toISOString(), kind: "event",
      category, type: "start", action: "exec", outcome: "success",
      module: `capture.${category}`, sequence: 1,
    },
    agent: { id: "a", version: "0.1.0" },
    host: { hostname: "h" },
    symbiot: { redactions: [] },
    ...over,
  } as SymbiotEvent;
}

function alert(id: string, evidence: string[], risk: "ACT NOW" | "WATCH" = "ACT NOW"): Alert {
  return {
    schema: { version: "1.0" },
    alert: {
      id, created: new Date(NOW).toISOString(), updated: "", status: "open",
      severity: risk === "ACT NOW" ? 5 : 3, risk_label: risk,
      category: "anomaly", confidence: "high",
    },
    detector: { type: "rule", id: "r", version: "1" },
    summary: { what: "node talked to an address nothing else has", why: "", todo: "" },
    technical: { title: "" },
    evidence: { event_ids: evidence, primary: {} as never },
    suggested_actions: [],
    agent: { id: "a" },
  } as Alert;
}

describe("riverModel", () => {
  it("a lane exists because events arrived on it", () => {
    // Not because the design draws seven. A Names lane on a machine with no
    // DNS capture would imply the capture works and the machine is quiet.
    const m = riverModel([ev("1", "network", 1000), ev("2", "network", 2000)], [], NOW);
    expect(m.lanes.map((l) => l.id)).toEqual(["network"]);
    expect(m.lanes[0].label).toBe("Network");
    expect(m.lanes[0].count).toBe(2);
  });

  it("places each dot at the time its event happened", () => {
    const m = riverModel(
      [ev("old", "process", WINDOW_MS - 1), ev("new", "process", 0)],
      [], NOW,
    );
    const [a, b] = m.lanes[0].dots;
    expect(a.at).toBeCloseTo(0, 2);
    expect(b.at).toBe(1);
  });

  it("drops what is older than the window, and counts it", () => {
    const m = riverModel([ev("x", "file", WINDOW_MS + 60_000), ev("y", "file", 10)], [], NOW);
    expect(m.older).toBe(1);
    expect(m.lanes[0].count).toBe(1);
  });

  it("pins an alert on the event it cites, not on when the rule fired", () => {
    // The rule fired at NOW; the event is four minutes old. A pin at the
    // alert's own time would put the mark after the thing it describes.
    const m = riverModel([ev("e1", "network", 4 * 60_000)], [alert("a1", ["e1"])], NOW);
    const dot = m.lanes[0].dots[0];
    expect(dot.at).toBeCloseTo(0.2, 2);
    expect(dot.alert?.label).toBe("node talked to an address nothing else has");
    expect(m.unpinned).toBe(0);
  });

  it("says how many alerts it could not place", () => {
    // Silently dropping them makes a river with alerts look like a river
    // without.
    const m = riverModel([ev("e1", "network", 1000)], [alert("a1", ["gone"])], NOW);
    expect(m.unpinned).toBe(1);
    expect(m.lanes[0].dots[0].alert).toBeUndefined();
  });

  it("orders the lanes the design's way, then anything else", () => {
    const m = riverModel(
      [ev("1", "ml", 10), ev("2", "process", 10), ev("3", "network", 10)],
      [], NOW,
    );
    expect(m.lanes.map((l) => l.id)).toEqual(["network", "process", "ml"]);
  });

  it("the rate is per minute over the window, not per second", () => {
    const m = riverModel(
      Array.from({ length: 10 }, (_, i) => ev(`e${i}`, "dns", i * 1000)), [], NOW,
    );
    expect(m.lanes[0].perMin).toBe(2);
    expect(rateLabel(m.lanes[0].perMin)).toBe("2.0 /min");
  });
});

describe("RiverView", () => {
  it("draws a lane per category and repeats them as text", () => {
    render(
      <RiverView
        events={[ev("1", "network", 1000), ev("2", "process", 2000)]}
        alerts={[]} nowMs={NOW}
      />,
    );
    expect(screen.getByTestId("river-lane-network")).toBeTruthy();
    expect(screen.getByTestId("river-row-process")).toBeTruthy();
  });

  it("an alert's dot is a pin carrying the Agent's own words", () => {
    render(
      <RiverView events={[ev("e1", "network", 1000)]} alerts={[alert("a1", ["e1"])]}
                 nowMs={NOW} />,
    );
    expect(screen.getByTestId("river-pin-e1").textContent)
      .toBe("node talked to an address nothing else has");
  });

  it("an unplaceable alert is stated under the canvas", () => {
    render(
      <RiverView events={[ev("e1", "network", 1000)]} alerts={[alert("a1", ["old"])]}
                 nowMs={NOW} />,
    );
    expect(screen.getByTestId("river-unpinned").textContent)
      .toContain("older than this window");
  });

  it("empty says which of the two empty things it is", () => {
    render(<RiverView events={[]} alerts={[]} nowMs={NOW} />);
    expect(screen.getByText(/this machine has simply been quiet/)).toBeTruthy();
  });
});
