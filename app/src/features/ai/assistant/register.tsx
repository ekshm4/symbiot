// The assistant's entry points — `01-frontend/05-ai-ui/assistant-panel`,
// behaviour 1: the title-bar "Ask" button, `Ctrl+J`, the first "Ask Symbiot: …"
// result in the command palette when the query reads as a question, and every
// "Ask about this" / "Explain" control.
//
// Four doors to one room. They all go through `AssistantController`, so there
// is one piece of state to be wrong about, and none of them sends a request:
// opening the panel must never be the thing that asks the model.

import { useEffect } from "react";
import { Button } from "../../../ui/components";
import type { CommandEntry } from "../../../ui/composites";
import type { ContextChip } from "../types";
import type { AssistantController } from "./controller";

/** The default from `assistant-panel`'s Settings table (`ui.assistant.shortcut`). */
export const DEFAULT_ASSISTANT_SHORTCUT = "Ctrl+J";

export interface AssistantShortcutOptions {
  controller: AssistantController;
  /** As written in app.toml, e.g. "Ctrl+J". */
  shortcut?: string;
  /** Context to attach when the shortcut is what opened the panel. */
  context?: () => readonly ContextChip[];
  enabled?: boolean;
  target?: Pick<Window, "addEventListener" | "removeEventListener">;
}

function matches(ev: KeyboardEvent, shortcut: string): boolean {
  const parts = shortcut.toLowerCase().split("+").map((p) => p.trim());
  const key = parts[parts.length - 1] ?? "";
  const wantCtrl = parts.includes("ctrl");
  const wantShift = parts.includes("shift");
  const wantAlt = parts.includes("alt");
  return (
    ev.key.toLowerCase() === key &&
    ev.ctrlKey === wantCtrl &&
    ev.shiftKey === wantShift &&
    ev.altKey === wantAlt &&
    !ev.metaKey
  );
}

export function useAssistantShortcut({
  controller, shortcut = DEFAULT_ASSISTANT_SHORTCUT, context, enabled = true, target,
}: AssistantShortcutOptions): void {
  useEffect(() => {
    if (!enabled) return;
    const host = target ?? window;
    const onKeyDown = (e: Event) => {
      const ev = e as KeyboardEvent;
      if (!matches(ev, shortcut)) return;
      ev.preventDefault();
      // Toggles, because behaviour 1 says the shortcut both opens AND closes.
      controller.toggle(context ? { context: context() } : undefined);
    };
    host.addEventListener("keydown", onKeyDown);
    return () => host.removeEventListener("keydown", onKeyDown);
  }, [controller, shortcut, context, enabled, target]);
}

const QUESTION_WORDS = [
  "what", "why", "how", "who", "when", "where", "which", "whose",
  "is", "are", "was", "were", "do", "does", "did", "can", "could",
  "should", "would", "will", "has", "have", "am",
];

/**
 * Behaviour 1: the palette shows "Ask Symbiot: …" FIRST when the query reads as
 * a question. It must not jump the queue for "pause capture", or every command
 * a user types becomes one keystroke further away.
 */
export function readsAsQuestion(query: string): boolean {
  const q = query.trim().toLowerCase();
  if (q === "") return false;
  if (q.endsWith("?")) return true;
  const first = q.split(/\s+/)[0] ?? "";
  // A single bare word is a command search ("globe"), not a question, even
  // when the word happens to be "is".
  if (!q.includes(" ")) return false;
  return QUESTION_WORDS.includes(first);
}

export interface AssistantPaletteOptions {
  controller: AssistantController;
  query: string;
  context?: readonly ContextChip[];
}

/**
 * The palette entries this spec contributes: the "Ask Symbiot" one when the
 * query reads as a question, and "Open assistant" always. The caller puts these
 * ABOVE its command matches (`CommandPalette`'s `leading` prop).
 */
export function assistantPaletteEntries({
  controller, query, context,
}: AssistantPaletteOptions): CommandEntry[] {
  const entries: CommandEntry[] = [];
  if (readsAsQuestion(query)) {
    entries.push({
      id: "assistant.ask",
      title: `Ask Symbiot: ${query.trim()}`,
      keywords: ["ask", "ai", "assistant"],
      tool: null,
      run: () => controller.open({ context, question: query.trim() }),
    });
  }
  entries.push({
    id: "assistant.open",
    title: `Open assistant (${DEFAULT_ASSISTANT_SHORTCUT})`,
    keywords: ["ask", "ai", "assistant", "copilot"],
    tool: null,
    run: () => controller.open({ context }),
  });
  return entries;
}

export interface AskButtonProps {
  controller: AssistantController;
  context?: readonly ContextChip[];
}

/** The title-bar door. */
export function AskButton({ controller, context }: AskButtonProps) {
  return (
    <Button tone="info" onClick={() => controller.toggle({ context })}>
      Ask
    </Button>
  );
}

export interface AskAboutThisProps {
  controller: AssistantController;
  /** What the user is pointing at, as chips. */
  context: readonly ContextChip[];
  label?: string;
}

/**
 * The per-item door, used by "Ask about this" and "Explain" controls on every
 * screen. It attaches the item's context, which is the entire reason a user
 * does not have to describe what they are looking at.
 */
export function AskAboutThis({
  controller, context, label = "Ask about this",
}: AskAboutThisProps) {
  return (
    <Button tone="info" onClick={() => controller.open({ context })}>
      {label}
    </Button>
  );
}
