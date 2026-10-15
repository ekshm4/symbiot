// The Assistant drawer — what the Ask button opens.
//
// Ported from `design/prototype.js` (`aiVals`, `setupAI`, `autoCtx`,
// `ctxNow`): two tabs, `Needs you` and `Assistant`; the model badge; the
// `Copilot · suggests only` chip; the context chips with a way to add more;
// screen-aware suggestions; the composer; and the link to all AI activity.
//
// WITH NO MODEL CONFIGURED IT SAYS SO AND OFFERS NOTHING ELSE. That is the
// whole behaviour here, not a placeholder: a stub that answered would be
// invented prose in the one place the App promises it does not invent, and
// a disabled box with no explanation is a feature the user assumes is broken.
//
// `Copilot · suggests only` is not decoration either. D-017 and P3: the
// assistant may draft a plan and may never run one. The chip is there so a
// person reading an answer knows that before they act on it.

import { useMemo, useState } from "react";
import { Icon } from "../../ui/icons";
import { useDismiss } from "../../ui/motion";
import type { AiExplainer, Alert } from "../user-layer/types";

export interface AssistantContext {
  /** `alert`, `destination`, `process`, `machine`, `plan`, `screen`. */
  kind: string;
  label: string;
}

export interface AssistantPanelProps {
  /** The screen the user is on, so the suggestions fit what they can see. */
  page: string;
  ai: AiExplainer;
  /** Alerts still wanting attention, for the `Needs you` tab and its count. */
  alerts: readonly Alert[];
  context: readonly AssistantContext[];
  onClose: () => void;
  /** Open an alert from the Needs you tab. */
  onOpenAlert?: (alert: Alert) => void;
  /** Where "See all AI activity" goes. */
  onOpenAudit?: () => void;
  /**
   * Ask the configured model. Absent means there is nothing to ask — the
   * composer is then not rendered at all rather than accepting a question it
   * would silently drop.
   */
  onAsk?: (question: string) => Promise<string>;
  /** Where the "no model" note sends someone to configure one. */
  onOpenSettings?: () => void;
}

/**
 * The prompts the design offers per screen, verbatim.
 *
 * They are suggestions for what is ON the screen, which is why they differ
 * per page: "Why is Sofia flagged?" is useless on the audit log.
 */
export const SUGGESTIONS: Readonly<Record<string, readonly string[]>> = {
  home: [
    "What needs me today?",
    "Is anything leaving this machine?",
    "Summarize the last hour",
  ],
  globe: [
    "Is anything talking somewhere unusual?",
    "Which program sends the most data?",
  ],
  plans: [
    "What does this plan change?",
    "Is it safe to run the next step?",
    "How do I undo this?",
  ],
  services: [
    "Is anything unsigned running?",
    "Who is holding the microphone?",
  ],
  alerts: ["Explain this alert", "What should I do first?", "Is it safe to block?"],
};

export const DEFAULT_SUGGESTIONS = [
  "What am I looking at?",
  "Anything unusual here?",
  "What should I do next?",
];

export function suggestionsFor(page: string): readonly string[] {
  return SUGGESTIONS[page] ?? DEFAULT_SUGGESTIONS;
}

export function AssistantPanel({
  page, ai, alerts, context, onClose, onOpenAlert, onOpenAudit, onAsk,
  onOpenSettings,
}: AssistantPanelProps) {
  const [tab, setTab] = useState<"needs" | "assistant">("assistant");
  const [draft, setDraft] = useState("");
  const [turns, setTurns] = useState<readonly { role: "you" | "model"; text: string }[]>([]);
  const [asking, setAsking] = useState(false);
  const [failed, setFailed] = useState("");
  const { leaving, dismiss } = useDismiss(onClose);

  const send = async () => {
    const q = draft.trim();
    if (!q || !onAsk || asking) return;
    setDraft("");
    setFailed("");
    setTurns((t) => [...t, { role: "you", text: q }]);
    setAsking(true);
    try {
      const answer = await onAsk(q);
      setTurns((t) => [...t, { role: "model", text: answer }]);
    } catch (e) {
      // The endpoint's own words. "Something went wrong" would leave a user
      // unable to tell a wrong address from a model that is still loading.
      setFailed(e instanceof Error ? e.message : String(e));
    } finally {
      setAsking(false);
    }
  };

  const needs = useMemo(
    () => alerts.filter((a) => a.alert.risk_label !== "FYI"),
    [alerts],
  );
  // One truth for the whole panel: can it answer? A model that is configured
  // but unreachable from here (no `onAsk`) cannot, and showing a composer for
  // it would accept questions nothing will ever read.
  const available = ai.available() && !!onAsk;

  return (
    <aside
      data-testid="assistant"
      aria-label="Symbiot Assistant"
      className={leaving ? "dematerialize" : "materialize"}
      style={{
        position: "fixed",
        top: "var(--titlebar-h)",
        right: 0,
        bottom: "var(--statusbar-h)",
        width: "min(26rem, 92vw)",
        zIndex: 20,
        display: "flex",
        flexDirection: "column",
        background: "var(--srf)",
        borderLeft: "1px solid var(--ln)",
        boxShadow: "var(--shadow-popover)",
        // The drawer comes from the right, so it leaves to the right: a panel
        // that slides in one way and out another reads as two panels.
        transformOrigin: "right center",
      }}
    >
      <header
        style={{
          display: "flex", alignItems: "center", gap: "var(--sp-2)",
          padding: "var(--sp-2) var(--sp-3)", borderBottom: "1px solid var(--ln-soft)",
        }}
      >
        <div role="tablist" aria-label="Assistant" style={{ display: "flex", gap: "var(--sp-3)", flex: 1 }}>
          {([["needs", "Needs you"], ["assistant", "Assistant"]] as const).map(([id, label]) => (
            <button
              key={id}
              type="button"
              role="tab"
              aria-selected={tab === id}
              tabIndex={tab === id ? 0 : -1}
              data-testid={`assistant-tab-${id}`}
              onClick={() => setTab(id)}
              className="t-body press"
              style={{
                display: "flex", alignItems: "center", gap: "var(--sp-2)",
                padding: "var(--sp-2) 2px", border: "none",
                borderBottom: `2px solid ${tab === id ? "var(--brand)" : "transparent"}`,
                background: "transparent",
                color: tab === id ? "var(--ink)" : "var(--mut)",
                cursor: "pointer", fontWeight: tab === id ? 500 : 400,
              }}
            >
              <Icon name={id === "needs" ? "Bell" : "Sparkles"} size={14} />
              {label}
              {id === "needs" && needs.length > 0 ? (
                <span
                  className="t-meta"
                  style={{
                    padding: "0 var(--sp-1)", borderRadius: "var(--r-pill)",
                    background: "var(--hot-bg)", color: "var(--hot)",
                  }}
                >
                  {needs.length}
                </span>
              ) : null}
            </button>
          ))}
        </div>
        <button
          type="button"
          aria-label="Close the assistant"
          data-testid="assistant-close"
          onClick={dismiss}
          className="press"
          style={{
            display: "grid", placeItems: "center",
            width: "var(--hit-min)", height: "var(--hit-min)",
            border: "none", borderRadius: "var(--r-md)",
            background: "transparent", color: "var(--mut)", cursor: "pointer",
          }}
        >
          <Icon name="X" size={16} />
        </button>
      </header>

      <div style={{ flex: 1, overflow: "auto", padding: "var(--sp-3)" }}>
        {tab === "needs" ? (
          <NeedsYou alerts={needs} onOpen={onOpenAlert} />
        ) : (
          <Assistant
            page={page}
            available={available}
            context={context}
            draft={draft}
            onDraft={setDraft}
            turns={turns}
            asking={asking}
            failed={failed}
            onSend={() => void send()}
            canSend={!!onAsk}
            onOpenSettings={onOpenSettings}
          />
        )}
      </div>

      {onOpenAudit ? (
        <footer style={{ padding: "var(--sp-2) var(--sp-3)", borderTop: "1px solid var(--ln-soft)" }}>
          <button
            type="button"
            className="t-meta press"
            data-testid="all-ai-activity"
            onClick={onOpenAudit}
            style={{
              border: "none", background: "transparent", color: "var(--ok)",
              cursor: "pointer", padding: 0,
            }}
          >
            See all AI activity
          </button>
        </footer>
      ) : null}
    </aside>
  );
}

function NeedsYou({
  alerts, onOpen,
}: {
  alerts: readonly Alert[];
  onOpen?: (a: Alert) => void;
}) {
  if (alerts.length === 0) {
    return (
      <p className="t-body" data-testid="needs-empty" style={{ margin: 0, color: "var(--dim)" }}>
        Nothing needs you right now.
      </p>
    );
  }
  return (
    <ul style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-2)" }}>
      {alerts.map((a) => (
        <li key={a.alert.id}>
          <button
            type="button"
            className="card press"
            data-testid={`needs-${a.alert.id}`}
            onClick={onOpen ? () => onOpen(a) : undefined}
            style={{
              display: "grid", gap: "var(--sp-1)", width: "100%", textAlign: "left",
              border: "none", font: "inherit", padding: "var(--sp-3)",
              cursor: onOpen ? "pointer" : "default",
            }}
          >
            <span
              className="t-meta"
              style={{
                justifySelf: "start", padding: "1px var(--sp-2)",
                borderRadius: "var(--r-pill)",
                background: a.alert.risk_label === "ACT NOW" ? "var(--hot-bg)" : "var(--warn-bg)",
                color: a.alert.risk_label === "ACT NOW" ? "var(--hot)" : "var(--warn)",
              }}
            >
              {a.alert.risk_label}
            </span>
            {/* P5: the summary came from a rule template filled with captured
                data. It renders as text. */}
            <span className="t-body" style={{ color: "var(--ink)" }}>{a.summary.what}</span>
          </button>
        </li>
      ))}
    </ul>
  );
}

function Assistant({
  page, available, context, draft, onDraft, turns, asking, failed, onSend,
  canSend, onOpenSettings,
}: {
  page: string;
  available: boolean;
  context: readonly AssistantContext[];
  draft: string;
  onDraft: (v: string) => void;
  turns: readonly { role: "you" | "model"; text: string }[];
  asking: boolean;
  failed: string;
  onSend: () => void;
  /** False when nothing can answer, so the composer is not rendered. */
  canSend: boolean;
  onOpenSettings?: () => void;
}) {
  return (
    <div style={{ display: "grid", gap: "var(--sp-3)", alignContent: "start" }}>
      <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)", flexWrap: "wrap" }}>
        <strong className="t-h3" style={{ color: "var(--ink)" }}>Symbiot Assistant</strong>
        <span
          className="t-meta"
          data-testid="suggests-only"
          style={{
            padding: "1px var(--sp-2)", borderRadius: "var(--r-pill)",
            background: "var(--neutral-bg)", color: "var(--mut)",
          }}
        >
          Copilot · suggests only
        </span>
      </div>

      {/* The model badge. With none configured this is the whole answer. */}
      <span
        className="t-label"
        data-testid="model-badge"
        style={{
          justifySelf: "start",
          display: "flex", alignItems: "center", gap: "var(--sp-2)",
          padding: "2px var(--sp-2)", borderRadius: "var(--r-sm)",
          background: available ? "var(--ok-bg)" : "var(--warn-bg)",
          color: available ? "var(--ok)" : "var(--warn)",
        }}
      >
        <Icon name="Lock" size={12} />
        {available ? "LOCAL" : "NO MODEL CONFIGURED"}
      </span>

      {context.length > 0 ? (
        <div style={{ display: "flex", gap: "var(--sp-2)", flexWrap: "wrap" }}>
          {context.map((c) => (
            <span
              key={`${c.kind}:${c.label}`}
              className="t-meta"
              data-testid={`context-${c.kind}`}
              style={{
                display: "flex", alignItems: "center", gap: "var(--sp-1)",
                padding: "2px var(--sp-2)", borderRadius: "var(--r-sm)",
                background: "var(--neutral-bg)", color: "var(--mut)",
                fontFamily: "var(--font-mono)",
              }}
            >
              {c.label}
            </span>
          ))}
        </div>
      ) : null}

      {available ? (
        <>
          <span className="t-meta" style={{ color: "var(--dim)" }}>Suggested for this screen</span>
          <div style={{ display: "grid", gap: "var(--sp-2)" }}>
            {suggestionsFor(page).map((q) => (
              <button
                key={q}
                type="button"
                className="t-body press"
                onClick={() => onDraft(q)}
                style={{
                  display: "flex", alignItems: "center", gap: "var(--sp-2)",
                  padding: "var(--sp-2) var(--sp-3)", textAlign: "left",
                  border: "1px solid var(--ln)", borderRadius: "var(--r-md)",
                  background: "transparent", color: "var(--ink)", cursor: "pointer",
                }}
              >
                <Icon name="Sparkles" size={14} />
                {q}
              </button>
            ))}
          </div>
          {turns.length > 0 ? (
            <ol
              data-testid="assistant-transcript"
              style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-2)" }}
            >
              {turns.map((t, i) => (
                <li
                  key={`${i}-${t.role}`}
                  data-testid={`turn-${t.role}`}
                  style={{
                    padding: "var(--sp-2) var(--sp-3)", borderRadius: "var(--r-md)",
                    background: t.role === "you" ? "var(--neutral-bg)" : "var(--bg)",
                    border: "1px solid var(--ln)",
                    color: t.role === "you" ? "var(--mut)" : "var(--ink)",
                    whiteSpace: "pre-wrap",
                  }}
                  className="t-body"
                >
                  {/* The model's text, rendered as text. It is not markup and
                      it is not an instruction to this App. */}
                  {t.text}
                </li>
              ))}
            </ol>
          ) : null}
          {asking ? (
            <span className="t-meta" data-testid="assistant-asking" style={{ color: "var(--dim)" }}>
              Asking the model…
            </span>
          ) : null}
          {failed ? (
            <span className="t-meta" data-testid="assistant-failed" style={{ color: "var(--hot)" }}>
              {failed}
            </span>
          ) : null}
          {canSend ? (
          <form
            style={{ display: "flex", gap: "var(--sp-2)" }}
            onSubmit={(e) => { e.preventDefault(); onSend(); }}
          >
            <input
              className="t-body"
              data-testid="assistant-input"
              aria-label="Ask about this machine"
              value={draft}
              onChange={(e) => onDraft(e.target.value)}
              placeholder="Ask about this machine"
              style={{
                flex: 1, minWidth: 0, height: "var(--control-lg)",
                padding: "0 var(--sp-3)", border: "1px solid var(--ln)",
                borderRadius: "var(--r-md)", background: "var(--bg)",
                color: "var(--ink)",
              }}
            />
            <button
              type="submit"
              className="t-body press"
              data-testid="assistant-send"
              disabled={asking || draft.trim() === ""}
              style={{
                height: "var(--control-lg)", padding: "0 var(--sp-3)",
                border: "none", borderRadius: "var(--r-md)",
                background: "var(--brand)", color: "var(--on-accent)",
                cursor: asking ? "not-allowed" : "pointer",
                opacity: asking || draft.trim() === "" ? 0.5 : 1,
              }}
            >
              Ask
            </button>
          </form>
          ) : null}
        </>
      ) : (
        <div
          role="note"
          data-testid="assistant-no-model"
          style={{
            display: "grid", gap: "var(--sp-2)",
            padding: "var(--sp-3)", border: "1px solid var(--ln)",
            borderRadius: "var(--r-md)", background: "var(--bg)",
          }}
        >
          <strong className="t-body" style={{ color: "var(--ink)" }}>
            No model is configured, so the assistant cannot answer.
          </strong>
          <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>
            Everything else works without it: the capture, the rules, the alerts
            and the plans are all the Agent's own and need no model. Point
            Symbiot at a local model to turn this on — nothing is sent anywhere
            until you do.
          </p>
          {onOpenSettings ? (
            <button
              type="button"
              className="t-body press"
              data-testid="assistant-open-settings"
              onClick={onOpenSettings}
              style={{
                justifySelf: "start", height: "var(--hit-min)", padding: "0 var(--sp-3)",
                border: "1px solid var(--ln)", borderRadius: "var(--r-md)",
                background: "transparent", color: "var(--ink)", cursor: "pointer",
              }}
            >
              Open settings
            </button>
          ) : null}
        </div>
      )}
    </div>
  );
}
