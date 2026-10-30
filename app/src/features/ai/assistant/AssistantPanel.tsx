// The assistant panel — `01-frontend/05-ai-ui/assistant-panel`, behaviours 1-4
// and 6-10. (Behaviour 5, the plan card, is increment 2.)
//
// P3 is structural here, not a rule someone remembers: this component is given
// an `AiService` and a `Navigator` and NOTHING ELSE. It has no `AgentClient`,
// no `ActionUI`, and therefore no way to call a tool or confirm a plan. Until
// the plan card arrives there is no execute path to misuse, and when it does
// arrive its only action is "Review plan", which opens Plan View.

import { useCallback, useEffect, useRef, useState } from "react";
import { Button, EmptyState } from "../../../ui/components";
import { Toast } from "../../../ui/primitives";
import type { Navigator } from "../../../shell/Navigator";
import type {
  AiRole, AiService, ContextChip, ContextKind, EvidenceRecord, Vote,
} from "../types";
import { ContextChips } from "./ContextChips";
import {
  AnswerView, emptyAnswer, evidenceKey, type Answer,
} from "./AnswerView";
import { suggestionsFor } from "./suggestions";
import type { AssistantController, AssistantTab } from "./controller";

/** Behaviour 3: the role is fixed. The assistant suggests; it does not act. */
export const ROLE_CHIP = "Copilot · suggests only";
/** The role the panel asks under (D-067: read tools only). */
export const PANEL_ROLE: AiRole = "copilot";

export const NO_MODEL_TEXT =
  "Add a model to ask questions — everything else works without AI";
export const EMPTY_TEXT =
  "Ask anything about this machine. I can explain and suggest — I never change anything without you.";

export interface AssistantPanelProps {
  controller: AssistantController;
  ai: AiService;
  /** The screen the user is on, for suggestions (behaviour 7). */
  viewId: string;
  /** Behaviour 8: where "Add a model" goes. */
  onAddModel?: () => void;
  /** Behaviour 4: evidence rows link to the right screen. */
  nav?: Pick<Navigator, "go">;
  /** Fills a chip when "+ Add context" is used. */
  resolveContext?: (kind: ContextKind) => ContextChip | null;
  /** "Needs you" shares the drawer as the second tab (behaviour 1). */
  needsYouSlot?: React.ReactNode;
  pro?: boolean;
}

export function AssistantPanel({
  controller, ai, viewId, onAddModel, nav, resolveContext, needsYouSlot, pro,
}: AssistantPanelProps) {
  const [state, setState] = useState(controller.state());
  const [answers, setAnswers] = useState<readonly Answer[]>([]);
  const [draft, setDraft] = useState("");
  const [streaming, setStreaming] = useState(false);
  const lastQuestion = useRef<string | null>(null);

  useEffect(() => controller.onChange(setState), [controller]);

  const ask = useCallback(
    async (question: string) => {
      const trimmed = question.trim();
      if (trimmed === "") return;
      lastQuestion.current = trimmed;
      setDraft("");
      setStreaming(true);

      // A placeholder id until the engine sends `done` with the real request
      // id. The answer has to exist before the first chunk, or there is
      // nothing on screen while a small local model warms up.
      const localId = `pending-${answers.length}`;
      let current = { ...emptyAnswer(localId), text: "" };
      const commit = (next: Answer) => {
        current = next;
        setAnswers((prev) => {
          const at = prev.findIndex((a) => a.id === current.id || a.id === localId);
          if (at < 0) return [...prev, next];
          const copy = [...prev];
          copy[at] = next;
          return copy;
        });
      };
      commit(current);

      try {
        for await (const chunk of ai.ask(PANEL_ROLE, {
          question: trimmed,
          context: controller.state().context,
        })) {
          switch (chunk.type) {
            case "model":
              commit({ ...current, model: {
                model: chunk.model, locality: chunk.locality,
                provider: chunk.provider ?? null,
              } });
              break;
            case "text":
              commit({ ...current, text: current.text + chunk.text });
              break;
            case "tool":
              commit({ ...current, tools: [...current.tools, chunk] });
              break;
            case "evidence": {
              const evidence = new Map(current.evidence);
              evidence.set(evidenceKey(chunk.record.kind, chunk.record.id), chunk.record);
              commit({ ...current, evidence });
              break;
            }
            case "data_flagged":
              commit({ ...current,
                       flaggedSources: [...current.flaggedSources, chunk.source] });
              break;
            case "cached":
              commit({ ...current, cachedAsOf: chunk.as_of });
              break;
            case "envelope":
              commit({ ...current, envelope: chunk.envelope });
              break;
            case "error":
              commit({ ...current, error: { code: chunk.code, message: chunk.message },
                       streaming: false });
              break;
            case "done":
              commit({ ...current, id: chunk.request_id, streaming: false });
              break;
          }
        }
      } finally {
        setStreaming(false);
        // A stream that ends without `done` (cancelled, or the engine died)
        // must still stop saying "thinking…", or the panel looks hung.
        commit({ ...current, streaming: false });
      }
    },
    [ai, answers.length, controller],
  );

  // Behaviour 1: a question handed in by an entry point (the palette's "Ask
  // Symbiot: …") is asked as soon as the panel takes it.
  useEffect(() => {
    if (!state.open) return;
    const pending = controller.takeQuestion();
    if (pending !== null) void ask(pending);
  }, [state.open, state.pendingQuestion, controller, ask]);

  const stop = useCallback(() => {
    ai.cancel();
    setStreaming(false);
    setAnswers((prev) =>
      prev.map((a, i) => (i === prev.length - 1 ? { ...a, streaming: false } : a)),
    );
  }, [ai]);

  // Behaviour 9: Esc cancels. It does NOT close the panel, which would hide the
  // partial answer the user was reading at the moment they asked it to stop.
  useEffect(() => {
    if (!streaming) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.preventDefault();
      stop();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [streaming, stop]);

  const vote = (answer: Answer, next: Vote | null) => {
    ai.recordVote(answer.id, next);
    setAnswers((prev) =>
      prev.map((a) => (a.id === answer.id ? { ...a, vote: next } : a)),
    );
  };

  const openEvidence = (record: EvidenceRecord) => {
    if (!record.link || !nav) return;
    nav.go(record.link.viewId, record.link.params);
  };

  if (!state.open) return null;

  const available = ai.available(PANEL_ROLE);

  return (
    <aside
      data-testid="assistant-panel"
      aria-label="Symbiot assistant"
      style={{ width: "var(--assistant-w)", display: "grid",
               gridTemplateRows: "auto auto 1fr auto", height: "100%",
               borderLeft: "1px solid var(--ln)", background: "var(--srf)" }}
    >
      <div role="tablist" aria-label="Right drawer"
           style={{ display: "flex", borderBottom: "1px solid var(--ln)" }}>
        {([["assistant", "Assistant"], ["needs-you", "Needs you"]] as const).map(
          ([id, title]: readonly [AssistantTab, string]) => (
            <button
              key={id}
              type="button"
              role="tab"
              aria-selected={state.tab === id}
              className="t-label"
              onClick={() => controller.setTab(id)}
              style={{ minHeight: "var(--hit-min)", padding: "0 var(--sp-3)",
                       border: "none",
                       borderBottom: `2px solid ${state.tab === id ? "var(--ok)" : "transparent"}`,
                       background: "transparent",
                       color: state.tab === id ? "var(--ink)" : "var(--mut)",
                       cursor: "pointer" }}
            >
              {title}
            </button>
          ),
        )}
        <span style={{ marginLeft: "auto", display: "flex", alignItems: "center",
                       paddingRight: "var(--sp-2)" }}>
          <Button onClick={() => controller.close()}>Close</Button>
        </span>
      </div>

      {state.tab === "needs-you" ? (
        <div data-testid="needs-you" style={{ gridRow: "2 / span 3",
                                              padding: "var(--sp-3)" }}>
          {needsYouSlot ?? (
            <EmptyState title="Nothing needs you">
              <p className="t-body" style={{ color: "var(--mut)" }}>
                Anything waiting for a decision shows up here.
              </p>
            </EmptyState>
          )}
        </div>
      ) : (
        <>
          <header style={{ display: "grid", gap: "var(--sp-2)",
                           padding: "var(--sp-3)",
                           borderBottom: "1px solid var(--ln-soft)" }}>
            <span className="t-label" data-testid="role-chip"
                  style={{ color: "var(--info)" }}>
              {ROLE_CHIP}
            </span>
            <ContextChips
              chips={state.context}
              onRemove={(id) => controller.removeContext(id)}
              onAdd={
                resolveContext
                  ? (kind) => {
                      const chip = resolveContext(kind);
                      if (chip) controller.addContext(chip);
                    }
                  : undefined
              }
            />
          </header>

          <div data-testid="assistant-body" style={{ overflow: "auto" }}>
            {!available ? (
              // Behaviour 8. The panel is usable, says exactly what is missing,
              // and nothing else on any screen changes (D-013: AI is optional).
              <EmptyState title={NO_MODEL_TEXT}>
                <p className="t-body" style={{ color: "var(--mut)" }}>
                  Local models run on this machine — nothing leaves it. Cloud
                  models send your question to the provider.
                </p>
                <Button tone="ok" variant="filled" onClick={() => onAddModel?.()}>
                  Add a model
                </Button>
              </EmptyState>
            ) : answers.length === 0 ? (
              <div style={{ display: "grid", gap: "var(--sp-3)",
                            padding: "var(--sp-3)" }}>
                <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>
                  {EMPTY_TEXT}
                </p>
                {/* Behaviour 7: three questions for THIS screen. */}
                <div data-testid="suggestions"
                     style={{ display: "grid", gap: "var(--sp-2)" }}>
                  {suggestionsFor(viewId).map((q) => (
                    <Button key={q} tone="info" onClick={() => void ask(q)}>
                      {q}
                    </Button>
                  ))}
                </div>
              </div>
            ) : (
              answers.map((a) => (
                <AnswerView
                  key={a.id}
                  answer={a}
                  pro={pro}
                  onVote={(next) => vote(a, next)}
                  onOpenEvidence={openEvidence}
                  onRetry={
                    lastQuestion.current === null
                      ? undefined
                      : () => void ask(lastQuestion.current!)
                  }
                />
              ))
            )}
          </div>

          <footer style={{ display: "grid", gap: "var(--sp-2)",
                           padding: "var(--sp-3)",
                           borderTop: "1px solid var(--ln)" }}>
            {available ? (
              <>
                <label className="t-label" htmlFor="assistant-draft"
                       style={{ color: "var(--mut)" }}>
                  Ask about this machine
                </label>
                <textarea
                  id="assistant-draft"
                  value={draft}
                  rows={2}
                  onChange={(e) => setDraft(e.target.value)}
                  className="t-body"
                  style={{ background: "transparent", color: "var(--ink)",
                           border: "1px solid var(--ln)",
                           borderRadius: "var(--r-md)", padding: "var(--sp-2)" }}
                />
                <div style={{ display: "flex", gap: "var(--sp-2)" }}>
                  <Button tone="ok" variant="filled" disabled={streaming}
                          onClick={() => void ask(draft)}>
                    Ask Symbiot
                  </Button>
                  {streaming ? (
                    <Button tone="hot" onClick={stop}>Stop</Button>
                  ) : null}
                </div>
              </>
            ) : (
              <Toast kind="info">
                Everything except the assistant works without a model.
              </Toast>
            )}
          </footer>
        </>
      )}
    </aside>
  );
}
