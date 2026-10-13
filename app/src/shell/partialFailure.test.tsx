/**
 * `99-integration/agent-app-wiring` behaviour 6 — the App half of
 * `partial_failure_visible`.
 *
 * A feature that fails to start is reported and does not stop the rest. The
 * Agent half is `module_loader.rs` in symbiotd; this is the shell's side.
 */
import { describe, expect, it, vi } from "vitest";
import { createViewRegistry, type ViewDef, type ViewRegistry } from "./views";

const view = (id: string, order = 1): ViewDef => ({
  id,
  title: id,
  area: "main",
  order,
  render: () => null,
});

describe("partial_failure_visible", () => {
  it("a feature that throws is reported and does not stop the others", () => {
    const r = createViewRegistry();
    const err = vi.spyOn(console, "error").mockImplementation(() => {});

    expect(r.mount("user-layer", (reg) => reg.registerAll([view("alerts", 1)]))).toBe(true);
    // This one throws partway through.
    expect(
      r.mount("broken", (reg) => {
        reg.register(view("half", 2));
        throw new Error("its service was not configured");
      }),
    ).toBe(false);
    // The feature AFTER the failure still mounts, which is the claim — a
    // registry that threw would never reach this line.
    expect(r.mount("visual", (reg) => reg.registerAll([view("globe", 3)]))).toBe(true);

    const ids = r.all().map((v) => v.id);
    expect(ids).toContain("alerts");
    expect(ids).toContain("globe");
    // What the failed feature half-registered is rolled back, so the shell
    // does not show part of a feature that did not start.
    expect(ids).not.toContain("half");

    // Reported, with the reason, for the modules view.
    expect(r.failures()).toEqual([
      { feature: "broken", reason: "its service was not configured" },
    ]);

    // And in the CI log.
    expect(err).toHaveBeenCalledWith(
      expect.stringContaining('feature "broken" failed to mount'),
    );
    expect(err).toHaveBeenCalledWith(expect.stringContaining("not configured"));
    err.mockRestore();
  });

  it("a duplicate view id fails only its own feature", () => {
    const r = createViewRegistry();
    const err = vi.spyOn(console, "error").mockImplementation(() => {});

    r.mount("a", (reg) => reg.register(view("shared")));
    // The second feature claims a view id the first already has. Before
    // `mount` existed this threw out of startup and nothing after it loaded.
    expect(r.mount("b", (reg) => reg.register(view("shared")))).toBe(false);
    expect(r.mount("c", (reg) => reg.register(view("own")))).toBe(true);

    expect(r.all().map((v) => v.id).sort()).toEqual(["own", "shared"]);
    expect(r.failures().map((f) => f.feature)).toEqual(["b"]);
    expect(r.failures()[0].reason).toContain("already registered");
    err.mockRestore();
  });

  it("reports nothing when every feature mounts", () => {
    const r = createViewRegistry();
    const err = vi.spyOn(console, "error").mockImplementation(() => {});
    for (const [i, id] of ["a", "b", "c"].entries()) {
      expect(r.mount(id, (reg) => reg.register(view(id, i)))).toBe(true);
    }
    // An empty failure list is the normal case, and it must stay empty —
    // otherwise the modules view would always show a warning.
    expect(r.failures()).toEqual([]);
    expect(err).not.toHaveBeenCalled();
    expect(r.all()).toHaveLength(3);
    err.mockRestore();
  });

  it("several failures are all reported, in order", () => {
    const r = createViewRegistry();
    const err = vi.spyOn(console, "error").mockImplementation(() => {});
    const boom = (why: string) => (_r: ViewRegistry) => {
      throw new Error(why);
    };
    r.mount("one", boom("no socket"));
    r.mount("ok", (reg) => reg.register(view("fine")));
    r.mount("two", boom("no model"));

    // Both, not just the first: a shell that reported only one failure would
    // send the user chasing half the problem.
    expect(r.failures()).toEqual([
      { feature: "one", reason: "no socket" },
      { feature: "two", reason: "no model" },
    ]);
    expect(r.all().map((v) => v.id)).toEqual(["fine"]);
    err.mockRestore();
  });
});
