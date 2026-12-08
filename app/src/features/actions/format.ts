// The section's plain-language strings, in one place.
//
// They are constants rather than literals inside JSX because the tests assert
// the exact sentences `product.md`'s "Plain-language layer" specifies, and a
// test that re-types the sentence passes while the screen says something
// subtly different. They are also the strings a translator would touch.

import type { Actor, Plan, Step, AuditOutcome, AuditRecord } from "./types";
import { isAiActor } from "./types";

/** plan-view behaviour 2 / the prototype's panel title. */
export const PANEL_TITLE = "AGENT — PLAN → CONFIRM → EXECUTE";

/** plan-view behaviour 2's trailing clause, shown on every live plan. */
export const CONFIRM_NOTICE = "confirm required before destructive steps";

/** plan-view behaviour 7's footer. */
export const AUDIT_FOOTER = "every action logged to capture";

/** action-schema §2: the tag on a step whose effect is `destructive`. */
export const DESTRUCTIVE_TAG = "DESTRUCTIVE";

/** confirm-dialogs behaviour 1's two answers, verbatim. */
export const UNDO_YES = "Yes, with one click";
export const UNDO_NO = "No";

/** confirm-dialogs behaviour 4's label on quoted captured content (P5). */
export const UNTRUSTED_NOTE = "from captured data (untrusted)";

/** confirm-dialogs behaviour 4's heading. */
export const WHY_AI_HEADING = "Why the AI suggested this";

/** plan-view behaviour 5's badge on a Copilot draft. */
export const COPILOT_DRAFT = "Draft from Copilot";

/** audit-viewer behaviour 3's two answers. */
export const CHAIN_OK = "✓ chain verified";
export const CHAIN_EMPTY = "nothing to verify";
export const CHAIN_BROKEN = "chain broken at";

/** audit-viewer behaviour 2: "paging 100 per page". */
export const AUDIT_PAGE_SIZE = 100;

/**
 * Who asked, as behaviour 2 words it: "You", "Operator · <model>", "Rule <id>".
 *
 * An AI actor ALWAYS shows its model. P3 means the reader has to be able to
 * tell a proposal from an instruction, and "Operator" alone reads like a
 * person — "Operator · anthropic/claude-sonnet-4" cannot be mistaken for one.
 */
export function requesterLine(actor: Actor): string {
  if (actor.type === "human") return "You";
  if (actor.type === "rule") return `Rule ${actor.id.replace(/^rule:/, "")}`;
  if (isAiActor(actor)) {
    return actor.model ? `${actor.display} · ${actor.model}` : actor.display;
  }
  return actor.display;
}

/** behaviour 2: "step <n> of <m>". */
export function stepProgress(plan: Plan): string {
  const total = plan.steps.length;
  const done = plan.steps.filter((s) =>
    s.state === "succeeded" || s.state === "skipped" || s.state === "cancelled",
  ).length;
  const current = Math.min(done + 1, total);
  return `step ${current} of ${total}`;
}

/** confirm-dialogs behaviour 1: the title, "<Verb> <object>?". */
export function dialogTitle(step: Step): string {
  // The verb comes from the step's own plain description, which already starts
  // with one ("delete 6 images — frees 4.2 GB"). Deriving it from the tool name
  // instead would read "Container_watch.remove_images?" to a non-coder.
  const head = step.description.split(/\s+[—–-]\s+/)[0] ?? step.description;
  const trimmed = head.trim().replace(/[.?!]+$/, "");
  return `${trimmed.charAt(0).toUpperCase()}${trimmed.slice(1)}?`;
}

/** confirm-dialogs behaviour 1's undo answer. */
export function undoAnswer(step: Step): string {
  return step.reversible && step.undo ? UNDO_YES : UNDO_NO;
}

/** audit-viewer behaviour 1's result column. */
export function outcomeText(outcome: AuditOutcome): string {
  if (outcome.kind === "ok") return "ok";
  return `${outcome.kind} — ${outcome.code}`;
}

/**
 * The audit log's "<who>", which is NOT the plan header's.
 *
 * The header says "You" because it is addressing the person reading it. The
 * audit log is evidence, read later and possibly by somebody else, so it names
 * the actor: "Ek", not "You". An AI actor still carries its model, because
 * behaviour 1 says so and because "which model did this" is the question the
 * log exists to answer.
 */
export function auditWho(actor: Actor): string {
  if (isAiActor(actor) && actor.model) return `${actor.display} · ${actor.model}`;
  if (actor.type === "rule") return `Rule ${actor.id.replace(/^rule:/, "")}`;
  return actor.display;
}

/**
 * audit-viewer behaviour 1: "<time> · <who> · <what> · <result>".
 *
 * Built as one string by the same function the row renders from, so the test
 * that asserts the format is asserting what is on screen rather than its own
 * idea of it.
 */
export function auditRowText(rec: AuditRecord): string {
  return [
    rec.at, auditWho(rec.actor), rec.subject, outcomeText(rec.outcome),
  ].join(" · ");
}
