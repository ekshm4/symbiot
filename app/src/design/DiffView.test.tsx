// What the person sees before approving.
//
// The rules under test are the ones that decide whether a review is real: the
// explanation is present and above the diff, nothing is applied until a
// click, the undo warning names what will be lost, and diff text is rendered
// as text.

import { afterEach, describe, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { ChangeSetView, FileDiff, PlanView, countLabel, diffLines } from "./DiffView";
import type { ChangeSet, FileEdit } from "../services/coding";

afterEach(cleanup);

const DIFF = "@@ -1,3 +1,3 @@\n one\n-two\n+TWO\n three\n";

function edit(over: Partial<FileEdit> = {}): FileEdit {
  return {
    path: "src/main.rs", kind: "modify", diff: DIFF,
    explanation: "Capitalises the second line.", ...over,
  };
}

function changeSet(over: Partial<ChangeSet> = {}): ChangeSet {
  return { id: "cs-1", task_id: "t1", edits: [edit()], state: "proposed",
           checkpoint_id: "", ...over };
}

describe("diffLines", () => {
  it("keeps the change and drops the file headers", () => {
    // The path is in the block above; repeating it pushes the actual change
    // off the screen.
    const lines = diffLines("--- a/x\n+++ b/x\n" + DIFF);
    expect(lines.filter((l) => l.kind === "hunk")).toHaveLength(1);
    expect(lines.filter((l) => l.kind === "add").map((l) => l.text)).toEqual(["TWO"]);
    expect(lines.filter((l) => l.kind === "remove").map((l) => l.text)).toEqual(["two"]);
    expect(lines.filter((l) => l.kind === "context").map((l) => l.text)).toEqual(["one", "three"]);
  });

  it("counts what changed, for the header", () => {
    expect(countLabel(edit())).toBe("1 added, 1 removed");
    expect(countLabel(edit({ kind: "create", content: "x" }))).toBe("new file");
    expect(countLabel(edit({ kind: "delete" }))).toBe("deleted");
    expect(countLabel(edit({ kind: "rename", new_path: "src/other.rs" })))
      .toBe("renamed to src/other.rs");
  });
});

describe("a file's diff", () => {
  it("puts the explanation above the change", () => {
    // A diff with no sentence is a diff people approve by scrolling past.
    const { container } = render(<FileDiff edit={edit()} />);
    const explanation = container.querySelector(".diff-explanation");
    const body = container.querySelector(".diff-body");
    expect(explanation?.textContent).toBe("Capitalises the second line.");
    expect(explanation!.compareDocumentPosition(body!) & Node.DOCUMENT_POSITION_FOLLOWING)
      .toBeTruthy();
  });

  it("renders diff text as text", () => {
    // The lines come from a model by way of a file on this machine, and
    // neither is markup.
    const { container } = render(
      <FileDiff edit={edit({ diff: '@@ -1,1 +1,1 @@\n+<img src=x onerror=alert(1)>\n' })} />,
    );
    expect(container.querySelector("img")).toBeNull();
    expect(container.textContent).toContain("<img src=x onerror=alert(1)>");
  });
});

describe("approving", () => {
  it("says nothing has changed yet, and that a checkpoint comes first", () => {
    render(<ChangeSetView changeSet={changeSet()} />);
    expect(screen.getByText(/Nothing has changed yet/)).toBeTruthy();
    expect(screen.getByText(/checkpoint is saved before/)).toBeTruthy();
  });

  it("applies only on a click", () => {
    const onApprove = vi.fn();
    render(<ChangeSetView changeSet={changeSet()} onApprove={onApprove} />);
    expect(onApprove).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: /Apply this change/ }));
    expect(onApprove).toHaveBeenCalledTimes(1);
  });

  it("cannot be clicked twice while it is applying", () => {
    const onApprove = vi.fn();
    render(<ChangeSetView changeSet={changeSet()} onApprove={onApprove} busy />);
    const button = screen.getByRole("button", { name: /Applying/ });
    expect(button).toBeDisabled();
    fireEvent.click(button);
    expect(onApprove).not.toHaveBeenCalled();
  });

  it("offers no apply button once it is applied", () => {
    render(<ChangeSetView changeSet={changeSet({ state: "applied" })} />);
    expect(screen.queryByRole("button", { name: /Apply/ })).toBeNull();
    expect(screen.getByRole("button", { name: "Undo" })).toBeTruthy();
    expect(screen.getByText(/checkpoint was saved before this/)).toBeTruthy();
  });
});

describe("undoing", () => {
  it("shows the warning naming what the person will lose", () => {
    // Behaviour 4. Counting them would not tell someone whether it matters.
    render(
      <ChangeSetView
        changeSet={changeSet({ state: "applied" })}
        undoWarning="You have changed a file since this was applied, and undoing will put it back as well: src/notes.rs"
      />,
    );
    expect(screen.getByRole("alert").textContent).toContain("src/notes.rs");
  });

  it("shows no warning when there is nothing to warn about", () => {
    render(<ChangeSetView changeSet={changeSet({ state: "applied" })} undoWarning="" />);
    expect(screen.queryByRole("alert")).toBeNull();
  });
});

describe("the plan", () => {
  it("marks what is done, what is happening and what is next", () => {
    // An agent that works in silence is one nobody can interrupt.
    const { container } = render(<PlanView steps={["read it", "change it", "test it"]} done={1} />);
    const states = [...container.querySelectorAll(".plan-step")].map(
      (s) => s.getAttribute("data-state"),
    );
    expect(states).toEqual(["done", "now", "next"]);
  });
});
