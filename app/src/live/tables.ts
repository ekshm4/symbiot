// The seam.
//
// `src/design/data.ts` holds the fixtures every screen of the design app reads
// — endpoints, the process tree, events, rules, the audit log, plans, alerts,
// modules. This module holds the SAME shapes, filled from `symbiotd`.
//
// It is a mutable record on purpose. The design app is a class component that
// reads those tables as module constants; swapping the import for this object
// changes one word per read site, rather than threading a dozen props through
// 2,400 lines that were not written to take them.
//
// The rule that governs everything here: when an Agent is connected, these
// tables are its answer, empty included. A fixture is NEVER left in place as
// a stand-in — demo traffic rendered as this machine's own is the one failure
// a security cockpit cannot have.

export interface LiveTables {
  /** Whether anything is connected at all. False means every table is empty. */
  connected: boolean;
  /** `system.status`, verbatim. */
  status: Record<string, unknown> | null;
  /** Destinations, in `data.ts`'s EP shape. */
  ep: EpRow[];
  /** The process tree, in `data.ts`'s TREE shape. */
  tree: TreeRow[];
  /** Recent events, in `data.ts`'s EVENTS shape. */
  events: EventRow[];
  rules: RuleRow[];
  audit: AuditRow[];
  plans: PlanRow[];
  /** Keyed by alert id: the design's detail screen looks one up. */
  alerts: Record<string, AlertRow>;
  mods: ModRow[];
  /** Figures for Core and River, or null where the Agent keeps no counter. */
  counters: Counters;
}

export interface EpRow {
  id: string; city: string; cc: string; lon: number | null; lat: number | null;
  host: string; proc: string; pid: number | null; ip: string; conns: number;
  status: "ok" | "watch" | "flagged";
}

export interface TreeRow {
  id: string; name: string; cpu: string; col: number; row: number;
  parent: string | null; pid: number; signed: boolean; cmd: string;
  status: "ok" | "watch" | "flagged"; note: string;
}

export interface EventRow {
  id: string; time: string; type: string; prog: string; pid: number;
  what: string; verdict: string;
}

export interface RuleRow {
  id: string; name: string; mode: string; rule: string; src: string;
  /** null when the Agent keeps no hit count — never 0, which means "never matched". */
  hits: number | null;
}

export interface AuditRow {
  id: string; time: string; actor: string; kind: string; input: string;
  hash: string;
}

export interface PlanRow {
  id: string; kind: string; status: string; tone: string; title: string;
  by: string; done: number; failed: number; failNote: string; outcome: string;
  /** [title, command, note] — the design's step tuple. */
  steps: string[][];
}

export interface AlertRow {
  id: string;
  risk: "ACT" | "WATCH" | "FYI";
  /** The design's tone key. */
  t: string;
  sev: string;
  mitre: string;
  meta: string;
  title: string;
  summary: string;
  todo: string;
  /** The suggested question, when there is one. */
  q: string;
  done: string;
  module: string;
  detector: string;
  created: string;
  /** [label, value, where-to-go] */
  ev: string[][];
  plan: { goal: string; steps: string[][] } | null;
}

export interface ModRow {
  id: string; name: string; desc: string; st: string; meta: string;
  icon: string; passed: number; total: number; unit: string;
}

export interface Counters {
  /** Events a second, as the Agent reports it. */
  eventsPerSec: number | null;
  /** Dropped in the last five minutes. */
  dropped: number | null;
  /** Per capture source: admitted and dropped since the Agent started. */
  sources: Record<string, { admitted: number; dropped: number; limit: number }> | null;
}

export const EMPTY: LiveTables = {
  connected: false,
  status: null,
  ep: [], tree: [], events: [], rules: [], audit: [], plans: [],
  alerts: {}, mods: [],
  counters: { eventsPerSec: null, dropped: null, sources: null },
};

/** The current tables. Replaced wholesale on every refresh, never patched. */
export const LIVE: LiveTables = { ...EMPTY };

const listeners = new Set<() => void>();

export function onLiveChange(cb: () => void): () => void {
  listeners.add(cb);
  return () => listeners.delete(cb);
}

/** Replace the tables and tell every screen. */
export function setLive(next: Partial<LiveTables>): void {
  Object.assign(LIVE, next);
  for (const cb of listeners) cb();
}

/** Put everything back to empty — what a lost connection must look like. */
export function clearLive(): void {
  setLive({ ...EMPTY });
}
