// A minimal newline-delimited JSON-RPC 2.0 client over a Unix socket, for
// `bridge-check.ts`.
//
// DEVELOPMENT ONLY, and deliberately NOT the App's client: the shipped App
// reaches the socket through Tauri and `app/agent-client` (Rust). This exists
// because `02-backend/01-agent-connections/agent-client` behaviours 1, 2, 4
// and 5 are properties of the *wire* — the handshake, the method names, the
// push batching and the request deadline — and `bridgeAgent.ts` cannot observe
// any of them: `tools/dev/bridge.mjs` performs the handshake on the App's
// behalf and re-shapes everything into HTTP. Checking those four behaviours
// against the bridge would only ever confirm that the bridge works, which is
// exactly the kind of vacuous pass this repo has been bitten by.
//
// It is a checking instrument, so it is as literal as possible: it sends what
// it is told to send and reports what came back, with no retries and no
// defaults that could paper over a wrong answer.

import net from "node:net";

/** The `data.code` string from `tool-schema.md` §3, not the numeric JSON-RPC code. */
export interface RpcFailure {
  /** `INVALID_ARGS`, `NOT_FOUND`, `PROTOCOL_VERSION`, `TIMEOUT`, … */
  code: string;
  message: string;
}

export function isRpcFailure(e: unknown): e is RpcFailure {
  return typeof e === "object" && e !== null && typeof (e as RpcFailure).code === "string";
}

/** An `events.push` notification's params: `event-subscriptions` behaviours 1 and 2. */
export interface PushBatch {
  subscription: string;
  items: unknown[];
  dropped: number;
}

interface Waiter {
  resolve: (v: unknown) => void;
  reject: (e: RpcFailure) => void;
  timer: ReturnType<typeof setTimeout>;
}

export class SocketRpc {
  private sock: net.Socket;
  private buf = "";
  private nextId = 0;
  private waiters = new Map<number, Waiter>();
  private pushHandlers = new Set<(b: PushBatch) => void>();
  private closed = false;

  private constructor(sock: net.Socket) {
    this.sock = sock;
    sock.setEncoding("utf8");
    sock.on("data", (chunk: string) => this.onData(chunk));
    // A peer that goes away must fail every waiter at once. Leaving them to
    // their individual deadlines would turn "the Agent died" into "everything
    // is slow", and a check would then report a timeout for a connection that
    // is simply gone.
    sock.on("close", () => this.failAll("INTERNAL", "the Agent closed the connection"));
    sock.on("error", (e) => this.failAll("INTERNAL", `socket error: ${e.message}`));
  }

  static connect(path: string): Promise<SocketRpc> {
    return new Promise((resolve, reject) => {
      const sock = net.createConnection(path);
      sock.once("error", (e) => reject(e));
      sock.once("connect", () => {
        sock.removeAllListeners("error");
        resolve(new SocketRpc(sock));
      });
    });
  }

  private onData(chunk: string): void {
    this.buf += chunk;
    let nl: number;
    // Newline-delimited: a frame that arrived split across reads is left in the
    // buffer rather than parsed as truncated JSON.
    while ((nl = this.buf.indexOf("\n")) >= 0) {
      const line = this.buf.slice(0, nl);
      this.buf = this.buf.slice(nl + 1);
      if (!line.trim()) continue;
      let msg: Record<string, unknown>;
      try {
        msg = JSON.parse(line) as Record<string, unknown>;
      } catch {
        // A frame this client cannot parse is a protocol failure, not noise, so
        // it is surfaced rather than skipped: silently dropping it would make a
        // malformed reply look like a timeout.
        this.failAll("INTERNAL", `unparseable frame from the Agent: ${line.slice(0, 200)}`);
        return;
      }
      if (msg["method"] === "events.push") {
        for (const h of this.pushHandlers) h(msg["params"] as PushBatch);
        continue;
      }
      const id = msg["id"];
      if (typeof id !== "number") continue;
      const w = this.waiters.get(id);
      if (!w) continue;
      this.waiters.delete(id);
      clearTimeout(w.timer);
      const e = msg["error"] as
        | { code: number; message: string; data?: { code?: string } }
        | undefined;
      if (e) {
        // The string code in `data.code` is the one the App's contract names;
        // the numeric one is JSON-RPC's. Behaviour 2 is about the string code
        // surviving the round trip, so that is what is reported — and it is NOT
        // defaulted, because a missing `data.code` is itself a protocol bug and
        // must not be reported as some plausible code.
        w.reject({ code: e.data?.code ?? `<no data.code, rpc ${e.code}>`, message: e.message });
      } else {
        w.resolve(msg["result"]);
      }
    }
  }

  private failAll(code: string, message: string): void {
    this.closed = true;
    for (const [, w] of this.waiters) {
      clearTimeout(w.timer);
      w.reject({ code, message });
    }
    this.waiters.clear();
  }

  /**
   * One request, with a deadline. `agent-client` behaviour 5: a request that
   * gets no answer must reject with `TIMEOUT`, never hang — a hung request in
   * the App is a screen that shows stale data for ever with no error.
   */
  request(method: string, params: unknown, timeoutMs: number): Promise<unknown> {
    return this.send(method, params, timeoutMs, true);
  }

  /**
   * The same request written WITHOUT its terminating newline.
   *
   * This is how a request that the real Agent will never answer is produced
   * without having to fake anything: `toolapi.rs` reads the socket with
   * `BufReader::lines()`, so an unterminated frame sits in the Agent's buffer
   * and is never dispatched. The bytes arrive, the Agent is healthy, and the
   * answer never comes — which is precisely the condition behaviour 5 exists
   * for, and it cannot be reached with a well-formed request because this Agent
   * answers every method it knows and `NOT_FOUND`s the rest.
   */
  requestUnterminated(method: string, params: unknown, timeoutMs: number): Promise<unknown> {
    return this.send(method, params, timeoutMs, false);
  }

  private send(
    method: string,
    params: unknown,
    timeoutMs: number,
    terminate: boolean,
  ): Promise<unknown> {
    if (this.closed) {
      const gone: RpcFailure = {
        code: "INTERNAL",
        message: "this connection is already closed",
      };
      return Promise.reject(gone);
    }
    const id = ++this.nextId;
    const frame = JSON.stringify({ jsonrpc: "2.0", id, method, params });
    return new Promise<unknown>((resolve, reject) => {
      const timer = setTimeout(() => {
        this.waiters.delete(id);
        const late: RpcFailure = {
          code: "TIMEOUT",
          message: `${method} got no answer within ${timeoutMs} ms`,
        };
        reject(late);
      }, timeoutMs);
      this.waiters.set(id, { resolve, reject, timer });
      this.sock.write(terminate ? frame + "\n" : frame);
    });
  }

  onPush(h: (b: PushBatch) => void): void {
    this.pushHandlers.add(h);
  }

  close(): void {
    this.closed = true;
    for (const [, w] of this.waiters) clearTimeout(w.timer);
    this.waiters.clear();
    this.sock.destroy();
  }
}

/**
 * A Unix socket that accepts a connection and then says nothing, ever.
 *
 * Behaviour 5's other half: the Agent above has the request and chooses not to
 * answer; here the peer never answers anything at all. Both must end in
 * `TIMEOUT` rather than a wait with no end, because the App cannot tell the two
 * apart and must not hang on either.
 */
export function silentSocket(path: string): Promise<{ close: () => void }> {
  return new Promise((resolve, reject) => {
    // Held open deliberately: a server that ended the connection would make the
    // client fail fast for the WRONG reason (peer closed, not peer silent), and
    // the check would pass without ever exercising the deadline.
    const held: net.Socket[] = [];
    const server = net.createServer((s) => held.push(s));
    server.once("error", reject);
    server.listen(path, () => {
      resolve({
        close: () => {
          for (const s of held) s.destroy();
          server.close();
        },
      });
    });
  });
}
