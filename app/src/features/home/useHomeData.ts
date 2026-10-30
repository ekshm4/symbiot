// What Home counts, and what the sidebar badges.
//
// Every number here is DERIVED from something already on screen somewhere
// else — the alerts the inbox polls, the destinations the globe draws, the
// status the bar reports. Nothing is fetched twice and nothing is invented:
// a dashboard whose figures disagree with the screen they link to is worse
// than no dashboard, because it is the screen people check first.
//
// A figure the Agent cannot supply is `null`, not 0. "0 events today" and
// "we do not know how many events today" look identical as a number and mean
// opposite things, and only one of them is reassuring.

import { useEffect, useState } from "react";
import type { AgentStatus } from "../../contracts/types";
import type { Alert } from "../user-layer/types";
import type { VisualViewData } from "../visual/views";
import type { Plan } from "../actions/types";
import type { RuleRow } from "../rules/RulesView";
import { COUNTRY_NAMES } from "../visual/globe/world";

/** How often Home re-reads the alerts. The globe polls faster; this is a summary. */
export const HOME_POLL_MS = 5_000;

export interface HomeData {
  /** Alerts still wanting attention. Drives the bell and the ALERTS badge. */
  needYou: number;
  /** Of those, the ACT NOW ones. */
  actNow: number;
  watch: number;
  /** Destinations the cache holds, or null when the Agent did not answer. */
  destinations: number | null;
  /** Of those, the ones not marked ok. */
  flagged: number;
  /** Programs with network activity. */
  programs: number | null;
  capture: AgentStatus["capture"] | "offline";
  /** Per view id, for the sidebar. A 0 is omitted rather than badged. */
  badges: Record<string, number>;
  /** Whether anything is connected at all. */
  connected: boolean;
  /** The worst thing true right now, as the headline. */
  headline: { text: string; tone: "ok" | "warn" | "hot" };
  /**
   * The alerts still wanting attention.
   *
   * Exposed because the Assistant's "Needs you" tab reads the SAME list the
   * Home counts came from — two polls would let the bell say 3 and the tab
   * show 2.
   */
  alerts: readonly Alert[];
  /**
   * The programs opening the most connections, from the SAME rollups the
   * globe and the services tree draw. Six, which is the design's count.
   */
  topPrograms: readonly {
    program: string; pid: number | null; connections: number; flagged: number;
  }[];
  /**
   * Where those connections went, by country. Only destinations the local
   * GeoIP could place — the rest are counted in `unplaced` rather than being
   * lumped into one wrong country.
   */
  topCountries: readonly { code: string; name: string; connections: number }[];
  unplaced: number;
  /** The design's health strip: a figure per screen that can prove it. */
  health: readonly {
    id: string; label: string; value: string; note: string; viewId: string;
  }[];
}

export interface HomeInputs {
  status: AgentStatus | null;
  visual: VisualViewData;
  pollAlerts?: () => Promise<readonly Alert[]>;
  /** For the health strip. Absent means that tile reads "—". */
  plans?: readonly Plan[];
  rules?: readonly RuleRow[];
}

/**
 * The headline sentence.
 *
 * It states the WORST thing that is true, in that order: not connected beats
 * an ACT NOW alert beats something to watch beats protected. A dashboard that
 * leads with "protected" while four things need the user is one nobody
 * believes twice.
 */
export function headlineFor(
  connected: boolean,
  capture: string,
  actNow: number,
  watch: number,
): { text: string; tone: "ok" | "warn" | "hot" } {
  if (!connected) {
    return { text: "Not connected to an Agent", tone: "warn" };
  }
  if (capture === "offline") {
    return { text: "Nothing is being recorded", tone: "warn" };
  }
  if (capture === "paused") {
    return { text: "Recording is paused", tone: "warn" };
  }
  if (actNow > 0) {
    return {
      text: actNow === 1 ? "1 thing needs you now" : `${actNow} things need you now`,
      tone: "hot",
    };
  }
  if (watch > 0) {
    return {
      text: watch === 1 ? "1 thing to watch" : `${watch} things to watch`,
      tone: "warn",
    };
  }
  return { text: "This machine is protected", tone: "ok" };
}

/** The six busiest programs, worst-first within equal traffic. */
export function topPrograms(visual: VisualViewData): HomeData["topPrograms"] {
  return [...visual.rollups]
    .sort((a, b) => b.connections - a.connections)
    .slice(0, 6)
    .map((r) => ({
      program: r.program,
      pid: r.pid,
      connections: r.connections,
      flagged: (r.byVerdict.flagged ?? 0) + (r.byVerdict.watch ?? 0),
    }));
}

/** Connections per country, from the destinations the GeoIP could place. */
export function topCountries(visual: VisualViewData): {
  countries: HomeData["topCountries"];
  unplaced: number;
} {
  const by = new Map<string, number>();
  let unplaced = 0;
  for (const d of visual.destinations) {
    if (d.isPrivate) continue;
    const code = d.geo?.country;
    if (!code) {
      // Counted, not guessed. A destination with no country is a gap in the
      // GeoIP database, and putting it anywhere would be an invented fact.
      unplaced += 1;
      continue;
    }
    by.set(code, (by.get(code) ?? 0) + Math.max(1, d.connections));
  }
  return {
    countries: [...by.entries()]
      .sort((a, b) => b[1] - a[1])
      .slice(0, 5)
      .map(([code, connections]) => ({
        code, name: COUNTRY_NAMES[code] ?? code, connections,
      })),
    unplaced,
  };
}

export function useHomeData(
  agent: unknown,
  { status, visual, pollAlerts, plans, rules }: HomeInputs,
): HomeData {
  const [alerts, setAlerts] = useState<readonly Alert[]>([]);

  useEffect(() => {
    if (!pollAlerts) {
      setAlerts([]);
      return;
    }
    let live = true;
    const tick = async () => {
      try {
        const next = await pollAlerts();
        if (live) setAlerts(next);
      } catch {
        // A failed read leaves the last figures rather than zeroing them:
        // "0 need you" after a dropped connection is the one wrong answer
        // that makes someone stop looking.
      }
    };
    void tick();
    const t = setInterval(() => void tick(), HOME_POLL_MS);
    return () => {
      live = false;
      clearInterval(t);
    };
  }, [pollAlerts]);

  const open = alerts.filter(
    (a) => a.alert.status === "open" || a.alert.status === "acknowledged",
  );
  const actNow = open.filter((a) => a.alert.severity >= 4).length;
  const watch = open.filter((a) => a.alert.severity >= 2 && a.alert.severity < 4).length;

  const destinations = visual.destinations.length;
  const flagged = visual.destinations.filter((d) => d.verdict !== "ok").length;
  const programs = visual.rollups.length;

  const connected = agent !== null && agent !== undefined;
  const capture = status?.capture ?? "offline";

  const badges: Record<string, number> = {};
  if (open.length > 0) badges.alerts = open.length;
  if (flagged > 0) badges.globe = flagged;

  const { countries, unplaced } = topCountries(visual);

  const awaiting = plans?.filter(
    (p) => p.steps.some((st) => st.state === "awaiting_confirm"),
  ).length;
  const failed = plans?.filter((p) => p.steps.some((st) => st.state === "failed")).length ?? 0;
  const rulesOn = rules?.filter((r) => r.enabled).length;

  const health: HomeData["health"] = [
    {
      id: "rules", label: "Rules", viewId: "rules",
      value: rules === undefined ? "—" : `${rulesOn}/${rules.length}`,
      note: rules === undefined ? "not read"
        : rules.length - (rulesOn ?? 0) === 0 ? "all on"
          : `${rules.length - (rulesOn ?? 0)} off`,
    },
    {
      id: "plans", label: "Plans awaiting you", viewId: "plans",
      value: awaiting === undefined ? "—" : String(awaiting),
      note: awaiting === undefined ? "not read"
        : failed > 0 ? `${failed} with a failed step` : "nothing stuck",
    },
    {
      id: "modules", label: "Capture modules", viewId: "modules",
      value: status ? String(status.modules.length) : "—",
      note: !status ? "no Agent connected"
        : status.modules.some((m) => m.health !== "ok") ? "one is degraded" : "running",
    },
  ];

  return {
    alerts: open,
    topPrograms: topPrograms(visual),
    topCountries: countries,
    unplaced,
    health,
    needYou: open.length,
    actNow,
    watch,
    // `null` when nothing is connected: zero destinations on a machine that
    // is plainly using the network would be a claim, and this one cannot be
    // made without an Agent.
    destinations: connected ? destinations : null,
    flagged,
    programs: connected ? programs : null,
    capture,
    badges,
    connected,
    headline: headlineFor(connected, capture, actNow, watch),
  };
}
