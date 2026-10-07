// `01-frontend/03-user-layer/risk-levels`, behaviours 1, 2 and 4 — the rules,
// kept out of the components because the mapping is the part that must not
// drift from alert-schema.

import type { Alert, RiskLabel } from "../types";

export const RISK_LEVELS: readonly RiskLabel[] = ["ACT NOW", "WATCH", "FYI"];

/**
 * Behaviour 1: "severity maps to labels exactly as alert-schema": 1→FYI,
 * 2-3→WATCH, 4-5→ACT NOW.
 *
 * It THROWS outside 1-5 rather than clamping. `alert.severity` is an int 1-5
 * in the contract, so an 0 or a 6 means the App and the Agent disagree about
 * the schema; clamping a 6 to ACT NOW would hide that, and clamping a 0 to FYI
 * would quietly file a broken alert under "nothing to do".
 */
export function riskLevel(severity: number): RiskLabel {
  if (!Number.isInteger(severity) || severity < 1 || severity > 5) {
    throw new RangeError(
      `alert.severity must be an integer 1-5 (alert-schema §1), got ${severity}`,
    );
  }
  if (severity === 1) return "FYI";
  if (severity <= 3) return "WATCH";
  return "ACT NOW";
}

export type RiskCounts = Record<RiskLabel, number>;

export const ZERO_COUNTS: RiskCounts = { "ACT NOW": 0, WATCH: 0, FYI: 0 };

/**
 * Behaviour 2's input. Only `open` alerts count: the behaviour says "no open
 * WATCH/ACT NOW" for "All clear", so an acknowledged or resolved alert must
 * not keep the machine looking unwell.
 */
export function openAlerts(alerts: readonly Alert[]): Alert[] {
  return alerts.filter((a) => a.alert.status === "open");
}

/**
 * Behaviour 4: "counts update live". This is a plain fold so that staying
 * current is the caller's single responsibility — recompute on every change
 * rather than maintaining a counter that can fall behind the list.
 *
 * The severity is re-derived rather than trusting `alert.risk_label`: the
 * label is a derived field, and if a producer ever sends one that disagrees
 * with its severity, the number the user acts on should follow the severity.
 */
export function countsByRisk(alerts: readonly Alert[]): RiskCounts {
  const counts: RiskCounts = { ...ZERO_COUNTS };
  for (const a of alerts) counts[riskLevel(a.alert.severity)] += 1;
  return counts;
}

/**
 * Behaviour 2: "All clear" / "<n> things to watch" / "<n> need you now".
 *
 * Two things the behaviour does not state and this decides:
 *
 * 1. With both WATCH and ACT NOW open, ACT NOW wins. A line reading "3 things
 *    to watch" while something needs a decision now would be the single worst
 *    sentence this App could show.
 * 2. At n = 1 the spec's wording is ungrammatical ("1 things to watch"), so
 *    the singular is used. The plural wording is left exactly as specced.
 */
export function overallLine(counts: RiskCounts): string {
  const now = counts["ACT NOW"];
  if (now > 0) return now === 1 ? "1 needs you now" : `${now} need you now`;
  const watch = counts.WATCH;
  if (watch > 0) return watch === 1 ? "1 thing to watch" : `${watch} things to watch`;
  return "All clear";
}
