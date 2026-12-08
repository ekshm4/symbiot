// Fixtures for this section's tests.
//
// They live in one file so no test invents its own "raspberry pi" with
// slightly different fields — a divergence like that is how two tests can both
// pass while disagreeing about what the Agent sends.
//
// `HOSTILE_NAME` is here for P5: machine names, hostnames and fingerprints come
// from remote peers. Every view that renders one is tested with this value, and
// the test asserts it stays TEXT. If it ever becomes markup, the Agent on the
// other end of a connection can draw whatever it likes in this App's window.

import type { DirectoryFile } from "./directory";
import type { Machine, PairedClient, Project } from "./types";

/** A name that is valid as a hostname-ish string and hostile as HTML. */
export const HOSTILE_NAME = '<img src=x onerror="alert(1)">pwn';

export const PROJECTS: Project[] = [
  { id: "p-local", name: "this machine", unit: "nodes" },
  { id: "p-pi", name: "raspberry pi", unit: "nodes" },
  { id: "p-vps", name: "4 VPS", unit: "orchestrated" },
];

export function mkMachine(over: Partial<Machine> & { id: string }): Machine {
  return {
    name: over.id,
    role: "owner",
    state: "connected",
    projectId: "p-local",
    ...over,
  };
}

/**
 * Three projects: one with a single machine, one with three, one orchestrated.
 * The single-machine project matters — it is the case that must NOT aggregate.
 */
export const MACHINES: Machine[] = [
  mkMachine({ id: "local", name: "this machine", projectId: "p-local" }),
  mkMachine({ id: "pi-1", name: "pi-1", projectId: "p-pi" }),
  mkMachine({ id: "pi-2", name: "pi-2", projectId: "p-pi", state: "offline" }),
  mkMachine({ id: "pi-3", name: "pi-3", projectId: "p-pi", state: "connecting" }),
  mkMachine({ id: "vps-a", name: "vps-a", projectId: "p-vps" }),
  mkMachine({ id: "vps-b", name: "vps-b", projectId: "p-vps" }),
];

export const DIRECTORY_FILE: DirectoryFile = {
  projects: PROJECTS,
  machines: MACHINES,
  selection: null,
};

// ---------------------------------------------------------------- paired clients

export function mkClient(over: Partial<PairedClient> & { id: string }): PairedClient {
  return {
    name: over.id,
    role: "owner",
    fingerprint: "a1b2c3d4e5f60718",
    pairedAt: "2026-07-01T09:30:00.000Z",
    lastSeenAt: "2026-10-07T18:05:00.000Z",
    isThisApp: false,
    ...over,
  };
}

/** `now` for the paired-devices tests: 2026-10-08T12:00:00Z. */
export const NOW_MS = Date.parse("2026-10-08T12:00:00.000Z");

export const CLIENTS: PairedClient[] = [
  mkClient({
    id: "c-this",
    name: "ek-laptop (this App)",
    fingerprint: "deadbeefcafe0001",
    isThisApp: true,
  }),
  mkClient({ id: "c-phone", name: "ek-phone", role: "viewer",
             fingerprint: "0f1e2d3c4b5a6978" }),
  // Last seen 2026-05-01: 160 days before NOW_MS, so behaviour 6's hint fires.
  mkClient({ id: "c-old", name: "old-tablet",
             lastSeenAt: "2026-05-01T08:00:00.000Z" }),
];
