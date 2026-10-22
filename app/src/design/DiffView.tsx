// A change the person reads before it happens — `diff-and-checkpoints`
// behaviour 1.
//
// "Each FileEdit is shown as a diff with a one-sentence explanation above
// it." The sentence is above on purpose and is required by the type: a diff
// with no sentence is a diff people approve by scrolling past, and the whole
// value of proposing rather than applying is that somebody read it.
//
// It renders the diff as TEXT. The lines come from a model, by way of a file
// on this machine, and neither is markup (P5). Nothing here interprets what
// it is shown.

import type { ChangeSet, FileEdit } from "../services/coding";

/** One line of a unified diff, and what it is. */
export interface DiffLine {
  kind: "add" | "remove" | "context" | "hunk";
  text: string;
}

/**
 * Split a unified diff into lines for rendering.
 *
 * Headers are dropped: the path is already in the block above, and repeating
 * it inside the diff is noise that pushes the actual change off the screen.
 */
export function diffLines(diff: string): DiffLine[] {
  const out: DiffLine[] = [];
  for (const raw of diff.split("\n")) {
    if (raw.startsWith("--- ") || raw.startsWith("+++ ")) continue;
    if (raw.startsWith("@@")) {
      out.push({ kind: "hunk", text: raw });
      continue;
    }
    if (raw.startsWith("\\")) continue;
    const first = raw.charAt(0);
    out.push({
      kind: first === "+" ? "add" : first === "-" ? "remove" : "context",
      text: raw.slice(first === "+" || first === "-" || first === " " ? 1 : 0),
    });
  }
  // A trailing empty line from the final newline is not a line of the diff.
  if (out.length && out[out.length - 1]!.kind === "context" && out[out.length - 1]!.text === "") {
    out.pop();
  }
  return out;
}

/** "3 added, 1 removed" — what the header says before anything is expanded. */
export function countLabel(edit: FileEdit): string {
  if (edit.kind === "create") return "new file";
  if (edit.kind === "delete") return "deleted";
  if (edit.kind === "rename") return `renamed to ${edit.new_path ?? "?"}`;
  const lines = diffLines(edit.diff ?? "");
  const added = lines.filter((l) => l.kind === "add").length;
  const removed = lines.filter((l) => l.kind === "remove").length;
  const parts = [];
  if (added) parts.push(`${added} added`);
  if (removed) parts.push(`${removed} removed`);
  return parts.join(", ") || "no change";
}

export function FileDiff({ edit }: { edit: FileEdit }) {
  const lines = edit.kind === "create"
    ? (edit.content ?? "").split("\n").map((t) => ({ kind: "add" as const, text: t }))
    : diffLines(edit.diff ?? "");

  return (
    <section className="diff-file" data-kind={edit.kind}>
      <header className="diff-file-head">
        <code className="diff-path">{edit.path}</code>
        <span className="diff-count">{countLabel(edit)}</span>
      </header>
      {/* Above the diff, and required: the reason to read on. */}
      <p className="diff-explanation">{edit.explanation}</p>
      {lines.length > 0 && (
        <pre className="diff-body" aria-label={`Changes to ${edit.path}`}>
          {lines.map((l, i) => (
            <span key={i} className="diff-line" data-kind={l.kind}>
              <span aria-hidden="true" className="diff-sign">
                {l.kind === "add" ? "+" : l.kind === "remove" ? "−" : " "}
              </span>
              {l.text}
              {"\n"}
            </span>
          ))}
        </pre>
      )}
    </section>
  );
}

export interface ChangeSetViewProps {
  changeSet: ChangeSet;
  /** Absent while busy, so a double click cannot apply twice. */
  onApprove?: () => void;
  onReject?: () => void;
  onUndo?: () => void;
  /** The sentence shown before an undo, when there is one. */
  undoWarning?: string;
  busy?: boolean;
}

export function ChangeSetView({
  changeSet, onApprove, onReject, onUndo, undoWarning, busy,
}: ChangeSetViewProps) {
  const { state, edits } = changeSet;
  const files = edits.length;

  return (
    <section className="diff-set" data-state={state} aria-label="Proposed changes">
      <header className="diff-set-head">
        <strong>
          {files} file{files === 1 ? "" : "s"}
          {state === "proposed" ? " to review"
            : state === "applied" ? " changed"
            : state === "reverted" ? " put back"
            : " rejected"}
        </strong>
        {state === "applied" && (
          // The sentence that makes undo findable at the moment it matters.
          <span className="diff-set-note">A checkpoint was saved before this.</span>
        )}
      </header>

      {edits.map((e) => (
        <FileDiff key={`${e.path}:${e.kind}`} edit={e} />
      ))}

      {state === "proposed" && (
        // The numbered prompt a TUI asks with. It is still a CHOICE a human
        // makes — these are real buttons calling the same callbacks, and
        // nothing applies until one is pressed (P2, P3). Only the shape of
        // the question changed.
        <div className="diff-ask">
          <span aria-hidden="true">
            {busy ? "Applying…" : `Apply ${files === 1 ? "this change" : "these changes"}?`}
          </span>
          {/* The visible label is TUI shorthand; the ACCESSIBLE name is the
              whole sentence. A screen reader announcing "button, 1 yes" would
              be a worse control than the one this replaced. */}
          <button
            aria-label={busy ? "Applying…" : `Apply ${files === 1 ? "this change" : "these changes"}`}
            disabled={busy}
            onClick={onApprove}
          >
            <span aria-hidden="true" className="tui-key">1</span>
            <span aria-hidden="true">yes</span>
          </button>
          <button aria-label="Reject" disabled={busy} onClick={onReject}>
            <span aria-hidden="true" className="tui-key">2</span>
            <span aria-hidden="true">no</span>
          </button>
          <span className="diff-set-note">
            Nothing has changed yet. A checkpoint is saved before anything does.
          </span>
        </div>
      )}

      {state === "applied" && (
        <div className="diff-ask">
          {/* Behaviour 4: the warning names the files rather than counting
              them, because the person is about to lose that work. */}
          {undoWarning ? <p role="alert" className="diff-warning">{undoWarning}</p> : null}
          <button
            aria-label={busy ? "Putting it back…" : "Undo"}
            disabled={busy}
            onClick={onUndo}
          >
            <span aria-hidden="true" className="tui-key">u</span>
            <span aria-hidden="true">{busy ? "putting it back…" : "undo"}</span>
          </button>
        </div>
      )}
    </section>
  );
}

/** The agent's plan, while it works — `coding-tools` behaviour 2. */
export function PlanView({ steps, done }: { steps: string[]; done: number }) {
  return (
    <ol className="plan" aria-label="What the agent is doing">
      {steps.map((s, i) => (
        <li key={i} className="plan-step" data-state={i < done ? "done" : i === done ? "now" : "next"}>
          <span aria-hidden="true" className="plan-mark">
            {i < done ? "✓" : i === done ? "→" : "·"}
          </span>
          {s}
        </li>
      ))}
    </ol>
  );
}
