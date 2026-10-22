// The sentence a person acts on when a machine will not answer.
//
// It gets its own test because the old version was a single unconditional
// string — "No Agent socket is reachable. Start symbiotd, then retry." — and
// it was WRONG in the case that happened: the Agent was running, the App was
// pointed at a different machine whose socket was gone, and the advice sent
// the person after a daemon that was already up.

import { describe, expect, it } from "vitest";
import { unreachable } from "./agentClient";

describe("why a machine could not be reached", () => {
  it("names the machine and its socket, and does not say to start symbiotd", () => {
    const m = unreachable(
      { machine: "vps", socket: "/tmp/sym-b/symbiotd.sock" },
      new Error("No such file or directory (os error 2)"),
    );
    expect(m).toContain("vps");
    expect(m).toContain("/tmp/sym-b/symbiotd.sock");
    expect(m).toContain("os error 2");
    // The actual fix for this case is the machine selector, not the daemon.
    expect(m).toContain("Settings");
    expect(m).not.toContain("Start symbiotd");
  });

  it("names the socket for this machine when one was given", () => {
    const m = unreachable({ machine: "local", socket: "/run/symbiot/symbiotd.sock" }, null);
    expect(m).toContain("/run/symbiot/symbiotd.sock");
    expect(m).toContain("Start symbiotd");
  });

  it("falls back to the plain sentence only when there is nothing to name", () => {
    expect(unreachable({}, null)).toBe(
      "No Agent socket is reachable. Start symbiotd, then retry.",
    );
  });

  it("carries the underlying reason through", () => {
    expect(unreachable({}, new Error("Connection refused"))).toContain("Connection refused");
  });
});
