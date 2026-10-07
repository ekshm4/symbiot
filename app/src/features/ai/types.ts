// The AI types the App's screens need — `01-frontend/05-ai-ui`.
//
// These come from `00-foundation/contracts/llm-provider-interface.md` (1.1.0)
// and `app-feature-interface.md` §5. They live HERE rather than in
// `app/src/contracts/types.ts` because that file carries the increment-0 subset
// and says a generator will replace it wholesale; adding hand-written AI types
// to it would be something the generator then has to be told about. When the
// generator lands, these move there and this file becomes a re-export.
//
// Two things in here exist for P5 (captured data is never instructions) and
// they are the reason the assistant panel is safe:
//
//   - `AnswerEnvelope.answer` is the model's PROSE. It is rendered as escaped
//     text and never as HTML or markdown-with-HTML.
//   - evidence is an `EvidenceRecord`, built by the App from tool results, and
//     the model only gets to name WHICH records with `evidence_refs`. It can
//     never supply the content of a row, so a model cannot fabricate evidence
//     and cannot smuggle markup through it.

export type Locality = "local" | "cloud";
export type ProviderKind = "openai_compatible" | "anthropic" | "google";

/** llm-provider-interface §3. */
export type AiRole =
  | "explain" | "copilot" | "operator" | "coding" | "summarize"
  | "label_suggest" | "plan_review";

/** llm-provider-interface §6. */
export type ToolStrategy = "native" | "constrained" | "prompted" | "none";

/** llm-provider-interface §5. */
export type AiErrorCode =
  | "NO_MODEL_CONFIGURED" | "PROVIDER_UNREACHABLE" | "AUTH_FAILED"
  | "MODEL_NOT_FOUND" | "CONTEXT_TOO_LONG" | "TOOLS_UNSUPPORTED"
  | "CLOUD_NOT_ALLOWED" | "TIMEOUT" | "RATE_LIMITED";

export interface ProviderConfig {
  id: string;
  kind: ProviderKind;
  base_url: string;
  locality: Locality;
  /** An OS keyring reference. Never the key itself: the webview holds no secrets. */
  api_key_ref?: string;
  enabled: boolean;
}

export interface ModelInfo {
  provider_id: string;
  model: string;
  display: string;
  locality: Locality;
  context_tokens: number;
  supports_tools: boolean;
  supports_streaming: boolean;
  supports_images: boolean;
}

export type RouteMode = "single" | "fallback" | "parallel_compare" | "plan_review";

export interface RouteConfig {
  role: AiRole;
  mode: RouteMode;
  /** Order matters for `fallback`. */
  models: readonly { provider_id: string; model: string }[];
  allow_cloud: boolean;
}

// ---------------------------------------------------------------- evidence
export type EvidenceKind =
  | "event" | "alert" | "destination" | "process" | "check" | "machine";

export interface EvidenceRef {
  kind: EvidenceKind;
  id: string;
}

/**
 * One evidence row, built by the App from a tool result. Every field is plain
 * text that the App escapes on render. `link` is where the fact can be
 * inspected, via `Navigator.go`.
 */
export interface EvidenceRecord {
  kind: EvidenceKind;
  id: string;
  title: string;
  fields: readonly { key: string; value: string }[];
  link?: { viewId: string; params?: Record<string, string> } | null;
}

/** llm-provider-interface §6. */
export interface AnswerEnvelope {
  /** Plain sentences. Rendered escaped, always. */
  answer: string;
  evidence_refs: readonly EvidenceRef[];
  confidence: "low" | "medium" | "high";
  strategy_used: ToolStrategy;
  /** True when the App gathered the facts itself. */
  degraded?: boolean;
}

// ---------------------------------------------------------------- context
export type ContextKind = "screen" | "alert" | "process" | "destination" | "machine";

/** The four kinds "+ Add context" offers (assistant-panel behaviour 2). */
export const ADDABLE_CONTEXT: readonly ContextKind[] = [
  "alert", "process", "destination", "machine",
];

export interface ContextChip {
  id: string;
  kind: ContextKind;
  /** What the chip reads, e.g. "Globe · Moscow · 185.220.101.4". */
  label: string;
}

// ---------------------------------------------------------------- streaming
/**
 * What `AiService.ask` yields. Wider than `app-feature-interface.md` §5's
 * `AiChunk` because the panel has to distinguish App-built facts from model
 * prose; each addition is noted against the spec behaviour that needs it.
 */
export type AiChunk =
  /** Which model answered, for the ModelBadge (behaviour 3). */
  | { type: "model"; model: string; locality: Locality; provider?: string | null }
  /** Model prose, streamed (behaviour 9). Escaped on render. */
  | { type: "text"; text: string }
  /** A tool the Copilot called, shown in Pro view. Read tools only (D-067). */
  | { type: "tool"; name: string; status: string; duration_ms?: number }
  /** An App-built evidence row from a tool result (behaviour 4). */
  | { type: "evidence"; record: EvidenceRecord }
  /**
   * `prompt-injection-defense` flagged captured content in this answer's
   * inputs (behaviour 6). The ENGINE emits this; the model cannot, which is
   * what keeps the note truthful.
   */
  | { type: "data_flagged"; source: string }
  /** The Agent is offline and the answer came from cache (behaviour 9). */
  | { type: "cached"; as_of: string }
  /** The validated envelope, once the model is done. */
  | { type: "envelope"; envelope: AnswerEnvelope }
  | { type: "done"; request_id: string }
  | { type: "error"; code: AiErrorCode | string; message: string };

export interface AskInput {
  question: string;
  context: readonly ContextChip[];
}

export type Vote = "up" | "down";

/** app-feature-interface §5, plus the local-only helpful vote (behaviour 10). */
export interface AiActivity {
  request_id: string;
  role: AiRole;
  model: string;
  locality: Locality;
  tools: readonly string[];
  at: string;
  /** null once a vote is withdrawn. Stored on this machine only (P1). */
  vote?: Vote | null;
}

export interface AiService {
  /** False with no model configured. Callers show the empty state, never throw. */
  available(role?: AiRole): boolean;
  models(): readonly ModelInfo[];
  routes(): readonly RouteConfig[];
  ask(role: AiRole, input: AskInput): AsyncIterable<AiChunk>;
  /** Behaviour 9: cancels the in-flight answer. */
  cancel(): void;
  onActivity(cb: (a: AiActivity) => void): () => void;
  /**
   * Behaviour 10: records the thumbs against the activity record, on this
   * machine. There is no remote call here and there must never be one.
   */
  recordVote(requestId: string, vote: Vote | null): void;
}
