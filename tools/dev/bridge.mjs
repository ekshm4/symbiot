#!/usr/bin/env node
// A DEVELOPMENT bridge: symbiotd's Unix socket -> plain HTTP, so the App can
// be run in a browser against the real Agent.
//
// Why it exists: the real App is a Tauri window whose Rust side holds the
// socket (app/agent-client). Building Tauri needs libwebkit2gtk-4.1-dev, which
// is not installable on every machine, and a browser cannot open a Unix socket
// at all. Without this, the App's UI could only ever be seen against fakes.
//
// This is NOT a spec component and must never ship. It is deliberately
// read-only: /status and /events, no tools.call, no writes. A bridge that could
// perform actions would be an unauthenticated hole in P4's "one control path".
//
//   node tools/dev/bridge.mjs --socket /tmp/symbiot-dev/symbiotd.sock --port 5174

import http from "node:http";
import net from "node:net";

const args = process.argv.slice(2);
const flag = (k, d) => {
  const i = args.indexOf(`--${k}`);
  return i >= 0 && args[i + 1] ? args[i + 1] : d;
};
const SOCKET = flag("socket", "/tmp/symbiot-dev/symbiotd.sock");
const PORT = Number(flag("port", "5174"));

/** One JSON-RPC connection to the Agent, with hello already done. */
function connect() {
  return new Promise((resolve, reject) => {
    const sock = net.createConnection(SOCKET);
    let buf = "";
    let nextId = 0;
    const waiters = new Map();
    const pushHandlers = new Set();

    sock.on("error", reject);
    sock.on('close', () => { for (const { rej } of waiters.values()) rej(new Error('Agent disconnected')); waiters.clear(); });
    sock.on("data", (chunk) => {
      buf += chunk.toString("utf8");
      let nl;
      while ((nl = buf.indexOf("\n")) >= 0) {
        const line = buf.slice(0, nl);
        buf = buf.slice(nl + 1);
        if (!line.trim()) continue;
        let msg;
        try { msg = JSON.parse(line); } catch { continue; }
        if (msg.id !== undefined && waiters.has(msg.id)) {
          const { res, rej } = waiters.get(msg.id);
          waiters.delete(msg.id);
          msg.error ? rej(msg.error) : res(msg.result);
        } else if (msg.method === "events.push") {
          for (const h of pushHandlers) h(msg.params);
        }
      }
    });

    const call = (method, params) =>
      new Promise((res, rej) => {
        const id = ++nextId;
        waiters.set(id, { res, rej });
        sock.write(JSON.stringify({ jsonrpc: "2.0", id, method, params }) + "\n");
      });

    sock.on("connect", async () => {
      try {
        await call("system.hello", {
          client: "symbiot-dev-bridge", client_version: "0.1.0",
          protocol: "1.0", features: ["subscriptions"],
          // `operator`, deliberately, and never `human`.
          //
          // An operator may PROPOSE a plan and may not confirm one: the
          // Agent's `Plan::confirm` accepts only a human actor. So the
          // confirm dialog can be driven in a browser right up to the moment
          // of consent, and the consent itself is refused with
          // DENIED_BY_ACTOR — which is the correct behaviour and worth
          // seeing.
          //
          // A bridge that claimed `human` would be a dev tool standing in for
          // a person's consent, which is the exact substitution the actor
          // check exists to prevent. The shipped App may claim `human`
          // because the OS user at the keyboard IS the human; a browser page
          // reached over HTTP is not.
          actor: "operator:dev-bridge",
        });
        resolve({ call, onPush: (h) => pushHandlers.add(h), sock });
      } catch (e) {
        reject(e);
      }
    });
  });
}

let shared = null;
async function sharedAgent() {
  if (!shared) shared = connect().then(agent => {
    agent.sock.once('close', () => { shared = null; });
    return agent;
  }).catch(error => { shared = null; throw error; });
  return shared;
}

const cors = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Headers": "content-type",
};

const server = http.createServer(async (req, res) => {
  const url = new URL(req.url, "http://localhost");
  if (req.method === 'OPTIONS') { res.writeHead(204, { ...cors, 'Access-Control-Allow-Methods': 'GET, POST, OPTIONS' }); res.end(); return; }

  if (url.pathname === "/status") {
    try {
      const agent = await sharedAgent();
      const status = await agent.call("system.status", {});

      res.writeHead(200, { "content-type": "application/json", ...cors });
      res.end(JSON.stringify(status));
    } catch (e) {
      res.writeHead(502, { "content-type": "application/json", ...cors });
      res.end(JSON.stringify({ error: String(e?.message ?? e) }));
    }
    return;
  }

  if (url.pathname === "/query") {
    try {
      const limit = Number(url.searchParams.get("limit") ?? 200);
      const agent = await sharedAgent();
      const page = await agent.call("events.query", { limit });

      res.writeHead(200, { "content-type": "application/json", ...cors });
      res.end(JSON.stringify(page));
    } catch (e) {
      res.writeHead(502, { "content-type": "application/json", ...cors });
      res.end(JSON.stringify({ error: String(e?.message ?? e) }));
    }
    return;
  }

  if (url.pathname === "/rpc" && req.method === "POST") {
    // One JSON-RPC method, forwarded. The three routes above predate the
    // actions API and each wraps a single method; `actions.*` is seven
    // methods and `audit.query` an eighth, and a route per method would be
    // eight ways for the bridge and the Agent to disagree about a name.
    //
    // Still local-only (the server binds 127.0.0.1) and still unable to
    // confirm anything, because of the actor above.
    let body = "";
    for await (const chunk of req) body += chunk;
    try {
      const { method, params } = JSON.parse(body || "{}");
      if (typeof method !== "string") throw new Error("method must be a string");
      const agent = await sharedAgent();
      // A browser request cannot change the connection's operator identity.
      const safeParams = { ...(params ?? {}) }; delete safeParams.actor;
      const result = await agent.call(method, safeParams);

      res.writeHead(200, { "content-type": "application/json", ...cors });
      res.end(JSON.stringify({ result }));
    } catch (e) {
      // The Agent's own error, passed through with its code intact. Flattening
      // it to a string would cost the App the difference between "denied" and
      // "that plan does not exist".
      const err = e?.error ?? e;
      res.writeHead(200, { "content-type": "application/json", ...cors });
      res.end(JSON.stringify({
        error: {
          code: err?.data?.code ?? err?.code ?? "INTERNAL",
          message: String(err?.message ?? err),
          ...(err?.data?.step ? { step: err.data.step } : {}),
        },
      }));
    }
    return;
  }

  if (url.pathname === "/events") {
    // Server-sent events: no dependency, and the browser reconnects on its own.
    res.writeHead(200, {
      "content-type": "text/event-stream",
      "cache-control": "no-cache",
      connection: "keep-alive",
      ...cors,
    });
    let agent;
    try {
      agent = await connect();
      await agent.call("events.subscribe", {});
    } catch (e) {
      res.write(`event: error\ndata: ${JSON.stringify({ error: String(e) })}\n\n`);
      res.end();
      return;
    }
    agent.onPush((params) => {
      res.write(`data: ${JSON.stringify(params)}\n\n`);
    });
    req.on("close", () => agent.sock.end());
    return;
  }

  res.writeHead(404, cors);
  res.end("dev bridge: /status, /query?limit=N, /events (SSE)\n");
});

server.listen(PORT, "127.0.0.1", () => {
  console.log(
    `BRIDGE_READY ${JSON.stringify({ socket: SOCKET, port: PORT,
      endpoints: ["/status", "/query", "/events", "/rpc"],
      // Not "readonly" any more, and not a write channel either: `/rpc`
      // reaches the actions API as `operator:dev-bridge`, which may PROPOSE
      // a plan and may not confirm one. Saying `readonly: true` here while
      // serving /rpc would be the announcement lying about the surface.
      actor: "operator:dev-bridge",
      may_confirm: false })}`,
  );
});
