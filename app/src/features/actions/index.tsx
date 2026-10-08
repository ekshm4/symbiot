// This section's public surface.
//
// `SECTION.md` "Provides" promises other sections ONE thing: the `ActionUI`
// service. Everything else here is exported only so integration
// (`01-frontend/99`) can mount the views — other sections read this section's
// state through the `plans` slice's registered selectors, not by importing its
// components (app-feature-interface.md §6.1).
//
// WHAT IS DELIBERATELY NOT EXPORTED, and must not be added:
//
//   `confirmStep`, `confirmAllRemainingSafe`, `userGesture`
//
// `SECTION.md` makes it an acceptance criterion that "No code path outside
// this section calls `AgentClient.confirm`", and the whole of P3 — AI
// proposes, humans confirm — rests on it. Another section that could import
// the confirm path could confirm a destructive step from a card, a palette
// command or a tool handler, with no dialog and no person. The barrel is the
// enforcement: a module outside `features/actions/` has nothing to import.
//
// The file is `.tsx` despite containing no JSX for the reason
// `features/user-layer/index.tsx` records: a `.ts` barrel re-exporting a
// component is handled differently by `tsc` than the `.tsx` the components
// live in.

// --- promised to other sections ---
export { createActionUI, adoptDraft, NotAProposerError } from "./ActionUI";
export type { ActionUI, ToolProposal, CreateActionUIOptions } from "./ActionUI";

// --- for integration (01-frontend/99) ---
export { ACTIONS_FEATURE_ID, actionsSlices, actionsViews } from "./views";
export type { ActionsViewFactories, ActionsViewFactory } from "./views";
export { PlanView } from "./PlanView";
export type { PlanViewProps, PlanDenial } from "./PlanView";
export { AuditView } from "./AuditView";
export type { AuditViewProps } from "./AuditView";
export {
  plansSlice, planKey, selectActivePlan, selectOpenPlans, OPEN_PLAN_STATES,
} from "./slice";
export type { PlansState } from "./slice";

// --- read-only helpers other sections may need for display ---
export { requesterLine, stepProgress, auditWho, outcomeText } from "./format";
export { isDestructive, bulkSafeSteps, bulkConfirmOffered } from "./confirm";
export { verifyChain, sealChain, GENESIS_HASH } from "./chain";

export type {
  Actor, ActionsAgent, AgentNames, AuditKind, AuditQuery, AuditRecord,
  ChainBreak, ChainStatus, ConfirmChannel, Plan, PlanDraft, PlanResult,
  PlanSource, PlanState, SaveDialog, Step, StepGate, StepProvenance,
  StepSelector, StepState, ViewMode,
} from "./types";
export { AI_ACTOR_TYPES, AUDIT_KINDS, isAiActor, isHumanActor } from "./types";
