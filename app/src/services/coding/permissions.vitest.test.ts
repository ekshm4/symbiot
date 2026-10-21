import { describe, it, expect } from "vitest";
import { decide, modeCaveat, DEFAULT_RULES, MODES, type Mode } from "./permissions";

const MODE_IDS: Mode[] = ["ask", "acceptEdits", "acceptSandboxed"];

describe("Symbiot actions", () => {
  // This is the boundary. If any of these ever returns "allow", the App is
  // asking the Agent to do something the Agent will refuse anyway — but the
  // UI would have promised it, which is worse.
  it("never auto-allows, in any mode, with any rules", () => {
    const loosest = { allow: ["response.block_ip", "profile.set", "capture.pause"], deny: [] };
    for (const mode of MODE_IDS) {
      for (const tool of ["response.block_ip", "profile.set", "capture.pause", "devices.revoke"]) {
        const d = decide({ kind: "symbiot", tool }, mode, loosest);
        expect(d.verdict).toBe("ask");
        expect(d.rule).toBe("symbiot");
      }
    }
  });

  it("says no setting can make it automatic", () => {
    const d = decide({ kind: "symbiot", tool: "response.block_ip" }, "acceptSandboxed");
    expect(d.reason).toContain("No setting can make that automatic");
  });
});

describe("commands", () => {
  it("refuses the deny list whatever the mode", () => {
    for (const mode of MODE_IDS) {
      const d = decide({ kind: "command", command: "git push origin main", sandboxed: true }, mode);
      expect(d.verdict).toBe("deny");
      expect(d.rule).toBe("deny-list");
    }
  });

  it("matches deny rules at a word boundary, not as a prefix", () => {
    // "git pushover" is not "git push".
    const d = decide({ kind: "command", command: "git pushover", sandboxed: true }, "acceptSandboxed");
    expect(d.verdict).toBe("allow");
  });

  it("catches a denied command chained after a separator", () => {
    const d = decide({ kind: "command", command: "sudo;rm", sandboxed: true }, "acceptSandboxed");
    expect(d.verdict).toBe("deny");
  });

  it("always asks for anything on the host, even in the loosest mode", () => {
    const d = decide({ kind: "command", command: "ls", sandboxed: false }, "acceptSandboxed", {
      allow: ["ls"],
      deny: [],
    });
    expect(d.verdict).toBe("ask");
    expect(d.rule).toBe("host");
  });

  it("allows an allow-listed sandboxed command even in ask mode", () => {
    const d = decide({ kind: "command", command: "git status", sandboxed: true }, "ask", {
      allow: ["git status"],
      deny: [],
    });
    expect(d.verdict).toBe("allow");
    expect(d.rule).toBe("allow-list");
  });

  it("lets deny beat allow when a rule is on both lists", () => {
    const d = decide({ kind: "command", command: "sudo ls", sandboxed: true }, "acceptSandboxed", {
      allow: ["sudo"],
      deny: ["sudo"],
    });
    expect(d.verdict).toBe("deny");
  });

  it("asks in ask and acceptEdits, allows in acceptSandboxed", () => {
    const cmd = { kind: "command" as const, command: "cargo build", sandboxed: true };
    expect(decide(cmd, "ask").verdict).toBe("ask");
    expect(decide(cmd, "acceptEdits").verdict).toBe("ask");
    expect(decide(cmd, "acceptSandboxed").verdict).toBe("allow");
  });

  it("is case-insensitive about the deny list", () => {
    const d = decide({ kind: "command", command: "SUDO rm", sandboxed: true }, "acceptSandboxed");
    expect(d.verdict).toBe("deny");
  });
});

describe("edits", () => {
  it("asks in ask mode and applies above it", () => {
    const e = { kind: "edit" as const, paths: ["src/a.rs"] };
    expect(decide(e, "ask").verdict).toBe("ask");
    expect(decide(e, "acceptEdits").verdict).toBe("allow");
    expect(decide(e, "acceptSandboxed").verdict).toBe("allow");
  });

  it("promises a checkpoint when it applies without asking", () => {
    expect(decide({ kind: "edit", paths: ["a"] }, "acceptEdits").reason).toContain("checkpoint");
  });
});

describe("presentation", () => {
  it("names every mode it offers", () => {
    expect(MODES.map((m) => m.id)).toEqual(MODE_IDS);
    for (const m of MODES) expect(m.note.length).toBeGreaterThan(20);
  });

  it("says what no mode covers, in every mode", () => {
    for (const mode of MODE_IDS) {
      expect(modeCaveat(mode)).toContain("always go through a plan you confirm");
    }
  });

  it("mentions the host in the looser modes", () => {
    expect(modeCaveat("acceptSandboxed")).toContain("host");
    expect(modeCaveat("acceptEdits")).toContain("host");
  });

  it("ships no allow rules by default", () => {
    expect(DEFAULT_RULES.allow).toEqual([]);
    expect(DEFAULT_RULES.deny).toContain("sudo");
  });
});
