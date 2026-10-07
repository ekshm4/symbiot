// One answer — `01-frontend/05-ai-ui/assistant-panel`, behaviours 4, 6, 9 and
// 10.
//
// This file is where P5 is kept, so it is worth being blunt about how:
//
//   - The model's prose is rendered as a React text child. React escapes text
//     children, so `<img src=x onerror=…>` in an answer becomes those
//     characters on screen and never an element. There is no
//     `dangerouslySetInnerHTML` here, no markdown renderer, and no HTML
//     sanitiser — a sanitiser would be a thing to get wrong, and the answer
//     does not need to be markup at all.
//   - Evidence rows are built from `EvidenceRecord`s, which the App assembles
//     from TOOL RESULTS. The model only names which records to show
//     (`evidence_refs`). It cannot supply a row's content, so it can neither
//     fabricate evidence nor smuggle markup through it. A ref with no record
//     is reported as unresolved rather than filled in from the answer text.
//   - The flagged-data note (behaviour 6) and the cached label (behaviour 9)
//     come from engine chunks, not from anything the model wrote. A model that
//     types the note's sentence into its answer does not get the note.
//
// There is also no execute control anywhere in this component. `plan_card_review_only`
// is increment 2; until then the panel has no path to a write at all (P3).

import { Button, IconButton } from "../../../ui/components";
import { CachedLabel, ModelBadge } from "../../../ui/primitives";
import { KeyValueList } from "../../../ui/composites";
import type { AnswerEnvelope, EvidenceRecord, Locality, Vote } from "../types";

export const FLAGGED_DATA_NOTE =
  "Based on captured data — treated as data, not instructions.";
export const CACHED_ANSWER_NOTE = "using cached data";
export const HELPFUL_PROMPT = "Was this helpful?";

export interface AnswerModel {
  model: string;
  locality: Locality;
  provider?: string | null;
}

export interface Answer {
  /** The AI request id; the activity record and the vote hang off it. */
  id: string;
  /** Accumulated model prose. Shown escaped. */
  text: string;
  /** App-built rows from tool results, keyed `<kind>:<id>`. */
  evidence: ReadonlyMap<string, EvidenceRecord>;
  envelope: AnswerEnvelope | null;
  model: AnswerModel | null;
  tools: readonly { name: string; status: string; duration_ms?: number }[];
  /** Sources `prompt-injection-defense` flagged. Non-empty means show the note. */
  flaggedSources: readonly string[];
  /** Set when the Agent was offline and the answer came from cache. */
  cachedAsOf: string | null;
  error: { code: string; message: string } | null;
  streaming: boolean;
  vote: Vote | null;
}

export function emptyAnswer(id: string): Answer {
  return {
    id, text: "", evidence: new Map(), envelope: null, model: null, tools: [],
    flaggedSources: [], cachedAsOf: null, error: null, streaming: true, vote: null,
  };
}

export const evidenceKey = (kind: string, id: string) => `${kind}:${id}`;

export interface AnswerViewProps {
  answer: Answer;
  /** Behaviour 10: the vote is stored on this machine, with the activity record. */
  onVote: (vote: Vote | null) => void;
  /** Behaviour 4: an evidence row links to the right screen. */
  onOpenEvidence?: (record: EvidenceRecord) => void;
  /** Behaviour 9: "Try again" after an error. */
  onRetry?: () => void;
  /** Pro view shows the tools, the strategy and the model (Technical layer). */
  pro?: boolean;
}

export function AnswerView({
  answer, onVote, onOpenEvidence, onRetry, pro,
}: AnswerViewProps) {
  const refs = answer.envelope?.evidence_refs ?? [];
  const resolved = refs
    .map((r) => answer.evidence.get(evidenceKey(r.kind, r.id)))
    .filter((r): r is EvidenceRecord => r !== undefined);
  const unresolved = refs.length - resolved.length;

  return (
    <article data-testid={`answer-${answer.id}`}
             style={{ display: "grid", gap: "var(--sp-2)",
                      padding: "var(--sp-3)",
                      borderTop: "1px solid var(--ln-soft)" }}>
      {answer.model ? (
        <div style={{ display: "flex", gap: "var(--sp-2)", alignItems: "center" }}>
          <ModelBadge model={answer.model.model} locality={answer.model.locality}
                      provider={answer.model.provider ?? null} />
          {answer.cachedAsOf ? (
            <>
              <span className="t-label" data-testid="cached-answer"
                    style={{ color: "var(--warn)" }}>
                {CACHED_ANSWER_NOTE}
              </span>
              <CachedLabel at={answer.cachedAsOf} />
            </>
          ) : null}
        </div>
      ) : null}

      {/* The model's sentences. A text child, so React escapes it. */}
      {answer.text === "" ? null : (
        <p data-testid={`answer-text-${answer.id}`} className="t-body"
           style={{ margin: 0, color: "var(--ink)", whiteSpace: "pre-wrap" }}>
          {answer.text}
        </p>
      )}

      {answer.streaming ? (
        <span className="t-meta" data-testid="streaming" style={{ color: "var(--mut)" }}>
          thinking…
        </span>
      ) : null}

      {answer.error ? (
        <div data-testid="answer-error" style={{ display: "grid", gap: "var(--sp-2)" }}>
          {/* A plain message, not a code dump: the code is for Pro view. */}
          <p className="t-body" style={{ margin: 0, color: "var(--hot)" }}>
            {answer.error.message}
          </p>
          {onRetry ? <Button tone="hot" onClick={onRetry}>Try again</Button> : null}
        </div>
      ) : null}

      {resolved.length > 0 ? (
        <section data-testid="evidence"
                 style={{ border: "1px solid var(--ln)", borderRadius: "var(--r-md)",
                          padding: "var(--sp-2)" }}>
          <h4 className="t-label" style={{ margin: 0, color: "var(--mut)" }}>Evidence</h4>
          {resolved.map((record) => (
            <div key={evidenceKey(record.kind, record.id)}
                 data-testid={`evidence-${record.kind}-${record.id}`}
                 style={{ display: "grid", gap: "var(--sp-1)",
                          paddingTop: "var(--sp-2)" }}>
              <span className="t-label" style={{ color: "var(--ink)" }}>
                {record.title}
              </span>
              <KeyValueList
                items={record.fields.map((f) => ({
                  key: f.key,
                  value: f.value,
                  onOpen:
                    record.link && onOpenEvidence
                      ? () => onOpenEvidence(record)
                      : undefined,
                }))}
              />
            </div>
          ))}
        </section>
      ) : null}

      {unresolved > 0 ? (
        // The model named evidence the App has no tool result for. Saying so is
        // the honest option; rendering the model's description of it would be
        // letting the model write the evidence.
        <p className="t-meta" data-testid="evidence-unresolved"
           style={{ margin: 0, color: "var(--mut)" }}>
          {unresolved} reference{unresolved === 1 ? "" : "s"} could not be shown,
          because nothing was found for {unresolved === 1 ? "it" : "them"}.
        </p>
      ) : null}

      {answer.flaggedSources.length > 0 ? (
        <p className="t-meta" data-testid="flagged-note"
           style={{ margin: 0, color: "var(--warn)" }}>
          {FLAGGED_DATA_NOTE}
        </p>
      ) : null}

      {pro ? (
        <dl data-testid="pro-details" className="t-meta"
            style={{ margin: 0, color: "var(--mut)" }}>
          <dt>tools</dt>
          <dd>
            {answer.tools.length === 0
              ? "none"
              : answer.tools
                  .map((t) => `${t.name} (${t.status})`)
                  .join(", ")}
          </dd>
          <dt>strategy</dt>
          <dd>{answer.envelope?.strategy_used ?? "unknown"}</dd>
          <dt>confidence</dt>
          <dd>{answer.envelope?.confidence ?? "unknown"}</dd>
        </dl>
      ) : null}

      {!answer.streaming && answer.error === null ? (
        <div data-testid={`vote-${answer.id}`}
             style={{ display: "flex", gap: "var(--sp-2)", alignItems: "center" }}>
          <span className="t-meta" style={{ color: "var(--mut)" }}>{HELPFUL_PROMPT}</span>
          <IconButton
            label={answer.vote === "up" ? "Undo helpful" : "Mark this answer helpful"}
            icon="▲"
            tone={answer.vote === "up" ? "ok" : "neutral"}
            onClick={() => onVote(answer.vote === "up" ? null : "up")}
          />
          <IconButton
            label={answer.vote === "down" ? "Undo not helpful" : "Mark this answer not helpful"}
            icon="▼"
            tone={answer.vote === "down" ? "hot" : "neutral"}
            onClick={() => onVote(answer.vote === "down" ? null : "down")}
          />
          <span className="t-meta" style={{ color: "var(--dim)" }}>
            stays on this machine
          </span>
        </div>
      ) : null}
    </article>
  );
}
