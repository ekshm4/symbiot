// `01-frontend/03-user-layer/event-stream-view` behaviour 3 — "filter chips
// (NETWORK, CAMERA, MIC, COMMANDS, AGENT RUNS, SELF-AUDIT, …) and a search box
// translate into subscription conditions".
//
// The translation is here rather than in the view because it is the part that
// can be wrong without looking wrong: a condition the Agent silently matches
// nothing against gives an empty stream that reads exactly like a quiet
// machine. Conditions follow `rule-format.md` §3, which is what `tool-api.md`
// §3 says `events.subscribe`'s `where` is.

import type { Condition } from "../../contracts/types";

export interface FilterChip {
  id: string;
  /** The uppercase mono label, as the prototype shows it. */
  label: string;
  /** This chip on its own, as a rule-format §3 condition. */
  where: Condition;
}

/**
 * The chips the spec names. `event.category` and `device.type` come from
 * event-schema §2 and §3; nothing here invents a field.
 *
 * CAMERA and MIC are both `device` events, separated by `device.type` — a chip
 * matching `event.category: device` alone would put every USB stick under
 * CAMERA, which is the sort of quietly wrong filter this file exists to keep
 * out of the view.
 */
export const FILTER_CHIPS: readonly FilterChip[] = [
  {
    id: "network",
    label: "NETWORK",
    // DNS is a separate category in event-schema but the same thing to a user
    // watching what their machine talks to.
    where: { field: "event.category", op: "in", value: ["network", "dns"] },
  },
  {
    id: "camera",
    label: "CAMERA",
    where: {
      all: [
        { field: "event.category", op: "eq", value: "device" },
        { field: "device.type", op: "eq", value: "camera" },
      ],
    },
  },
  {
    id: "mic",
    label: "MIC",
    where: {
      all: [
        { field: "event.category", op: "eq", value: "device" },
        { field: "device.type", op: "eq", value: "microphone" },
      ],
    },
  },
  {
    id: "commands",
    label: "COMMANDS",
    where: { field: "event.category", op: "eq", value: "process" },
  },
  {
    id: "agent-runs",
    label: "AGENT RUNS",
    // `action` is the plan/step lifecycle category (event-schema §2).
    where: { field: "event.category", op: "eq", value: "action" },
  },
  {
    id: "self-audit",
    label: "SELF-AUDIT",
    where: { field: "event.category", op: "eq", value: "agent" },
  },
];

/** The fields a free-text search looks in. */
export const SEARCH_FIELDS: readonly string[] = [
  "process.name",
  "process.executable",
  "destination.domain",
  "destination.ip",
  "event.action",
];

/**
 * Behaviour 3. Chips are OR'd with each other (picking NETWORK and CAMERA
 * means "either"), and the search box is AND'd with them (picking NETWORK and
 * typing "chrome" means "network events mentioning chrome") — which is what
 * the chips-plus-box layout promises.
 *
 * `null` means no filter at all, which is what `events.subscribe` wants for
 * "everything" (`Condition | null` in tool-api.md §3). Returning an empty
 * `all: []` instead would be a condition the Agent has to evaluate, and
 * depending on its evaluator could match everything or nothing.
 */
export function toConditions(selectedChipIds: readonly string[], search: string): Condition {
  const chips = FILTER_CHIPS.filter((c) => selectedChipIds.includes(c.id));
  const query = search.trim();

  const parts: Condition[] = [];
  if (chips.length > 0) parts.push({ any: chips.map((c) => c.where) });
  if (query !== "") {
    parts.push({
      any: SEARCH_FIELDS.map((field) => ({
        field,
        op: "contains",
        value: query,
        // rule-format §3: "String comparisons are case-sensitive unless
        // `case_insensitive: true`". A search box that is case-sensitive by
        // accident finds nothing and looks like an empty machine.
        case_insensitive: true,
      })),
    });
  }

  if (parts.length === 0) return null;
  if (parts.length === 1) return parts[0];
  return { all: parts };
}
