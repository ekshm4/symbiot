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
        });
        resolve({ call, onPush: (h) => pushHandlers.add(h), sock });
      } catch (e) {
        reject(e);
      }
    });
  });
}

const cors = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Headers": "content-type",
};

const server = http.createServer(async (req, res) => {
  const url = new URL(req.url, "http://localhost");

  if (url.pathname === "/status") {
    try {
      const agent = await connect();
      const status = await agent.call("system.status", {});
      agent.sock.end();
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
      const agent = await connect();
      const page = await agent.call("events.query", { limit });
      agent.sock.end();
      res.writeHead(200, { "content-type": "application/json", ...cors });
      res.end(JSON.stringify(page));
    } catch (e) {
      res.writeHead(502, { "content-type": "application/json", ...cors });
      res.end(JSON.stringify({ error: String(e?.message ?? e) }));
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
      endpoints: ["/status", "/query", "/events"], readonly: true })}`,
  );
});
