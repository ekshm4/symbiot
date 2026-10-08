// Keepalive and round-trip latency — connection-health behaviours 1 and 4.
//
// The state machine is pure functions over `AgentHealth` and the React hook
// below is a thin driver. That split is deliberate: "offline after 3 misses"
// and "p50 over the last minute" are the parts that can be quietly wrong, and
// a render test cannot tell a p50 from a mean, or 3 misses from 2.

import { useEffect, useRef, useState } from "react";
import type { AgentHealth, LinkState, RttSample } from "../types";
import { backoffDelayMs } from "./backoff";

/** Behaviour 1: "sends `system.ping` every 15 s". */
export const PING_INTERVAL_MS = 15_000;

/** Behaviour 1: "marks the connection offline after 3 misses". */
export const MAX_MISSES = 3;

/** Behaviour 4: "p50 over the last minute". */
export const RTT_WINDOW_MS = 60_000;

export function initialHealth(agentId: string, nowMs: number | null = null): AgentHealth {
  return {
    agentId,
    // A connection starts "reconnecting", not "online". Nothing has answered
    // yet, and a view that starts green has told the user the link is up
    // before anyone checked.
    state: "reconnecting",
    missed: 0,
    attempt: 0,
    lastPingMs: null,
    lastUpdateMs: nowMs,
    samples: [],
  };
}

/** Drop samples that have aged out, so the window cannot grow without bound. */
function withinWindow(samples: readonly RttSample[], nowMs: number): RttSample[] {
  return samples.filter((s) => nowMs - s.atMs <= RTT_WINDOW_MS);
}

export function onPingOk(h: AgentHealth, nowMs: number, rttMs: number): AgentHealth {
  return {
    ...h,
    state: "online",
    missed: 0,
    attempt: 0,
    lastPingMs: nowMs,
    // A successful ping proves the LINK is up. It does not refresh the data on
    // screen, so `lastUpdateMs` is left alone — see `markUpdated`. Bumping it
    // here is exactly the bug behaviour 3 exists to prevent: a stale screen
    // claiming to be one second old because a ping came back.
    samples: [...withinWindow(h.samples, nowMs), { atMs: nowMs, rttMs }],
  };
}

export function onPingMiss(h: AgentHealth, nowMs: number): AgentHealth {
  const missed = h.missed + 1;
  const offline = missed >= MAX_MISSES;
  return {
    ...h,
    // Fewer than 3 misses is "reconnecting": something is wrong but the spec
    // does not call it offline yet, and claiming offline early makes the
    // overlay cry wolf on one dropped packet.
    state: offline ? "offline" : "reconnecting",
    missed,
    // The attempt counter only advances once the link is actually offline,
    // because the backoff schedule is the RECONNECT schedule. Counting the
    // first two misses as attempts would start a dropped link at an 4 s
    // retry instead of 1 s.
    attempt: offline ? h.attempt + 1 : h.attempt,
    samples: withinWindow(h.samples, nowMs),
  };
}

/** Called when this Agent's DATA was refreshed, which a ping is not. */
export function markUpdated(h: AgentHealth, nowMs: number): AgentHealth {
  return { ...h, lastUpdateMs: nowMs };
}

/**
 * Behaviour 4: round-trip p50 over the last minute, or null when the window
 * holds no sample.
 *
 * null rather than 0. A latency of "0 ms" is a measurement; "we have not
 * measured" is not, and a dashboard reading 0 ms for a machine that has never
 * answered is the most reassuring possible lie.
 */
export function rttP50(samples: readonly RttSample[], nowMs: number): number | null {
  const inWindow = samples.filter((s) => nowMs - s.atMs <= RTT_WINDOW_MS);
  if (inWindow.length === 0) return null;
  const sorted = inWindow.map((s) => s.rttMs).sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  // Even counts average the two middle samples, which is the usual definition
  // and, unlike "take the upper one", cannot drift upward as samples arrive.
  return sorted.length % 2 === 1
    ? sorted[mid]
    : Math.round((sorted[mid - 1] + sorted[mid]) / 2);
}

// ---------------------------------------------------------------- the driver

export interface KeepaliveOptions {
  /** The Agent ids to watch. Adding or removing one restarts only its timer. */
  agentIds: readonly string[];
  /**
   * One `system.ping`. Resolve with the measured round trip in ms; reject (or
   * resolve with null) to count a miss. The caller measures, not this hook:
   * the real round trip is known inside the Tauri bridge and anything measured
   * out here also includes the webview's own event-loop delay.
   */
  ping: (agentId: string) => Promise<number | null>;
  /** Injected so a test can fake timers without faking the whole clock. */
  now?: () => number;
  intervalMs?: number;
  rand?: () => number;
  /** Behaviour 5's trigger. Called once per actual state change. */
  onTransition?: (agentId: string, to: LinkState, from: LinkState) => void;
}

/**
 * Drives `ping` on the 15 s cadence, and on the backoff schedule once a link
 * is offline (behaviours 1 and 2).
 *
 * The authoritative state is a ref and `setState` only publishes a copy for
 * rendering. A `setState` updater that also called `onTransition` would fire
 * the toast twice under React's double-invoked updaters, and "announce once
 * per transition" is the whole of behaviour 5.
 */
export function useKeepalive(opts: KeepaliveOptions): ReadonlyMap<string, AgentHealth> {
  const latest = useRef(opts);
  latest.current = opts;

  const healthRef = useRef<Map<string, AgentHealth>>(new Map());
  const [published, setPublished] = useState<ReadonlyMap<string, AgentHealth>>(
    () => new Map(),
  );

  // The effect must not restart when the caller passes a fresh array with the
  // same ids — a restarted timer means the 15 s cadence never completes and
  // `keepalive` would pass while pinging on every render instead.
  const idKey = opts.agentIds.join("\u0000");
  const intervalMs = opts.intervalMs ?? PING_INTERVAL_MS;

  useEffect(() => {
    const ids = idKey === "" ? [] : idKey.split("\u0000");
    const nowOf = () => (latest.current.now ?? Date.now)();
    let stopped = false;
    const timers = new Map<string, ReturnType<typeof setTimeout>>();

    for (const id of ids) {
      if (!healthRef.current.has(id)) {
        healthRef.current.set(id, initialHealth(id, nowOf()));
      }
    }
    for (const id of [...healthRef.current.keys()]) {
      if (!ids.includes(id)) healthRef.current.delete(id);
    }
    setPublished(new Map(healthRef.current));

    function schedule(id: string, delayMs: number): void {
      if (stopped) return;
      timers.set(id, setTimeout(() => void tick(id), delayMs));
    }

    async function tick(id: string): Promise<void> {
      if (stopped) return;
      let rtt: number | null = null;
      try {
        rtt = await latest.current.ping(id);
      } catch {
        rtt = null;
      }
      if (stopped) return;

      const before = healthRef.current.get(id) ?? initialHealth(id, nowOf());
      const at = nowOf();
      const after = rtt === null ? onPingMiss(before, at) : onPingOk(before, at, rtt);
      healthRef.current.set(id, after);
      setPublished(new Map(healthRef.current));

      if (after.state !== before.state) {
        latest.current.onTransition?.(id, after.state, before.state);
      }

      schedule(
        id,
        after.state === "offline"
          ? backoffDelayMs(after.attempt, latest.current.rand ?? Math.random)
          : intervalMs,
      );
    }

    // Ping immediately as well as on the interval. Waiting 15 s for the first
    // measurement means the cockpit opens with no latency and no proof the
    // link is up, which is indistinguishable from a broken connection.
    for (const id of ids) void tick(id);

    return () => {
      stopped = true;
      for (const t of timers.values()) clearTimeout(t);
    };
  }, [idKey, intervalMs]);

  return published;
}
