// Modules.
//
// What it must never do: imply a switch that does not exist, or let the
// Agent's own warning about degraded capture go unseen.

import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import { ModulesView } from "./ModulesView";
import { moduleRows, surprising, switchesOf } from "./modules";
import type { AgentStatus } from "../../contracts/types";

function status(over: Partial<AgentStatus> = {}): AgentStatus {
  return {
    capture: "capturing",
    latency: { net_ms: 3, proc_ms: 1 },
    modules: [],
    dropped: 0,
    kill_switch: "off",
    active_profile: "balanced",
    version: "0.1.0",
    remote_operator_enabled: false,
    cloud_sources_enabled: false,
    deep_inspection: { enabled: false, apps: 0 },
    route_probes_enabled: false,
    ...over,
  };
}

describe("switchesOf", () => {
  it("reads every switch the status reports", () => {
    const s = switchesOf(status({ cloud_sources_enabled: true }));
    expect(s.map((x) => x.id)).toEqual([
      "kill_switch", "remote_operator", "cloud_sources", "deep_inspection", "route_probes",
    ]);
    expect(s.find((x) => x.id === "cloud_sources")?.state).toBe("on");
  });

  it("marks the state that needs explaining, not simply 'on'", () => {
    // Everything that could send data away is safe OFF, so ON is what the
    // screen highlights. Colouring "off" would train people to ignore it.
    const on = switchesOf(status({ deep_inspection: { enabled: true, apps: 2 } }));
    expect(surprising(on.find((x) => x.id === "deep_inspection")!)).toBe(true);
    expect(surprising(on.find((x) => x.id === "cloud_sources")!)).toBe(false);
  });

  it("with no Agent there are no switches to report", () => {
    expect(switchesOf(null)).toEqual([]);
  });
});

describe("moduleRows", () => {
  it("names the capture modules the Agent can run", () => {
    const rows = moduleRows(status({
      modules: [{ id: "capture.process_poll", enabled: true, health: "degraded" }],
    }));
    expect(rows[0].label).toBe("/proc poller");
    expect(rows[0].what).toMatch(/misses programs that start and exit/);
  });

  it("an unknown module keeps its id rather than being hidden", () => {
    const rows = moduleRows(status({
      modules: [{ id: "capture.something_new", enabled: true, health: "ok" }],
    }));
    expect(rows[0].label).toBe("capture.something_new");
  });
});

describe("ModulesView", () => {
  it("shows the Agent's own note about degraded capture", () => {
    // "eBPF unavailable, using the /proc poller" is the single most important
    // sentence about what this Agent can see. It is the Agent's words, shown.
    render(<ModulesView status={status({
      modules: [{
        id: "capture.process_poll", enabled: true, health: "degraded",
        note: "/proc poller — NOT ebpf-process: it MISSES short-lived processes",
      }],
    })} />);
    expect(screen.getByTestId("module-note-capture.process_poll").textContent)
      .toContain("MISSES short-lived");
  });

  it("says the switches cannot be changed from here", () => {
    render(<ModulesView status={status()} />);
    expect(screen.getByText(/No button\s+on this screen can turn one on/)).toBeTruthy();
    expect(screen.getByTestId("switch-state-kill_switch").textContent).toBe("OFF");
  });

  it("tells no Agent apart from no modules", () => {
    const { rerender } = render(<ModulesView status={null} />);
    expect(screen.getByTestId("no-modules").textContent).toContain("No Agent is connected");
    rerender(<ModulesView status={status()} />);
    expect(screen.getByTestId("no-modules").textContent).toContain("Nothing is being recorded");
  });

  it("names what the design has and this build does not", () => {
    render(<ModulesView status={status()} />);
    const absent = screen.getByTestId("absent-modules").textContent ?? "";
    expect(absent).toContain("Vuln Check");
    // Each one says what it would need, so the gap is a fact rather than a
    // promise.
    expect(absent).toContain("a vulnerability feed");
  });
});
