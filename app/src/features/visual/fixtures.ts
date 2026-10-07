// Fixtures for the visual views, shared by the three test files and by the
// view list's standalone render.
//
// The cities and verdicts mirror the `globe_session` and `sysupd_exfil`
// mock-agent scenarios named in SECTION.md, so a test here and a run against
// mock-agent are looking at the same traffic. The coordinates are real, because
// SECTION.md's acceptance criteria say "Globe shows the fixture cities with
// correct positions" — a placeholder coordinate would make that criterion
// unverifiable.
//
// This file contains data only. No URL, no fetch, nothing executable: it is
// read by a view that is forbidden to touch the network.

import type { DestinationRecord, GeoPoint, ProcessNode, ProcessRollup } from "./types";

export const HOME: GeoPoint = { lat: 52.52, lon: 13.405, city: "Berlin", country: "DE" };

const BASE: Omit<DestinationRecord, "id" | "ip"> = {
  domain: null,
  port: 443,
  verdict: "ok",
  isPrivate: false,
  geo: null,
  asn: null,
  asOwner: null,
  program: null,
  pid: null,
  connections: 1,
  firstSeenToday: false,
  seenCount: 12,
  lastSeenAgo: "2 h",
  active: true,
  closedMsAgo: null,
  whyFlagged: null,
};

/** Build a destination with the fields a test cares about and sane defaults. */
export function dest(
  id: string,
  ip: string,
  over: Partial<DestinationRecord> = {},
): DestinationRecord {
  return { ...BASE, id, ip, ...over };
}

/**
 * A routine, repeat destination: Chrome talking to a CDN it uses all day.
 *
 * All three located fixtures sit on the hemisphere that faces a Berlin home
 * point. That is deliberate: an orthographic globe genuinely does not draw an
 * endpoint behind the limb (drawing one would be a lie about where it is), so
 * a fixture on the far side of the Earth would make a test fail for a reason
 * that has nothing to do with the behaviour it names.
 */
export const SEEN_BEFORE = dest("d-cdn", "151.101.1.69", {
  domain: "cdn.example.net",
  verdict: "ok",
  geo: { lat: 51.5074, lon: -0.1278, city: "London", country: "GB" },
  asn: 54113,
  asOwner: "Fastly",
  program: "chrome",
  pid: 2201,
  connections: 45,
  firstSeenToday: false,
  seenCount: 214,
  lastSeenAgo: "2 h",
});

/** The `sysupd_exfil` shape: first seen today, flagged, odd port. */
export const FLAGGED_NEW = dest("d-exfil", "91.207.4.18", {
  domain: null,
  port: 4444,
  verdict: "flagged",
  geo: { lat: 42.6977, lon: 23.3219, city: "Sofia", country: "BG" },
  asn: 203727,
  asOwner: "Lenwell",
  program: "node",
  pid: 3990,
  connections: 1,
  firstSeenToday: true,
  seenCount: 0,
  lastSeenAgo: null,
  whyFlagged:
    "update-helper doesn't usually talk to servers in this region, and it's using an uncommon port (4444).",
});

/** A destination Symbiot is only watching, to prove three distinct colours. */
export const WATCHED = dest("d-watch", "203.0.113.7", {
  domain: "metrics.example.org",
  verdict: "watch",
  geo: { lat: 19.076, lon: 72.8777, city: "Mumbai", country: "IN" },
  asn: 64496,
  asOwner: "Example Metrics",
  program: "node",
  pid: 3990,
  connections: 3,
  firstSeenToday: false,
  seenCount: 9,
  lastSeenAgo: "11 m",
});

/** behaviour 5: a private address, which must never get an arc. */
export const PRIVATE = dest("d-router", "192.168.1.1", {
  domain: "router.lan",
  isPrivate: true,
  program: "NetworkManager",
  pid: 701,
  connections: 2,
});

export const ROLLUPS: ProcessRollup[] = [
  {
    program: "chrome",
    pid: 2201,
    connections: 45,
    byVerdict: { ok: 45, watch: 0, flagged: 0 },
  },
  {
    program: "node",
    pid: 3990,
    connections: 4,
    byVerdict: { ok: 0, watch: 3, flagged: 1 },
  },
];

/** The tree from services-tree behaviour 1's own examples. */
export const TREE: ProcessNode[] = [
  {
    pid: 1,
    name: "init",
    description: "session leader",
    cpuPercent: 0.1,
    children: [
      {
        pid: 701,
        name: "NetworkManager",
        description: "dbus · wifi/wg0",
        cpuPercent: 1.4,
        children: [],
        rollup: {
          program: "NetworkManager",
          pid: 701,
          connections: 12,
          byVerdict: { ok: 12, watch: 0, flagged: 0 },
        },
      },
      {
        pid: 910,
        name: "symbiotd",
        description: "capture daemon · eBPF",
        cpuPercent: 2.7,
        children: [],
      },
    ],
  },
];
