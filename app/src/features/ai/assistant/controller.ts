// `Assistant.open({context})` — `01-frontend/05-ai-ui/assistant-panel`,
// behaviour 1 ("opens and closes from the title-bar Ask button, Ctrl+J, the
// command palette and every 'Ask about this' control") and the chip half of
// behaviour 2.
//
// This is the service the spec's "Provides to other sections" names, so it is a
// plain object: a screen deep inside another section calls
// `assistant.open({ context })` and cannot reach the shell's React state.
//
// It holds no model and performs no request. Opening a panel must never be the
// thing that sends a question.

import type { ContextChip } from "../types";

export type AssistantTab = "assistant" | "needs-you";

export interface AssistantState {
  open: boolean;
  /** Behaviour 1: the drawer is shared with "Needs you" as two tabs. */
  tab: AssistantTab;
  context: readonly ContextChip[];
  /** A question handed in by an entry point, e.g. from the palette. */
  pendingQuestion: string | null;
}

export interface AssistantController {
  /**
   * Opens the panel. Context passed here REPLACES what was attached, because
   * every entry point describes a different thing the user is looking at;
   * merging would leave chips from a screen they have left.
   */
  open(opts?: { context?: readonly ContextChip[]; question?: string }): void;
  close(): void;
  toggle(opts?: { context?: readonly ContextChip[] }): void;
  setTab(tab: AssistantTab): void;
  addContext(chip: ContextChip): void;
  removeContext(id: string): void;
  /** Clears the pending question once the panel has taken it. */
  takeQuestion(): string | null;
  state(): AssistantState;
  onChange(cb: (s: AssistantState) => void): () => void;
}

export function createAssistantController(
  initial: Partial<AssistantState> = {},
): AssistantController {
  let state: AssistantState = {
    open: false,
    tab: "assistant",
    context: [],
    pendingQuestion: null,
    ...initial,
  };
  const listeners = new Set<(s: AssistantState) => void>();

  const commit = (next: Partial<AssistantState>) => {
    state = { ...state, ...next };
    for (const cb of listeners) cb(state);
  };

  const controller: AssistantController = {
    open(opts) {
      commit({
        open: true,
        tab: "assistant",
        ...(opts?.context ? { context: [...opts.context] } : {}),
        ...(opts?.question === undefined ? {} : { pendingQuestion: opts.question }),
      });
    },

    close() {
      commit({ open: false });
    },

    toggle(opts) {
      if (state.open) controller.close();
      else controller.open(opts);
    },

    setTab(tab) {
      commit({ tab });
    },

    addContext(chip) {
      if (state.context.some((c) => c.id === chip.id)) return;
      commit({ context: [...state.context, chip] });
    },

    removeContext(id) {
      commit({ context: state.context.filter((c) => c.id !== id) });
    },

    takeQuestion() {
      const q = state.pendingQuestion;
      if (q !== null) commit({ pendingQuestion: null });
      return q;
    },

    state: () => state,

    onChange(cb) {
      listeners.add(cb);
      return () => listeners.delete(cb);
    },
  };

  return controller;
}

/**
 * The context the assistant attaches on open: the screen, plus the selected
 * item if there is one (behaviour 2's example is "Globe · Moscow ·
 * 185.220.101.4" together with ".sysupd (pid 9907)").
 */
export function screenContext(
  viewTitle: string, detail?: string | null,
): ContextChip {
  return {
    id: "screen",
    kind: "screen",
    label: detail ? `${viewTitle} · ${detail}` : viewTitle,
  };
}
