// The fleet: more than one machine, one of them on screen.
//
// These are about the three ways a fleet view can lie — showing one machine's
// data under another's name, keeping a machine connected after you removed
// it, and claiming nothing leaves this machine while it reads another one.

import { describe, expect, it, vi } from "vitest";
import { Fleet, BACKGROUND_MS, FOREGROUND_MS } from "./fleet";
import { machineSub, hasRemote, type Machine } from "./machines";
import { privacyLabel } from "./App";

const LOCAL: Machine = { id: "local", name: "this machine", reach: "local" };
const VPS: Machine = {
  id: "vps", name: "vps", reach: "tunnel", socket: "/tmp/vps.sock",
};

/** A runtime stub with the surface the Fleet touches. */
function stubRuntime() {
  return {
    snapshot: { connection: "connected" as const },
    aiActionsAllowed: true,
    machineName: "",
    started: false,
    stopped: false,
    pollMs: 0,
    setPollInterval(ms: number) { this.pollMs = ms; },
    start() { this.started = true; },
    stop() { this.stopped = true; },
  };
}

function fleetOf(machines: Machine[]) {
  const made = new Map<string, ReturnType<typeof stubRuntime>>();
  const fleet = new Fleet((m) => {
    const r = stubRuntime();
    made.set(m.id, r);
    return r as never;
  }, true);
  for (const m of machines) {
    // `add` persists; the storage call is a no-op outside Tauri.
    void fleet.add(m).catch(() => {});
  }
  return { fleet, made };
}

describe("the fleet", () => {
  it("keeps every machine running, and only reads the active one often", async () => {
    // A machine you switched away from must still be right when you come
    // back to it — its alert badge is on screen the whole time.
    const { fleet, made } = fleetOf([LOCAL, VPS]);
    fleet.setActive("vps");
    expect(made.get("vps")!.pollMs).toBe(FOREGROUND_MS);
    expect(made.get("local")!.pollMs).toBe(BACKGROUND_MS);
    expect(made.get("local")!.stopped).toBe(false);
  });

  it("switching repoints which runtime the screens read", () => {
    const { fleet, made } = fleetOf([LOCAL, VPS]);
    expect(fleet.active()).toBe(made.get("local"));
    fleet.setActive("vps");
    expect(fleet.activeId()).toBe("vps");
    expect(fleet.active()).toBe(made.get("vps"));
  });

  it("removing a machine stops it, rather than forgetting it", async () => {
    // Forgetting would leave the far Agent producing batches for a window
    // that stopped listening, and holding one of its twenty connections.
    const { fleet, made } = fleetOf([LOCAL, VPS]);
    await fleet.remove("vps");
    expect(made.get("vps")!.stopped).toBe(true);
    expect(fleet.list().map((m) => m.id)).toEqual(["local"]);
  });

  it("will not remove the machine the window is running on", async () => {
    const { fleet } = fleetOf([LOCAL]);
    await expect(fleet.remove("local")).rejects.toThrow(/cannot be removed/);
  });

  it("refuses a tunnelled machine with no socket path", async () => {
    // Without a path the connection falls back to the local search, and the
    // new machine quietly shows this machine's data.
    const { fleet } = fleetOf([LOCAL]);
    await expect(
      fleet.add({ id: "x", name: "x", reach: "tunnel" }),
    ).rejects.toThrow(/socket path/);
  });

  it("does not send AI actions to a tunnelled machine unless asked", async () => {
    // Off by default (P12). Over a tunnel the far Agent cannot enforce this
    // itself, so the App declining is all there is.
    const { fleet, made } = fleetOf([LOCAL, VPS]);
    expect(made.get("vps")!.aiActionsAllowed).toBe(false);
    expect(made.get("local")!.aiActionsAllowed).toBe(true);
    await fleet.setAiActions("vps", true);
    expect(made.get("vps")!.aiActionsAllowed).toBe(true);
  });
});

describe("what the switcher says", () => {
  it("names the reach, not just the state", () => {
    // "connected" means something different for a tunnel: the far Agent
    // granted owner rights to an SSH login and could not have limited them.
    expect(machineSub(VPS, "connected")).toBe("over an SSH tunnel · owner rights");
    expect(machineSub(LOCAL, "connected")).toBe("this machine");
    expect(machineSub(VPS, "offline")).toContain("offline");
  });

  it("knows when anything is off this machine", () => {
    expect(hasRemote([LOCAL])).toBe(false);
    expect(hasRemote([LOCAL, VPS])).toBe(true);
  });
});

describe("the privacy claim", () => {
  const off = { assistant: { enabled: false, endpointId: "" }, endpoints: [] };

  it("says nothing leaves this machine only when that is true", () => {
    expect(privacyLabel(off)).toBe("127.0.0.1 only · nothing leaves this machine");
    expect(privacyLabel(off, { list: () => [LOCAL] })).toBe(
      "127.0.0.1 only · nothing leaves this machine",
    );
  });

  it("drops the claim, and names the machine, while reading another one", () => {
    const label = privacyLabel(off, { list: () => [LOCAL, VPS] });
    expect(label).not.toContain("nothing leaves this machine");
    expect(label).toContain("vps");
  });

  it("names a hosted model and a remote machine together", () => {
    const on = {
      assistant: { enabled: true, endpointId: "a" },
      endpoints: [{ id: "a", name: "Anthropic" }],
    };
    const label = privacyLabel(on, { list: () => [LOCAL, VPS] });
    expect(label).toContain("Anthropic");
    expect(label).toContain("vps");
  });
});

describe("the AI guard", () => {
  it("refuses with the Agent's own code, so phase 2 changes nothing on screen", async () => {
    const { AppRuntime } = await import("./runtime");
    const runtime = new AppRuntime(async () => null, false);
    runtime.aiActionsAllowed = false;
    runtime.machineName = "vps";
    // Connected enough to reach the guard.
    (runtime as never as { connection: unknown }).connection = { rpc: vi.fn() };
    runtime.snapshot = { ...runtime.snapshot, connection: "connected" };
    await expect(
      runtime.rpc("tools.call", { tool: "response.block_ip", actor: "operator" }),
    ).rejects.toMatchObject({ code: "REMOTE_NOT_ALLOWED" });
    // And a human action still goes through.
    await expect(
      runtime.rpc("tools.call", { tool: "response.block_ip", actor: "human:ek" }),
    ).resolves.toBeUndefined();
  });
});
