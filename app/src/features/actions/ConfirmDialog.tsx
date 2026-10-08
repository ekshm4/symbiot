// The moment of consent — `confirm-dialogs`.
//
// This dialog is the hinge of the whole product. Everything upstream of it is
// a proposal; everything downstream runs on somebody's actual computer. Three
// properties are load-bearing, and each one has a named failure:
//
// P2 — a destructive step cannot be confirmed by the same careless click as a
//   safe one. Focus lands on Cancel, and Enter on the confirm button is
//   swallowed, so a person holding Enter through a run of safe confirms cannot
//   delete anything by arriving at a destructive step. `SECTION.md` lists this
//   as an acceptance criterion in those words.
// P3 — a step an AI proposed is marked as such here, with the model named,
//   before the question is asked. See `Provenance.tsx`.
// P5 — the description, the technical line and the dry-run output all contain
//   text that came from outside Symbiot. They render as text. A step
//   description is data about what will happen, never an instruction to the
//   reader and never markup.
//
// It is also one of only two views that reach `confirm.ts`, which is in turn
// the only module that reaches `actions.confirm` (`confirm-dialogs/tech.md`:
// "Only module importing `AgentClient.confirm`").

import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { Button } from "../../ui/components";
import { Modal } from "../../ui/primitives";
import { Provenance } from "./Provenance";
import {
  bulkConfirmOffered, bulkSafeSteps, confirmAllRemainingSafe, confirmStep,
  isDestructive,
} from "./confirm";
import { userGesture } from "./gesture";
import { DESTRUCTIVE_TAG, dialogTitle, requesterLine, undoAnswer } from "./format";
import { isAiActor } from "./types";
import type { ActionsAgent, Actor, Plan, Step, ViewMode } from "./types";

export const WHAT_LABEL = "What will happen:";
export const UNDO_LABEL = "Can I undo it?";
export const REQUESTER_LABEL = "Asked by:";
export const PREVIEW_LABEL = "Preview";
export const PREVIEW_RUNNING = "running the preview…";
export const CANCEL_LABEL = "Cancel";
export const BULK_LABEL = "Confirm all remaining safe steps";

/** D-026's heading on the plain diff explanation in Simple mode. */
export const DIFF_HEADING = "What changes in the file";

export interface ConfirmDialogProps {
  agent: ActionsAgent;
  plan: Plan;
  step: Step;
  /** The person confirming. Not an AI — `confirm.ts` refuses one (P3). */
  by: Actor;
  mode?: ViewMode;
  onClose: () => void;
  /** Called with the Agent's updated plan after a successful confirm. */
  onConfirmed?: (plan: Plan) => void;
  onError?: (err: unknown) => void;
}

export function ConfirmDialog({
  agent, plan, step, by, mode = "simple", onClose, onConfirmed, onError,
}: ConfirmDialogProps) {
  const destructive = isDestructive(step);
  const host = useRef<HTMLDivElement>(null);
  const [preview, setPreview] = useState<
    { state: "idle" } | { state: "running" } | { state: "done"; text: string }
  >({ state: "idle" });

  // P2: focus lands on Cancel for a destructive step, so whatever key a person
  // is already pressing does the harmless thing. For a safe step the confirm
  // button takes focus, because making someone hunt for the button on every
  // routine confirmation is how a product teaches them to stop reading — and
  // a person who has stopped reading is the one P2 is protecting.
  useEffect(() => {
    const slot = destructive ? "cancel" : "confirm";
    host.current
      ?.querySelector<HTMLButtonElement>(`[data-slot='${slot}'] button`)
      ?.focus();
  }, [destructive, step.id]);

  const run = (fn: () => Promise<Plan>) => {
    void (async () => {
      try {
        const next = await fn();
        onConfirmed?.(next);
        onClose();
      } catch (err) {
        // A refused confirm is reported, never swallowed: a confirm that
        // quietly does nothing is indistinguishable from one that worked, and
        // the reader would walk away believing the step ran.
        onError?.(err);
      }
    })();
  };

  const onConfirm = () =>
    run(() =>
      confirmStep(agent, {
        plan, step, by,
        // We are inside a design-system `Button`'s onClick, which React calls
        // only from a real click on a real <button>. `confirm.ts` re-checks
        // that a destructive step got a deliberate gesture.
        gesture: userGesture({ type: "click" }),
      }),
    );

  const onBulk = () =>
    run(async () =>
      (await confirmAllRemainingSafe(agent, {
        plan, by, gesture: userGesture({ type: "click" }),
      })).plan,
    );

  /**
   * P2's keyboard half.
   *
   * Enter on a destructive step's confirm button is swallowed, so the key a
   * person is already holding cannot delete anything. Enter anywhere else is
   * left alone — swallowing it wholesale would break Enter on Cancel, and a
   * dialog a keyboard user cannot dismiss is its own kind of trap.
   *
   * A safe step needs no code here: its confirm button has focus, and Enter on
   * a focused <button> is a click by definition.
   */
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    // Escape always backs out. The safe way out of a confirm dialog must never
    // be the harder one to find, or people learn to press the other button.
    if (e.key === "Escape") {
      e.preventDefault();
      onClose();
      return;
    }
    if (e.key !== "Enter" || !destructive) return;
    const target = e.target as HTMLElement | null;
    if (target?.closest("[data-slot='confirm']")) e.preventDefault();
  };

  const runPreview = () => {
    setPreview({ state: "running" });
    void agent.dryRun(step.tool, step.args).then((result) => {
      setPreview({
        state: "done",
        text: result.ok
          ? result.output.summary
          // A failed dry run says so. An empty preview would read as "nothing
          // would happen", which is the opposite of "we do not know".
          : `preview unavailable — ${result.error.code}: ${result.error.message}`,
      });
    });
  };

  const bulk = bulkSafeSteps(plan);
  const offerBulk = bulkConfirmOffered(plan);

  return (
    <Modal title={dialogTitle(step)} onClose={onClose}>
      <div
        ref={host}
        data-testid="confirm-dialog"
        data-step-id={step.id}
        data-effect={step.effect}
        data-destructive={destructive ? "true" : "false"}
        onKeyDown={onKeyDown}
        style={{ display: "grid", gap: "var(--sp-3)" }}
      >
        {destructive ? (
          <p
            className="t-label"
            data-testid="destructive-tag"
            style={{
              margin: 0, color: "var(--hot)", background: "var(--hot-bg)",
              border: "1px solid var(--hot)", borderRadius: "var(--r-sm)",
              padding: "var(--sp-1) var(--sp-2)", justifySelf: "start",
            }}
          >
            {DESTRUCTIVE_TAG}
          </p>
        ) : null}

        <p className="t-body" style={{ margin: 0, color: "var(--ink)" }}>
          <span className="t-label" style={{ color: "var(--mut)" }}>{WHAT_LABEL}</span>{" "}
          <span data-testid="what-will-happen">{step.description}</span>
        </p>

        <p className="t-body" style={{ margin: 0, color: "var(--ink)" }}>
          <span className="t-label" style={{ color: "var(--mut)" }}>{UNDO_LABEL}</span>{" "}
          <span data-testid="undo-answer">{undoAnswer(step)}</span>
        </p>

        <p className="t-body" style={{ margin: 0, color: "var(--ink)" }}>
          <span className="t-label" style={{ color: "var(--mut)" }}>{REQUESTER_LABEL}</span>{" "}
          <span data-testid="confirm-requester">{requesterLine(plan.requested_by)}</span>
        </p>

        {/* Pro view only: the exact call. A non-coder reading
            "container_watch.remove_images{ids:[…]}" learns nothing and is made
            to feel they should have. */}
        {mode === "pro" ? (
          <p className="t-code" data-testid="technical-line"
             style={{ margin: 0, color: "var(--mut)", wordBreak: "break-all" }}>
            {step.technical}
          </p>
        ) : null}

        {/* D-026: in Simple mode a file write is explained as a diff in words.
            A unified diff is not an explanation to the person this mode is
            for, and "+12 / -3" alone tells them nothing about what changed. */}
        {mode === "simple" && step.diff ? (
          <section data-testid="diff-explanation" style={{ display: "grid", gap: "var(--sp-1)" }}>
            <h3 className="t-label" style={{ margin: 0, color: "var(--ink)" }}>
              {DIFF_HEADING}
            </h3>
            <p className="t-body" data-testid="diff-plain" style={{ margin: 0, color: "var(--ink)" }}>
              {step.diff.plain}
            </p>
            <p className="t-meta" data-testid="diff-counts" style={{ margin: 0, color: "var(--mut)" }}>
              {`${step.diff.path} · +${step.diff.added} / -${step.diff.removed}`}
            </p>
          </section>
        ) : null}

        {/* P3: an AI proposed this, and the reader is told so, with the model
            named, before the question is asked. */}
        {step.provenance && isAiActor(plan.requested_by) ? (
          <Provenance proposedBy={plan.requested_by} provenance={step.provenance} />
        ) : null}

        {preview.state === "running" ? (
          <p className="t-meta" data-testid="preview-running" style={{ margin: 0, color: "var(--mut)" }}>
            {PREVIEW_RUNNING}
          </p>
        ) : null}
        {preview.state === "done" ? (
          <pre
            className="t-code"
            data-testid="preview-result"
            style={{
              margin: 0, color: "var(--ink)", background: "var(--neutral-bg)",
              padding: "var(--sp-2)", borderRadius: "var(--r-sm)",
              whiteSpace: "pre-wrap", wordBreak: "break-all",
            }}
          >
            {preview.text}
          </pre>
        ) : null}

        <div style={{ display: "flex", gap: "var(--sp-2)", flexWrap: "wrap" }}>
          <span data-slot="cancel">
            <Button onClick={onClose} tone="neutral">{CANCEL_LABEL}</Button>
          </span>

          {/* behaviour 3: offered only when the Agent says the tool supports a
              dry run. A Preview button that cannot preview teaches people that
              the preview is meaningless. */}
          {step.dry_run_supported ? (
            <span data-slot="preview">
              <Button onClick={runPreview} tone="info">{PREVIEW_LABEL}</Button>
            </span>
          ) : null}

          <span data-slot="confirm">
            <Button onClick={onConfirm} tone={destructive ? "hot" : "ok"} variant="filled">
              {confirmLabel(step)}
            </Button>
          </span>

          {/* behaviour 5: offered only when ≥ 2 safe steps are pending, and it
              covers ONLY those. */}
          {offerBulk ? (
            <span data-slot="bulk" data-covers={bulk.map((s) => s.id).join(",")}>
              <Button onClick={onBulk} tone="ok">
                {`${BULK_LABEL} (${bulk.length})`}
              </Button>
            </span>
          ) : null}
        </div>

        {offerBulk ? (
          <p className="t-meta" data-testid="bulk-excludes" style={{ margin: 0, color: "var(--mut)" }}>
            {bulkExcludesText(plan)}
          </p>
        ) : null}
      </div>
    </Modal>
  );
}

/**
 * The confirm button's label: the verb, not the word "Confirm".
 *
 * "Delete 6 images" tells someone what they are agreeing to even if they read
 * nothing else on the dialog, which — for the person who has stopped reading —
 * is the only line that still has a chance of stopping them.
 */
export function confirmLabel(step: Step): string {
  const head = step.description.split(/\s+[—–-]\s+/)[0] ?? step.description;
  const short = head.trim().split(/\s+/).slice(0, 3).join(" ");
  return `${short.charAt(0).toUpperCase()}${short.slice(1)}`;
}

/**
 * Which steps a bulk confirm leaves behind, in words.
 *
 * Named explicitly because behaviour 5's guarantee is invisible otherwise: a
 * reader cannot tell "confirms 3 steps" from "confirms everything", and the
 * difference is whether the destructive step runs.
 */
export function bulkExcludesText(plan: Plan): string {
  const excluded = plan.steps.filter(
    (s) => isDestructive(s) &&
      (s.state === "awaiting_confirm" || s.state === "pending"),
  );
  if (excluded.length === 0) {
    return `covers ${bulkSafeSteps(plan).length} safe steps; ` +
      `no destructive step is pending`;
  }
  return `does NOT include ${excluded.length} destructive step` +
    `${excluded.length === 1 ? "" : "s"} ` +
    `(${excluded.map((s) => `step ${s.index}`).join(", ")}) — ` +
    `each needs its own confirmation`;
}
