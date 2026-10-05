// Load the shared fixtures (`tools/fixtures/`) for the testkit, so the fakes
// and `mock-agent` are driven by the same data. Node-only: the browser build
// never reads the filesystem.

import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import type { SymbiotEvent, ToolDescriptor } from "../contracts/types";

export interface LoadedScenario {
  events: SymbiotEvent[];
  offsets: number[];
}

/**
 * Read a scenario's JSONL. `_t_ms` is fixture metadata and is stripped before
 * delivery (fixtures.md §3), so it is returned separately rather than left on
 * the events where a screen might read it.
 *
 * Throws if `event.sequence` is not monotonic in delivery order, which is the
 * same refusal mock-agent makes: replaying a stream the contract forbids would
 * let a screen pass against data a real Agent cannot produce.
 */
export function loadScenario(name: string, fixturesRoot = "tools/fixtures"): LoadedScenario {
  const path = join(fixturesRoot, "scenarios", name, "events.jsonl");
  const lines = readFileSync(path, "utf8").split("\n").filter((l) => l.trim() !== "");

  const rows = lines.map((line, i) => {
    const v = JSON.parse(line) as SymbiotEvent & { _t_ms?: number };
    if (typeof v._t_ms !== "number") {
      throw new Error(`${path}:${i + 1} has no numeric _t_ms`);
    }
    const t = v._t_ms;
    delete v._t_ms;
    return { t, event: v as SymbiotEvent };
  });

  rows.sort((a, b) => a.t - b.t);
  rows.forEach((r, i) => {
    if (r.event.event.sequence !== i + 1) {
      throw new Error(
        `${path}: event.sequence must be monotonic in delivery order; ` +
          `position ${i + 1} of the sorted stream has sequence ${r.event.event.sequence}`,
      );
    }
  });

  return { events: rows.map((r) => r.event), offsets: rows.map((r) => r.t) };
}

/** Read every tool descriptor under `tools/fixtures/tools/`, sorted by name. */
export function loadTools(fixturesRoot = "tools/fixtures"): ToolDescriptor[] {
  const dir = join(fixturesRoot, "tools");
  return readdirSync(dir)
    .filter((f) => f.endsWith(".json"))
    .map((f) => JSON.parse(readFileSync(join(dir, f), "utf8")) as ToolDescriptor)
    .sort((a, b) => a.name.localeCompare(b.name));
}
