// Plan and audit fixtures for this section's tests.
//
// `SECTION.md` makes one of them an acceptance criterion: "The docker_cleanup
// plan renders like the prototype and completes with one confirmation". It is
// also action-schema §7's worked example, so it is copied from the contract
// here ONCE. Re-typing it per test file is how one copy ends up with a
// `reversible: true` on the delete step and a test starts proving the opposite
// of what it claims.

import type {
  Actor, AuditKind, AuditRecord, Plan, Step, StepState,
} from "./types";
import { sealChain } from "./chain";

export const EK: Actor = {
  type: "human", id: "app:ek-laptop", display: "Ek",
};

export const COPILOT: Actor = {
  type: "copilot", id: "ai:copilot", display: "Copilot",
  model: "ollama/llama3.1:8b",
};

export const OPERATOR: Actor = {
  type: "operator", id: "ai:operator", display: "Operator",
  model: "anthropic/claude-sonnet-4",
};

export const RULE_ACTOR: Actor = {
  type: "rule", id: "rule:docker-hygiene", display: "Rule docker-hygiene",
};

export interface StepOverrides extends Partial<Step> {}

/** action-schema §7's four steps, in order. */
export function dockerCleanupSteps(): Step[] {
  return [
    {
      id: "s1", index: 1, tool: "container_watch.list_images",
      args: { unused_days: 30 },
      description: "list images unused > 30 days",
      technical: "container_watch.list_images{unused_days:30}",
      category: "read", effect: "read", reversible: true, gate: "auto",
      state: "succeeded",
    },
    {
      id: "s2", index: 2, tool: "container_watch.remove_images",
      args: { ids: ["sha256:a1", "sha256:b2"] },
      description: "delete 6 images — frees 4.2 GB",
      technical: "container_watch.remove_images{ids:[…6 ids…]}",
      category: "file_delete", effect: "destructive", reversible: false,
      gate: "confirm", state: "awaiting_confirm",
    },
    {
      id: "s3", index: 3, tool: "health_probes.disk_usage", args: {},
      description: "verify free space",
      technical: "health_probes.disk_usage{}",
      category: "read", effect: "read", reversible: true, gate: "auto",
      state: "pending",
    },
    {
      id: "s4", index: 4, tool: "actions.report", args: {},
      description: "verify + report space freed",
      technical: "actions.report{}",
      category: "read", effect: "read", reversible: true, gate: "auto",
      state: "pending",
    },
  ];
}

export interface PlanOverrides extends Partial<Plan> {}

/** The §7 plan. Overrides are shallow per top-level key. */
export function dockerCleanupPlan(over: PlanOverrides = {}): Plan {
  return {
    id: "01J3PLAN0000000000000001",
    title: "Free up disk space, safely",
    goal: "clean up docker images older than 30 days",
    created: "2026-10-05T12:00:00.000000Z",
    requested_by: EK,
    source: "user_request",
    profile: "routine-maintenance",
    state: "running",
    steps: dockerCleanupSteps(),
    agent_id: "7c0e",
    ...over,
  };
}

/** A step, for the cases §7 does not cover (several safe pending steps). */
export function mkStep(id: string, over: StepOverrides = {}): Step {
  const index = Number(id.replace(/\D/g, "")) || 1;
  return {
    id, index, tool: "config.set", args: { section: "ui" },
    description: `change setting ${id}`,
    technical: `config.set{section:"ui"}`,
    category: "config_change", effect: "write", reversible: true,
    gate: "confirm", state: "awaiting_confirm", ...over,
  };
}

/** A plan whose steps are exactly the ones given, renumbered in order. */
export function planOf(steps: Step[], over: PlanOverrides = {}): Plan {
  return dockerCleanupPlan({
    steps: steps.map((s, i) => ({ ...s, index: i + 1 })),
    ...over,
  });
}

/** Set one step's state without disturbing the others. */
export function withStepState(plan: Plan, id: string, state: StepState): Plan {
  return {
    ...plan,
    steps: plan.steps.map((s) => (s.id === id ? { ...s, state } : s)),
  };
}

export interface AuditOverrides extends Partial<AuditRecord> {}

/**
 * An audit record, UNSEALED — `prev_hash` and `hash` are placeholders.
 *
 * Always pass a list of these through `sealChain` before handing them to a
 * fake Agent. A test that forgets would be verifying a chain that was never
 * linked, which is the same vacuous pass as a verifier that always says ✓.
 */
export function mkAudit(id: string, over: AuditOverrides = {}): AuditRecord {
  const kind: AuditKind = "ToolCall";
  return {
    id, at: "2026-10-05T12:00:00.000000Z", actor: EK, kind,
    subject: "container_watch.list_images", input: { unused_days: 30 },
    outcome: { kind: "ok" }, detail: { duration_ms: 12 },
    prev_hash: "", hash: "", ...over,
  };
}

/** A sealed four-record log: a read, an AI proposal, a confirm and a denial. */
export function auditLog(): AuditRecord[] {
  return sealChain([
    mkAudit("01J3A1", { subject: "container_watch.list_images" }),
    mkAudit("01J3A2", {
      at: "2026-10-05T12:00:05.000000Z", actor: OPERATOR, kind: "AiActivity",
      subject: "proposed plan 01J3PLAN0000000000000001",
      detail: { steps: 4 },
    }),
    mkAudit("01J3A3", {
      at: "2026-10-05T12:00:30.000000Z", actor: EK, kind: "Confirm",
      subject: "step s2 of plan 01J3PLAN0000000000000001",
      detail: { channel: "app" },
    }),
    mkAudit("01J3A4", {
      at: "2026-10-05T12:01:00.000000Z", actor: COPILOT, kind: "ToolCall",
      subject: "firewall.block_ip",
      outcome: { kind: "denied", code: "DENIED_BY_ACTOR" },
    }),
  ]);
}
