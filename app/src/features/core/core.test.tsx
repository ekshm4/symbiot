// Core, the screen that answers "where does my data go".
//
// Every one of these is about a figure being honest: a stage the Agent does
// not count says "not measured", a stage this build does not have says so,
// and nothing on this screen reports a 0 it cannot stand behind.

import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import { CoreView } from "./CoreView";
import { coreModel, coreStats } from "./pipeline";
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

const SOURCES = {
  process: { eps_limit: 500, dropped: 0, admitted: 1200 },
  network: { eps_limit: 500, dropped: 14, admitted: 8900 },
  dns: { eps_limit: 200, dropped: 0, admitted: 310 },
  syscall: { eps_limit: 0, dropped: 0, admitted: 0 },
  file: { eps_limit: 300, dropped: 0, admitted: 0 },
};

function nodeById(m: ReturnType<typeof coreModel>, id: string) {
  const n = m.nodes.find((x) => x.id === id);
  if (!n) throw new Error(`no node ${id}`);
  return n;
}

describe("coreModel", () => {
  it("reports what each source admitted, and what it lost", () => {
    const m = coreModel({
      status: status({ capture_sources: SOURCES }), rules: 3, alerts: 0,
    });
    expect(nodeById(m, "process").count).toBe("1200 seen");
    // A dropped event is the one number a performance budget exists to make
    // visible; folding it into the total would hide exactly what it costs.
    expect(nodeById(m, "network").count).toBe("8900 seen · 14 dropped");
    expect(nodeById(m, "network").health).toBe("warn");
  });

  it("shows measured pipeline stages and keeps missing counters unknown", () => {
    const m = coreModel({
      status: status({
        pipeline: { unit: "events", since: "agent_start",
          counts: { queue_drained: 12, normalized: 10, rejected: 2, persisted: 10, subscriber_offers: 0 },
          queue_depth: 4 },
      }), rules: 3, alerts: 0,
    });
    expect(nodeById(m, "REDACTION").count).toBe("10 normalized · 2 rejected");
    expect(nodeById(m, "SQLITE").count).toBe("10 persisted · 4 queued");
    expect(nodeById(m, "REDACTION").what).toContain("unknown stages stay unknown");
  });

  it("a source with no budget is OFF, not a source that has seen nothing", () => {
    const m = coreModel({
      status: status({ capture_sources: SOURCES }), rules: 3, alerts: 0,
    });
    expect(nodeById(m, "syscall").count).toBe("OFF");
    expect(nodeById(m, "syscall").health).toBe("off");
    // `file` has a budget and has simply seen nothing yet. "0 seen" is a
    // measurement; "OFF" would be a claim about configuration.
    expect(nodeById(m, "file").count).toBe("0 seen");
    expect(nodeById(m, "file").health).toBe("ok");
  });

  it("an Agent that sends no per-source metrics measures nothing, rather than 0", () => {
    const m = coreModel({ status: status(), rules: null, alerts: null });
    expect(nodeById(m, "process").count).toBeNull();
    expect(nodeById(m, "RULES").count).toBeNull();
    expect(nodeById(m, "ALERTS").count).toBeNull();
  });

  it("redaction is never given a count it does not have", () => {
    // P6's gate. A number here would be read as "n secrets masked", which the
    // Agent does not report and nobody could check.
    const m = coreModel({
      status: status({ capture_sources: SOURCES, events_per_sec: 4.25 }),
      rules: 3, alerts: 1,
    });
    expect(nodeById(m, "REDACTION").count).toBeNull();
    expect(nodeById(m, "SQLITE").count).toBe("4.3 /s");
  });

  it("the model stage is drawn, and drawn as absent", () => {
    // The design's pipeline ends in an isolation forest. Drawing one here
    // would say this build scores your behaviour, which it does not.
    const m = coreModel({ status: status(), rules: 1, alerts: 0 });
    const model = nodeById(m, "MODEL");
    expect(model.health).toBe("off");
    expect(model.count).toBe("NOT IN THIS BUILD");
    expect(model.what).toMatch(/no alert comes from a model/);
    expect(m.edges.filter((e) => e.from === "MODEL" || e.to === "MODEL")
      .every((e) => e.off)).toBe(true);
  });

  it("with nothing connected every stage is off", () => {
    const m = coreModel({ status: null, rules: null, alerts: null });
    expect(m.nodes.every((n) => n.health === "off")).toBe(true);
    expect(nodeById(m, "CORE").health).toBe("off");
  });

  it("every edge joins two nodes that exist", () => {
    const m = coreModel({ status: status(), rules: 1, alerts: 0 });
    const ids = new Set(m.nodes.map((n) => n.id));
    for (const e of m.edges) {
      expect(ids.has(e.from), `${e.from} missing`).toBe(true);
      expect(ids.has(e.to), `${e.to} missing`).toBe(true);
    }
  });
});

describe("coreStats", () => {
  it("an unreported figure is an em dash, never a zero", () => {
    const s = coreStats({ status: status(), rules: null, alerts: null });
    expect(s[0].value).toBe("—");
    expect(s[2].value).toBe("—");
  });

  it("drops and open alerts carry their tone", () => {
    const s = coreStats({
      status: status({ dropped: 12, events_per_sec: 0 }), rules: 2, alerts: 3,
    });
    expect(s[0].value).toBe("0.0 /s");
    expect(s[1].tone).toBe("warn");
    expect(s[2].tone).toBe("hot");
  });
});

describe("CoreView", () => {
  it("lists every stage as text, not only as a drawing", () => {
    // An SVG cannot be tabbed through or read out, and this is the screen
    // that answers where the data goes.
    render(<CoreView status={status({ capture_sources: SOURCES })} rules={3} alerts={0} />);
    expect(screen.getByTestId("core-canvas")).toBeTruthy();
    const list = screen.getByTestId("core-list");
    expect(list.querySelectorAll("li").length).toBe(coreModel({
      status: status(), rules: null, alerts: null,
    }).nodes.length);
    expect(screen.getByTestId("core-row-MODEL").textContent).toContain("NOT IN THIS BUILD");
  });

  it("shows measured queue loss and explains delivery offers", () => {
    render(<CoreView status={status({ pipeline: {
      unit: "events", since: "agent_start", queue_depth: 0,
      queue_dropped_by_category: { file: 492 },
      counts: { queue_admitted: 11, queue_dropped: 492, queue_drained: 10,
        normalized: 9, rejected: 1, persisted: 9, subscriber_offers: 0 },
    } })} rules={1} alerts={0} />);
    const evidence = screen.getByTestId("core-queue-evidence");
    expect(evidence.textContent).toContain("11 entered the queue");
    expect(evidence.textContent).toContain("492 lost in the queue");
    expect(evidence.textContent).toContain("file: 492");
    expect(evidence.textContent).toContain("1 rejected during normalization");
    expect(evidence.textContent).toContain("Offers are not confirmed deliveries");
  });

  it("says 'not measured' on screen where a count is missing", () => {
    render(<CoreView status={status()} rules={null} alerts={null} />);
    expect(screen.getAllByText("not measured").length).toBeGreaterThan(0);
  });
});
