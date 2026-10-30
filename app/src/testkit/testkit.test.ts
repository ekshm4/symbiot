// Tests for the App testkit. Run with Node's own runner, no framework:
//   node --test --experimental-strip-types src/testkit/testkit.test.ts
// from the `app/` directory, with the repo root as cwd for fixture paths.

import { test } from "node:test";
import assert from "node:assert/strict";
import { FakeAgentClient, FakeAgentDirectory } from "./fakeAgent.ts";
import { loadScenario, loadTools } from "./fixtures.ts";

const ROOT = "../tools/fixtures";

test("loadScenario reads quiet_day and strips _t_ms", () => {
  const { events, offsets } = loadScenario("quiet_day", ROOT);
  assert.equal(events.length, 255);
  assert.equal(offsets.length, 255);
  assert.ok(events.every((e) => !("_t_ms" in e)), "_t_ms must be stripped");
  assert.equal(events[0].event.sequence, 1);
  assert.equal(events[0].event.category, "agent");
});

test("loadScenario keeps the event envelope the schema requires", () => {
  const { events } = loadScenario("quiet_day", ROOT);
  for (const e of events.slice(0, 20)) {
    for (const k of ["schema", "@timestamp", "event", "agent", "host", "symbiot"]) {
      assert.ok(k in e, `missing ${k}`);
    }
    for (const k of ["id", "ingested", "kind", "category", "type", "action",
                     "outcome", "module", "sequence"]) {
      assert.ok(k in e.event, `missing event.${k}`);
    }
  }
});

test("loadTools reads the descriptors, sorted", () => {
  const tools = loadTools(ROOT);
  assert.deepEqual(tools.map((t) => t.name),
    ["capture.pause", "capture.resume", "config.get", "system.modules"]);
});

test("queryEvents caps the limit the way tool-api.md §3 does", async () => {
  const { events, offsets } = loadScenario("quiet_day", ROOT);
  const c = new FakeAgentClient("a", { events, offsets });
  await assert.rejects(() => c.queryEvents({ limit: 5000 }), /limit must be/);
  await assert.rejects(() => c.queryEvents({ limit: 0 }), /limit must be/);
  const page = await c.queryEvents({ limit: 10 });
  assert.equal(page.items.length, 10);
  assert.equal(page.total, 255);
  assert.equal(page.truncated, true);
  c.dispose();
});

test("subscribe replays events in order and stops when disposed", async () => {
  const { events, offsets } = loadScenario("quiet_day", ROOT);
  const c = new FakeAgentClient("a", { events, offsets, speed: 100, batchSize: 20 });
  const seen: number[] = [];
  const stop = c.subscribe("events", null, (items) => {
    for (const i of items as typeof events) seen.push(i.event.sequence);
  });
  await new Promise((r) => setTimeout(r, 250));
  stop();
  c.dispose();
  assert.ok(seen.length > 0, "expected some events");
  assert.deepEqual(seen, [...seen].sort((a, b) => a - b), "must arrive in order");
});

test("subscribe refuses kinds the testkit cannot replay", () => {
  const c = new FakeAgentClient("a", {});
  assert.throws(() => c.subscribe("alerts", null, () => {}), /only replays/);
  c.dispose();
});

test("a viewer is refused a write, as operator-permissions requires", async () => {
  const tools = loadTools(ROOT);
  const viewer = new FakeAgentClient("v", { tools, role: "viewer" });
  const r = await viewer.call("capture.pause", {});
  assert.equal(r.ok, false);
  if (!r.ok) assert.equal(r.error.code, "ROLE_FORBIDDEN");
  const read = await viewer.call("system.modules", {});
  assert.equal(read.ok, true);
  viewer.dispose();
});

test("a write by an owner needs a plan rather than a faked result", async () => {
  const tools = loadTools(ROOT);
  const owner = new FakeAgentClient("o", { tools, role: "owner" });
  const r = await owner.call("capture.pause", {});
  assert.equal(r.ok, false);
  if (!r.ok) assert.equal(r.error.code, "NEEDS_PLAN");
  owner.dispose();
});

test("an unknown tool is NOT_FOUND", async () => {
  const c = new FakeAgentClient("a", { tools: loadTools(ROOT) });
  const r = await c.call("nope.nothing", {});
  assert.equal(r.ok, false);
  if (!r.ok) assert.equal(r.error.code, "NOT_FOUND");
  c.dispose();
});

test("unimplemented surfaces reject instead of resolving empty", async () => {
  const c = new FakeAgentClient("a", {});
  await assert.rejects(() => c.queryAlerts(), /not implemented/);
  await assert.rejects(() => c.plan(), /not implemented/);
  c.dispose();
});

test("status changes reach subscribers", () => {
  const c = new FakeAgentClient("a", {});
  let got = 0;
  const off = c.onStatus((s) => { got = s.latency.net_ms; });
  c.setStatus({ latency: { net_ms: 42, proc_ms: 2 } });
  assert.equal(got, 42);
  off();
  c.setStatus({ latency: { net_ms: 99, proc_ms: 2 } });
  assert.equal(got, 42, "unsubscribed callback must not fire");
  c.dispose();
});

test("the directory tracks agents and the active one", () => {
  const d = new FakeAgentDirectory();
  d.add("one", { hostname: "h1" });
  d.add("two", { hostname: "h2", role: "viewer" });
  assert.equal(d.activeId(), "one");
  assert.deepEqual(d.list().map((a) => a.name), ["h1", "h2"]);
  assert.equal(d.list()[1].role, "viewer");
  d.setActive("two");
  assert.equal(d.activeId(), "two");
  assert.throws(() => d.setActive("missing"), /no agent/);
  assert.equal(d.get("missing"), null);
  d.dispose();
});
