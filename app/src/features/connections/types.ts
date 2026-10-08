// Types for `01-frontend/02-connections-ui` that `app/src/contracts/types.ts`
// does not carry yet.
//
// `app-feature-interface.md` §3 says the contract types are GENERATED into
// `app/src/contracts/types.ts`. That file already holds `AgentRef` and
// `AgentDirectory`, so this section imports those rather than restating them —
// two copies of one contract type is how the App ends up accepting a shape the
// Agent can no longer produce. What lives here is only what the contracts do
// not describe: the project grouping (`agents.toml`, project-switcher
// behaviour 4), the health bookkeeping (connection-health) and the paired
// client record (auth-and-pairing, surfaced by `pairing.list_clients`).
//
// Every string field below that is marked REMOTE arrives from a peer machine.
// P5 says data is never instructions: these are rendered as text, never as
// markup, never as a URL, never joined into a command the user is told to run.

import type { AgentRef } from "../../contracts/types";

// ---------------------------------------------------------------- project-switcher

/**
 * The unit a project counts itself in. `SECTION.md` shows all three of
 * "this machine · 6 nodes", "raspberry pi · 3 nodes" and
 * "4 VPS · orchestrated", so the summary noun is NOT derivable from the member
 * count — a three-machine project reads "3 nodes" in one example and a
 * four-machine one reads "orchestrated" in another. It is therefore a stored
 * property of the project, written when the project is created, rather than
 * something the UI guesses. Guessing it would mean the switcher silently
 * renames a user's project the moment they add a machine to it.
 */
export type ProjectUnit = "nodes" | "machines" | "orchestrated";

export interface Project {
  id: string;
  /** REMOTE-ish: the user types this, but it is stored and re-read as data. */
  name: string;
  unit: ProjectUnit;
}

/**
 * A machine in the switcher: an `AgentRef` plus the project it belongs to.
 *
 * `AgentRef` already has an optional `project` field. It is a free-text name
 * there, and project-switcher behaviour 4 needs projects that can be RENAMED
 * without every machine's record having to be rewritten, so membership is
 * keyed by project id here and `AgentRef.project` is treated as the display
 * name only.
 */
export interface Machine extends AgentRef {
  projectId: string;
}

/**
 * What the whole App is pointed at (behaviour 2).
 *
 * A project with several machines selects `kind: "project"`, which is
 * aggregated mode; a single machine selects `kind: "machine"`. The two are one
 * union rather than two nullable fields because "a machine is active AND a
 * project is aggregated" is not a state this App has, and a pair of optional
 * fields is an invitation to construct it.
 */
export type Selection =
  | { kind: "machine"; id: string }
  | { kind: "project"; id: string };

/** One row of an aggregated list: the item, tagged with where it came from. */
export interface Tagged<T> {
  machineId: string;
  /** REMOTE: the machine's display name, for the tag beside the row. */
  machineName: string;
  item: T;
}

/**
 * Behaviour 3: "Plans always target exactly one Agent; in aggregated mode,
 * action buttons ask which machine if ambiguous."
 *
 * The resolution is returned as data rather than decided inside a click
 * handler so that a test can prove the ambiguous case is actually asked about.
 * A handler that silently picks the first machine would pass any render test.
 */
export type ActionTarget =
  | { resolved: true; machineId: string }
  | { resolved: false; choices: readonly Machine[] };

// ---------------------------------------------------------------- connection-health

/** connection-health behaviour 1 and 3. */
export type LinkState = "online" | "reconnecting" | "offline";

/** One round-trip measurement from `system.ping`. */
export interface RttSample {
  atMs: number;
  rttMs: number;
}

/**
 * Everything the health views need about one connection.
 *
 * `lastUpdateMs` is separate from `lastPingMs` on purpose. Behaviour 3 asks
 * the overlay to show "the last-updated time", which is the age of the DATA on
 * screen, not the age of the last successful keepalive. Conflating them would
 * let a view claim data is one second old because a ping succeeded one second
 * before the link dropped.
 */
export interface AgentHealth {
  agentId: string;
  state: LinkState;
  /** Consecutive missed pings; 3 means offline (behaviour 1). */
  missed: number;
  /** Reconnect attempt number, for the backoff schedule (behaviour 2). */
  attempt: number;
  /** When the last successful ping came back, or null if never. */
  lastPingMs: number | null;
  /** When the data this Agent's views are showing was last refreshed. */
  lastUpdateMs: number | null;
  /** Measurements kept long enough to compute a one-minute p50. */
  samples: readonly RttSample[];
}

// ---------------------------------------------------------------- paired-devices-ui

export type PairedRole = "owner" | "viewer";

/**
 * One row of `pairing.list_clients` (auth-and-pairing).
 *
 * `name` and `fingerprint` are REMOTE. The fingerprint is rendered through
 * `paired/fingerprint.ts` and the name as plain text; neither is ever placed
 * into the `symbiot pair` command string shown by behaviour 4, because that is
 * a command a user is being told to paste into a root shell.
 */
export interface PairedClient {
  id: string;
  /** REMOTE: the peer's self-reported display name. */
  name: string;
  role: PairedRole;
  /** REMOTE: hex, unseparated. Grouped for reading, never reformatted as data. */
  fingerprint: string;
  /** ISO-8601, when the pairing was created. */
  pairedAt: string;
  /** ISO-8601, when this client last connected, or null if never since. */
  lastSeenAt: string | null;
  /**
   * True for the pairing THIS App is using. Revoking it locks the user out of
   * the machine they are on (behaviour 3), which is why it is a field and not
   * something the view infers from a name match.
   */
  isThisApp: boolean;
}

/**
 * What the view emits instead of executing a revoke itself.
 *
 * `pairing.revoke_client` is destructive (P2) and behaviour 2 routes it
 * through `ActionUI`, which is `01-frontend/04`'s scope and does not exist
 * yet. This section renders the control and hands the proposal out; it never
 * calls the Agent. `text` travels with the proposal so the sentence the user
 * confirms is the sentence the spec wrote, not one ActionUI invents.
 */
export interface RevokeProposal {
  agentId: string;
  clientId: string;
  tool: "pairing.revoke_client";
  args: { client_id: string };
  /** The exact plain-language sentence from behaviour 2. */
  text: string;
  /** True when this proposal would lock this App out (behaviour 3). */
  isSelf: boolean;
}
