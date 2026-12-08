// The App testkit: fake services, so screens can be built and tested with no
// Agent and no mock-agent process (inc-0 step 0).
//
// It implements `AgentClient` / `AgentDirectory` from
// `app-feature-interface.md` §3 against the SAME fixture files `mock-agent`
// replays, so a screen that works here works there. The one rule it holds to is
// the one mock-agent holds to: never fake a capability. Anything not
// implemented rejects with the contract's own error code rather than resolving
// empty, because an empty resolve is what teaches a screen to depend on
// something that was never built.

import type {
  AgentClient, AgentDirectory, AgentRef, AgentStatus, ActorType, Condition,
  EventQuery, Page, SymbiotEvent, ToolDescriptor, ToolResult,
} from "../contracts/types";

export interface FakeAgentOptions {
  /** Events in delivery order; `_t_ms` already stripped. */
  events?: SymbiotEvent[];
  /** Offsets in ms, parallel to `events`, for replay pacing. */
  offsets?: number[];
  tools?: ToolDescriptor[];
  status?: Partial<AgentStatus>;
  hostname?: string;
  role?: "owner" | "viewer";
  /** Replay speed multiplier, as mock-agent's --speed. */
  speed?: number;
  /** Events per push batch; mock-agent flushes at 50. */
  batchSize?: number;
  /** Resolve calls after this many ms, as mock-agent's --latency. */
  latencyMs?: number;
}

const DEFAULT_STATUS: AgentStatus = {
  capture: "capturing",
  latency: { net_ms: 3, proc_ms: 1 },
  modules: [],
  dropped: 0,
  kill_switch: "off",
  active_profile: "balanced",
  version: "0.1.0",
  remote_operator_enabled: false,
  cloud_sources_enabled: false,
  deep_inspection: { enabled: false, apps: 0 },
  route_probes_enabled: false,
};

function notImplemented(what: string): Promise<never> {
  return Promise.reject(
    Object.assign(new Error(`${what} is not implemented by the testkit`), {
      code: "NOT_FOUND",
    }),
  );
}

export class FakeAgentClient implements AgentClient {
  readonly id: string;
  readonly info: { hostname: string; version: string; role: "owner" | "viewer" };

  private events: SymbiotEvent[];
  private offsets: number[];
  private toolList: ToolDescriptor[];
  private current: AgentStatus;
  private statusCbs = new Set<(s: AgentStatus) => void>();
  private opts: FakeAgentOptions;
  private timers = new Set<ReturnType<typeof setTimeout>>();

  constructor(id: string, opts: FakeAgentOptions = {}) {
    this.id = id;
    this.opts = opts;
    this.events = opts.events ?? [];
    this.offsets = opts.offsets ?? this.events.map((_, i) => i * 1000);
    this.toolList = opts.tools ?? [];
    this.current = { ...DEFAULT_STATUS, ...(opts.status ?? {}) };
    this.info = {
      hostname: opts.hostname ?? "testkit-host",
      version: this.current.version,
      role: opts.role ?? "owner",
    };
  }

  // ---- status ------------------------------------------------------------
  status(): AgentStatus {
    return this.current;
  }

  onStatus(cb: (s: AgentStatus) => void): () => void {
    this.statusCbs.add(cb);
    return () => this.statusCbs.delete(cb);
  }

  /** Test helper: push a status change, as `system.push` would. */
  setStatus(patch: Partial<AgentStatus>): void {
    this.current = { ...this.current, ...patch };
    for (const cb of this.statusCbs) cb(this.current);
  }

  // ---- reads -------------------------------------------------------------
  private after<T>(v: T): Promise<T> {
    const ms = this.opts.latencyMs ?? 0;
    return ms > 0
      ? new Promise((res) => {
          const t = setTimeout(() => {
            this.timers.delete(t);
            res(v);
          }, ms);
          this.timers.add(t);
        })
      : Promise.resolve(v);
  }

  async queryEvents(q: EventQuery): Promise<Page<SymbiotEvent>> {
    const limit = q.limit ?? 200;
    if (limit < 1 || limit > 1000) {
      // tool-api.md §3 caps it at 1000; the fake enforces the same bound so a
      // screen cannot pass a limit here that a real Agent would refuse.
      throw Object.assign(new Error("limit must be 1..1000"), {
        code: "INVALID_ARGS",
      });
    }
    const desc = (q.order ?? "desc") === "desc";
    const ordered = desc ? [...this.events].reverse() : [...this.events];
    const from = q.cursor ? Number(q.cursor) : 0;
    const items = ordered
      .filter((e) => from === 0 || e.event.sequence > from)
      .slice(0, limit);
    const last = items[items.length - 1];
    return this.after({
      items,
      cursor: last ? String(last.event.sequence) : null,
      total: this.events.length,
      truncated: items.length === limit,
    });
  }

  async tools(actor?: ActorType): Promise<ToolDescriptor[]> {
    const all = this.toolList;
    return this.after(actor ? all.filter((t) => t.actors.includes(actor)) : all);
  }

  // ---- subscriptions -----------------------------------------------------
  subscribe(
    kind: "events" | "alerts" | "actions",
    _where: Condition,
    onBatch: (items: unknown[], dropped: number) => void,
  ): () => void {
    if (kind !== "events") {
      // alerts and actions arrive with the increments that define them.
      throw Object.assign(
        new Error(`the testkit only replays "events", not "${kind}"`),
        { code: "NOT_FOUND" },
      );
    }
    const speed = Math.min(Math.max(this.opts.speed ?? 1, 1), 100);
    const batchSize = this.opts.batchSize ?? 50;
    let i = 0;
    let stopped = false;
    let batch: SymbiotEvent[] = [];

    const flush = () => {
      if (batch.length > 0) {
        onBatch(batch, this.current.dropped);
        batch = [];
      }
    };

    const step = () => {
      if (stopped || i >= this.events.length) {
        flush();
        return;
      }
      batch.push(this.events[i]);
      i += 1;
      if (batch.length >= batchSize || i >= this.events.length) flush();
      if (i < this.events.length) {
        const wait = Math.max(
          0,
          (this.offsets[i] - this.offsets[i - 1]) / speed,
        );
        const t = setTimeout(() => {
          this.timers.delete(t);
          step();
        }, wait);
        this.timers.add(t);
      }
    };
    step();

    return () => {
      stopped = true;
      flush();
    };
  }

  // ---- writes ------------------------------------------------------------
  async call<T = unknown>(
    tool: string,
    _args: object,
    _opts?: { dryRun?: boolean; actor?: ActorType },
  ): Promise<ToolResult<T>> {
    const known = this.toolList.find((t) => t.name === tool);
    if (!known) {
      return {
        ok: false,
        error: { code: "NOT_FOUND", message: `no tool ${tool}`, retryable: false },
      };
    }
    if (this.info.role === "viewer" && known.effect !== "read") {
      // operator-permissions.md: a viewer cannot write. Screens must be built
      // against real denials, not against a fake that always says yes.
      return {
        ok: false,
        error: {
          code: "ROLE_FORBIDDEN",
          message: `role viewer may not call a ${known.effect} tool`,
          retryable: false,
        },
      };
    }
    // Writes need a plan (tool-schema.md §4), and the plan lifecycle is a
    // later increment, so this refuses rather than inventing a result.
    if (known.effect !== "read") {
      return {
        ok: false,
        error: {
          code: "NEEDS_PLAN",
          message: `${tool} is a ${known.effect} tool; the plan lifecycle is not in increment 0`,
          retryable: false,
        },
      };
    }
    return {
      ok: true,
      output: {} as T,
      duration_ms: 1,
      redactions: [],
    };
  }

  queryAlerts(): Promise<never> {
    return notImplemented("queryAlerts");
  }
  plan(): Promise<never> {
    return notImplemented("plan");
  }
  confirm(): Promise<never> {
    return notImplemented("confirm");
  }
  cancel(): Promise<never> {
    return notImplemented("cancel");
  }

  /** Clear every pending timer, so tests do not leak them. */
  dispose(): void {
    for (const t of this.timers) clearTimeout(t);
    this.timers.clear();
    this.statusCbs.clear();
  }
}

export class FakeAgentDirectory implements AgentDirectory {
  private clients = new Map<string, FakeAgentClient>();
  private order: string[] = [];
  private active: string | null = null;
  private cbs = new Set<() => void>();

  add(id: string, opts: FakeAgentOptions = {}): FakeAgentClient {
    const c = new FakeAgentClient(id, opts);
    this.clients.set(id, c);
    this.order.push(id);
    if (this.active === null) this.active = id;
    for (const cb of this.cbs) cb();
    return c;
  }

  list(): AgentRef[] {
    return this.order.map((id) => {
      const c = this.clients.get(id)!;
      return {
        id,
        name: c.info.hostname,
        role: c.info.role,
        state: c.status().capture === "offline" ? "offline" : "connected",
      };
    });
  }

  activeId(): string | null {
    return this.active;
  }

  setActive(id: string): void {
    if (!this.clients.has(id)) throw new Error(`no agent ${id}`);
    this.active = id;
    for (const cb of this.cbs) cb();
  }

  get(id: string): AgentClient | null {
    return this.clients.get(id) ?? null;
  }

  onChange(cb: () => void): () => void {
    this.cbs.add(cb);
    return () => this.cbs.delete(cb);
  }

  dispose(): void {
    for (const c of this.clients.values()) c.dispose();
  }
}
