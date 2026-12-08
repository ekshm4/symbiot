// The section's exported view list.
//
// `tech.md` names no test for this, but integration (`01-frontend/99`) mounts
// what this file exports, and the unconnected list is what ships until the
// bridge is wired. So the two things that would waste a reviewer's afternoon
// are asserted: that the list is well formed, and that an unconnected view
// renders its honest empty state rather than invented machines.

import { describe, it, expect, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import {
  connectionsViews,
  createConnectionsViews,
  EMPTY_CONNECTIONS_DATA,
  CONNECTIONS_FEATURE_ID,
} from "./views";
import { createDirectory, createMemoryDirectoryStorage } from "./directory";
import { CLIENTS, DIRECTORY_FILE } from "./fixtures";

describe("connections views", () => {
  it("exports both screens with ids the registry can take", () => {
    expect(CONNECTIONS_FEATURE_ID).toBe("connections");
    expect(connectionsViews.map((v) => v.id)).toEqual(["connections", "paired-devices"]);
    for (const v of connectionsViews) {
      expect(v.title).not.toBe("");
      expect(typeof v.render).toBe("function");
      // `requires` is deliberately unset: this is the screen a user opens
      // BECAUSE nothing is connected. A hidden tab would leave them with a
      // dead cockpit and nowhere to look.
      expect(v.requires).toBeUndefined();
    }
  });

  it("renders empty states, not fixture data, while nothing is connected", () => {
    const view = connectionsViews.find((v) => v.id === "connections");
    render(<>{view?.render()}</>);

    expect(screen.getByText("No projects yet")).toBeInTheDocument();
    expect(screen.getByText("No machines paired yet")).toBeInTheDocument();
    // A view that shipped with the fixtures baked in would look like a working
    // cockpit pointed at machines that do not exist.
    expect(screen.queryByText("raspberry pi")).toBeNull();
  });

  it("names no machine on the paired screen when none is selected", () => {
    const view = connectionsViews.find((v) => v.id === "paired-devices");
    render(<>{view?.render()}</>);

    expect(screen.getByText("Nothing is paired with no machine selected")).toBeInTheDocument();
    expect(screen.queryByText("ek-phone")).toBeNull();
  });

  it("refuses to pretend an unwired revoke worked", () => {
    // If this ever stops throwing, a revoke control in a real build would emit
    // a proposal into nothing and look like it succeeded.
    expect(() =>
      EMPTY_CONNECTIONS_DATA.onProposeRevoke({
        agentId: "a", clientId: "c", tool: "pairing.revoke_client",
        args: { client_id: "c" }, text: "x", isSelf: false,
      }),
    ).toThrow(/not wired to ActionUI/);
  });

  it("passes real data through when integration supplies it", () => {
    const directory = createDirectory({
      storage: createMemoryDirectoryStorage({ ...DIRECTORY_FILE,
                                              selection: { kind: "machine", id: "pi-1" } }),
    });
    const views = createConnectionsViews({
      ...EMPTY_CONNECTIONS_DATA,
      directory,
      pairedClients: CLIENTS,
      appRole: "owner",
      onProposeRevoke: vi.fn(),
      nowMs: Date.parse("2026-10-08T12:00:00.000Z"),
    });

    render(<>{views.find((v) => v.id === "paired-devices")?.render()}</>);
    expect(screen.getByText("ek-phone")).toBeInTheDocument();
    expect(screen.queryByText(/Nothing is paired/)).toBeNull();
  });
});
