// Arc lifecycle, grouping and bundling — globe behaviours 4, 5, 7 and 8.
//
// This is deliberately pure: given the destination list and the geo status it
// returns exactly what should be drawn. Keeping the decisions out of the
// component is what lets the flood case (behaviour 7) be tested at 160 arcs
// without rendering 160 SVG nodes, and it is the only way to be sure the
// "above 150" threshold is a real cut-off rather than a visual impression.

import type { DestinationRecord, GeoStatus } from "../types";
import { bearingDeg, type LatLon } from "./projection";

/**
 * globe behaviour 7: "Above 150 simultaneous arcs, nearby arcs are bundled and
 * a density ring around home replaces single arcs until the load drops."
 * The threshold is exclusive — 150 arcs still draw individually.
 */
export const FLOOD_ARC_LIMIT = 150;

/**
 * globe behaviour 4: a closed connection's arc "fades a few seconds after it
 * closes". After this long it is gone, so a dead connection cannot leave a
 * mark on the globe forever and make the view look busier than the machine is.
 */
export const ARC_LINGER_MS = 4000;

/** Bundling resolution: arcs leaving home within 15° of each other merge. */
export const BUNDLE_SECTORS = 24;

/**
 * How a destination's arc should be drawn. The phase drives the CSS class, and
 * the CSS is where the animation lives (behaviour 9 — see globe.css).
 */
export type ArcPhase = "appearing" | "open" | "closing";

export interface ArcMark {
  dest: DestinationRecord;
  /** Where the arc ends. Never null: an undrawable destination has no mark. */
  at: LatLon;
  phase: ArcPhase;
  /**
   * behaviour 4: a destination already seen today gets a "seen before" tick
   * INSTEAD of the fade-in, so repeat traffic stays calm.
   */
  seenBefore: boolean;
}

/**
 * True when a destination belongs on the map as its own arc.
 *
 * Three separate reasons to say no, and each one is a behaviour:
 *  - private addresses are grouped as "local network" (behaviour 5),
 *  - an unplaced address has nowhere to draw to (behaviour 8), and
 *  - a connection closed longer than the linger window ago is finished
 *    (behaviour 4).
 */
export function isDrawable(d: DestinationRecord, geo: GeoStatus): boolean {
  if (d.isPrivate) return false;
  if (!geo.databasePresent || !d.geo) return false;
  if (d.active) return true;
  return d.closedMsAgo !== null && d.closedMsAgo < ARC_LINGER_MS;
}

/**
 * behaviour 4's three states. "appearing" is reserved for a destination that
 * is new TODAY and currently open; everything else that is open settles, and a
 * closed connection is on its way out.
 */
export function arcPhase(d: DestinationRecord): ArcPhase {
  if (!d.active) return "closing";
  return d.firstSeenToday ? "appearing" : "open";
}

/** The destinations that get their own arc, in a stable order. */
export function arcMarks(
  destinations: readonly DestinationRecord[],
  geo: GeoStatus,
): ArcMark[] {
  const marks: ArcMark[] = [];
  for (const d of destinations) {
    if (!isDrawable(d, geo)) continue;
    // `isDrawable` already proved `d.geo` is set; this keeps the compiler
    // honest without a non-null assertion that could outlive that guarantee.
    if (!d.geo) continue;
    marks.push({
      dest: d,
      at: { lat: d.geo.lat, lon: d.geo.lon },
      phase: arcPhase(d),
      seenBefore: !d.firstSeenToday,
    });
  }
  return marks;
}

/**
 * behaviour 5: private destinations are grouped. They are returned rather than
 * discarded because the group still has to be shown — "local network · <n>" —
 * and clicking it still has to be able to select something.
 */
export function localGroup(
  destinations: readonly DestinationRecord[],
): DestinationRecord[] {
  return destinations.filter((d) => d.isPrivate);
}

/**
 * behaviour 8: destinations the GeoIP database could not place. They are not
 * drawn, but the panels keep working from their IP and ASN, so the Globe must
 * not drop them from its counters either.
 */
export function unplaced(
  destinations: readonly DestinationRecord[],
  geo: GeoStatus,
): DestinationRecord[] {
  return destinations.filter((d) => !d.isPrivate && (!geo.databasePresent || !d.geo));
}

/** behaviour 7's trigger. Exclusive, so exactly 150 arcs are still drawn singly. */
export function shouldBundle(arcCount: number): boolean {
  return arcCount > FLOOD_ARC_LIMIT;
}

export interface ArcBundle {
  /** Sector index around home, 0 .. BUNDLE_SECTORS-1. Also the React key. */
  sector: number;
  /** Mean endpoint of the bundled arcs — where the single arc is drawn to. */
  at: LatLon;
  /** How many arcs this one line stands for. */
  count: number;
  /** The worst verdict in the bundle, so a flagged arc is never hidden. */
  verdict: DestinationRecord["verdict"];
}

/**
 * Merge arcs that leave home in the same direction into one line each.
 *
 * The verdict of a bundle is the WORST verdict inside it. If it were the
 * commonest, a single flagged destination inside a flood of routine traffic
 * would be painted as routine — which is the exact failure this view exists to
 * prevent.
 */
export function bundleArcs(
  marks: readonly ArcMark[],
  home: LatLon,
  sectors = BUNDLE_SECTORS,
): ArcBundle[] {
  const width = 360 / sectors;
  const acc = new Map<number, { lat: number; lon: number; n: number; verdict: DestinationRecord["verdict"] }>();
  for (const m of marks) {
    const sector = Math.floor(bearingDeg(home, m.at) / width) % sectors;
    const cur = acc.get(sector);
    if (!cur) {
      acc.set(sector, { lat: m.at.lat, lon: m.at.lon, n: 1, verdict: m.dest.verdict });
      continue;
    }
    cur.lat += m.at.lat;
    cur.lon += m.at.lon;
    cur.n += 1;
    if (m.dest.verdict === "flagged") cur.verdict = "flagged";
    else if (m.dest.verdict === "watch" && cur.verdict === "ok") cur.verdict = "watch";
  }
  return [...acc.entries()]
    .map(([sector, v]) => ({
      sector,
      at: { lat: v.lat / v.n, lon: v.lon / v.n },
      count: v.n,
      verdict: v.verdict,
    }))
    .sort((a, b) => a.sector - b.sector);
}

/** behaviour 2's counters. Unique destinations counts rows, not connections. */
export interface Counters {
  active: number;
  unique: number;
  flagged: number;
}

export function counters(destinations: readonly DestinationRecord[]): Counters {
  let active = 0;
  let flagged = 0;
  for (const d of destinations) {
    if (d.active) active += d.connections > 0 ? d.connections : 1;
    if (d.verdict === "flagged") flagged += 1;
  }
  return { active, unique: destinations.length, flagged };
}

/** behaviour 2's exact wording. */
export function countersText(c: Counters): string {
  return `${c.active} active connections · ${c.unique} unique destinations today · ${c.flagged} flagged`;
}
