// This section's views, exported rather than registered.
//
// `shell/views.ts` owns the registry and is owned by 01-ui-shell. Three
// sections are appending to it on separate branches, and a registry that they
// all edit is a guaranteed merge conflict. So this section exports a list and
// integration (`01-frontend/99`) registers it — which is also what
// `app-feature-interface.md` §2 means by a `FeatureModule`'s `views`.
//
// `createConnectionsViews` takes everything it renders, so the merge passes in
// the real `AgentDirectory`, the real `system.ping` and the real
// `pairing.list_clients` results. `connectionsViews` is the same list with
// nothing connected: it renders the honest "no projects yet" and "nothing is
// paired" states rather than fixture data, because a view showing invented
// machines in the shipped shell is indistinguishable from a broken one.
//
// NOT WIRED YET, and each is listed here so integration cannot miss it:
//   - `onProposeRevoke` must reach `ActionUI`'s plan → confirm → execute path
//     (`01-frontend/04`). Until it does, the revoke control is inert: the
//     proposal is emitted and nothing consumes it. It must NOT be shortcut to
//     a direct `pairing.revoke_client` call — that is the P2 confirm.
//   - `DirectoryStorage` must be backed by `agents.toml` through the Tauri
//     side. The memory implementation loses every project on restart, which
//     project-switcher behaviour 5 forbids.
//   - `ping` must be the Tauri bridge's `system.ping`, which measures the real
//     round trip. Anything measured in the webview also times the webview.

import { createElement } from "react";
import type { ViewDef } from "../../shell/views";
import { ConnectionHealthView } from "./health/ConnectionHealthView";
import { PairedDevices } from "./paired/PairedDevices";
import { ProjectSwitcher } from "./ProjectSwitcher";
import {
  createDirectory,
  createMemoryDirectoryStorage,
  type ConnectionsDirectory,
} from "./directory";
import type { PairedClient, PairedRole, RevokeProposal } from "./types";

export const CONNECTIONS_FEATURE_ID = "connections";

export interface ConnectionsViewData {
  directory: ConnectionsDirectory;
  /** One `system.ping`; resolves the round trip in ms, or null for a miss. */
  ping: (agentId: string) => Promise<number | null>;
  /** Render-time clock. The keepalive loop reads its own via `now`. */
  nowMs: number;
  /** Which Agent is this machine, so remote-only toasts stay remote-only. */
  localMachineId?: string | null;
  /** `pairing.list_clients` for the active Agent. */
  pairedClients: readonly PairedClient[];
  /** The role THIS App holds on the active Agent. */
  appRole: PairedRole;
  /** Handed to ActionUI. See the NOT WIRED note above. */
  onProposeRevoke: (proposal: RevokeProposal) => void;
}

export function createConnectionsViews(data: ConnectionsViewData): ViewDef[] {
  const activeId = data.directory.activeId();
  const activeMachine = data.directory.list().find((m) => m.id === activeId) ?? null;

  return [
    {
      id: "connections",
      title: "CONNECTIONS",
      area: "main",
      order: 10,
      section: "Network",
      // `requires` is deliberately NOT set. This is the screen a user opens
      // BECAUSE nothing is connected; hiding it when there is no Agent would
      // leave someone with a dead cockpit and nowhere to look.
      render: () =>
        createElement(
          "div",
          { style: { display: "grid", gap: "var(--sp-4)" } },
          createElement(ProjectSwitcher, {
            key: "switcher",
            directory: data.directory,
            editable: data.appRole === "owner",
          }),
          createElement(ConnectionHealthView, {
            key: "health",
            machines: data.directory.list(),
            ping: data.ping,
            nowMs: data.nowMs,
            localMachineId: data.localMachineId ?? null,
          }),
        ),
    },
    {
      id: "paired-devices",
      title: "PAIRED DEVICES",
      area: "settings",
      order: 20,
      section: "Network",
      render: () =>
        createElement(PairedDevices, {
          // With no active machine there is nothing to list clients for. The
          // view's own empty state says so, naming the placeholder, rather
          // than the screen rendering blank.
          agentId: activeId ?? "",
          machineName: activeMachine?.name ?? "no machine selected",
          clients: activeId === null ? [] : data.pairedClients,
          appRole: data.appRole,
          nowMs: data.nowMs,
          onProposeRevoke: data.onProposeRevoke,
        }),
    },
  ];
}

/**
 * Nothing connected. Every view shows its own empty state.
 *
 * `ping` rejects rather than resolving: with no bridge there is no connection,
 * and resolving with a number would put a latency on screen for a machine that
 * does not exist.
 */
export const EMPTY_CONNECTIONS_DATA: ConnectionsViewData = {
  directory: createDirectory({ storage: createMemoryDirectoryStorage(null) }),
  ping: () => Promise.reject(new Error("no Agent bridge wired yet")),
  nowMs: 0,
  localMachineId: null,
  pairedClients: [],
  appRole: "viewer",
  onProposeRevoke: () => {
    // Deliberately inert and deliberately loud if it ever runs in a real
    // build: an unwired revoke control must not look like it worked.
    throw new Error(
      "connections: onProposeRevoke is not wired to ActionUI (01-frontend/04)",
    );
  },
};

export const connectionsViews: ViewDef[] = createConnectionsViews(
  EMPTY_CONNECTIONS_DATA,
);
