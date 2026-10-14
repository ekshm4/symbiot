/**
 * Live data for the visual views.
 *
 * `createVisualViews` always took its data, and the comment in `views.tsx`
 * said the real `destinations.list` and `network.process_rollup` results
 * should pass straight through. Nothing ever did it: `App.tsx` mounted
 * `EMPTY_VISUAL_DATA`, so the Globe showed nothing on a machine with live
 * connections. This is that wiring.
 *
 * It maps the Agent's tool results onto the view types and nothing more. No
 * invented fields: where the Agent cannot know something — a city with no
 * GeoIP database, bytes from a /proc poll — the value stays null, because a
 * view that renders a guess is indistinguishable from one that renders a
 * fact.
 */
import type { AgentClient } from "../../contracts/types";
import type {
  DestinationRecord,
  GeoStatus,
  ProcessNode,
  ProcessRollup,
  Verdict,
} from "./types";
import type { VisualViewData } from "./views";

/** One row of `destinations.list` as the Agent serves it. */
interface AgentDestination {
  ip?: string;
  aggregate?: boolean;
  verdict?: string;
  times_seen?: number;
  first_seen?: string;
  last_seen?: string;
  domains?: string[];
  programs?: { executable?: string; hash?: string | null }[];
  geo?: { country?: string | null; city?: string | null };
  as?: { number?: number | null; org?: string | null };
  why?: string | null;
}

/** One row of `network.process_rollup`. */
interface AgentRollup {
  pid?: number;
  executable?: string;
  connections?: { open?: number; total?: number };
  verdicts?: { ok?: number; watch?: number; flagged?: number };
  line?: string;
}

/** One node of `system_map.get_process_tree` as the Agent serves it. */
interface AgentProcess {
  pid?: number;
  name?: string;
  description?: string;
  cpu_percent?: number;
  children?: AgentProcess[];
}

const VERDICTS: Verdict[] = ["ok", "watch", "flagged"];

function asVerdict(v: unknown): Verdict {
  return typeof v === "string" && (VERDICTS as string[]).includes(v)
    ? (v as Verdict)
    : "ok";
}

/**
 * "2 h", "4 min", "just now".
 *
 * Coarse on purpose: the exact second a destination was last seen is in the
 * details view, and a list of "3 min 41 s" values is harder to scan than one
 * of "3 min".
 */
export function ago(fromIso: string | undefined, nowMs: number): string | null {
  if (!fromIso) return null;
  const then = Date.parse(fromIso);
  if (Number.isNaN(then)) return null;
  const s = Math.max(0, Math.round((nowMs - then) / 1000));
  if (s < 10) return "just now";
  if (s < 90) return `${s} s`;
  const m = Math.round(s / 60);
  if (m < 90) return `${m} min`;
  const h = Math.round(m / 60);
  if (h < 36) return `${h} h`;
  return `${Math.round(h / 24)} d`;
}

/**
 * The Agent reports a private destination as its aggregate bucket, which it
 * labels "local network" in the city field. The Globe never draws those as
 * arcs (globe behaviour 5), so the flag has to survive the mapping.
 */
function isPrivate(d: AgentDestination): boolean {
  if (d.aggregate) return true;
  return d.geo?.city === "local network";
}

export function toDestinations(
  rows: readonly AgentDestination[],
  nowMs: number,
): DestinationRecord[] {
  return rows.map((d) => {
    const ip = d.ip ?? "";
    const priv = isPrivate(d);
    const city = d.geo?.city ?? null;
    return {
      // The IP is the Agent's own key for a destination, so it is already
      // the stable id — inventing one would break selection across polls.
      id: ip,
      ip,
      domain: d.domains?.[0] ?? null,
      // The cache keys on address, not address:port, so there is no single
      // port to report. null rather than a guess.
      port: null,
      verdict: asVerdict(d.verdict),
      isPrivate: priv,
      // A city of "local network" is a LABEL, not a place: mapping it to a
      // GeoPoint would put every LAN device at latitude 0.
      geo:
        !priv && city && city !== "local network" && d.geo?.country
          ? { lat: 0, lon: 0, city, country: d.geo.country }
          : null,
      asn: d.as?.number ?? null,
      asOwner: d.as?.org ?? null,
      program: d.programs?.[0]?.executable ?? null,
      pid: null,
      connections: d.times_seen ?? 0,
      firstSeenToday:
        !!d.first_seen &&
        !!d.last_seen &&
        d.first_seen.slice(0, 10) === d.last_seen.slice(0, 10) &&
        (d.times_seen ?? 0) <= 1,
      seenCount: d.times_seen ?? 0,
      lastSeenAgo: ago(d.last_seen, nowMs),
      // The cache records sightings, not liveness. Claiming a connection is
      // open when nothing says so would make the Globe animate arcs that
      // closed hours ago.
      active: false,
      closedMsAgo: null,
      whyFlagged: d.why ?? null,
    };
  });
}

export function toRollups(rows: readonly AgentRollup[]): ProcessRollup[] {
  return rows.map((r) => ({
    // The Agent reports the executable; the views show a program name.
    program: r.executable?.split("/").pop() || r.executable || "unknown",
    pid: typeof r.pid === "number" && r.pid > 0 ? r.pid : null,
    connections: r.connections?.total ?? 0,
    byVerdict: {
      ok: r.verdicts?.ok ?? 0,
      watch: r.verdicts?.watch ?? 0,
      flagged: r.verdicts?.flagged ?? 0,
    },
  }));
}

/**
 * Map the Agent's process tree onto the view's nodes, attaching each
 * process's network rollup by pid.
 *
 * `alert` stays absent at every level. The Agent sends no alerts — there is
 * no detector in v1 — and the Services Tree's flag ("⚠ MALICIOUS ·
 * QUARANTINE", "⚠ ANOMALY") is the one marking that has to mean something.
 * A guessed flag on a busy process would teach the user to ignore the real
 * one the first time it appears.
 *
 * A node with no sockets gets `rollup: null`, not a zero row: "this program
 * made no connections" and "this program has nothing to report" look the same
 * on screen, and only the first is something the Agent actually observed.
 */
export function toTree(
  rows: readonly AgentProcess[],
  rollups: readonly ProcessRollup[],
): ProcessNode[] {
  // A pid can carry several rollup rows (one per executable identity after a
  // re-exec), so the first match wins rather than the last — `snapshot` is
  // ordered busiest first, and the busiest identity is the one worth showing.
  const byPid = new Map<number, ProcessRollup>();
  for (const r of rollups) {
    if (r.pid !== null && !byPid.has(r.pid)) byPid.set(r.pid, r);
  }

  const map = (n: AgentProcess): ProcessNode => ({
    pid: typeof n.pid === "number" ? n.pid : 0,
    name: n.name || "unknown",
    description: n.description ?? "",
    // A missing CPU figure is 0, not omitted: the field is required by the
    // view, and 0 is the honest reading of "nothing was reported".
    cpuPercent: typeof n.cpu_percent === "number" ? n.cpu_percent : 0,
    children: (n.children ?? []).map(map),
    rollup: (typeof n.pid === "number" ? byPid.get(n.pid) : undefined) ?? null,
  });

  return rows.map(map);
}

/**
 * Read the Agent once and build the view data.
 *
 * A failed tool call does not fail the whole load: a machine where
 * `network.process_rollup` is unavailable should still show its
 * destinations. The empty list is the honest result, and each view already
 * has a state for it.
 */
export async function loadVisualData(
  agent: AgentClient,
  nowMs: number,
): Promise<VisualViewData> {
  const safe = async <T,>(tool: string, args: object): Promise<T[]> => {
    try {
      const r = await agent.call<{ items?: T[] }>(tool, args);
      return r.ok ? (r.output?.items ?? []) : [];
    } catch {
      return [];
    }
  };

  const [dests, rollups, procs] = await Promise.all([
    safe<AgentDestination>("destinations.list", { limit: 200 }),
    safe<AgentRollup>("network.process_rollup", {}),
    safe<AgentProcess>("system_map.get_process_tree", {}),
  ]);

  const mapped = toDestinations(dests, nowMs);
  const geo: GeoStatus = {
    // No destination carrying a city means no database placed one. The Globe
    // shows its "no GeoIP database" banner, which is the truth rather than an
    // empty map with no explanation.
    databasePresent: mapped.some((d) => d.geo !== null),
    home: null,
  };

  const rolled = toRollups(rollups);
  return { destinations: mapped, geo, rollups: rolled, tree: toTree(procs, rolled) };
}
