/**
 * The live mapping from the Agent's tool output to the visual views.
 *
 * This is the wiring whose absence meant the Globe showed nothing on a
 * machine with live connections, so the shapes are pinned against what
 * `destinations.list` and `network.process_rollup` ACTUALLY return — copied
 * from a running Agent, not invented here.
 */
import { describe, expect, it, vi } from "vitest";
import { ago, loadVisualData, toDestinations, toRollups } from "./live";
import type { AgentClient } from "../../contracts/types";

/** Verbatim from a running symbiotd on this machine. */
const REAL_DESTINATIONS = [
  {
    ip: "2607:6bc0::10",
    aggregate: false,
    first_seen: "2026-10-13T14:10:00Z",
    last_seen: "2026-10-13T14:12:00Z",
    times_seen: 6,
    bytes: { out: 0, in: 0 },
    geo: { country: null, city: null },
    as: { number: null, org: null },
    domains: [],
    programs: [{ executable: "claude", hash: null }, { executable: "claude-desktop", hash: null }],
    verdict: "ok",
  },
  {
    ip: "local network",
    aggregate: true,
    first_seen: "2026-10-13T14:11:00Z",
    last_seen: "2026-10-13T14:11:00Z",
    times_seen: 1,
    geo: { country: null, city: "local network" },
    as: { number: null, org: null },
    domains: [],
    programs: [{ executable: "unknown", hash: null }],
    verdict: "ok",
  },
];

const REAL_ROLLUPS = [
  {
    pid: 4242,
    start_ms: 0,
    executable: "/usr/bin/curl",
    exe_hash: "comm:curl",
    self: false,
    connections: { open: 1, total: 4 },
    unique_destinations: 2,
    verdicts: { ok: 2, watch: 0, flagged: 0 },
    line: "curl · 4 connections · all clean",
  },
];

const NOW = Date.parse("2026-10-13T14:14:00Z");

describe("toDestinations", () => {
  it("maps what the Agent really returns", () => {
    const [a] = toDestinations(REAL_DESTINATIONS, NOW);
    expect(a.id).toBe("2607:6bc0::10");
    expect(a.ip).toBe("2607:6bc0::10");
    expect(a.verdict).toBe("ok");
    expect(a.seenCount).toBe(6);
    expect(a.connections).toBe(6);
    expect(a.program).toBe("claude");
    expect(a.lastSeenAgo).toBe("2 min");
  });

  it("never invents a location the Agent could not place", () => {
    const [a, lan] = toDestinations(REAL_DESTINATIONS, NOW);
    // No GeoIP database means no city, so there is no point to draw. A
    // GeoPoint here would put the destination at latitude 0 off Africa.
    expect(a.geo).toBeNull();
    expect(a.asn).toBeNull();
    expect(a.asOwner).toBeNull();
    // "local network" is a LABEL, not a place. Mapping it to a point would
    // put every LAN device in the same wrong spot.
    expect(lan.geo).toBeNull();
    expect(lan.isPrivate).toBe(true);
  });

  it("marks a private aggregate so the Globe never draws it as an arc", () => {
    const [, lan] = toDestinations(REAL_DESTINATIONS, NOW);
    expect(lan.isPrivate).toBe(true);
    // And a public one is not private, or every arc would vanish.
    const [pub] = toDestinations(REAL_DESTINATIONS, NOW);
    expect(pub.isPrivate).toBe(false);
  });

  it("claims nothing is live, because the cache records sightings not liveness", () => {
    // The destinations cache knows when something was last seen, not whether
    // a socket is open. Reporting `active` would make the Globe animate arcs
    // that closed hours ago.
    for (const d of toDestinations(REAL_DESTINATIONS, NOW)) {
      expect(d.active).toBe(false);
      expect(d.closedMsAgo).toBeNull();
    }
  });

  it("places a destination only when the Agent gave both a city and a country", () => {
    const placed = toDestinations(
      [{ ip: "93.184.216.34", geo: { city: "Frankfurt", country: "DE" }, times_seen: 2 }],
      NOW,
    );
    expect(placed[0].geo).toEqual({ lat: 0, lon: 0, city: "Frankfurt", country: "DE" });
    // A city with no country is not enough to label a point with.
    const half = toDestinations(
      [{ ip: "1.2.3.4", geo: { city: "Frankfurt", country: null }, times_seen: 1 }],
      NOW,
    );
    expect(half[0].geo).toBeNull();
  });

  it("survives a row with nothing in it", () => {
    // The Agent is the only writer, but a shape change must not blank the
    // whole view.
    const [d] = toDestinations([{}], NOW);
    expect(d.ip).toBe("");
    expect(d.verdict).toBe("ok");
    expect(d.seenCount).toBe(0);
    expect(d.lastSeenAgo).toBeNull();
    expect(d.program).toBeNull();
  });

  it("falls back to ok for a verdict it does not recognise", () => {
    // Never upgrade an unknown verdict to flagged: a shape change would then
    // light the whole map red.
    const [d] = toDestinations([{ ip: "1.2.3.4", verdict: "sketchy" }], NOW);
    expect(d.verdict).toBe("ok");
    const [f] = toDestinations([{ ip: "1.2.3.4", verdict: "flagged" }], NOW);
    expect(f.verdict).toBe("flagged");
  });
});

describe("toRollups", () => {
  it("maps what the Agent really returns, with a program name not a path", () => {
    const [r] = toRollups(REAL_ROLLUPS);
    expect(r.program).toBe("curl");
    expect(r.pid).toBe(4242);
    expect(r.connections).toBe(4);
    expect(r.byVerdict).toEqual({ ok: 2, watch: 0, flagged: 0 });
  });

  it("reports no pid rather than pid 0 for an unattributed flow", () => {
    // The /proc poller cannot attribute another user's process without root
    // and reports pid 0. Showing "pid 0" would look like a real process.
    const [r] = toRollups([{ pid: 0, executable: "unknown", connections: { total: 1 } }]);
    expect(r.pid).toBeNull();
    expect(r.program).toBe("unknown");
  });

  it("survives a row with nothing in it", () => {
    const [r] = toRollups([{}]);
    expect(r.program).toBe("unknown");
    expect(r.connections).toBe(0);
    expect(r.byVerdict).toEqual({ ok: 0, watch: 0, flagged: 0 });
  });
});

describe("ago", () => {
  it("is coarse, because a list of exact seconds is harder to scan", () => {
    const t = (s: number) => ago(new Date(NOW - s * 1000).toISOString(), NOW);
    expect(t(2)).toBe("just now");
    expect(t(30)).toBe("30 s");
    expect(t(120)).toBe("2 min");
    expect(t(3600)).toBe("60 min");
    expect(t(7200)).toBe("2 h");
    expect(t(86400 * 3)).toBe("3 d");
  });

  it("returns null rather than a wrong number", () => {
    expect(ago(undefined, NOW)).toBeNull();
    expect(ago("not a date", NOW)).toBeNull();
    // A clock that has gone backwards reads as "just now", not as negative.
    expect(ago(new Date(NOW + 60_000).toISOString(), NOW)).toBe("just now");
  });
});

function fakeAgent(results: Record<string, unknown>): AgentClient {
  return {
    id: "t",
    info: { hostname: "h", version: "0.1.0", role: "owner" },
    status: () => ({}) as never,
    onStatus: () => () => {},
    call: vi.fn(async (tool: string) => {
      if (tool in results) {
        const v = results[tool];
        if (v === "throw") throw new Error("boom");
        if (v === "notok") return { ok: false, error: { code: "NOT_FOUND", message: "x" } };
        return { ok: true, output: { items: v }, duration_ms: 1, redactions: [] };
      }
      return { ok: false, error: { code: "NOT_FOUND", message: "no tool" } };
    }) as never,
    queryEvents: async () => ({ items: [], cursor: null }) as never,
    subscribe: () => () => {},
    tools: async () => [],
  } as unknown as AgentClient;
}

describe("loadVisualData", () => {
  it("reads both tools and reports whether geo is present", async () => {
    const d = await loadVisualData(
      fakeAgent({
        "destinations.list": REAL_DESTINATIONS,
        "network.process_rollup": REAL_ROLLUPS,
      }),
      NOW,
    );
    expect(d.destinations).toHaveLength(2);
    expect(d.rollups).toHaveLength(1);
    // No destination carries a city, so there is no database. The Globe then
    // shows its banner, which is the truth rather than an empty map with no
    // explanation.
    expect(d.geo.databasePresent).toBe(false);
    expect(d.geo.home).toBeNull();
    // The process tree needs a tool the Agent does not serve, so it stays
    // empty rather than being faked.
    expect(d.tree).toEqual([]);
  });

  it("says the database is present as soon as one destination is placed", async () => {
    const d = await loadVisualData(
      fakeAgent({
        "destinations.list": [
          { ip: "1.2.3.4", geo: { city: "Frankfurt", country: "DE" }, times_seen: 1 },
        ],
      }),
      NOW,
    );
    expect(d.geo.databasePresent).toBe(true);
  });

  it("one failing tool does not blank the other", async () => {
    // A machine where the rollup is unavailable should still show its
    // destinations. The empty list is the honest result and the view has a
    // state for it.
    const d = await loadVisualData(
      fakeAgent({
        "destinations.list": REAL_DESTINATIONS,
        "network.process_rollup": "throw",
      }),
      NOW,
    );
    expect(d.destinations).toHaveLength(2);
    expect(d.rollups).toEqual([]);

    const e = await loadVisualData(
      fakeAgent({ "destinations.list": "notok", "network.process_rollup": REAL_ROLLUPS }),
      NOW,
    );
    expect(e.destinations).toEqual([]);
    expect(e.rollups).toHaveLength(1);
  });

  it("an Agent serving neither tool gives empty views, not an error", async () => {
    const d = await loadVisualData(fakeAgent({}), NOW);
    expect(d.destinations).toEqual([]);
    expect(d.rollups).toEqual([]);
    expect(d.geo.databasePresent).toBe(false);
  });
});
