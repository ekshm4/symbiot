// The ActionUI port, as its CONSUMERS need it.
//
// Four increment-2 tests across three sections are about the same boundary:
// a screen PROPOSES and never performs. `01-frontend/04-action-confirm-ui`
// owns the plan, confirm and audit screens; this is only the narrow interface
// those screens are reached through, so a card can be built and tested without
// waiting for them.
//
// Why a port rather than importing the real thing: a consumer that holds the
// confirm UI can also call it. Giving each screen `proposeTool` and nothing
// else makes P3 structural — the screen has no execute path to misuse, rather
// than a convention that it should not.

/** A proposal. The Agent turns this into a plan; nothing here runs it. */
export interface ToolProposal {
  tool: string;
  args?: Record<string, unknown>;
  /** What the user will read on the confirm screen. */
  describe?: string;
  /** Set when an AI suggested it, so the confirm screen can say so
   *  (`ai_provenance`). A proposal whose origin is unknown must not be
   *  presented as the user's own idea. */
  proposedBy?: "user" | "ai" | "rule" | "operator";
}

export interface ActionUi {
  /**
   * Hand a proposal to the confirm flow. Returns nothing a caller can act on
   * DELIBERATELY: a screen that could read the outcome would start branching
   * on it, and the point is that the screen's job ends here.
   */
  proposeTool(proposal: ToolProposal): void;
}

/** Records proposals, for tests and for a browser session with no confirm UI. */
export function createRecordingActionUi() {
  const proposed: ToolProposal[] = [];
  const api: ActionUi & { proposed: ToolProposal[] } = {
    proposed,
    proposeTool(p) {
      proposed.push(p);
    },
  };
  return api;
}

/**
 * How long an Undo stays offered — alert-cards behaviour 5.
 *
 * Ten seconds is the spec's number. It is here rather than inline so the
 * component and its test cannot disagree about it, which is how a timing
 * assertion ends up passing against the wrong constant.
 */
export const UNDO_MS = 10_000;
