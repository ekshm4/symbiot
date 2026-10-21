// Core — what this machine's events actually pass through.
//
// Ported from `design/prototype.js`'s `CORE_N` / `CORE_S` graph, with one
// change the port had to make: the design's pipeline ends in a feature
// extractor and an isolation forest, and this build has neither. Drawing them
// anyway would be a diagram of a product rather than of this Agent, on the one
// screen whose whole job is to show what the Agent does with your data.
//
// So the stages that exist are drawn with their real figures, the model stage
// is drawn OFF with the reason, and any figure the Agent does not report is
// `null` — which renders as "not measured", never as 0.

import type { AgentStatus, CaptureSourceMetrics } from "../../contracts/types";

export type NodeKind = "source" | "stage" | "core";
export type NodeHealth = "ok" | "warn" | "hot" | "off";

export interface CoreNode {
  id: string;
  label: string;
  kind: NodeKind;
  x: number;
  y: number;
  health: NodeHealth;
  /** The headline figure, or null when the Agent does not report one. */
  count: string | null;
  /** What this stage is, in plain language. */
  what: string;
  /** Where it is, in the Agent's own terms. */
  technical: string;
}

export interface CoreEdge {
  from: string;
  to: string;
  /** A path nothing flows down yet. Drawn muted, like the design's `off`. */
  off?: boolean;
}

export interface CoreInputs {
  status: AgentStatus | null;
  /** Detection rules loaded, from `rules.list`. null when not read. */
  rules: number | null;
  /** Alerts still open, from the same list Home counted. */
  alerts: number | null;
}

/** The five sources the Agent sheds and counts separately. */
const SOURCES: ReadonlyArray<[id: string, label: string, what: string, technical: string]> = [
  ["process", "PROCESSES", "Every program that starts, with what started it and the command line.",
   "exec probe · table events (category: process)"],
  ["network", "NETWORK", "Every connection a program opens — which program, where to, how much.",
   "connect probe · table events (category: network)"],
  ["dns", "NAMES", "The names those addresses were looked up under, so a connection reads as github.com and not 140.82.x.x.",
   "DNS watch · table events (category: dns)"],
  ["syscall", "SYSCALLS", "The kernel calls a watched program makes. Off unless a module asks for them.",
   "syscall probe · table events (category: syscall)"],
  ["file", "FILES", "Files a watched program opened or changed.",
   "file watch · table events (category: file)"],
];

/** One decimal, because "0 /s" and "0.4 /s" mean different things here. */
function rate(n: number): string {
  return `${n < 10 ? n.toFixed(1) : Math.round(n)} /s`;
}

function sourceCount(m: CaptureSourceMetrics | undefined): string | null {
  if (!m) return null;
  const dropped = m.dropped > 0 ? ` · ${m.dropped} dropped` : "";
  return `${m.admitted} seen${dropped}`;
}

/**
 * The graph, with every figure traceable to something the Agent said.
 *
 * Coordinates are the design's own, so the shape is the shape in the
 * screenshots: the inputs in a column, redaction as the single gate they all
 * pass, and the store at the centre.
 */
export function coreModel({ status, rules, alerts }: CoreInputs): {
  nodes: CoreNode[];
  edges: CoreEdge[];
} {
  const live = status !== null && status.capture !== "offline";
  const metrics = status?.capture_sources;
  const nodes: CoreNode[] = [];

  SOURCES.forEach(([id, label, what, technical], i) => {
    const m = metrics?.[id];
    // A source whose limit is 0 is switched off, which is a different thing
    // from one that has simply seen nothing yet.
    const off = !live || (m !== undefined && m.eps_limit === 0);
    nodes.push({
      id, label, kind: "source", x: 300, y: 70 + i * 90,
      health: off ? "off" : m && m.dropped > 0 ? "warn" : "ok",
      count: off ? "OFF" : sourceCount(m),
      what, technical,
    });
  });

  const eps = status?.events_per_sec;
  const dropped = status?.dropped ?? null;
  const stages = status?.pipeline?.counts;
  const rejected = stages?.rejected;
  const persisted = stages?.persisted;
  const queueDepth = status?.pipeline?.queue_depth ?? status?.queue_depth;

  nodes.push(
    {
      id: "REDACTION", label: "REDACTION", kind: "stage", x: 490, y: 295,
      health: live ? "ok" : "off",
      count: stages ? `${stages.normalized ?? "unknown"} normalized · ${rejected ?? "unknown"} rejected` : null,
      what: "The first stop for every event. The counts are lifetime totals since Agent start; unknown stages stay unknown. Passwords, keys and tokens are masked before anything touches disk.",
      technical: "redact.rs · ~/.config/symbiot/redact.toml",
    },
    {
      id: "SQLITE", label: "SQLITE", kind: "stage", x: 660, y: 130,
      health: live ? (dropped && dropped > 0 ? "warn" : "ok") : "off",
      count: persisted === undefined ? (eps === undefined ? null : rate(eps)) : `${persisted} persisted · ${queueDepth ?? "unknown"} queued`,
      what: "One database file holds everything. Persisted and queue counts come from the Agent; they are not inferred from the live event rate.",
      technical: "~/.local/share/symbiot/events.db · WAL",
    },
    {
      id: "RULES", label: "RULES", kind: "stage", x: 870, y: 130,
      health: live ? "ok" : "off",
      count: rules === null ? null : `${rules} loaded`,
      what: "Each stored event is checked against the detection rules you have loaded.",
      technical: "rules.rs · rules/*.yaml, read from the Agent's working directory",
    },
    {
      id: "MODEL", label: "ON-DEVICE MODEL", kind: "stage", x: 870, y: 460,
      health: "off",
      count: "NOT IN THIS BUILD",
      what: "Where the design puts a small model that learns what normal looks like here and scores each window. This build does not have one, so nothing is scored and no alert comes from a model.",
      technical: "no feature extractor, no isolation forest",
    },
    {
      id: "ALERTS", label: "ALERTS", kind: "stage", x: 660, y: 460,
      health: alerts && alerts > 0 ? "hot" : live ? "ok" : "off",
      count: alerts === null ? null : `${alerts} open`,
      what: "What a rule matched becomes an alert in your inbox, in plain language, with the events it was based on.",
      technical: "alert.rs · alerts.query",
    },
    {
      id: "CORE", label: "SYMBIOT", kind: "core", x: 660, y: 295,
      health: live ? "ok" : "off",
      count: null,
      what: "See everything. Share nothing. Every input flows through redaction into one local SQLite file on this disk.",
      technical: "SQLITE · ON-DEVICE · YOURS",
    },
  );

  const edges: CoreEdge[] = [
    ...SOURCES.map(([id]) => ({ from: id, to: "REDACTION" })),
    { from: "REDACTION", to: "SQLITE" },
    { from: "SQLITE", to: "RULES" },
    { from: "RULES", to: "ALERTS" },
    { from: "ALERTS", to: "CORE" },
    { from: "SQLITE", to: "CORE" },
    { from: "REDACTION", to: "CORE" },
    // Drawn, and drawn dead: the path the design has and this build does not.
    { from: "SQLITE", to: "MODEL", off: true },
    { from: "MODEL", to: "ALERTS", off: true },
  ];

  return { nodes, edges };
}

/** The stat row above the graph. A null value renders as an em dash. */
export function coreStats({ status, alerts }: CoreInputs): Array<{
  value: number | string;
  label: string;
  tone?: "warn" | "hot";
}> {
  const eps = status?.events_per_sec;
  const dropped = status?.dropped;
  return [
    { value: eps === undefined ? "—" : rate(eps), label: "through the pipeline" },
    {
      value: dropped === undefined ? "—" : dropped,
      label: "dropped in the last 5 min",
      tone: dropped && dropped > 0 ? "warn" : undefined,
    },
    {
      value: alerts === null ? "—" : alerts,
      label: "alerts open",
      tone: alerts && alerts > 0 ? "hot" : undefined,
    },
  ];
}
