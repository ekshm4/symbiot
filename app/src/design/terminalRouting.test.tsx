// The terminal's one input, as the person meets it.
//
// The routing module is tested on its own; this is about the wiring: that the
// chip says where the line is going before Enter, that there is no mode to
// put the terminal into any more, and that English with no model configured
// runs nothing and says why.

import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup } from "@testing-library/react";
import { terminalModel } from "./terminalModel";
import { NO_MODEL } from "./routing";

afterEach(cleanup);

/** The slice of `Host` the terminal model reads. */
function host(termQ: string, over: Record<string, unknown> = {}) {
  return {
    state: {
      termQ,
      termAi: [],
      termNative: { session: { alive: true, ready: true }, error: "" },
      settings: { assistant: { model: "llama3.1", enabled: true } },
      snapshot: {
        connection: "connected",
        status: { active_profile: "routine-maintenance" },
        terminal: { state: "ready", value: { items: [], uid: 1000, cwd: "/home/ek", shell: "bash" } },
      },
      ...over,
    },
    terminal: undefined,
    runCommand: vi.fn(),
    setState: vi.fn(),
    go: vi.fn(),
    propose: vi.fn(),
    routingWorld: () => ({ commands: new Set(["git", "ls"]), aliases: new Set<string>() }),
  } as never;
}

describe("the routing chip", () => {
  it("says → shell for a command", () => {
    const m = terminalModel(host("git status"));
    expect(m.routeHint).toBe("→ shell");
    expect(m.isAi).toBe(false);
  });

  it("says → AI for plain English", () => {
    const m = terminalModel(host("why did the build fail"));
    expect(m.routeHint).toBe("→ AI");
    expect(m.isAi).toBe(true);
  });

  it("says nothing on an empty line, where there is no decision yet", () => {
    expect(terminalModel(host("")).routeHint).toBe("");
    expect(terminalModel(host("   ")).routeHint).toBe("");
  });

  it("marks a forced line, so an override is visibly an override", () => {
    expect(terminalModel(host("!make me a sandwich")).routeForced).toBe(true);
    expect(terminalModel(host("#git status")).routeForced).toBe(true);
    expect(terminalModel(host("git status")).routeForced).toBe(false);
  });
});

describe("the composer", () => {
  it("invites both kinds of input", () => {
    // The spec's own placeholder. The old one said "Type a command…" in one
    // mode and "Ask anything…" in the other, which is the mode this screen
    // no longer has.
    expect(terminalModel(host("")).placeholder).toBe(
      "run a command — or just say what you want",
    );
  });

  it("teaches the override that matches where the line is going", () => {
    expect(terminalModel(host("git status")).help).toContain("# asks the AI");
    expect(terminalModel(host("why did it fail")).help).toContain("! runs it as a command");
  });

  it("has no mode to switch", () => {
    // `setMode` is gone: there is one input, and the classifier decides.
    expect((terminalModel(host("")) as Record<string, unknown>).setMode).toBeUndefined();
  });
});

describe("the blocked states still read as themselves", () => {
  it("an offline Agent blocks commands and says so", () => {
    const m = terminalModel(host("git status", {
      snapshot: {
        connection: "offline",
        terminal: { state: "ready", value: { items: [], uid: 1000 } },
      },
    }));
    expect(m.notice).toContain("Connect to the Agent");
  });

  it("a root Agent refuses, with the reason", () => {
    const m = terminalModel(host("git status", {
      snapshot: {
        connection: "connected",
        status: { active_profile: "routine-maintenance" },
        terminal: { state: "ready", value: { items: [], uid: 0 } },
      },
    }));
    expect(m.notice).toContain("runs as root");
  });
});

describe("no model", () => {
  it("has a sentence that names the setting and the way round it", () => {
    // Behaviour 4: English with no model runs NOTHING. The way out is the
    // override, and it is in the sentence.
    expect(NO_MODEL).toContain("Settings → AI models");
    expect(NO_MODEL).toContain("start the line with !");
  });
});

describe("the workspace turns a question into a task", () => {
  it("offers to open the folder the terminal is in", () => {
    // One button rather than a file dialog: the terminal already knows where
    // it is. Explicit rather than automatic, because opening a workspace is
    // what decides where an agent may write.
    const m = terminalModel(host("", {
      termNative: { session: { alive: true, ready: true, cwd: "/home/ek/project" }, error: "" },
    }));
    expect(m.workspace).toBeNull();
    expect(m.workspaceCwd).toBe("/home/ek/project");
  });

  it("carries the sandbox warning on the workspace rather than hiding it", () => {
    // Said when the folder is opened, not at the moment someone asks the
    // agent to run something — the reason has a fix in it.
    const m = terminalModel(host("", {
      workspace: { id: "ws", root: "/p", name: "project", isGit: true,
                   sandboxReady: false, sandboxNote: "bubblewrap is installed but…" },
    }));
    expect(m.workspace.sandboxReady).toBe(false);
    expect(m.workspace.sandboxNote).toContain("bubblewrap");
  });

  it("a task block carries approve and undo only once there is a change set", () => {
    const withChange = terminalModel(host("", {
      termAi: [{ id: "b1", kind: "task", prompt: "fix it", started: new Date().toISOString(),
                 state: "completed", output: "", changeSet: { id: "cs-1", state: "proposed", edits: [] } }],
    })).blocks.find((b) => b.kind === "task");
    expect(withChange?.approve).toBeTypeOf("function");

    const without = terminalModel(host("", {
      termAi: [{ id: "b2", kind: "task", prompt: "explain", started: new Date().toISOString(),
                 state: "completed", output: "no change needed" }],
    })).blocks.find((b) => b.kind === "task");
    expect(without?.approve).toBeUndefined();
  });
});
