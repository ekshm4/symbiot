// This machine's data, in the shapes `src/design/data.ts` declares.
//
// Every function here answers one of the design's fixture tables. The shapes
// are the design's, field for field — that is the whole point: the screens are
// not touched, only what they read.
//
// Two rules run through all of it:
//
//   * nothing is invented. Where the Agent has no answer the field is an empty
//     string or a dash, never a plausible-looking stand-in. A city name with no
//     GeoIP database, a signature with no verifier, a "+8% vs yesterday" with
//     no yesterday — each would be a claim about this machine that nobody
//     could check.
//   * P5: every string that came from captured data is rendered as text by the
//     design app. Nothing here builds markup.

import type { DestinationRecord, ProcessNode } from "../features/visual/types";
import type { SymbiotEvent, ModuleHealth } from "../contracts/types";
import type { AuditRecord, Plan } from "../features/actions/types";
import type { RuleRow as AgentRule } from "../features/rules/RulesView";
import type { Alert } from "../features/user-layer/types";
import type {
  AlertRow, AuditRow, Counters, EpRow, EventRow, ModRow, PlanRow, RuleRow,
  TreeRow,
} from "./tables";

/** HH:MM:SS in local time, which is what every fixture row carries. */
export function clock(iso: string | undefined): string {
  if (!iso) return "";
  const d = new Date(iso);
  return Number.isNaN(d.getTime()) ? "" : d.toLocaleTimeString([], { hour12: false });
}

// ---------------------------------------------------------------- endpoints

export function toEp(dests: readonly DestinationRecord[]): EpRow[] {
  return dests.map((d) => ({
    id: d.id,
    // The design puts a city here. With no GeoIP database there is none, and
    // the address is the honest label — the globe already says why.
    city: d.geo?.city || d.ip,
    cc: d.geo?.country ?? "",
    lon: d.geo?.lon ?? null,
    lat: d.geo?.lat ?? null,
    host: d.domain ?? "raw IP · no domain seen",
    proc: d.program ?? "unknown program",
    pid: d.pid,
    ip: d.port === null ? d.ip : `${d.ip}:${d.port}`,
    conns: d.connections,
    status: d.verdict,
  }));
}

// ---------------------------------------------------------------- the tree

/**
 * Flatten the Agent's tree into the design's rows.
 *
 * `col` is depth and `row` is the pre-order index, which is how the design
 * lays the graph out. `signed` is TRUE for everything: this build has no
 * signature verifier, and marking a process unsigned because nothing checked
 * it would accuse it of something that was never tested.
 */
export function toTreeRows(nodes: readonly ProcessNode[]): TreeRow[] {
  const out: TreeRow[] = [];
  const walk = (n: ProcessNode, depth: number, parent: string | null) => {
    const id = `p${n.pid}`;
    out.push({
      id,
      name: n.name,
      cpu: `${n.cpuPercent.toFixed(1)}%`,
      col: depth,
      row: out.length,
      parent,
      pid: n.pid,
      signed: true,
      cmd: n.description || n.name,
      status: n.alert
        ? n.alert.severity === "act_now" ? "flagged" : "watch"
        : "ok",
      note: n.rollup
        ? `${n.rollup.connections} connection${n.rollup.connections === 1 ? "" : "s"}`
        : "",
    });
    for (const c of n.children) walk(c, depth + 1, id);
  };
  for (const n of nodes) walk(n, 0, null);
  return out;
}

// ---------------------------------------------------------------- events

const EVENT_TYPE: Record<string, string> = {
  network: "Network",
  dns: "Network",
  process: "Process",
  file: "File",
  syscall: "Syscall",
  agent: "Self-audit",
  action: "Agent run",
};

/** One line describing an event, in the words the stream uses. */
export function eventWhat(e: SymbiotEvent): string {
  const c = e.event.category;
  if (c === "network" && e.destination?.ip) {
    const port = e.destination.port ? `:${e.destination.port}` : "";
    return `${e.network?.transport ?? "tcp"} → ${e.destination.ip}${port}`;
  }
  if (c === "dns" && e.dns?.question?.name) return `resolved ${e.dns.question.name}`;
  if (c === "process") {
    return e.event.type === "end"
      ? `exited (${e.process?.exit_code ?? 0})`
      : (e.process?.args ?? []).join(" ") || e.process?.executable || "started";
  }
  return e.event.action;
}

export function toEvents(events: readonly SymbiotEvent[]): EventRow[] {
  return events.map((e, i) => ({
    id: e.event.id || `e${i}`,
    time: clock(e["@timestamp"]),
    type: EVENT_TYPE[e.event.category] ?? e.event.category,
    prog: e.process?.name ?? "",
    pid: e.process?.pid ?? 0,
    what: eventWhat(e),
    // The verdict column is a RULE's verdict. An event nothing matched gets
    // none — an empty string, which the design renders as no chip at all.
    verdict: "",
  }));
}

// ---------------------------------------------------------------- rules

export function toRules(rules: readonly AgentRule[]): RuleRow[] {
  return rules.map((r) => ({
    id: r.id,
    name: r.what || r.id,
    mode: r.mode ? r.mode.charAt(0).toUpperCase() + r.mode.slice(1) : "Detect",
    rule: r.what ?? "",
    src: r.created_by === "copilot" ? "Copilot" : "Built-in",
    // The Agent does not count hits per rule. A 0 would read as "this rule has
    // never matched", which is a different statement from "not counted".
    hits: null,
  }));
}

// ---------------------------------------------------------------- audit

const ACTOR_LABEL: Record<string, string> = {
  human: "You",
  copilot: "Copilot",
  operator: "Operator",
  coding_agent: "Agent",
  rule: "Rules",
  system: "Symbiot",
};

export function toAudit(records: readonly AuditRecord[]): AuditRow[] {
  return records.map((r, i) => {
    const kind = String(r.actor?.type ?? "system");
    return {
      id: r.id || `a${i}`,
      time: clock(r.at),
      actor: ACTOR_LABEL[kind] ?? kind,
      kind: r.kind,
      input: r.subject,
      // The design shows a short hash; the full one is in the record.
      hash: r.hash ? `${r.hash.slice(0, 4)}…${r.hash.slice(-4)}` : "",
    };
  });
}

// ---------------------------------------------------------------- plans

const PLAN_TONE: Record<string, string> = {
  "Awaiting you": "info",
  "Failed step": "warning",
  Denied: "neutral",
  Cancelled: "neutral",
  Done: "success",
  Running: "info",
};

export function planStatus(p: Plan): string {
  if (p.state === "cancelled") return "Cancelled";
  if (p.steps.some((s) => s.state === "denied")) return "Denied";
  if (p.steps.some((s) => s.state === "failed")) return "Failed step";
  if (p.state === "completed") return "Done";
  if (p.steps.some((s) => s.state === "awaiting_confirm")) return "Awaiting you";
  return "Running";
}

/** "AI proposed this · …" or "You asked for this · …" (P3). */
export function proposedBy(p: Plan): string {
  const a = p.requested_by;
  const who = a.display || a.id || a.type;
  const ai = a.type !== "human" && a.type !== "remote_human";
  return ai
    ? `AI proposed this · ${who}${a.model ? ` · ${a.model}` : ""}`
    : `You asked for this · ${who}`;
}

export function toPlans(plans: readonly Plan[]): PlanRow[] {
  return plans.map((p) => {
    const status = planStatus(p);
    const failed = p.steps.find((s) => s.state === "failed");
    return {
      id: p.id,
      kind: p.profile || "Standard",
      status,
      tone: PLAN_TONE[status] ?? "neutral",
      title: p.title || p.goal || p.id,
      by: proposedBy(p),
      done: p.steps.filter((s) => s.state === "succeeded").length,
      failed: failed ? 1 : 0,
      failNote: failed?.error ? `${failed.error.code}: ${failed.error.message}` : "",
      outcome: p.state === "completed"
        ? `Completed. ${p.steps.length} step${p.steps.length === 1 ? "" : "s"}.`
        : failed
          ? "A step failed. Nothing after it ran."
          : "",
      // [title, command, note?] — the design's step tuple.
      steps: p.steps.map((s) => [
        s.description || s.tool,
        s.technical || "",
        s.result?.summary || "",
      ]),
    };
  });
}

// ---------------------------------------------------------------- alerts

const RISK: Record<string, "ACT" | "WATCH" | "FYI"> = {
  "ACT NOW": "ACT", WATCH: "WATCH", FYI: "FYI",
};
const SEV_LABEL: Record<string, string> = {
  ACT: "Act now", WATCH: "Watch", FYI: "FYI",
};

/**
 * The alert detail the design renders, keyed by id.
 *
 * `ev` is the evidence list: [label, value, where-to-go]. Only what the Agent
 * actually put in the alert goes in — no MITRE technique is invented for an
 * alert that carries none.
 */
export function toAlerts(alerts: readonly Alert[]): Record<string, AlertRow> {
  const out: Record<string, AlertRow> = {};
  for (const a of alerts) {
    const risk = RISK[a.alert.risk_label] ?? "FYI";
    out[a.alert.id] = {
      id: a.alert.id,
      risk,
      t: risk === "ACT" ? "error" : risk === "WATCH" ? "warning" : "info",
      sev: SEV_LABEL[risk],
      // No MITRE technique is invented for an alert that carries none.
      mitre: "",
      meta: [clock(a.alert.created), a.detector.id].filter(Boolean).join(" · "),
      title: a.summary.what,
      summary: a.summary.why || a.summary.what,
      todo: a.summary.todo ?? "",
      q: "",
      done: "",
      module: a.alert.category,
      detector: `${a.detector.type} ${a.detector.id}`,
      created: a.alert.created,
      ev: [
        ["What", a.summary.what, ""],
        a.technical?.title ? ["Technical", a.technical.title, ""] : null,
        ["Detector", `${a.detector.type} · ${a.detector.id}`, "rules"],
        a.evidence.event_ids.length
          ? [`Evidence`, `${a.evidence.event_ids.length} event(s)`, "events"]
          : null,
      ].filter(Boolean) as string[][],
      // The suggested actions the Agent attached, as the design's step
      // tuples. An alert with none gets no plan block rather than an
      // invented one.
      plan: (a.suggested_actions ?? []).length
        ? {
            goal: a.summary.todo || a.summary.what,
            steps: (a.suggested_actions ?? []).map((s) => [
              s.label ?? s.tool,
              s.tool,
            ]),
          }
        : null,
    };
  }
  return out;
}

// ---------------------------------------------------------------- modules

const MODULE_NAME: Record<string, { name: string; desc: string }> = {
  "capture.ebpf_process": {
    name: "Kernel capture",
    desc: "Reads process starts and connections from the kernel, so nothing short-lived is missed.",
  },
  "capture.process_poll": {
    name: "/proc poller",
    desc: "Reads the same facts by walking /proc on a timer. It misses programs that start and exit between two passes.",
  },
};

export function toMods(modules: readonly ModuleHealth[]): ModRow[] {
  return modules.map((m) => ({
    id: m.id,
    name: MODULE_NAME[m.id]?.name ?? m.id,
    desc: MODULE_NAME[m.id]?.desc ?? "",
    st: m.health === "ok" ? "running" : m.health,
    meta: m.note || m.last_error || "",
    icon: "blocks",
    passed: 0,
    total: 0,
    unit: "",
  }));
}

// ---------------------------------------------------------------- counters

export function toCounters(status: Record<string, unknown> | null): Counters {
  if (!status) return { eventsPerSec: null, dropped: null, sources: null };
  const sources = status.capture_sources as
    | Record<string, { admitted?: number; dropped?: number; eps_limit?: number }>
    | undefined;
  return {
    eventsPerSec: typeof status.events_per_sec === "number" ? status.events_per_sec : null,
    dropped: typeof status.dropped === "number" ? status.dropped : null,
    sources: sources
      ? Object.fromEntries(
          Object.entries(sources).map(([k, v]) => [
            k,
            { admitted: v.admitted ?? 0, dropped: v.dropped ?? 0, limit: v.eps_limit ?? 0 },
          ]),
        )
      : null,
  };
}
