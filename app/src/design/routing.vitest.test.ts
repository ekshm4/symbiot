// Where the terminal input goes.
//
// One test per behaviour of `natural-language-routing`, plus the cases that
// decide whether this feels right in the hand: a sentence that opens with a
// program name, and a question that contains a pipe character.

import { describe, expect, it } from "vitest";
import { EMPTY_WORLD, NO_MODEL, hint, route, type RoutingWorld } from "./routing";

const world: RoutingWorld = {
  commands: new Set(["git", "ls", "make", "npm", "cargo", "python3", "find"]),
  aliases: new Set(["gs", "ll"]),
};

const where = (input: string) => route(input, world).route;

describe("behaviour 1 — a command goes to the shell", () => {
  it("when the first token is a program on $PATH", () => {
    expect(where("git status")).toBe("shell");
    expect(where("npm run build")).toBe("shell");
  });

  it("when it is a shell builtin", () => {
    // `cd` is on no $PATH, and routing it to the AI would be the first thing
    // anyone noticed.
    expect(where("cd ~/projects")).toBe("shell");
    expect(where("export PATH=$PATH:/opt/bin")).toBe("shell");
  });

  it("when it is an alias the session defined", () => {
    expect(where("gs")).toBe("shell");
    expect(where("ll -a")).toBe("shell");
  });

  it("when it is a path", () => {
    expect(where("./build.sh")).toBe("shell");
    expect(where("../scripts/test.sh")).toBe("shell");
    expect(where("/usr/bin/env python3")).toBe("shell");
    expect(where("~/bin/deploy")).toBe("shell");
  });

  it("when it contains shell syntax, whatever the words are", () => {
    // Nobody types a pipe in a question.
    expect(where("cat log | grep error")).toBe("shell");
    expect(where("make && ./run")).toBe("shell");
    expect(where("echo $(date)")).toBe("shell");
    expect(where("thing > out.txt")).toBe("shell");
  });

  it("when an environment assignment comes first", () => {
    expect(where("RUST_LOG=debug cargo test")).toBe("shell");
  });
});

describe("behaviour 2 — everything else goes to the AI", () => {
  it("plain English", () => {
    expect(where("why did the build fail")).toBe("ai");
    expect(where("what is listening on port 8080")).toBe("ai");
    expect(where("add a test for the parser")).toBe("ai");
  });

  it("a sentence that happens to open with a program name", () => {
    // "make me a sandwich" starts with `make`. The question mark and the
    // list comma are what give it away.
    expect(where("make the tests pass, then commit")).toBe("ai");
    expect(where("find the bug in this file?")).toBe("ai");
  });

  it("an unknown first word", () => {
    expect(where("summarise the last hour")).toBe("ai");
  });

  it("and the hint says which before Enter", () => {
    expect(hint(route("git status", world))).toBe("→ shell");
    expect(hint(route("why did it fail", world))).toBe("→ AI");
  });
});

describe("behaviour 3 — ! and # force it", () => {
  it("! forces the shell and the prefix is not part of the command", () => {
    const r = route("!why-did-it-fail", world);
    expect(r.route).toBe("shell");
    expect(r.text).toBe("why-did-it-fail");
    expect(r.forced).toBe(true);
  });

  it("# forces the AI even for a real command", () => {
    const r = route("#git status", world);
    expect(r.route).toBe("ai");
    expect(r.text).toBe("git status");
    expect(r.forced).toBe(true);
  });

  it("the override beats shell syntax", () => {
    expect(route("#what does | do", world).route).toBe("ai");
  });
});

describe("behaviour 4 — no model", () => {
  it("has a sentence that names the setting and the way out", () => {
    expect(NO_MODEL).toContain("Settings → AI models");
    expect(NO_MODEL).toContain("!");
  });
});

describe("behaviour 5 — local and fast", () => {
  it("classifies a thousand lines well under the budget", () => {
    const inputs = [
      "git status", "why did the build fail", "cat a | grep b", "./x.sh",
      "cd /tmp", "add a test for the parser", "RUST_LOG=debug cargo test",
    ];
    const started = performance.now();
    for (let i = 0; i < 1000; i++) route(inputs[i % inputs.length]!, world);
    const each = (performance.now() - started) / 1000;
    expect(each).toBeLessThan(5);
  });

  it("needs no model and no world to answer at all", () => {
    // With an empty $PATH every word is English, which is the right default
    // for a session whose shell has not reported yet: the worst case is
    // "command not found" from the AI lane, not a silent misfire.
    expect(route("git status", EMPTY_WORLD).route).toBe("ai");
    expect(route("!git status", EMPTY_WORLD).route).toBe("shell");
    expect(route("cd /tmp", EMPTY_WORLD).route).toBe("shell");
  });
});

describe("the empty line", () => {
  it("is a shell no-op rather than a question", () => {
    expect(route("   ", world)).toEqual({ route: "shell", text: "", forced: false });
  });
});
