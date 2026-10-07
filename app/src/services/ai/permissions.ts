// Which tools each AI role may be offered — `operator-permissions` 1.3.0.
//
// The Agent is the authority (the contract says so twice). This module is the
// App applying the same matrix *before* a model ever sees a tool, for two
// reasons that are not about trust:
//
//   1. A tool a model is never shown is a tool it cannot be talked into
//      calling by text found in a log file. Enforcement at the far end stops
//      the call; not offering it stops the attempt, and the attempt is what
//      shows up in an audit log as "the AI tried to pause capture".
//   2. Small models have 4k of context (model-adapter behaviour 3). Spending
//      it describing tools the Agent would refuse is the difference between a
//      usable local model and an unusable one.
//
// If this list drifts from the contract the consequence is not a crash: it is
// an AI actor being offered `capture.pause`, which is the one tool whose
// success would hide the evidence of everything that followed.

import type { ActorType, ToolDescriptor } from "../../contracts/types";
import type { AiRole } from "../../features/ai/types";

/**
 * operator-permissions §2: forbidden to every AI actor, no profile can allow
 * it. Prefixes end in `.` or `*` and match a whole segment, never a bare
 * substring — a suffix or substring match is how `pid` once resolved to
 * `common_pid` in the Agent's eBPF loader and quietly returned the wrong
 * answer for weeks.
 */
export const AI_FORBIDDEN_TOOLS: readonly string[] = [
  "capture.pause",
  "system.set_module_enabled",
  "rules.delete",
  "profiles.set_active",
  "profiles.edit",
  "permissions.set",
  "pairing.pair",
  "pairing.revoke_client",
  "remote.set_operator_enabled",
  "agent.stop",
  "agent.uninstall",
  "agent.update",
  "secrets.read",
  // Added by 1.3.0 for the rebuild.
  "traffic.enable_interception",
  "destinations.set_verdict",
  "routes.probe_now",
  "cloud.enable_source",
  "cloud.disable_source",
];

/** `config.set` of these keys is forbidden to AI actors (§2, 1.3.0). */
export const AI_FORBIDDEN_CONFIG_PREFIXES: readonly string[] = [
  "enrichment.routes.",
];

/**
 * operator-permissions §6. The ONLY write tools Copilot may call. They write
 * to a suggestion store that changes nothing until a human accepts; adding to
 * this list is a minor contract change, which is why it is a named constant
 * and not a predicate somebody can widen by accident.
 */
export const SUGGESTION_TOOLS: readonly string[] = ["ml.suggest_labels"];

/** operator-permissions §7: bookkeeping, allowed for any AI actor. */
export const BOOKKEEPING_TOOLS: readonly string[] = ["ai.record"];

/** The actor each role runs as, for `tools.list` and the audit record. */
export const ROLE_ACTOR = {
  explain: "copilot",
  copilot: "copilot",
  summarize: "copilot",
  label_suggest: "copilot",
  plan_review: "copilot",
  operator: "operator",
  coding: "coding_agent",
} as const satisfies Record<AiRole, ActorType>;

/** Roles that may draft a plan at all (§1: Copilot draft only, Operator yes). */
export const ROLES_THAT_MAY_DRAFT_PLANS: readonly AiRole[] = ["copilot", "operator"];

export function isForbiddenForAi(tool: string, args?: object): boolean {
  if (AI_FORBIDDEN_TOOLS.includes(tool)) return true;
  if (tool === "config.set") {
    const key = (args as { key?: unknown } | undefined)?.key;
    if (typeof key === "string") {
      return AI_FORBIDDEN_CONFIG_PREFIXES.some((p) => key.startsWith(p));
    }
    // A `config.set` whose key we cannot read is refused rather than allowed.
    // The alternative — allow and hope — is the "a lookup that cannot fail is
    // not therefore correct" trap this repo has already paid for once.
    return true;
  }
  return false;
}

/**
 * The tools `role` may be OFFERED, from everything the Agent published.
 *
 * Read tools for every role; plus the §6 suggestion tools for Copilot roles.
 * Writes and destructives are never offered to anybody here — the Operator
 * reaches a write by drafting a PLAN, which a human confirms elsewhere, so the
 * Operator needs the descriptor but not the ability to call it. That is why
 * `plannableTools` is a separate function below.
 */
export function offeredTools(
  role: AiRole, all: readonly ToolDescriptor[],
): readonly ToolDescriptor[] {
  const actor = ROLE_ACTOR[role];
  return all.filter((t) => {
    if (isForbiddenForAi(t.name)) return false;
    // tool-schema §1: `actors` is the descriptor's own allowlist. A tool that
    // does not name this actor is not for it, whatever its effect.
    if (!t.actors.includes(actor)) return false;
    if (t.effect === "read") return true;
    if (BOOKKEEPING_TOOLS.includes(t.name)) return true;
    return actor === "copilot" && SUGGESTION_TOOLS.includes(t.name);
  });
}

/**
 * The tools whose descriptors `role` may put into a plan DRAFT. A plan step is
 * not a call: nothing here is executed by this section.
 */
export function plannableTools(
  role: AiRole, all: readonly ToolDescriptor[],
): readonly ToolDescriptor[] {
  if (!ROLES_THAT_MAY_DRAFT_PLANS.includes(role)) return [];
  const actor = ROLE_ACTOR[role];
  return all.filter(
    (t) => !isForbiddenForAi(t.name)
      && t.actors.includes(actor)
      && t.effect !== "read",
  );
}

/** May `role` CALL `tool` directly, with no human in between? */
export function mayCallDirectly(
  role: AiRole, descriptor: ToolDescriptor | undefined,
): boolean {
  if (descriptor === undefined) return false;
  if (isForbiddenForAi(descriptor.name)) return false;
  if (descriptor.effect === "read") return true;
  if (BOOKKEEPING_TOOLS.includes(descriptor.name)) return true;
  // §6: the suggestion store, and only for Copilot actors.
  return ROLE_ACTOR[role] === "copilot" && SUGGESTION_TOOLS.includes(descriptor.name);
}
