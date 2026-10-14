// Demo data for the fake Agent.
//
// `npm run dev` with no Agent used to render an empty shell: the fake replays
// events, but it answers no read tools and refuses an alert subscription, so
// the globe, the services tree and the inbox were all blank. That is honest
// and it is impossible to judge a design against.
//
// So this exists — and the one rule it must never break is that nobody can
// mistake it for their machine. Every demo surface says so:
//
//   * the machine pill reads "demo data", not a hostname;
//   * the status bar still reads OFFLINE, because no Agent is connected;
//   * the destinations are RFC 5737 / RFC 3849 documentation addresses
//     (192.0.2.x, 2001:db8::), which exist for exactly this and route
//     nowhere;
//   * the programs are ordinary names with no path that resolves on anyone's
//     machine.
//
// It is only reached when there is no bridge. With a bridge the App shows the
// real Agent and none of this is loaded.

import type { AuditRecord } from "../features/actions/types";
import type { RuleRow } from "../features/rules/RulesView";
import type { Alert } from "../features/user-layer/types";
import type { DestinationRecord, ProcessNode, ProcessRollup } from "../features/visual/types";

/** What the top bar shows instead of a hostname. */
export const DEMO_MACHINE = "demo data · no Agent";

function alert(over: Partial<Alert["alert"]> & { id: string }, rest: Partial<Alert>): Alert {
  return {
    schema: { version: "1.0" },
    alert: {
      created: "2026-10-14T19:58:00.000Z",
      updated: "2026-10-14T20:05:00.000Z",
      status: "open",
      severity: 3,
      risk_label: "WATCH",
      category: "misconfiguration",
      confidence: "medium",
      ...over,
    } as Alert["alert"],
    detector: { type: "rule", id: "demo", version: "0.1.0" },
    summary: { what: "", why: "", todo: "" },
    technical: { title: "" },
    evidence: { event_ids: ["demo-1"], primary: {} as Alert["evidence"]["primary"] },
    suggested_actions: [],
    agent: { id: "demo" },
    ...rest,
  } as Alert;
}

/**
 * Three findings, matching the rules that actually ship.
 *
 * Not a tour of every severity: these are the three `rules/default.yaml`
 * raises, written the way the Agent writes them, so the demo shows the
 * product rather than a showcase of the component library.
 */
export const DEMO_ALERTS: readonly Alert[] = [
  alert(
    { id: "demo-1", severity: 4, risk_label: "ACT NOW", category: "malware" },
    {
      detector: { type: "rule", id: "program-ran-from-tmp", version: "0.1.0" },
      summary: {
        what: "updater ran from /tmp, a folder anything can write to.",
        why: "Installed software does not live in /tmp. Malware often does.",
        todo: "If you did not just run this yourself, treat it as suspicious.",
      },
      technical: { title: "exec from world-writable path: /tmp/updater (pid 4821)" },
      entities: { process: { name: "updater", pid: 4821 } },
      group: { key: "tmp-exec:/tmp/updater", count: 1 },
    },
  ),
  alert(
    { id: "demo-2", severity: 3, category: "misconfiguration" },
    {
      detector: { type: "rule", id: "new-listening-port", version: "0.1.0" },
      summary: {
        what: "Port 8080 is open to other machines (program: python3).",
        why: "Anything on your network can connect to it.",
        todo: "If you did not mean to share this, stop the program or firewall the port.",
      },
      technical: { title: "new listener 0.0.0.0:8080 by /usr/bin/python3 (pid 2210)" },
      entities: { process: { name: "python3", pid: 2210 } },
      group: { key: "listener:0.0.0.0:8080", count: 2 },
      suggested_actions: [
        { tool: "response.block_ip", args: { direction: "in" }, label: "Block incoming" },
      ],
    },
  ),
  alert(
    { id: "demo-3", severity: 2, category: "persistence", status: "acknowledged" },
    {
      detector: {
        type: "rule",
        id: "program-ran-from-a-hidden-system-directory",
        version: "0.1.0",
      },
      summary: {
        what: "helper ran from a hidden folder in a system directory.",
        why: "System folders have no reason to hide anything. Malware does.",
        todo: "Check what /opt/.cache/helper is before you keep it.",
      },
      technical: { title: "exec from a dot-directory outside $HOME: /opt/.cache/helper" },
      entities: { process: { name: "helper" } },
      group: { key: "hidden-exec:/opt/.cache/helper", count: 6 },
    },
  ),
];

export async function demoAlerts(): Promise<readonly Alert[]> {
  return DEMO_ALERTS;
}

function dest(over: Partial<DestinationRecord> & { id: string; ip: string }): DestinationRecord {
  return {
    domain: null,
    port: null,
    verdict: "ok",
    isPrivate: false,
    geo: null,
    asn: null,
    asOwner: null,
    program: null,
    pid: null,
    connections: 1,
    firstSeenToday: false,
    seenCount: 1,
    lastSeenAgo: "2 min",
    active: false,
    closedMsAgo: null,
    whyFlagged: null,
    ...over,
  } as DestinationRecord;
}

/**
 * Documentation addresses only.
 *
 * 192.0.2.0/24 is RFC 5737 and 2001:db8::/32 is RFC 3849 — both reserved for
 * examples and routed nowhere. A demo that showed a real address would have
 * someone look it up, and a demo that showed THEIR address would be a lie
 * about what the App can see with no Agent.
 */
export const DEMO_DESTINATIONS: readonly DestinationRecord[] = [
  dest({
    id: "d1", ip: "192.0.2.14", domain: "updates.example.net", connections: 24,
    seenCount: 24, program: "/usr/bin/apt", lastSeenAgo: "just now",
  }),
  dest({
    id: "d2", ip: "2001:db8::10", domain: "api.example.com", connections: 11,
    seenCount: 11, program: "/usr/bin/curl", lastSeenAgo: "30 s",
  }),
  dest({
    id: "d3", ip: "192.0.2.77", verdict: "watch", connections: 3, seenCount: 3,
    program: "/usr/bin/python3", lastSeenAgo: "5 min",
    whyFlagged: "first time this program has reached this address",
  }),
  dest({
    id: "d4", ip: "local network", isPrivate: true, connections: 6, seenCount: 6,
    lastSeenAgo: "1 min",
  }),
];

export const DEMO_ROLLUPS: readonly ProcessRollup[] = [
  { program: "apt", pid: 1820, connections: 24, byVerdict: { ok: 24, watch: 0, flagged: 0 } },
  { program: "curl", pid: 4120, connections: 11, byVerdict: { ok: 11, watch: 0, flagged: 0 } },
  { program: "python3", pid: 2210, connections: 3, byVerdict: { ok: 2, watch: 1, flagged: 0 } },
];

function node(
  pid: number, name: string, description: string, cpu: number, children: ProcessNode[] = [],
): ProcessNode {
  return { pid, name, description, cpuPercent: cpu, children };
}

export const DEMO_TREE: readonly ProcessNode[] = [
  node(1, "systemd", "sleeping · 1 thread", 0.1, [
    node(820, "systemd-journal", "sleeping · 1 thread", 0.2),
    node(1820, "apt", "sleeping · 2 threads", 0.4),
    node(2100, "gnome-shell", "sleeping · 23 threads", 1.1, [
      node(2210, "python3", "running · 4 threads", 0.8),
      node(4120, "curl", "sleeping · 1 thread", 0.0),
    ]),
  ]),
];

// ---------------------------------------------------------------- audit

/**
 * A short audit trail, in the order the Agent writes one: a plan created, a
 * human confirming it, the step running. It is the shape that makes the
 * screen judgeable — one row of each kind — not a tour of every outcome.
 */
export const DEMO_AUDIT: readonly AuditRecord[] = [
  {
    id: "d-a3", at: "2026-10-14T20:03:40.000Z",
    actor: { type: "human" as const, id: "human:you", display: "You" },
    kind: "ToolCall", subject: "plan-0002",
    input: {}, outcome: { kind: "ok" as const }, detail: {},
    prev_hash: "b".repeat(64), hash: "c".repeat(64),
  },
  {
    id: "d-a2", at: "2026-10-14T20:03:12.000Z",
    actor: { type: "human" as const, id: "human:you", display: "You" },
    kind: "Confirm", subject: "plan-0002",
    input: {}, outcome: { kind: "ok" as const }, detail: {},
    prev_hash: "a".repeat(64), hash: "b".repeat(64),
  },
  {
    id: "d-a1", at: "2026-10-14T20:01:40.000Z",
    actor: { type: "operator" as const, id: "operator:dev-bridge", display: "dev-bridge" },
    kind: "PlanChange", subject: "plan-0002",
    input: {}, outcome: { kind: "denied" as const, code: "DENIED_BY_ACTOR" }, detail: {},
    prev_hash: "0".repeat(64), hash: "a".repeat(64),
  },
];

// ---------------------------------------------------------------- rules

/** The three rules that actually ship, as `rules.list` returns them. */
export const DEMO_RULES: readonly RuleRow[] = [
  {
    id: "program-ran-from-tmp", enabled: true, mode: "alert", category: "process",
    severity: 3, alert_category: "malware", confidence: "medium",
    what: "{process.name} ran from /tmp, a folder anything can write to.",
    suppressed: 0, created_by: null, error: null,
  },
  {
    id: "program-ran-from-a-hidden-system-directory", enabled: true, mode: "alert",
    category: "process", severity: 3, alert_category: "persistence",
    confidence: "medium",
    what: "{process.name} ran from a hidden folder in a system directory.",
    suppressed: 0, created_by: null, error: null,
  },
  {
    id: "new-listening-port", enabled: true, mode: "alert", category: "network",
    severity: 3, alert_category: "misconfiguration", confidence: "medium",
    what: "Port {source.port} is open to other machines (program: {process.name}).",
    suppressed: 2, created_by: null, error: null,
  },
];
