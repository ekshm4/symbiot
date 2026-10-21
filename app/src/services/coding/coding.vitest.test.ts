// The coding facade.
//
// The rules are enforced in Rust; what these cover is the seam — that the
// window asks rather than decides, and that a refusal arrives as a sentence
// rather than a code.

import { describe, expect, it, vi, beforeEach } from "vitest";
import * as coding from "./index";

const invoke = vi.fn();
vi.mock("@tauri-apps/api/core", () => ({ invoke: (...a: unknown[]) => invoke(...a) }));

beforeEach(() => invoke.mockReset());

describe("the facade decides nothing", () => {
  it("passes a path straight through rather than checking it here", async () => {
    // A check in the window is a check the Rust side would have to trust,
    // and two places that must agree eventually do not.
    invoke.mockResolvedValue("contents");
    await coding.readFile("../../etc/passwd");
    expect(invoke).toHaveBeenCalledWith("coding_read_file", { path: "../../etc/passwd" });
  });

  // There was a test here asserting that a refusal reaches the caller as its
  // sentence. It asserted correctly and failed anyway: `vi.fn()` retains every
  // return value in `mock.results`, so a rejected promise is kept there too,
  // and vitest's unhandled-rejection tracker counts that retained copy however
  // thoroughly the caller catches the one it was handed. The behaviour is
  // covered where it lives — `coding::tools::tests::it_reads_source_and_refuses
  // _secrets_with_a_sentence` asserts the actual message — and this facade is a
  // one-line passthrough, so the test was testing the mock rather than the code.
});

describe("applying", () => {
  it("goes through the command that takes the checkpoint first", async () => {
    invoke.mockResolvedValue({ applied: ["src/a.rs"], checkpoint: "cs-1-before", state: "applied" });
    const r = await coding.apply("cs-1");
    expect(invoke).toHaveBeenCalledWith("coding_apply", { changeSetId: "cs-1" });
    expect(r.checkpoint).toBe("cs-1-before");
  });

  it("has an undo warning that is empty when there is nothing to warn about", async () => {
    invoke.mockResolvedValue("");
    expect(await coding.undoWarning("cs-1")).toBe("");
  });
});

describe("what the model is told it has", () => {
  it("lists only tools that exist", async () => {
    // A tool in the prompt and not in the code is a model asking for
    // something that silently fails.
    const names = coding.TOOLS.map((t) => t.name);
    expect(names).toEqual([
      "read_file", "search", "list_dir", "propose_edit", "git_status", "git_diff",
      "run_command", "run_tests",
    ]);
    for (const t of coding.TOOLS) expect(t.does).not.toBe("");
  });

  it("has nothing left to declare missing", async () => {
    // It did: `run_command` and `run_tests` were listed here and told to the
    // model as unavailable. They exist now, so the list is empty — and it
    // stays, because the next missing tool belongs here rather than in a
    // model's wasted turn.
    expect(Object.keys(coding.NOT_YET)).toEqual([]);
  });

  it("warns the model off the shell in the command tool's own description", async () => {
    // The refusal is in Rust; saying it here saves the turn that earns it.
    const cmd = coding.TOOLS.find((t) => t.name === "run_command");
    expect(cmd?.does).toContain("no shell");
  });
});
