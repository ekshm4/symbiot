// View-model types for `01-frontend/09-visual-views` (globe, globe-panels,
// services-tree).
//
// The tech specs say these types are "generated from the rebuild's contract
// additions" into `app/src/contracts/`. That generator does not exist yet and
// `contracts/types.ts` carries only the increment-0 subset, so the shapes the
// Globe needs live here, inside the section that owns them. They are written to
// match the contract names (`DestinationRecord`, `ProcessRollup`) so a later
// generated type can replace this file without the views changing. Putting them
// in `contracts/types.ts` instead would mean editing a file two other sections
// are also editing right now.
//
// Everything in here is OBSERVED DATA: domains, programs and cities come from
// captured traffic. Principle P5 says data is never instructions, so these are
// plain strings that the views render as text — never as markup, never
// evaluated. Nothing in this file is a template or a URL.

/**
 * The design system's `Tone`, restated.
 *
 * It is NOT imported from `ui/components` because that is a `.tsx` file and
 * `tsconfig.json` type-checks `src/**\/*.ts` with no `jsx` option set: a `.ts`
 * file that imports a `.tsx` one fails `tsc --noEmit` with TS6142 (which is
 * also why `App.tsx` is outside that graph). Restating five string literals
 * keeps this file inside the type-checked set, which is worth more than the
 * import. The verdict-to-token mapping below is checked against the real
 * tokens in `globe/Globe.test.tsx`, so a tone that stopped existing would
 * fail a test rather than silently render an unstyled mark.
 */
type Tone = "ok" | "hot" | "warn" | "info" | "neutral";

/** Symbiot's verdict for a destination (`destinations.list`). */
export type Verdict = "ok" | "watch" | "flagged";

/**
 * The RiskBadge palette, as design tokens. globe behaviour 3 says arcs are
 * coloured "using the RiskBadge palette", so this mapping is the single place
 * a verdict becomes a colour; getting it wrong would make a flagged
 * destination look routine, which is the one mistake this view cannot make.
 */
export const VERDICT_TONE: Record<Verdict, Tone> = {
  ok: "ok",
  watch: "warn",
  flagged: "hot",
};

/** Uppercase label used in rows and badges, e.g. "Sofia · FLAGGED · …". */
export const VERDICT_LABEL: Record<Verdict, string> = {
  ok: "OK",
  watch: "WATCH",
  flagged: "FLAGGED",
};

/** Sort order for "rows sort by risk" (globe-panels behaviour 2): worst first. */
export const VERDICT_RANK: Record<Verdict, number> = {
  flagged: 0,
  watch: 1,
  ok: 2,
};

/** The worst verdict in a set — what a process's badge must show. */
export function worstVerdict(verdicts: readonly Verdict[]): Verdict {
  let worst: Verdict = "ok";
  for (const v of verdicts) {
    if (VERDICT_RANK[v] < VERDICT_RANK[worst]) worst = v;
  }
  return worst;
}

/** A located point. `lat`/`lon` are degrees; resolved by the local GeoIP DB. */
export interface GeoPoint {
  lat: number;
  lon: number;
  city: string;
  country: string;
}

/** `geo.status`: whether a GeoIP database is present, and where home is. */
export interface GeoStatus {
  /**
   * globe behaviour 8: with no GeoIP database the map shows only home and a
   * banner, while the panels keep working from IPs and ASNs. The two are
   * separate because home can come from the Agent's own configuration.
   */
  databasePresent: boolean;
  /** `enrichment.home_city` — null before the Agent has reported one. */
  home: GeoPoint | null;
}

/** One row of `destinations.list`. */
export interface DestinationRecord {
  /** Stable identity for selection; the Agent's destination id. */
  id: string;
  ip: string;
  /** null means "raw IP · no domain seen" (globe-panels behaviour 2). */
  domain: string | null;
  port: number | null;
  verdict: Verdict;
  /**
   * RFC1918 / link-local / loopback. globe behaviour 5: private destinations
   * are grouped as "local network" and never drawn as arcs.
   */
  isPrivate: boolean;
  /** null when the GeoIP database could not place it. */
  geo: GeoPoint | null;
  asn: number | null;
  asOwner: string | null;
  /** The program that opened the connection, as observed. */
  program: string | null;
  pid: number | null;
  /** Connections to this destination THIS SESSION. */
  connections: number;
  /** True when today is the first day this destination was ever seen. */
  firstSeenToday: boolean;
  /** Times seen before today; 0 when `firstSeenToday`. */
  seenCount: number;
  /** Humanised age of the last sighting, e.g. "2 h". null when never. */
  lastSeenAgo: string | null;
  /** A connection is currently open. */
  active: boolean;
  /**
   * Milliseconds since the last connection closed, or null while open.
   * globe behaviour 4: a closed arc fades "a few seconds after it closes",
   * so the view needs the age, not just the fact.
   */
  closedMsAgo: number | null;
  /** The verdict reason, rendered as the WHY FLAGGED sentence. */
  whyFlagged: string | null;
}

/** One row of `network.process_rollup`. */
export interface ProcessRollup {
  program: string;
  pid: number | null;
  connections: number;
  /** Destination counts per verdict — the small ok/watch/flagged bar. */
  byVerdict: Record<Verdict, number>;
}

/**
 * services-tree behaviour 2's flag. `malware` distinguishes
 * "⚠ MALICIOUS · QUARANTINE" (detector confirmed) from "⚠ ANOMALY".
 */
export interface ProcessAlert {
  severity: "act_now" | "review";
  malware: boolean;
}

/** A node of `system_map.get_process_tree`. */
export interface ProcessNode {
  pid: number;
  name: string;
  /** The sub-description, e.g. "session leader", "dbus · wifi/wg0". */
  description: string;
  cpuPercent: number;
  children: ProcessNode[];
  alert?: ProcessAlert | null;
  /** From `network.process_rollup`; absent when the process has no sockets. */
  rollup?: ProcessRollup | null;
}

/**
 * The verdict line for a rollup (globe-panels behaviour 3, services-tree
 * behaviour 6). The specs give only the all-clean wording
 * ("45 connections · all clean"); the watch and flagged wordings below are
 * this section's reading of the same pattern, kept in one function so the two
 * views cannot drift apart.
 */
export function verdictLine(r: ProcessRollup): string {
  const n = r.connections;
  const noun = n === 1 ? "connection" : "connections";
  if (r.byVerdict.flagged > 0) return `${n} ${noun} · ${r.byVerdict.flagged} flagged`;
  if (r.byVerdict.watch > 0) return `${n} ${noun} · ${r.byVerdict.watch} to watch`;
  return `${n} ${noun} · all clean`;
}

/** The worst verdict a rollup touches — what its RiskBadge shows. */
export function rollupVerdict(r: ProcessRollup): Verdict {
  if (r.byVerdict.flagged > 0) return "flagged";
  if (r.byVerdict.watch > 0) return "watch";
  return "ok";
}

/**
 * The history badge (globe-panels behaviour 2). "first seen today" is the
 * whole point of the view: it is how a one-off exfiltration stands out from
 * hundreds of routine connections.
 */
export function historyBadge(d: DestinationRecord): string {
  if (d.firstSeenToday) return "first seen today";
  const times = `seen ${d.seenCount} times`;
  return d.lastSeenAgo ? `${times} · last ${d.lastSeenAgo} ago` : times;
}

/** The domain cell: the observed name, or the spec's stand-in for none. */
export function domainCell(d: DestinationRecord): string {
  return d.domain ?? "raw IP · no domain seen";
}
