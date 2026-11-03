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
  connection_id?: string;
  subscription: string;
  items: unknown[];
  dropped: number;
}

export interface TauriAgentOptions {
  /** An explicit socket path. Without one the Rust side tries its candidates. */
  socket?: string;
  ssh?: {host:string;user:string;port:number;platform?:'linux'|'windows'};
  background?: boolean;
  propagateErrors?: boolean;
}

/**
 * Connect, say hello, and return a client — or `null` when no Agent is there.
 *
 * `null` rather than a client in an error state: `App` already renders "no
 * Agent connected" for a missing client, and a client that exists but answers
 * nothing would make every screen invent its own version of that message.
 */
export async function connectTauriAgent(
  opts: TauriAgentOptions = {},
): Promise<TauriAgentClient | null> {
  try {
    const hello = await invoke<{
      agent?: { id?: string; hostname?: string; version?: string; platform?: "linux" | "windows" };
      role?: "owner" | "viewer";
      connection?: {id:string;kind:string;address:string;host_key_verification?:string;verification_detail?:string};
    }>("agent_connect", { socket: opts.socket ?? null, background: opts.background ?? false, ...(opts.ssh?{ssh:opts.ssh}:{}) });
    return new TauriAgentClient(hello);
  } catch (error) {
    if(opts.propagateErrors)throw error;
    return null;
  }
}

export class TauriAgentClient implements AgentClient {
  readonly id: string;
  readonly info: { hostname: string; version: string; role: "owner" | "viewer"; platform?: "linux" | "windows"; connection?: {id?:string;kind:string;address:string;host_key_verification?:string;verification_detail?:string} };

  private disposed = false;
  private connectionClosed = false;
  private connectionId?: string;
  private current: AgentStatus = OFFLINE;
  private statusCbs = new Set<(s: AgentStatus) => void>();
  private poll: ReturnType<typeof setInterval> | null = null;
  private statusPollMs = STATUS_POLL_MS;
  /** Subscription id → the batch handler that asked for it. */
  private subs = new Map<string, (items: unknown[], dropped: number) => void>();
  private unlisteners: (() => void)[] = [];
  private refreshing = false;
  private revision = 0;

  constructor(hello: {
    agent?: { id?: string; hostname?: string; version?: string; platform?: "linux" | "windows" };
    role?: "owner" | "viewer";
    connection?: {id:string;kind:string;address:string;host_key_verification?:string;verification_detail?:string};
  }) {
    this.connectionId=hello.connection?.id;
    this.id = hello.agent?.id ?? "local";
    this.info = {
      hostname: hello.agent?.hostname ?? "this machine",
      version: hello.agent?.version ?? "unknown",
      role: hello.role ?? "owner",
      platform: hello.agent?.platform,
      connection: hello.connection,
    };

    this.listen<Push>("symbiot://push", (p) => {
      if (!this.accepts(p)) return;
      const handler = this.subs.get(p.subscription);
      if (handler) handler(p.items ?? [], p.dropped ?? 0);
    });
    this.listen<{connection_id?:string;capture?:string}>("symbiot://status", p => {
      if (!this.accepts(p)) return;
      if (p.capture === "capturing" || p.capture === "paused") {
        this.revision++;
        this.publish({...this.current,capture:p.capture});
      }
      void this.refresh();
    });
    this.listen<{connection_id?:string}>("symbiot://closed", p => {
      if (!this.accepts(p)) return;
      this.revision++;
      this.connectionClosed = true;
      this.publish(OFFLINE);
      if(this.poll){clearInterval(this.poll);this.poll=null;}
    });

    void this.refresh();
    this.poll = setInterval(() => void this.refresh(), this.statusPollMs);
  }

  /**
   * One JSON-RPC call. Rejects with the Agent's OWN error object
   * (`{code, message, step?}`), which is what the confirm flow branches on.
   */
  private connectionError(code:"STALE_CONNECTION"|"TRANSPORT", outcome:"not_admitted"|"unknown") {
    return {code,message:code==="TRANSPORT"?"The Agent closed the connection.":"This machine connection was closed.",
      data:{outcome,retryable:false,retry:outcome==="unknown"?"inspect_state":"never"}};
  }
  private request = (method:string,params:object={}) => invoke("agent_rpc",{method,params,...(this.connectionId?{connectionId:this.connectionId}:{})});
  rpc = async (method: string, params: object = {}): Promise<unknown> => {
    if(this.disposed)throw this.connectionError("STALE_CONNECTION","not_admitted");
    if(this.connectionClosed)throw this.connectionError("TRANSPORT","not_admitted");
    const revision=this.revision;
    let result:unknown;
    try { result=await this.request(method,params); } catch(error) {
      if(this.disposed||this.connectionClosed)
        throw this.connectionError(this.disposed?"STALE_CONNECTION":"TRANSPORT","unknown");
      throw error;
    }
    if(this.disposed)throw this.connectionError("STALE_CONNECTION","unknown");
    if(revision!==this.revision&&this.current.capture==="offline")
      throw this.connectionError("TRANSPORT","unknown");
    if(method==="system.status"&&revision!==this.revision)
      return {...(result as AgentStatus),capture:this.current.capture};
    return result;
  };
  private accepts(p:{connection_id?:string}|null|undefined):boolean {
    return !this.disposed&&!this.connectionClosed&&!!p&&(!this.connectionId||p.connection_id===this.connectionId);
  }
  private listen<T>(name:string,handler:(p:T)=>void):void {
    void listen<T>(name,e=>handler(e.payload)).then(un=>{
      if(this.disposed)un();else this.unlisteners.push(un);
    }).catch(()=>{/* Status polling remains available if native event registration fails. */});
  }
  private publish(status:AgentStatus):void {
    if(this.disposed)return;
    this.current=status;
    for(const cb of this.statusCbs)cb(status);
  }
  private async refresh(): Promise<void> {
    if(this.disposed||this.refreshing)return;
    this.refreshing=true;
    const revision=this.revision;
    try {
      const status=await this.rpc("system.status") as AgentStatus;
      if(revision===this.revision)this.publish(status);
    } catch {
      if(revision===this.revision)this.publish(OFFLINE);
    } finally {this.refreshing=false;if(!this.disposed&&revision!==this.revision)queueMicrotask(()=>void this.refresh());}
  }
  // Cleanup is pinned to the original native generation even after disposal.
  // It can remove subscriptions, never redirect a request to another machine.
  private unsubscribe(id:string):void {void this.request("events.unsubscribe",{subscription:id}).catch(()=>{});}

  status(): AgentStatus {
    return this.current;
  }

  onStatus(cb: (s: AgentStatus) => void): () => void {
    this.statusCbs.add(cb);
    return () => this.statusCbs.delete(cb);
  }

  setStatusPollInterval(ms: number): void {
    if (this.disposed) return;
    this.statusPollMs = ms;
    if (this.poll) clearInterval(this.poll);
    this.poll = setInterval(() => void this.refresh(), ms);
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
        const r = (await this.request("events.subscribe", { where })) as {
          subscription?: string;
        };
        if (!r.subscription) return;
        if (cancelled || this.disposed) {
          this.unsubscribe(r.subscription);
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
        this.unsubscribe(id);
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
      const err = e as { code?: string; data?: { code?: string; outcome?: "not_admitted" | "failed" | "unknown"; retryable?: boolean; retry?: "never" | "after_backoff" | "inspect_state" }; message?: string };
      const code=err.data?.code ?? err.code ?? "INTERNAL";
      const lostReply=(code==="TRANSPORT"||code==="STALE_CONNECTION")&&!err.data?.outcome;
      return {
        ok: false,
        error: {
          // The Agent's own code, kept: a caller branches on NOT_FOUND vs
          // DENIED_BY_ACTOR, and flattening both to INTERNAL loses that.
          code: code as ToolErrorCode,
          message: err.message ?? String(e),
          retryable: err.data?.retryable ?? false,
          ...((err.data?.outcome||lostReply) ? { outcome: err.data?.outcome ?? "unknown" } : {}),
          ...((err.data?.retry||lostReply) ? { retry: err.data?.retry ?? "inspect_state" } : {}),
        },
      } as ToolResult<T>;
    }
  }

  dispose(): void {
    if (this.poll) clearInterval(this.poll);
    this.poll = null;
    for(const unlisten of this.unlisteners)unlisten();
    this.unlisteners=[];
    for (const id of this.subs.keys()) this.unsubscribe(id);
    this.subs.clear();
    this.disposed = true;
    this.revision++;
    this.statusCbs.clear();
    if (this.connectionId) void invoke('agent_disconnect', { connectionId: this.connectionId }).catch(() => {});
  }
}
