// River — the events of the last few minutes, by lane.
//
// Ported from `design/prototype.js`'s `riverSvg`, with its invented `LANES`
// table replaced by the categories the Agent actually emitted: a lane exists
// here because events arrived on it, not because the design drew one. A
// machine with no DNS capture has no Names lane, rather than an empty lane
// implying the capture is working and quiet.
//
// Every dot is one event, placed at the time it happened. There is no
// animation loop and no synthetic flow: the design's dots drift because they
// are decoration, and these are data.

import type { SymbiotEvent } from "../../contracts/types";
import { summarize } from "../event-stream/summarize";
import type { Alert } from "../user-layer/types";

/** The window the river shows. Five minutes is the design's ~820px of travel. */
export const WINDOW_MS = 5 * 60_000;

/**
 * Lane order, and the names the design uses where it has one.
 *
 * Categories not listed sort after these, alphabetically — a capture module
 * added later gets a lane without anyone editing this.
 */
const KNOWN: ReadonlyArray<[category: string, label: string]> = [
  ["network", "Network"],
  ["dns", "Names"],
  ["process", "Processes"],
  ["file", "Files"],
  ["syscall", "Syscalls"],
  ["agent", "Self-audit"],
  ["action", "Agent runs"],
];

export interface RiverDot {
  id: string;
  /** 0 at the left edge of the window, 1 at now. */
  at: number;
  /** The alert this event is evidence for, when there is one. */
  alert?: { id: string; label: string; risk: string };
}

export interface RiverLane {
  id: string;
  label: string;
  /** Events in the window. */
  count: number;
  /** Per minute over the window. */
  perMin: number;
  /** The newest event's one-liner, as the stream would word it. */
  latest: string | null;
  dots: RiverDot[];
}

export interface RiverModel {
  lanes: RiverLane[];
  /** When the window ends, so a view can label the axis. */
  nowMs: number;
  windowMs: number;
  /** Events older than the window, dropped from the drawing. */
  older: number;
  /**
   * Alerts that could not be pinned, because the event they cite is not in
   * this window. Said out loud rather than dropped silently — a river with no
   * pin looks like a machine with no alerts.
   */
  unpinned: number;
}

function label(category: string): string {
  const k = KNOWN.find(([c]) => c === category);
  if (k) return k[1];
  return category.charAt(0).toUpperCase() + category.slice(1).replace(/_/g, " ");
}

function order(category: string): number {
  const i = KNOWN.findIndex(([c]) => c === category);
  return i === -1 ? KNOWN.length : i;
}

function timeOf(e: SymbiotEvent): number {
  return Date.parse(e["@timestamp"]);
}

/**
 * The lanes, from the events themselves.
 *
 * `alerts` pins an event that an alert cites as evidence. The pin is the
 * alert's, but the POSITION is the event's own timestamp — pinning at the
 * alert's creation time would put the mark after the thing it describes, by
 * however long the rule took to fire.
 */
export function riverModel(
  events: readonly SymbiotEvent[],
  alerts: readonly Alert[],
  nowMs: number,
  windowMs = WINDOW_MS,
): RiverModel {
  const from = nowMs - windowMs;

  // event id → the alert citing it. First alert wins; an event cited twice is
  // one dot, and the louder label is the one already sorted first by the inbox.
  const byEvent = new Map<string, Alert>();
  for (const a of alerts) {
    for (const id of a.evidence.event_ids ?? []) {
      if (!byEvent.has(id)) byEvent.set(id, a);
    }
  }

  const lanes = new Map<string, RiverLane>();
  let older = 0;
  const pinned = new Set<string>();

  for (const e of events) {
    const t = timeOf(e);
    if (!Number.isFinite(t)) continue;
    if (t < from) {
      older += 1;
      continue;
    }
    const cat = e.event.category;
    let lane = lanes.get(cat);
    if (!lane) {
      lane = { id: cat, label: label(cat), count: 0, perMin: 0, latest: null, dots: [] };
      lanes.set(cat, lane);
    }
    lane.count += 1;
    const alert = byEvent.get(e.event.id);
    if (alert) pinned.add(alert.alert.id);
    lane.dots.push({
      id: e.event.id,
      at: Math.min(1, Math.max(0, (t - from) / windowMs)),
      alert: alert
        ? {
            id: alert.alert.id,
            // P5: the Agent's own summary, rendered as text.
            label: alert.summary.what,
            risk: alert.alert.risk_label,
          }
        : undefined,
    });
  }

  for (const lane of lanes.values()) {
    lane.dots.sort((a, b) => a.at - b.at);
    lane.perMin = lane.count / (windowMs / 60_000);
    const newest = lane.dots[lane.dots.length - 1];
    const e = newest ? events.find((x) => x.event.id === newest.id) : undefined;
    lane.latest = e ? summarize(e) : null;
  }

  return {
    lanes: [...lanes.values()].sort(
      (a, b) => order(a.id) - order(b.id) || a.label.localeCompare(b.label),
    ),
    nowMs,
    windowMs,
    older,
    unpinned: alerts.filter((a) => !pinned.has(a.alert.id)).length,
  };
}

/** "4.2 /min", or "0 /min" — a rate the user can check against the lane's dots. */
export function rateLabel(perMin: number): string {
  return `${perMin >= 10 ? Math.round(perMin) : perMin.toFixed(1)} /min`;
}
