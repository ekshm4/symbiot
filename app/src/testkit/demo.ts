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

import type { AgentStatus } from "../contracts/types";
import type { AuditRecord, Plan } from "../features/actions/types";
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

/**
 * The tree, with the rollups attached to the processes that have them.
 *
 * Attached rather than left off, because the Services tree counts "on the
 * network" from exactly this and the Globe lists the same three programs —
 * a demo whose two screens disagree about how many programs use the network
 * teaches the reader to trust neither.
 */
export const DEMO_TREE: readonly ProcessNode[] = [
  node(1, "systemd", "sleeping · 1 thread", 0.1, [
    node(820, "systemd-journal", "sleeping · 1 thread", 0.2),
    { ...node(1820, "apt", "sleeping · 2 threads", 0.4), rollup: DEMO_ROLLUPS[0] },
    node(2100, "gnome-shell", "sleeping · 23 threads", 1.1, [
      { ...node(2210, "python3", "running · 4 threads", 0.8), rollup: DEMO_ROLLUPS[2] },
      { ...node(4120, "curl", "sleeping · 1 thread", 0.0), rollup: DEMO_ROLLUPS[1] },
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

// ---------------------------------------------------------------- plans

/**
 * Two plans in the states the design shows: one waiting for a human, one
 * that failed a step. Both are AI-proposed, because that is the case the
 * screen exists for — P3 turns on a person seeing which it is before they
 * agree to anything.
 */
export const DEMO_PLANS: readonly Plan[] = [
  {
    id: "plan-0002",
    title: "Stop talking to 192.0.2.77",
    goal: "block the address the globe flagged",
    created: "2026-10-15T09:12:00.000Z",
    requested_by: {
      type: "operator", id: "operator:llama", display: "Operator",
      model: "llama-3.1-8b (local)",
    },
    source: "copilot_draft",
    profile: "routine-maintenance",
    state: "proposed",
    agent_id: "demo",
    steps: [
      {
        id: "s1", index: 1, tool: "destinations.set_verdict",
        args: { ip: "192.0.2.77", verdict: "flagged" },
        description: "mark 192.0.2.77 as a problem — this changes what Symbiot shows, not what the machine does",
        technical: 'destinations.set_verdict {"ip":"192.0.2.77","verdict":"flagged"}',
        category: "policy_change", effect: "write", reversible: true,
        gate: "auto", state: "succeeded",
        result: { summary: "marked" },
      },
      {
        id: "s2", index: 2, tool: "response.block_ip",
        args: { ip: "192.0.2.77", direction: "out" },
        description: "stop outgoing traffic to 192.0.2.77 until it is unblocked",
        technical: 'response.block_ip {"direction":"out","ip":"192.0.2.77"}',
        category: "network_block", effect: "destructive", reversible: true,
        gate: "confirm", state: "awaiting_confirm",
        dry_run_supported: true,
      },
    ],
  },
  {
    id: "plan-0001",
    title: "Revoke the paired laptop",
    goal: "",
    created: "2026-10-15T08:40:00.000Z",
    requested_by: {
      type: "operator", id: "operator:llama", display: "Operator",
      model: "llama-3.1-8b (local)",
    },
    source: "copilot_draft",
    profile: "routine-maintenance",
    state: "paused",
    agent_id: "demo",
    steps: [
      {
        id: "s1", index: 1, tool: "pairing.revoke_client",
        args: { client_id: "client-2" },
        description: "take away the access of the paired device client-2",
        technical: 'pairing.revoke_client {"client_id":"client-2"}',
        category: "device_change", effect: "destructive", reversible: false,
        gate: "confirm", state: "failed",
        error: { code: "NOT_FOUND", message: "no client client-2" },
      },
    ],
  },
] as Plan[];

/**
 * What `system.status` would report, for the screens that draw its figures.
 *
 * Only the fields a real Agent sends and the demo run would otherwise leave
 * blank: Core's whole point is the per-source counts, and a demo in which
 * every stage reads "not measured" demonstrates the empty state rather than
 * the screen. Labelled demo like everything else here — the machine pill says
 * so and the status bar still reads OFFLINE.
 */
export const DEMO_STATUS: Partial<AgentStatus> = {
  events_per_sec: 4.2,
  // The fallback capture path, which is what an unprivileged run really gets.
  modules: [
    {
      id: "capture.process_poll",
      enabled: true,
      health: "degraded",
      note:
        "/proc poller — NOT ebpf-process: it MISSES processes that live and "
        + "exit between two passes",
    },
  ],
  capture_sources: {
    process: { eps_limit: 500, dropped: 0, admitted: 1842 },
    network: { eps_limit: 500, dropped: 14, admitted: 9603 },
    dns: { eps_limit: 200, dropped: 0, admitted: 411 },
    // Off in this profile, which is the state the screen must render
    // differently from "has seen nothing".
    syscall: { eps_limit: 0, dropped: 0, admitted: 0 },
    file: { eps_limit: 300, dropped: 0, admitted: 128 },
  },
  dropped: 14,
};
