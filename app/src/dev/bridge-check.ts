// Drives BridgeAgentClient against a live Agent + bridge, from Node, so the
// path the App's screens use can be checked without a browser.
//
//   ./agent/symbiotd/target/release/symbiotd --dev &
//   node tools/dev/bridge.mjs --socket /tmp/symbiot-dev/symbiotd.sock &
//   node --experimental-strip-types app/src/dev/bridge-check.ts
//
// 11 checks: real status, stored events with a decodable ULID timestamp, the
// 1000 limit, the bridge's refusal to write, and live SSE events in order.
import { BridgeAgentClient } from "./bridgeAgent.ts";

const c = new BridgeAgentClient("http://127.0.0.1:5174");
const ok: string[] = [], bad: string[] = [];
function check(n: string, v: boolean, d = ""): void {
  (v ? ok : bad).push(n);
  console.log((v ? "  ok   " : "  FAIL ") + n + (d ? ` — ${d}` : ""));
}

await new Promise((r) => setTimeout(r, 1500));
const st = c.status();
check("status comes from the real Agent", st.capture === "capturing", st.capture);
check("version is reported", st.version !== "unknown", st.version);
check("rss is real", (st as any).rss_mb > 0, String((st as any).rss_mb));

const page = await c.queryEvents({ limit: 5 });
check("queryEvents returns stored events", page.items.length > 0, `${page.items.length}`);
check("events carry the envelope",
  page.items.every((e) => e.schema && e.event && e.agent && e.host));
const id = page.items[0]?.event.id ?? "";
check("event.id is a 26-char ULID", id.length === 26, id);
const A32 = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const ms = [...id.slice(0, 10)].reduce((a, ch) => a * 32 + A32.indexOf(ch), 0);
check("and its timestamp decodes to about now", Math.abs(Date.now() - ms) < 120_000,
  new Date(ms).toISOString());

try {
  await c.queryEvents({ limit: 5000 });
  check("limit over 1000 is refused", false, "it was accepted");
} catch {
  check("limit over 1000 is refused", true);
}

const w = await c.call("capture.pause");
check("the bridge refuses writes", w.ok === false && (w as any).error.code === "REMOTE_NOT_ALLOWED");

// Live stream.
const seen: number[] = [];
const stop = c.subscribe("events", null, (items) => {
  for (const e of items as any[]) seen.push(e.event.sequence);
});
const { spawn } = await import("node:child_process");
// Processes that live long enough for the /proc poller to see them.
for (const _ of [1, 2, 3]) spawn("/bin/sleep", ["2"]);
await new Promise((r) => setTimeout(r, 9000));
stop();
check("live events arrived over SSE", seen.length > 0, `${seen.length} events`);
check("and in order", JSON.stringify(seen) === JSON.stringify([...seen].sort((a, b) => a - b)));
c.dispose();
console.log(`\n${ok.length} passed, ${bad.length} failed`);
process.exit(bad.length ? 1 : 0);
