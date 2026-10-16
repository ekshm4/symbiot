// Connect to `symbiotd` and keep the design's tables filled with its answers.
//
// Transport order: the window's own Unix socket (Tauri), else the dev bridge
// if one was configured, else nothing — in which case every table stays empty
// and the UI shows its offline state, which is the truth.
//
// Reads are polled rather than pushed, except events. The Agent has one push
// channel (`events.push`), and polling the rest at the rate a human reads is
// cheaper than inventing a subscription protocol it does not serve.

import type { AgentClient } from "../contracts/types";
import { connectTauriAgent } from "../tauri/agentClient";
import { isTauri } from "../tauri/windowApi";
import { BridgeAgentClient } from "../dev/bridgeAgent";
import { createActionsAgent } from "../features/actions/socketAgent";
import type { ActionsAgent } from "../features/actions/types";
import { queryAlerts } from "../features/user-layer";
import { loadVisualData } from "../features/visual/live";
import type { RuleRow as AgentRule } from "../features/rules/RulesView";
import {
  toAlerts, toAudit, toCounters, toEp, toEvents, toMods, toPlans, toRules,
  toTreeRows,
} from "./map";
import { clearLive, setLive } from "./tables";

/** How often the tables are re-read. Slower than a heartbeat, faster than a tea break. */
export const REFRESH_MS = 5_000;
/** The status pill's rate, which is what the design's footer shows. */
export const STATUS_MS = 1_000;

export interface LiveConnection {
  client: AgentClient;
  /** `actions.*`, `alerts.*`, `audit.query` — the methods not on AgentClient. */
  rpc: (method: string, params: object) => Promise<unknown>;
  actions: ActionsAgent;
  stop(): void;
}

/** The dev bridge, when one was configured at build time. */
function bridge(): BridgeAgentClient | null {
  const base = import.meta.env.VITE_SYMBIOT_BRIDGE as string | undefined;
  return base ? new BridgeAgentClient(base) : null;
}

/**
 * Connect and start filling the tables.
 *
 * Returns null when there is no Agent. The caller shows the offline state —
 * it does NOT fall back to fixtures, because demo traffic rendered as this
 * machine's own is the one mistake a security cockpit cannot make.
 */
export async function startLive(): Promise<LiveConnection | null> {
  const tauri = isTauri() ? await connectTauriAgent() : null;
  const dev = tauri ? null : bridge();
  const client: AgentClient | null = tauri ?? dev;
  if (!client) {
    clearLive();
    return null;
  }

  const rpc = tauri ? tauri.rpc : dev!.rpc;
  const actions = createActionsAgent(rpc, {
    id: client.id,
    hostname: client.info.hostname,
    role: client.info.role,
  });

  const refresh = async () => {
    // Each read is independent: an Agent that cannot serve one tool should
    // still fill every other table. A failure empties that table alone.
    const [visual, rules, audit, plans, alerts, events] = await Promise.all([
      loadVisualData(client, Date.now()).catch(() => null),
      client.call<{ items?: AgentRule[] }>("rules.list", {})
        .then((r) => (r.ok ? r.output?.items ?? [] : []))
        .catch(() => []),
      rpc("audit.query", { limit: 200 })
        .then((r) => ((r as { items?: unknown[] }).items ?? []))
        .catch(() => []),
      actions.list().catch(() => []),
      queryAlerts(rpc).catch(() => []),
      client.queryEvents({ limit: 200, order: "desc" })
        .then((p) => p.items)
        .catch(() => []),
    ]);

    setLive({
      connected: true,
      ep: visual ? toEp(visual.destinations) : [],
      tree: visual ? toTreeRows(visual.tree) : [],
      rules: toRules(rules),
      // eslint-disable-next-line @typescript-eslint/no-explicit-any
      audit: toAudit(audit as any),
      plans: toPlans(plans),
      alerts: toAlerts(alerts),
      events: toEvents(events),
    });
  };

  const readStatus = () => {
    const s = client.status() as unknown as Record<string, unknown>;
    setLive({
      status: s,
      mods: toMods(client.status().modules ?? []),
      counters: toCounters(s),
    });
  };

  await refresh();
  readStatus();

  const t1 = setInterval(() => void refresh(), REFRESH_MS);
  const t2 = setInterval(readStatus, STATUS_MS);

  // Live events, from the Agent's own push channel. Prepended, so the stream
  // reads newest-first like the table it feeds.
  const stopEvents = client.subscribe("events", {}, () => void refresh());

  return {
    client,
    rpc,
    actions,
    stop() {
      clearInterval(t1);
      clearInterval(t2);
      stopEvents();
      clearLive();
    },
  };
}
