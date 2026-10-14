// An `AgentClient` backed by `tools/dev/bridge.mjs`, so the App's screens can
// be run in a browser against the REAL Agent.
//
// DEVELOPMENT ONLY. The shipped App talks to the socket through Tauri and
// `app/agent-client`; this exists because Tauri cannot be built on every
// machine and a browser cannot open a Unix socket. It implements the same
// interface the screens already use, so nothing in them changes.
//
// Like the bridge, it is read-only: `call` refuses rather than pretending a
// write happened.

import type {
  AgentClient, AgentStatus, ActorType, Condition, EventQuery, Page,
  SymbiotEvent, ToolDescriptor, ToolResult,
} from "../contracts/types";

const OFFLINE: AgentStatus = {
  capture: "offline",
  latency: { net_ms: 0, proc_ms: 0 },
  modules: [],
  dropped: 0,
  kill_switch: "off",
  active_profile: "unknown",
  version: "unknown",
  remote_operator_enabled: false,
  cloud_sources_enabled: false,
  deep_inspection: { enabled: false, apps: 0 },
  route_probes_enabled: false,
};

export class BridgeAgentClient implements AgentClient {
  readonly id = "bridge";
  readonly info: { hostname: string; version: string; role: "owner" | "viewer" };

  private base: string;
  private current: AgentStatus = OFFLINE;
  private statusCbs = new Set<(s: AgentStatus) => void>();
  private poll: ReturnType<typeof setInterval> | null = null;
  // Every open stream, not just the newest. A single slot meant a second
  // `subscribe` overwrote the first controller, so `dispose` aborted only one
  // and the other stream stayed open — holding a connection and a live
  // subscription on the Agent for the rest of the process's life.
  private sources = new Set<AbortController>();

  constructor(base: string) {
    this.base = base.replace(/\/$/, "");
    this.info = { hostname: "via dev bridge", version: "unknown", role: "owner" };
    void this.refresh();
    // system.push does not cross the bridge, so status is polled. Once a
    // second, matching status-bar behaviour 2's display rate — polling faster
    // would not make the pill more current, because the pill is what this is
    // for.
    this.poll = setInterval(() => void this.refresh(), 1000);
  }

  private async refresh(): Promise<void> {
    try {
      const r = await fetch(`${this.base}/status`);
      if (!r.ok) throw new Error(`status ${r.status}`);
      const s = (await r.json()) as AgentStatus;
      this.current = s;
      (this.info as { hostname: string }).hostname =
        (s as unknown as { host?: string }).host ?? this.info.hostname;
      (this.info as { version: string }).version = s.version;
    } catch {
      // The Agent is not reachable. Report OFFLINE rather than the last known
      // state: status-bar behaviour 7 exists so a stale pill never claims the
      // machine is being watched when nothing is watching it.
      this.current = OFFLINE;
    }
    for (const cb of this.statusCbs) cb(this.current);
  }

  status(): AgentStatus {
    return this.current;
  }

  /**
   * One JSON-RPC method, through the bridge's `/rpc` route.
   *
   * Not part of `AgentClient`: that interface carries `tools.call` and the
   * event query, and the `actions.*` / `audit.query` methods in
   * `tool-api.md` §1 are not on it. This is the transport
   * `createActionsAgent` needs, kept on the dev client because the shipped
   * App reaches the same methods through Tauri.
   *
   * It rejects with the Agent's OWN error object (`{code, message, step?}`),
   * not an `Error`: the difference between DENIED_BY_ACTOR and NOT_FOUND is
   * what the confirm flow branches on, and a thrown string loses it.
   */
  rpc = async (method: string, params: object): Promise<unknown> => {
    const r = await fetch(`${this.base}/rpc`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ method, params }),
    });
    if (!r.ok) {
      throw { code: "INTERNAL", message: `the bridge answered ${r.status}` };
    }
    const body = (await r.json()) as {
      result?: unknown;
      error?: { code: string; message: string; step?: string };
    };
    if (body.error) throw body.error;
    return body.result;
  };

  onStatus(cb: (s: AgentStatus) => void): () => void {
    this.statusCbs.add(cb);
    return () => this.statusCbs.delete(cb);
  }

  async queryEvents(q: EventQuery): Promise<Page<SymbiotEvent>> {
    const limit = q.limit ?? 200;
    if (limit < 1 || limit > 1000) {
      throw Object.assign(new Error("limit must be 1..1000"), { code: "INVALID_ARGS" });
    }
    const r = await fetch(`${this.base}/query?limit=${limit}`);
    if (!r.ok) throw new Error(`query failed: ${r.status}`);
    const page = (await r.json()) as { items: SymbiotEvent[]; cursor: string | null };
    // `total` is deliberately absent. `events.query` answers with items and a
    // cursor and never says how many events exist, so reporting the page size
    // as the total would have a screen render "5 of 5" for a store holding
    // thousands — a number that looks measured and is not. `Page.total` is
    // optional precisely so an unknown total can be unknown.
    return { items: page.items, cursor: page.cursor ?? null };
  }

  subscribe(
    kind: "events" | "alerts" | "actions",
    _where: Condition,
    onBatch: (items: unknown[], dropped: number) => void,
  ): () => void {
    if (kind !== "events") {
      throw Object.assign(
        new Error(`the dev bridge only carries "events", not "${kind}"`),
        { code: "NOT_FOUND" },
      );
    }
    // `fetch` with a streaming body rather than `EventSource`, because that
    // works in a browser AND in Node — so this path can actually be tested
    // outside a browser, which EventSource-only code could not be.
    const ctl = new AbortController();
    this.sources.add(ctl);
    void (async () => {
      try {
        const r = await fetch(`${this.base}/events`, {
          signal: ctl.signal,
          headers: { accept: "text/event-stream" },
        });
        if (!r.body) return;
        const reader = r.body.getReader();
        const dec = new TextDecoder();
        let buf = "";
        for (;;) {
          const { done, value } = await reader.read();
          if (done) return;
          buf += dec.decode(value, { stream: true });
          let nl: number;
          // SSE frames are separated by a blank line; a frame can arrive split
          // across reads, so only complete ones are parsed.
          while ((nl = buf.indexOf("\n\n")) >= 0) {
            const frame = buf.slice(0, nl);
            buf = buf.slice(nl + 2);
            for (const line of frame.split("\n")) {
              if (!line.startsWith("data: ")) continue;
              try {
                const p = JSON.parse(line.slice(6)) as {
                  items: SymbiotEvent[];
                  dropped: number;
                };
                onBatch(p.items, p.dropped ?? 0);
              } catch {
                // A malformed frame is skipped rather than thrown, which would
                // end the stream for every later frame too.
              }
            }
          }
        }
      } catch {
        // Aborted, or the bridge went away. The status poll reports OFFLINE.
      }
    })();
    return () => {
      ctl.abort();
      this.sources.delete(ctl);
    };
  }

  async tools(_actor?: ActorType): Promise<ToolDescriptor[]> {
    // The bridge does not expose tools.list, and inventing an empty list would
    // tell the App there are no tools rather than that it cannot see them.
    throw Object.assign(new Error("the dev bridge does not expose tools.list"), {
      code: "NOT_FOUND",
    });
  }

  async call<T = unknown>(tool: string): Promise<ToolResult<T>> {
    return {
      ok: false,
      error: {
        code: "REMOTE_NOT_ALLOWED",
        message:
          `the dev bridge is read-only and will not call ${tool}; ` +
          `use the symbiot CLI over the socket`,
        retryable: false,
      },
    };
  }

  queryAlerts(): Promise<never> {
    return Promise.reject(
      Object.assign(new Error("alerts are a later increment"), { code: "NOT_FOUND" }),
    );
  }

  dispose(): void {
    if (this.poll) clearInterval(this.poll);
    for (const ctl of this.sources) ctl.abort();
    this.sources.clear();
    this.statusCbs.clear();
  }
}
