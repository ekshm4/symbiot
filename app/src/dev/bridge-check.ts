// Drives the App's Agent-facing code against a LIVE Agent, from Node, so the
// path the App's screens use can be checked without a browser.
//
//   npm run check:bridge          (from app/)
//
// It needs one thing running, and says so loudly if it is missing:
//
//   agent/symbiotd/target/release/symbiotd --dev
//
// The dev HTTP bridge is started and stopped by this script, because it is an
// implementation detail of the check rather than something an operator should
// have to remember; the Agent is not, because starting an Agent on someone's
// machine behind their back is not this script's business.
//
// Two halves, for two different reasons:
//
//  1. `BridgeAgentClient` over `tools/dev/bridge.mjs` — the App's screens'
//     actual code path: real status, stored events with a decodable ULID
//     timestamp, the 1000 limit, the bridge's refusal to write, live SSE.
//  2. `SocketRpc` straight onto the Agent's Unix socket — the four
//     `02-backend/01-agent-connections/agent-client` behaviours increment 0
//     pulls (1 handshake, 2 method mapping, 4 push batching, 5 request
//     deadline). These are properties of the wire and the bridge hides every
//     one of them: it does the handshake itself and re-shapes the rest into
//     HTTP, so checking them through it would only prove the bridge works.
//
// Nothing here is allowed to pass without having observed something. If the
// Agent is not listening the script exits non-zero before any check runs,
// rather than reporting an empty suite as a clean run.
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { BridgeAgentClient } from "./bridgeAgent.ts";
import { SocketRpc, isRpcFailure, silentSocket } from "./socketRpc.ts";
import type { PushBatch } from "./socketRpc.ts";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO = path.resolve(HERE, "../../..");
// `symbiotd --dev` puts everything under one directory and SYMBIOT_DEV_DIR
// moves it, so two --dev Agents (and two of these checks) do not collide.
const DEV_DIR = process.env["SYMBIOT_DEV_DIR"] ?? "/tmp/symbiot-dev";
const SOCKET = path.join(DEV_DIR, "symbiotd.sock");
const PORT = Number(process.env["SYMBIOT_BRIDGE_PORT"] ?? "5174");

const HOW_TO_START_AN_AGENT = `
No Agent is listening on ${SOCKET}.

Start one (unprivileged; it falls back from eBPF to the /proc poller, which is
enough for this check):

    cd ${REPO}/agent/symbiotd
    cargo build --offline --release
    ${DEV_DIR === "/tmp/symbiot-dev" ? "" : `SYMBIOT_DEV_DIR=${DEV_DIR} `}./target/release/symbiotd --dev

It prints SYMBIOTD_READY as JSON once the socket is up. Then re-run this check.
Set SYMBIOT_DEV_DIR to point at an Agent started somewhere else.
`;

const ok: string[] = [];
const bad: string[] = [];
function check(n: string, v: boolean, d = ""): void {
  (v ? ok : bad).push(n);
  console.log((v ? "  ok   " : "  FAIL ") + n + (d ? ` — ${d}` : ""));
}
/** The code of a rejection, or a marker, so a non-RpcFailure throw is never read as one. */
function codeOf(e: unknown): string {
  return isRpcFailure(e) ? e.code : `<not an RPC failure: ${String(e)}>`;
}
const sleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));
const HELLO = {
  client: "bridge-check",
  client_version: "0.1.0",
  protocol: "1.0",
  features: ["subscriptions"],
};

// ------------------------------------------------------------------ preflight
// A missing Agent must stop the run, not shrink it. A suite that quietly drops
// every check it cannot perform reports "0 failed" having tested nothing, which
// is the failure mode this project has already been bitten by twice.
if (!existsSync(SOCKET)) {
  console.error(HOW_TO_START_AN_AGENT);
  process.exit(1);
}
try {
  const probe = await SocketRpc.connect(SOCKET);
  await probe.request("system.hello", HELLO, 5000);
  probe.close();
} catch (e) {
  console.error(HOW_TO_START_AN_AGENT);
  console.error(`The socket exists but did not complete system.hello: ${codeOf(e)}`);
  process.exit(1);
}
console.log(`Agent socket: ${SOCKET}`);

// The bridge is this script's own child so the run is one command. It is
// read-only by construction (see tools/dev/bridge.mjs) and dies with the check.
const bridgeProc = spawn(
  process.execPath,
  [path.join(REPO, "tools/dev/bridge.mjs"), "--socket", SOCKET, "--port", String(PORT)],
  { stdio: ["ignore", "pipe", "pipe"] },
);
// Buffered from the moment it starts: a bridge that dies on EADDRINUSE writes
// its reason and exits before any later listener could be attached, and the
// diagnostic below is the only thing that explains the failure.
let bridgeErr = "";
bridgeProc.stderr.on("data", (b: Buffer) => (bridgeErr += b.toString()));
const bridgeReady = await new Promise<boolean>((resolve) => {
  const give_up = setTimeout(() => resolve(false), 10_000);
  bridgeProc.stdout.on("data", (b: Buffer) => {
    if (b.toString().includes("BRIDGE_READY")) {
      clearTimeout(give_up);
      resolve(true);
    }
  });
  bridgeProc.once("exit", () => {
    clearTimeout(give_up);
    resolve(false);
  });
});
if (!bridgeReady) {
  await sleep(200); // let the dying child's last stderr write land
  console.error(
    `\nThe dev bridge did not reach BRIDGE_READY on port ${PORT}.\n` +
      `Is something else already bound to it? Set SYMBIOT_BRIDGE_PORT to move it.\n` +
      `bridge stderr:\n${bridgeErr.trim() || "(none)"}\n`,
  );
  bridgeProc.kill("SIGTERM");
  process.exit(1);
}
console.log(`Dev bridge: http://127.0.0.1:${PORT}\n`);

let exitCode = 1;
try {
  // ------------------------------------------- the App's screens, via the bridge
  console.log("the App's screens, through tools/dev/bridge.mjs");
  const c = new BridgeAgentClient(`http://127.0.0.1:${PORT}`);
  // BridgeAgentClient polls status once a second and starts OFFLINE, so the
  // first poll has to have landed before status() means anything.
  await sleep(1500);
  const st = c.status();
  check("status comes from the real Agent", st.capture === "capturing", st.capture);
  check("version is reported", st.version !== "unknown", st.version);
  check("rss is real", (st as unknown as { rss_mb: number }).rss_mb > 0,
    String((st as unknown as { rss_mb: number }).rss_mb));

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
  // This expected REMOTE_NOT_ALLOWED, which is what the Agent said back when
  // a write over the bridge was refused for being remote. It now answers
  // NEEDS_PLAN — a write tool reached through `tools.call` is refused for
  // being a WRITE, before anything about who is asking. That is the stronger
  // answer and the one P2 actually requires: no caller, local or not, gets to
  // skip plan → confirm by calling the tool directly.
  //
  // Both are refusals, so either keeps the check honest; naming both is what
  // keeps it from failing the next time the Agent picks the more precise one.
  const refused = ["NEEDS_PLAN", "REMOTE_NOT_ALLOWED"];
  check("the bridge cannot write without a plan",
    w.ok === false && refused.includes(w.error.code),
    w.ok ? "it was ACCEPTED" : `${w.error.code}: ${w.error.message ?? ""}`);

  // Live stream.
  const seen: number[] = [];
  const stop = c.subscribe("events", null, (items) => {
    for (const e of items as { event: { sequence: number } }[]) seen.push(e.event.sequence);
  });
  // Processes that live long enough for the /proc poller (250 ms) to see them.
  for (const _ of [1, 2, 3]) spawn("/bin/sleep", ["2"]);
  await sleep(9000);
  stop();
  check("live events arrived over SSE", seen.length > 0, `${seen.length} events`);
  check("and in order",
    JSON.stringify(seen) === JSON.stringify([...seen].sort((a, b) => a - b)));
  c.dispose();

  // ------------------------------------- agent-client behaviour 1: the handshake
  console.log("\nagent-client behaviour 1 — handshake and protocol version");
  const live = await SocketRpc.connect(SOCKET);
  const hello = (await live.request("system.hello", HELLO, 5000)) as {
    protocol?: string;
    agent?: { hostname?: string; version?: string; id?: string };
    role?: string;
  };
  check("system.hello agrees protocol 1.0", hello.protocol === "1.0", String(hello.protocol));
  check("the handshake carries the Agent's identity and version",
    typeof hello.agent?.version === "string" && hello.agent.version.length > 0 &&
      typeof hello.agent?.hostname === "string" && hello.agent.hostname.length > 0,
    `${hello.agent?.hostname} v${hello.agent?.version} role=${hello.role}`);

  // Without this, a client that forgot the handshake would appear to work and
  // the Agent's one authentication point would be decorative.
  const unauth = await SocketRpc.connect(SOCKET);
  try {
    await unauth.request("system.status", {}, 5000);
    check("a method before system.hello is refused", false, "it was answered");
  } catch (e) {
    check("a method before system.hello is NOT_AUTHENTICATED",
      codeOf(e) === "NOT_AUTHENTICATED", codeOf(e));
  }
  unauth.close();

  // A client built against a future protocol must be told so, not served a
  // version it cannot read. Refusing the MAJOR is the whole point: 1.9 would be
  // fine, 2.0 is not.
  const future = await SocketRpc.connect(SOCKET);
  try {
    await future.request("system.hello", { ...HELLO, protocol: "2.0" }, 5000);
    check("a protocol major other than 1 is refused", false, "2.0 was accepted");
  } catch (e) {
    check("a protocol major other than 1 is PROTOCOL_VERSION",
      codeOf(e) === "PROTOCOL_VERSION", codeOf(e));
  }
  future.close();

  // --------------------------------- agent-client behaviour 2: methods mapped
  console.log("\nagent-client behaviour 2 — the client's methods map onto the Agent's");
  const status = (await live.request("system.status", {}, 5000)) as {
    capture?: string;
    version?: string;
    modules?: { id?: string }[];
  };
  check("status()  -> system.status",
    status.capture === "capturing" && Array.isArray(status.modules) &&
      status.modules.length > 0,
    `capture=${status.capture} modules=${status.modules?.map((m) => m.id).join(",")}`);

  const toolList = (await live.request("tools.list", {}, 5000)) as {
    tools?: { name?: string; effect?: string; timeout_ms?: number }[];
  };
  const tools = toolList.tools ?? [];
  check("tools()   -> tools.list",
    tools.length > 0 &&
      tools.every((t) => typeof t.name === "string" && typeof t.effect === "string" &&
        typeof t.timeout_ms === "number"),
    `${tools.length} descriptors: ${tools.map((t) => t.name).join(", ")}`);

  const query = (await live.request("events.query", { limit: 5 }, 5000)) as {
    items?: unknown[];
    cursor?: string | null;
  };
  check("queryEvents() -> events.query, answering {items, cursor}",
    Array.isArray(query.items) && query.items.length > 0 && "cursor" in query,
    `${query.items?.length} items, cursor=${query.cursor}`);

  // system.modules is a TOOL, not a top-level method. Both halves are checked,
  // because a client that called it as a method would get NOT_FOUND and could
  // report "this Agent has no modules" instead of "I asked the wrong way".
  const modules = (await live.request(
    "tools.call", { tool: "system.modules", args: {} }, 5000,
  )) as { modules?: unknown[] };
  check("call()    -> tools.call, and system.modules is reached as a tool",
    Array.isArray(modules.modules) && modules.modules.length === status.modules?.length,
    `${modules.modules?.length} modules, matching system.status`);
  try {
    await live.request("system.modules", {}, 5000);
    check("system.modules is NOT a top-level method", false, "it was answered");
  } catch (e) {
    check("system.modules is NOT a top-level method (NOT_FOUND)",
      codeOf(e) === "NOT_FOUND", codeOf(e));
  }

  // Behaviour 2's other half: the string error code survives the round trip.
  // If it did not, every failure would reach the screens as a generic one and
  // the App could not tell "you asked wrongly" from "the Agent broke".
  try {
    await live.request("events.query", { limit: 5000 }, 5000);
    check("the error code survives the round trip", false, "limit 5000 was accepted");
  } catch (e) {
    check("the error code survives the round trip (INVALID_ARGS)",
      codeOf(e) === "INVALID_ARGS", codeOf(e));
  }
  try {
    await live.request("no.such.method", {}, 5000);
    check("an unimplemented method is NOT_FOUND", false, "it was answered");
  } catch (e) {
    check("an unimplemented method is NOT_FOUND", codeOf(e) === "NOT_FOUND", codeOf(e));
  }

  // ----------------------------- agent-client behaviour 4: subscriptions batch
  console.log("\nagent-client behaviour 4 — live events arrive batched");
  const subConn = await SocketRpc.connect(SOCKET);
  await subConn.request("system.hello", HELLO, 5000);
  const batches: PushBatch[] = [];
  subConn.onPush((b) => batches.push(b));
  const sub = (await subConn.request("events.subscribe", {}, 5000)) as {
    subscription?: string;
  };
  check("subscribe() -> events.subscribe", typeof sub.subscription === "string",
    String(sub.subscription));
  // A burst, so several events fall inside one 100 ms flush window. One event
  // per push would satisfy "events arrived" while proving nothing about
  // batching, which is the behaviour under test: unbatched pushes are what
  // melts the App's render loop under load.
  for (let i = 0; i < 12; i++) spawn("/bin/sleep", ["1"]);
  await sleep(4000);
  const biggest = batches.reduce((m, b) => Math.max(m, b.items.length), 0);
  check("events.push notifications arrived", batches.length > 0, `${batches.length} pushes`);
  check("every push carries subscription, items and a dropped count",
    batches.length > 0 && batches.every((b) =>
      b.subscription === sub.subscription && Array.isArray(b.items) &&
      typeof b.dropped === "number"),
    `subscription=${batches[0]?.subscription} dropped=${batches[0]?.dropped}`);
  check("at least one push carried more than one event, so they are batched",
    biggest > 1,
    `largest batch ${biggest} items across ${batches.length} pushes ` +
      `(${batches.map((b) => b.items.length).join("+")})`);
  // event-subscriptions behaviour 1's cap. A push over it would mean the batcher
  // is not bounding its flush, which is the other half of protecting the App.
  check("no push exceeded the 200-item cap", biggest <= 200, `largest ${biggest}`);
  subConn.close();

  // -------------------------------- agent-client behaviour 5: request deadline
  console.log("\nagent-client behaviour 5 — a request that gets no answer times out");
  // The control. Without it a TIMEOUT below would be indistinguishable from a
  // deadline so short that nothing could ever answer inside it.
  const t0 = Date.now();
  await live.request("system.status", {}, 3000);
  const answered = Date.now() - t0;
  check("the same request answers well inside the same deadline",
    answered < 1000, `${answered} ms against a 3000 ms deadline`);

  // The real Agent, given a request it will never answer: an unterminated
  // frame. `toolapi.rs` reads with BufReader::lines(), so the bytes sit in its
  // buffer and are never dispatched. This connection is poisoned afterwards --
  // anything else written to it becomes a continuation of that line -- so it
  // gets one of its own.
  const stalled = await SocketRpc.connect(SOCKET);
  await stalled.request("system.hello", HELLO, 5000);
  const t1 = Date.now();
  try {
    await stalled.requestUnterminated("system.status", {}, 2000);
    check("an unanswered request to the real Agent times out", false, "it was answered");
  } catch (e) {
    const waited = Date.now() - t1;
    check("an unanswered request to the real Agent times out with TIMEOUT",
      codeOf(e) === "TIMEOUT" && waited >= 1900 && waited < 4000,
      `${codeOf(e)} after ${waited} ms (deadline 2000 ms)`);
  }
  stalled.close();

  // A peer that answers nothing at all, which is what a wedged Agent looks
  // like from the App. It must end in TIMEOUT too, not in a wait with no end.
  const quietPath = path.join(tmpdir(), `symbiot-bridge-check-silent-${process.pid}.sock`);
  const quiet = await silentSocket(quietPath);
  const mute = await SocketRpc.connect(quietPath);
  const t2 = Date.now();
  try {
    await mute.request("system.hello", HELLO, 1500);
    check("a silent peer times out", false, "it answered");
  } catch (e) {
    const waited = Date.now() - t2;
    check("a silent peer times out with TIMEOUT rather than hanging",
      codeOf(e) === "TIMEOUT" && waited >= 1400 && waited < 3500,
      `${codeOf(e)} after ${waited} ms (deadline 1500 ms)`);
  }
  mute.close();
  quiet.close();
  live.close();

  // A suite that ran nothing must not report success. This is the guard against
  // the exact vacuous pass the comments above keep naming.
  if (ok.length + bad.length === 0) {
    console.error("\nno checks ran at all — refusing to report a pass");
    exitCode = 1;
  } else {
    console.log(`\n${ok.length} passed, ${bad.length} failed`);
    exitCode = bad.length ? 1 : 0;
  }
} catch (e) {
  // An exception is a failed run, never a short one: a check that threw was not
  // a check that passed.
  console.error(`\nthe check threw before finishing: ${String(e)}`);
  if (e instanceof Error && e.stack) console.error(e.stack);
  console.error(`${ok.length} passed, ${bad.length} failed, then it stopped`);
  exitCode = 1;
} finally {
  bridgeProc.kill("SIGTERM");
}
process.exit(exitCode);
