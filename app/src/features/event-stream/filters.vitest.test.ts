// event-stream-view behaviour 3 — the chip and search translation, as a unit
// test, because a condition that matches nothing produces an empty stream
// that looks exactly like a quiet machine.

import { describe, it, expect } from "vitest";
import { FILTER_CHIPS, SEARCH_FIELDS, toConditions } from "./filters";

describe("filters_to_conditions", () => {
  it("offers every chip the spec names", () => {
    expect(FILTER_CHIPS.map((c) => c.label)).toEqual([
      "NETWORK", "CAMERA", "MIC", "COMMANDS", "AGENT RUNS", "SELF-AUDIT",
    ]);
  });

  it("subscribes to everything when nothing is selected", () => {
    // `events.subscribe` takes `Condition | null`, and null is "everything".
    // An empty `all: []` would be a condition the Agent has to evaluate, and
    // could match everything or nothing depending on its evaluator.
    expect(toConditions([], "")).toBeNull();
    expect(toConditions([], "   ")).toBeNull();
  });

  it("translates one chip into that chip's condition", () => {
    expect(toConditions(["network"], "")).toEqual({
      any: [{ field: "event.category", op: "in", value: ["network", "dns"] }],
    });
  });

  it("ORs the chips with each other", () => {
    const where = toConditions(["camera", "mic"], "") as { any: unknown[] };
    expect(where.any).toHaveLength(2);
    expect(where.any).toEqual([
      {
        all: [
          { field: "event.category", op: "eq", value: "device" },
          { field: "device.type", op: "eq", value: "camera" },
        ],
      },
      {
        all: [
          { field: "event.category", op: "eq", value: "device" },
          { field: "device.type", op: "eq", value: "microphone" },
        ],
      },
    ]);
  });

  it("separates CAMERA from MIC by device.type, not by category alone", () => {
    // Both are `device` events. A chip matching the category alone would put
    // every USB stick under CAMERA.
    const camera = JSON.stringify(FILTER_CHIPS.find((c) => c.id === "camera")?.where);
    expect(camera).toContain("device.type");
    expect(camera).toContain("camera");
    expect(camera).not.toContain("microphone");
  });

  it("searches the fields a user would type into, case-insensitively", () => {
    const where = toConditions([], "sysupd") as { any: Record<string, unknown>[] };
    expect(where.any.map((c) => c.field)).toEqual([...SEARCH_FIELDS]);
    for (const leaf of where.any) {
      expect(leaf.op).toBe("contains");
      expect(leaf.value).toBe("sysupd");
      // rule-format §3: comparisons are case-sensitive unless asked otherwise,
      // and a search box that is case-sensitive by accident finds nothing.
      expect(leaf.case_insensitive).toBe(true);
    }
  });

  it("trims the search box rather than searching for whitespace", () => {
    const where = toConditions([], "  sysupd  ") as { any: Record<string, unknown>[] };
    expect(where.any[0].value).toBe("sysupd");
  });

  it("ANDs the search with the chips", () => {
    // Picking NETWORK and typing "chrome" means network events mentioning
    // chrome, which is what the chips-plus-box layout promises.
    const where = toConditions(["network"], "chrome") as { all: unknown[] };
    expect(Object.keys(where)).toEqual(["all"]);
    expect(where.all).toHaveLength(2);
    expect(JSON.stringify(where.all[0])).toContain("event.category");
    expect(JSON.stringify(where.all[1])).toContain("chrome");
  });

  it("ignores a chip id it does not know rather than inventing a condition", () => {
    expect(toConditions(["no-such-chip"], "")).toBeNull();
    expect(toConditions(["no-such-chip", "network"], "")).toEqual({
      any: [{ field: "event.category", op: "in", value: ["network", "dns"] }],
    });
  });

  it("names only fields event-schema defines", () => {
    // A condition on a field that does not exist matches nothing, forever,
    // silently — the exact failure this translation layer exists to prevent.
    const known = new Set([
      "event.category", "device.type", "process.name", "process.executable",
      "destination.domain", "destination.ip", "event.action",
    ]);
    const fields = JSON.stringify([...FILTER_CHIPS, { where: toConditions([], "x") }])
      .match(/"field":"([^"]+)"/g)
      ?.map((m) => m.slice('"field":"'.length, -1)) ?? [];
    expect(fields.length).toBeGreaterThan(0);
    for (const f of fields) expect(known).toContain(f);
  });
});
