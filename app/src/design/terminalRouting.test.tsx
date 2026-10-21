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
