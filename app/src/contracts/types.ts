// Types for the App, from the frozen JSON contracts in
// `symbiot-docs/00-foundation/contracts/`.
//
// app-feature-interface.md §3 says these are "generated from the JSON
// contracts into app/src/contracts/types.ts". There is no generator yet, so
// this file is written by hand and carries the INCREMENT 0 SUBSET only. Each
// block names the contract and section it comes from, so a later generator can
// replace this file wholesale without anyone having to guess what was meant.

// ---------------------------------------------------------------- event-schema.md §1
export type EventKind = "event" | "state" | "metric" | "finding";

/** event-schema.md §2. Adding one is a minor version bump there. */
export type EventCategory =
  | "process" | "network" | "dns" | "file" | "syscall" | "device"
  | "authentication" | "iam" | "package" | "configuration" | "vulnerability"
  | "secret" | "malware" | "host" | "container" | "log" | "web" | "ml"
  | "action" | "ai" | "agent" | "cloud";

export type EventOutcome = "success" | "failure" | "unknown";

export interface Redaction {
  field: string;
  reason: string;
}

/** The envelope every event carries (event-schema.md §1). */
export interface SymbiotEvent {
  schema: { version: string };
  "@timestamp": string;
  event: {
    id: string;
    ingested: string;
    kind: EventKind;
    category: EventCategory;
    type: string;
    action: string;
    outcome: EventOutcome;
    module: string;
    sequence: number;
  };
  agent: { id: string; version: string };
  host: { hostname: string };
  symbiot: { redactions: Redaction[]; [k: string]: unknown };

  // event-schema.md §3 field groups, present when relevant.
  process?: {
    pid?: number; ppid?: number; name?: string; executable?: string;
    args?: string[]; start?: string; start_ms?: number; identity_available?: boolean; owner_uid?: number; exe_hash?: string; exit_code?: number;
  };
  user?: { name?: string };
  network?: { transport?: string; direction?: string; bytes?: number };
  destination?: {
    ip?: string; port?: number;
    geo?: { country_iso_code?: string; city_name?: string };
    as?: { number?: number; organization?: { name?: string } };
  };
  source?: { ip?: string; port?: number };
  dns?: {
    question?: { name?: string; type?: string };
    resolved_ip?: string[]; response_code?: string;
  };
  device?: { type?: string; name?: string; manufacturer?: string; vendor_id?: string; product_id?: string; serial?: string; path?: string; interface_classes?: string[]; state?: string; promiscuous?: boolean; subtype?: string };
  package?: { name?: string; version?: string };
  [k: string]: unknown;
}

// ---------------------------------------------------------------- action-schema.md §3, §4
export type ActionCategory =
  | "read" | "file_write" | "file_delete" | "process_signal" | "process_kill"
  | "network_block" | "network_unblock" | "firewall_change" | "package_change"
  | "service_change" | "user_change" | "device_change" | "policy_change"
  | "config_change" | "model_change" | "capture_change" | "shell_exec"
  | "kill_switch";

export type ActorType =
  | "human" | "copilot" | "operator" | "coding_agent" | "rule" | "module"
  | "remote_human" | "remote_operator" | "system";

// ---------------------------------------------------------------- tool-schema.md §1, §3
export type ToolEffect = "read" | "write" | "destructive";

export interface ToolDescriptor {
  name: string;
  title: string;
  description: string;
  technical: string;
  input_schema: object;
  output_schema: object;
  effect: ToolEffect;
  category: ActionCategory;
  reversible: boolean;
  undo_tool?: string;
  idempotent: boolean;
  timeout_ms: number;
  actors: ActorType[];
  remote: boolean;
  streams?: boolean;
  dry_run: boolean;
  since: string;
}

/** tool-schema.md §3. Error codes are the fixed set in that section. */
export type ToolErrorCode =
  | "INVALID_ARGS" | "NOT_FOUND" | "DENIED_BY_PROFILE" | "DENIED_BY_ACTOR"
  | "NEEDS_CONFIRMATION" | "NEEDS_PLAN" | "TIMEOUT" | "MODULE_DISABLED"
  | "MODULE_FAILED" | "CONFLICT" | "INTERNAL" | "REMOTE_NOT_ALLOWED"
  | "RATE_LIMITED" | "SERVICE_ERROR" | "TRANSPORT" | "NOT_CONNECTED" | "STALE_CONNECTION"
  // app-agent-protocol.md §5 adds these three.
  | "PROTOCOL_VERSION" | "NOT_AUTHENTICATED" | "ROLE_FORBIDDEN";

export type ToolResult<T = unknown> =
  | { ok: true; output: T; undo?: { tool: string; args: object };
      duration_ms: number; redactions: Redaction[] }
  | { ok: false; error: { code: ToolErrorCode; message: string; retryable: boolean;
      outcome?: "not_admitted" | "failed" | "unknown"; retry?: "never" | "after_backoff" | "inspect_state" } };

// ---------------------------------------------------------------- tool-api.md §1, §3
/** tool-api.md §3. A full Condition is rule-format.md §3; inc-0 needs none. */
export type Condition = object | null;

export interface EventQuery {
  time?: { from: string; to: string };
  where?: Condition;
  fields?: string[];
  limit?: number;     // <= 1000 (tool-api.md §3)
  cursor?: string;
  order?: "asc" | "desc";
}

export interface Page<T> {
  items: T[];
  cursor: string | null;
  total?: number;
  truncated?: boolean;
}

// ---------------------------------------------------------------- system.status
export type CaptureState = "capturing" | "paused" | "offline";

export interface ModuleHealth {
  id: string;
  enabled: boolean;
  health: "ok" | "degraded" | "failed" | "disabled";
  last_error?: string | null;
  /** The Agent's own one-line explanation, e.g. why it fell back to /proc. */
  note?: string | null;
}

/**
 * Per capture source, from `Budgets::metrics()`.
 *
 * `admitted` and `dropped` are cumulative since the Agent started, and
 * `eps_limit` is the shed threshold. Optional because an older Agent does not
 * send it, and Core draws "not measured" rather than a zero in that case.
 */
export interface CaptureSourceMetrics {
  eps_limit: number;
  dropped: number;
  admitted: number;
}

/** The shape `system.status` returns; consumed by the status bar. */
export interface AgentStatus {
  capture: CaptureState;
  latency: { net_ms: number; proc_ms: number };
  modules: ModuleHealth[];
  dropped: number;
  kill_switch: "off" | "engaged";
  active_profile: string;
  version: string;
  remote_operator_enabled: boolean;
  cloud_sources_enabled: boolean;
  deep_inspection: { enabled: boolean; apps: number };
  route_probes_enabled: boolean;
  /** Events a second over the last 5 s. Absent on an Agent that omits it. */
  events_per_sec?: number;
  /** Per source: `process`, `network`, `dns`, `syscall`, `file`. */
  capture_sources?: Record<string, CaptureSourceMetrics>;
  /** Lifetime counters since Agent start; subscriber_offers are offers, not confirmed client reads. */
  pipeline?: { unit: string; since: "agent_start"; counts: Record<string, number>; queue_depth: number; queue_dropped_by_category?: Record<string, number> };
  queue_depth?: number;
  cpu_pct?: number;
  rss_mb?: number;
}

// ---------------------------------------------------------------- app-feature-interface.md §3
export interface AgentRef {
  id: string;
  name: string;
  project?: string;
  role: "owner" | "viewer";
  state: "connected" | "connecting" | "offline";
}

export interface AgentClient {
  readonly id: string;
  readonly info: { hostname: string; version: string; role: "owner" | "viewer"; platform?: "linux" | "windows"; connection?: {id?:string;kind:string;address:string;host_key_verification?:string;verification_detail?:string} };
  status(): AgentStatus;
  onStatus(cb: (s: AgentStatus) => void): () => void;
  call<T = unknown>(
    tool: string, args: object,
    opts?: { dryRun?: boolean; actor?: ActorType },
  ): Promise<ToolResult<T>>;
  queryEvents(q: EventQuery): Promise<Page<SymbiotEvent>>;
  subscribe(
    kind: "events" | "alerts" | "actions",
    where: Condition,
    onBatch: (items: unknown[], dropped: number) => void,
  ): () => void;
  tools(actor?: ActorType): Promise<ToolDescriptor[]>;
}

export interface AgentDirectory {
  list(): AgentRef[];
  activeId(): string | null;
  setActive(id: string): void;
  get(id: string): AgentClient | null;
  onChange(cb: () => void): () => void;
}
