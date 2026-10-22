// The real `AgentClient`: the window talking to `symbiotd` over its socket.
//
// This is the path the dev bridge has been standing in for. `src-tauri/agent.rs`
// holds the Unix socket — a webview cannot open one — and this is the other
// half: one `rpc`, a status poll, and a subscription fed by the Agent's own
// `events.push` notifications rather than by polling.
//
// It lives outside `src/shell/` and `src/features/` for the same reason
// `windowApi.ts` does: nothing in the shell may import `@tauri-apps/api`, or
// the browser session and every jsdom test break on the import alone.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  ActorType, AgentClient, AgentStatus, Condition, EventQuery, Page,
  SymbiotEvent, ToolDescriptor, ToolErrorCode, ToolResult,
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

/** Matches the status bar's display rate; polling faster makes no pill newer. */
const STATUS_POLL_MS = 1000;

interface Push {
  subscription: string;
  items: unknown[];
  dropped: number;
  /** Which Agent sent it. Absent only from an older native side. */
  machine?: string;
}

export interface TauriAgentOptions {
  /** An explicit socket path. Without one the Rust side tries its candidates. */
  socket?: string;
  /**
   * Which machine this connection is for.
   *
   * The key the native side holds the socket under, and the tag every push
   * carries back. Absent means the machine the window runs on — the only one
   * allowed to be found by searching.
   */
  machine?: string;
}

/**
 * Connect, say hello, and return a client — or throw saying why not.
 *
 * This used to `catch { return null }`, and the caller turned every null into
 * one sentence: "No Agent socket is reachable. Start symbiotd, then retry."
 * That sentence was wrong in the case that actually happened. The active
 * machine was a second Agent left over from fleet testing, its socket was
 * gone, and the App told the person to start a daemon that was already
 * running — on a window whose every screen then sat at "Loading…".
 *
 * So the reason travels now: which machine, which socket path, and what the
 * native side actually said. A missing Agent is still an ordinary state the
 * App renders calmly; it just gets to be the TRUE one.
 */
export async function connectTauriAgent(
  opts: TauriAgentOptions = {},
): Promise<TauriAgentClient | null> {
  try {
    const hello = await invoke<{
      agent?: { id?: string; hostname?: string; version?: string };
      role?: "owner" | "viewer";
    }>("agent_connect", {
      machine: opts.machine ?? null,
      socket: opts.socket ?? null,
    });
    return new TauriAgentClient(hello, opts.machine ?? "local");
  } catch (e) {
    throw new Error(unreachable(opts, e));
  }
}

/**
 * What to say when a machine cannot be reached.
 *
 * Exported because it is the message a person acts on, which makes it worth
 * testing directly rather than through a Tauri call nothing can make in a
 * unit test.
 */
export function unreachable(opts: TauriAgentOptions, cause: unknown): string {
  const why = String(
    (cause as { message?: string } | null)?.message ?? cause ?? "",
  ).trim();
  const tail = why ? ` ${why}` : "";
  // A named machine is reached at the one path given for it, so that path is
  // the whole diagnosis — and it is the case where "start symbiotd" is most
  // likely to be the wrong advice.
  if (opts.machine && opts.machine !== "local") {
    const at = opts.socket ? ` at ${opts.socket}` : "";
    return (
      `Cannot reach machine \`${opts.machine}\`${at}.${tail} ` +
      "That is not the machine Symbiot runs on; switch to this machine in " +
      "Settings \u2192 Machines, or start its Agent."
    );
  }
  if (opts.socket) {
    return `No Agent is listening on ${opts.socket}.${tail} Start symbiotd, then retry.`;
  }
  return `No Agent socket is reachable.${tail} Start symbiotd, then retry.`;
}

export class TauriAgentClient implements AgentClient {
  readonly id: string;
  readonly info: { hostname: string; version: string; role: "owner" | "viewer" };

  private disposed = false;
  private current: AgentStatus = OFFLINE;
  private statusCbs = new Set<(s: AgentStatus) => void>();
  private poll: ReturnType<typeof setInterval> | null = null;
  /** Subscription id → the batch handler that asked for it. */
  private subs = new Map<string, (items: unknown[], dropped: number) => void>();
  private unlisten: (() => void) | null = null;

  constructor(
    hello: {
      agent?: { id?: string; hostname?: string; version?: string };
      role?: "owner" | "viewer";
    },
    /** The machine key this client speaks for. */
    readonly machine: string = "local",
  ) {
    this.id = hello.agent?.id ?? "local";
    this.info = {
      hostname: hello.agent?.hostname ?? "this machine",
      version: hello.agent?.version ?? "unknown",
      role: hello.role ?? "owner",
    };

    void listen<Push>("symbiot://push", (e) => {
      const p = e.payload;
      if (!p) return;
      // Every window hears every machine's pushes. A batch from another
      // Agent is dropped here: a VPS's events rendered under the laptop's
      // name is the one mistake a fleet view cannot make, and subscription
      // ids are per-connection, so two machines can easily share one.
      if ((p.machine ?? "local") !== this.machine) return;
      const handler = this.subs.get(p.subscription);
      // A push for a subscription this client did not ask for is dropped
      // rather than broadcast: two screens subscribing with different filters
      // must not see each other's events.
      if (handler) handler(p.items ?? [], p.dropped ?? 0);
    }).then((un) => {
      if (this.disposed) un(); else this.unlisten = un;
    });

    void this.refresh();
    this.poll = setInterval(() => void this.refresh(), STATUS_POLL_MS);
  }

  /**
   * One JSON-RPC call. Rejects with the Agent's OWN error object
   * (`{code, message, step?}`), which is what the confirm flow branches on.
   */
  rpc = async (method: string, params: object = {}): Promise<unknown> =>
    invoke("agent_rpc", { machine: this.machine, method, params });

  private async refresh(): Promise<void> {
    try {
      this.current = (await this.rpc("system.status")) as AgentStatus;
    } catch {
      // Report OFFLINE rather than the last known state: a stale pill that
      // still says "capturing" is the one lie the status bar must not tell.
      this.current = OFFLINE;
    }
    for (const cb of this.statusCbs) cb(this.current);
  }

  status(): AgentStatus {
    return this.current;
  }

  onStatus(cb: (s: AgentStatus) => void): () => void {
    this.statusCbs.add(cb);
    return () => this.statusCbs.delete(cb);
  }

  async queryEvents(q: EventQuery): Promise<Page<SymbiotEvent>> {
    const limit = q.limit ?? 200;
    if (limit < 1 || limit > 1000) {
      throw Object.assign(new Error("limit must be 1..1000"), { code: "INVALID_ARGS" });
    }
    const page = (await this.rpc("events.query", { ...q, limit })) as {
      items?: SymbiotEvent[];
      cursor?: string | null;
    };
    // No `total`: `events.query` does not say how many exist, and reporting
    // the page size as the total would render "5 of 5" over a store of
    // thousands.
    return { items: page.items ?? [], cursor: page.cursor ?? null };
  }

  subscribe(
    kind: "events" | "alerts" | "actions",
    where: Condition,
    onBatch: (items: unknown[], dropped: number) => void,
  ): () => void {
    if (kind !== "events") {
      throw Object.assign(
        new Error(`this Agent carries "events", not "${kind}"`),
        { code: "NOT_FOUND" },
      );
    }
    let id: string | null = null;
    let cancelled = false;
    void (async () => {
      try {
        const r = (await this.rpc("events.subscribe", { where })) as {
          subscription?: string;
        };
        if (!r.subscription) return;
        if (cancelled) {
          void this.rpc("events.unsubscribe", { subscription: r.subscription }).catch(() => {});
          return;
        }
        id = r.subscription;
        this.subs.set(id, onBatch);
      } catch {
        // The screen that asked keeps rendering what it has; the status poll
        // is what reports that the Agent is gone.
      }
    })();

    return () => {
      cancelled = true;
      if (id) {
        this.subs.delete(id);
        // Unsubscribe on the Agent too: a connection lives as long as the
        // window, so a dropped handler alone would leave it producing
        // batches for a screen that closed.
        void this.rpc("events.unsubscribe", { subscription: id }).catch(() => {});
      }
    };
  }

  async tools(actor?: ActorType): Promise<ToolDescriptor[]> {
    const r = (await this.rpc("tools.list", actor ? { actor } : {})) as {
      tools?: ToolDescriptor[];
    };
    return r.tools ?? [];
  }

  async call<T = unknown>(
    tool: string,
    args: object,
    opts?: { dryRun?: boolean; actor?: ActorType },
  ): Promise<ToolResult<T>> {
    try {
      const r = (await this.rpc("tools.call", {
        tool,
        args,
        ...(opts?.dryRun ? { dry_run: true } : {}),
        ...(opts?.actor ? { actor: opts.actor } : {}),
      })) as ToolResult<T>;
      return r;
    } catch (e) {
      const err = e as { code?: string; data?: { code?: string }; message?: string };
      return {
        ok: false,
        error: {
          // The Agent's own code, kept: a caller branches on NOT_FOUND vs
          // DENIED_BY_ACTOR, and flattening both to INTERNAL loses that.
          code: (err.data?.code ?? err.code ?? "INTERNAL") as ToolErrorCode,
          message: err.message ?? String(e),
          retryable: false,
        },
      } as ToolResult<T>;
    }
  }

  dispose(): void {
    this.disposed = true;
    if (this.poll) clearInterval(this.poll);
    this.poll = null;
    this.unlisten?.();
    this.unlisten = null;
    for (const id of this.subs.keys()) void this.rpc("events.unsubscribe", { subscription: id }).catch(() => {});
    this.subs.clear();
    // A machine the App has let go keeps no socket open. Unsubscribing is
    // not enough: the Agent frees a connection's subscriptions when the
    // connection drops, and a held-open socket counts against its 20.
    if (this.machine !== "local") {
      void invoke("agent_disconnect", { machine: this.machine }).catch(() => {});
    }
  }
}
