// Modules — what is switched on inside the Agent.
//
// The design lists ten named checks (Config Check, Vuln Check, Secret Scan…).
// This Agent has one capture module and a handful of switches, and those are
// what this screen shows. The design's other ten are named at the bottom as
// absent rather than drawn as "off", because an "off" row implies a switch
// that could be turned on.

import type { AgentStatus, ModuleHealth } from "../../contracts/types";

export type SwitchState = "on" | "off";

export interface AgentSwitch {
  id: string;
  label: string;
  state: SwitchState;
  /** What it means when it is on — in the user's terms, not the Agent's. */
  meaning: string;
  /**
   * Which state is the safe one. `off` for everything that could send data
   * away, so the screen can colour a surprise rather than colour "off".
   */
  safe: SwitchState;
}

/**
 * The switches `system.status` reports.
 *
 * All read-only: no tool changes any of them, so the screen says where they
 * are changed instead of offering a toggle that would do nothing.
 */
export function switchesOf(status: AgentStatus | null): AgentSwitch[] {
  if (!status) return [];
  const on = (b: boolean): SwitchState => (b ? "on" : "off");
  return [
    {
      id: "kill_switch", label: "Kill switch",
      state: status.kill_switch === "engaged" ? "on" : "off",
      meaning: "Cuts this machine's network, except for what you allow. While it is engaged, nothing reaches the internet.",
      safe: "off",
    },
    {
      id: "remote_operator", label: "Remote operator",
      state: on(status.remote_operator_enabled),
      meaning: "Lets a paired operator on another machine act on this one. Off means only you can.",
      safe: "off",
    },
    {
      id: "cloud_sources", label: "Cloud sources",
      state: on(status.cloud_sources_enabled),
      meaning: "Pulls events from cloud accounts. Off means everything on this screen came from this machine.",
      safe: "off",
    },
    {
      id: "deep_inspection", label: "Deep inspection",
      state: on(status.deep_inspection.enabled),
      meaning: "Reads the contents of your apps' requests. Off means Symbiot sees who talked to whom, never what was said.",
      safe: "off",
    },
    {
      id: "route_probes", label: "Route probes",
      state: on(status.route_probes_enabled),
      meaning: "Traces the path packets take to a destination. It sends packets of its own, which is why it is a switch and not always on.",
      safe: "off",
    },
  ];
}

/** True when a switch is in the state that needs explaining. */
export function surprising(s: AgentSwitch): boolean {
  return s.state !== s.safe;
}

export interface ModuleRow extends ModuleHealth {
  label: string;
  /** What this module is, in plain language. */
  what: string;
}

/** The design's names for the capture modules the Agent can report. */
const KNOWN: Record<string, { label: string; what: string }> = {
  "capture.ebpf_process": {
    label: "Kernel capture",
    what: "Reads process starts and connections from the kernel itself, so nothing short-lived is missed.",
  },
  "capture.process_poll": {
    label: "/proc poller",
    what: "Reads the same facts by walking /proc on a timer. It is the fallback, and it misses programs that start and exit between two passes.",
  },
};

export function moduleRows(status: AgentStatus | null): ModuleRow[] {
  return (status?.modules ?? []).map((m) => ({
    ...m,
    label: KNOWN[m.id]?.label ?? m.id,
    what: KNOWN[m.id]?.what ?? "",
  }));
}

/**
 * The design's modules this build does not have, with what each would need.
 *
 * Listed rather than omitted: someone who saw the design will look for them,
 * and "it is not here yet" is a better answer than a screen that silently
 * lacks nine of the ten rows they remember.
 */
export const NOT_IN_THIS_BUILD: ReadonlyArray<[name: string, needs: string]> = [
  ["Config Check", "a hardening baseline to compare this machine against"],
  ["Vuln Check", "a vulnerability feed, which would have to be downloaded"],
  ["Secret Scan", "a file scanner; capture watches events, not contents"],
  ["Dependency Scan", "package index data for npm, pip and cargo"],
  ["Threat Scan", "signatures, which would have to be downloaded"],
  ["USB Guard", "a device-authorisation hook in udev"],
  ["Health Probes", "disk, memory and temperature thresholds"],
];
