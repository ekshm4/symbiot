// details-view behaviour 4 — process lineage as a chain.

import type { SymbiotEvent } from "../../../contracts/types";

export interface LineageStep {
  name: string;
  /** Only the self and parent pids are in the event; the rest are unknown. */
  pid?: number;
}

export const LINEAGE_SEPARATOR = " → ";

/**
 * Behaviour 4: "systemd → cron → .sysupd with pids in Pro".
 *
 * `process.lineage` (event-schema §3) is "names root→self, max 16" — names
 * ONLY. The event carries pids for the process itself (`process.pid`) and its
 * parent (`process.parent.pid` / `process.ppid`), and for nothing further up.
 *
 * So pids are attached to the last two steps and left off the rest, rather
 * than invented. A chain that showed a plausible pid for `systemd` would be
 * the details view lying in the one place the product promises it does not
 * (P7: "engineers must be able to verify everything").
 */
export function lineageOf(event: SymbiotEvent): LineageStep[] {
  const process = event.process as
    | (NonNullable<SymbiotEvent["process"]> & {
        lineage?: string[];
        parent?: { pid?: number; name?: string };
      })
    | undefined;
  if (process === undefined) return [];

  const names = process.lineage;
  const selfName = process.name;
  const parentPid = process.parent?.pid ?? process.ppid;

  if (names === undefined || names.length === 0) {
    // No lineage captured: the most that can honestly be shown is parent→self.
    const steps: LineageStep[] = [];
    const parentName = process.parent?.name;
    if (parentName !== undefined) steps.push({ name: parentName, pid: parentPid });
    if (selfName !== undefined) steps.push({ name: selfName, pid: process.pid });
    return steps;
  }

  return names.map((name, i) => {
    if (i === names.length - 1) return { name, pid: process.pid };
    if (i === names.length - 2) return { name, pid: parentPid };
    return { name };
  });
}

/** The chain as one string. Simple view drops the pids (behaviour 4). */
export function formatLineage(steps: readonly LineageStep[], pids: boolean): string {
  return steps
    .map((s) => (pids && s.pid !== undefined ? `${s.name} (${s.pid})` : s.name))
    .join(LINEAGE_SEPARATOR);
}
