// The events River draws: a rolling five minutes, live.
//
// It subscribes rather than polls, for the same reason the event stream does:
// a poll every second against `events.query` asks the Agent to re-read what it
// has already pushed, and would still miss anything between two polls.

import { useEffect, useState } from "react";
import type { AgentClient, SymbiotEvent } from "../../contracts/types";
import { WINDOW_MS } from "./lanes";

/** Enough for a busy five minutes; older ones leave the window anyway. */
const MAX = 2000;

export function useRiverData(agent: AgentClient | null, windowMs = WINDOW_MS): {
  events: readonly SymbiotEvent[];
  /** Bumped once a second, so the dots travel and the rates stay current. */
  nowMs: number;
} {
  const [events, setEvents] = useState<readonly SymbiotEvent[]>([]);
  const [nowMs, setNow] = useState(() => Date.now());

  useEffect(() => {
    const t = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(t);
  }, []);

  useEffect(() => {
    if (!agent) {
      setEvents([]);
      return;
    }
    // Backfill first, so the river is not empty for its first five minutes.
    // A failure here is not reported on screen: the subscription below is the
    // live path, and a river that fills from now on is still a river.
    let live = true;
    void agent
      .queryEvents({
        time: { from: new Date(Date.now() - windowMs).toISOString(), to: new Date().toISOString() },
        limit: 1000,
        order: "asc",
      })
      .then((page) => {
        if (live) setEvents((prev) => (prev.length > 0 ? prev : page.items));
      })
      .catch(() => {});

    const stop = agent.subscribe("events", {}, (items) => {
      setEvents((prev) => {
        const next = [...prev, ...(items as SymbiotEvent[])];
        const cut = Date.now() - windowMs * 2;
        const kept = next.filter((e) => Date.parse(e["@timestamp"]) >= cut);
        return kept.length > MAX ? kept.slice(kept.length - MAX) : kept;
      });
    });
    return () => {
      live = false;
      stop();
    };
  }, [agent, windowMs]);

  return { events, nowMs };
}
