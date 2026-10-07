// event-stream-view behaviours 1, 2, 4 and 5, through the testkit fake so the
// view is exercised against the same fixture mock-agent replays.

import { describe, it, expect, vi, afterEach } from "vitest";
import { render, screen, act } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { EventStreamView } from "./EventStreamView";
import { FakeAgentClient } from "../../testkit/fakeAgent";
import type { AgentClient, SymbiotEvent } from "../../contracts/types";

function ev(seq: number, over: Partial<SymbiotEvent> = {}): SymbiotEvent {
  return {
    schema: { version: "1.0" },
    "@timestamp": "2026-10-05T08:15:42.000000Z",
    event: {
      id: `id-${seq}`, ingested: "2026-10-05T08:15:42.002000Z", kind: "event",
      category: "process", type: "start", action: "exec", outcome: "success",
      module: "capture.process", sequence: seq,
    },
    agent: { id: "a", version: "0.1.0" },
    host: { hostname: "h" },
    symbiot: { redactions: [] },
    process: { pid: 100 + seq, name: "git", executable: "/usr/bin/git", args: ["git", "status"] },
    ...over,
  };
}

/** A client whose subscription this test drives by hand. */
function controllable(): AgentClient & { push: (b: SymbiotEvent[], dropped?: number) => void } {
  const c = new FakeAgentClient("a", {}) as unknown as AgentClient & {
    push: (b: SymbiotEvent[], dropped?: number) => void;
  };
  let sink: ((items: unknown[], dropped: number) => void) | null = null;
  c.subscribe = (_k, _w, onBatch) => {
    sink = onBatch;
    return () => { sink = null; };
  };
  c.push = (b, dropped = 0) => {
    act(() => { sink?.(b, dropped); });
  };
  return c;
}

afterEach(() => vi.useRealTimers());

describe("the header (behaviour 2)", () => {
  it("reads exactly what the spec says", () => {
    render(<EventStreamView agent={controllable()} eventsToday={41} />);
    expect(
      screen.getByText("EVENT STREAM — CAPTURED TO SQLITE (REDACTED FIRST)"),
    ).toBeInTheDocument();
    expect(screen.getByTestId("events-today").textContent).toBe("41 EVENTS TODAY");
  });
});

describe("rows (behaviour 1)", () => {
  it("shows time, type, process and a summary", () => {
    const c = controllable();
    render(<EventStreamView agent={c} />);
    c.push([ev(1)]);
    const row = screen.getByTestId("row");
    expect(row.textContent).toContain("08:15:42");
    expect(row.textContent).toContain("process");
    expect(row.textContent).toContain("git");
    expect(row.textContent).toContain("git status");
  });

  it("summarises a network event by its destination", () => {
    const c = controllable();
    render(<EventStreamView agent={c} />);
    c.push([ev(2, {
      event: { ...ev(2).event, category: "network", type: "connection", action: "connect" },
      network: { transport: "tcp", direction: "outbound", bytes: 1 },
      destination: { ip: "140.82.121.4", port: 443 },
    })]);
    expect(screen.getByTestId("row").textContent).toContain("140.82.121.4:443");
  });

  it("adds at most one row per ui.event_rate_sec, while the table shows all", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const c = controllable();
    render(<EventStreamView agent={c} eventRateSec={1} />);
    c.push([ev(1), ev(2), ev(3), ev(4), ev(5)]);
    expect(screen.getAllByTestId("row")).toHaveLength(1);

    act(() => { vi.advanceTimersByTime(2000); });
    expect(screen.getAllByTestId("row").length).toBeGreaterThanOrEqual(2);

    // The table view is not paced: it shows everything already buffered.
    await userEvent.click(screen.getByRole("button", { name: "TABLE VIEW" }));
    expect(screen.getAllByTestId("row")).toHaveLength(5);
  });
});

describe("pausing (behaviour 4)", () => {
  it("freezes rendering, keeps buffering, and offers '<n> new'", async () => {
    const c = controllable();
    render(<EventStreamView agent={c} eventRateSec={0} />);
    c.push([ev(1)]);
    await userEvent.click(screen.getByRole("button", { name: "PAUSE" }));
    c.push([ev(2), ev(3), ev(4)]);

    // Still one row: rendering is frozen.
    expect(screen.getAllByTestId("row")).toHaveLength(1);
    const flush = screen.getByRole("button", { name: "3 new" });

    await userEvent.click(flush);
    expect(screen.getAllByTestId("row")).toHaveLength(4);
  });
});

describe("dropped counts (behaviour 5)", () => {
  it("shows what the subscription skipped, in the spec's words", () => {
    const c = controllable();
    render(<EventStreamView agent={c} eventRateSec={0} />);
    c.push([ev(1)], 12);
    expect(screen.getByTestId("skipped").textContent).toBe("12 events skipped for display");
  });

  it("says nothing when nothing was dropped", () => {
    const c = controllable();
    render(<EventStreamView agent={c} eventRateSec={0} />);
    c.push([ev(1)], 0);
    expect(screen.queryByTestId("skipped")).toBeNull();
  });
});
