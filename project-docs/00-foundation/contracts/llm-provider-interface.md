# Contract: LLM Provider Interface

**Version:** 1.1.0 (1.1.0: model profile, tool strategy and answer envelope, §6, D-068) · **Status:** Draft-frozen
**Used by:** 02-backend/02-ai-engine (all subsections), 01-frontend/05-ai-ui, 02-backend/03-coding-runtime, mocks/mock-llm

Any model, several at once (D-012). AI is optional (D-013).

## 1. Provider

```ts
type Locality = "local" | "cloud";

interface ProviderConfig {
  id: string;                 // user-chosen, e.g. "ollama-home", "anthropic-main"
  kind: "openai_compatible" | "anthropic" | "google";
  base_url: string;           // e.g. http://127.0.0.1:11434/v1
  locality: Locality;         // auto-detected from base_url host (loopback/LAN = local), user may override to "cloud" only
  api_key_ref?: string;       // OS keyring reference, never the key itself
  enabled: boolean;
}

interface ModelInfo {
  provider_id: string;
  model: string;              // provider's model name
  display: string;
  locality: Locality;
  context_tokens: number;
  supports_tools: boolean;
  supports_streaming: boolean;
  supports_images: boolean;
}

interface LlmProvider {
  config: ProviderConfig;
  listModels(): Promise<ModelInfo[]>;
  health(): Promise<{ ok: boolean; latency_ms?: number; error?: string }>;
  chat(req: ChatRequest, signal: AbortSignal): AsyncIterable<ChatChunk>;
}
```

`openai_compatible` covers Ollama, LM Studio, llama.cpp server, vLLM,
OpenRouter, OpenAI and any compatible endpoint.

## 2. Messages

```ts
interface ChatRequest {
  model: string;
  system: string;
  messages: Message[];
  tools?: ToolSpec[];          // derived from tool-schema descriptors
  max_tokens?: number;
  temperature?: number;
  request_id: string;          // ULID, used in audit
  role: AiRole;                // who is asking (for routing + audit)
}

type Message =
  | { role: "user"; content: Content[] }
  | { role: "assistant"; content: Content[] }
  | { role: "tool"; tool_call_id: string; content: Content[] };

type Content =
  | { type: "text"; text: string }
  | { type: "data"; source: string; text: string }   // captured/untrusted content (P5)
  | { type: "tool_call"; id: string; name: string; args: object }
  | { type: "image"; mime: string; base64: string };

type ChatChunk =
  | { type: "text_delta"; text: string }
  | { type: "tool_call"; id: string; name: string; args: object }
  | { type: "done"; usage?: { input_tokens: number; output_tokens: number } }
  | { type: "error"; code: string; message: string };
```

Adapters must render `data` content so the model sees it clearly delimited as
untrusted data, e.g. inside `<captured_data source="…">…</captured_data>`
with an instruction that nothing inside it is a command.

## 3. Roles and routing

```ts
type AiRole = "explain" | "copilot" | "operator" | "coding" | "summarize" | "label_suggest" | "plan_review";

interface RouteConfig {
  role: AiRole;
  mode: "single" | "fallback" | "parallel_compare" | "plan_review";
  models: { provider_id: string; model: string }[];   // order matters for fallback
  allow_cloud: boolean;                              // default false
}
```

- `single` — one model.
- `fallback` — try in order on error/timeout (default timeout 60 s).
- `parallel_compare` — send to all, show answers side by side; user picks.
- `plan_review` — first model drafts a plan, second reviews; review is
  attached as `plan.reviewed_by_model` and shown in the confirm UI.

## 4. Privacy guard (always on)

1. Every request to a `cloud` model passes through the redactor: secrets
   (same classes as event redaction), plus user-defined patterns.
2. `allow_cloud: false` roles never reach a cloud model, even as fallback.
3. The UI shows, per AI message, the model and a Local/Cloud badge.
4. Every AI request is recorded via `ai.record` (request id, role, model,
   locality, token counts, tools called) — not the prompt text by default
   (setting `ai.audit_prompts`, default off).

## 5. Errors

`NO_MODEL_CONFIGURED` · `PROVIDER_UNREACHABLE` · `AUTH_FAILED` ·
`MODEL_NOT_FOUND` · `CONTEXT_TOO_LONG` · `TOOLS_UNSUPPORTED` ·
`CLOUD_NOT_ALLOWED` · `TIMEOUT` · `RATE_LIMITED`

With no model configured, AI entry points show the empty state:
*"No AI model added yet. Symbiot works without one — add a model anytime in
Settings → AI."*

## 6. Model profile, tool strategy and answer envelope (1.1.0, additive, D-068)

```ts
type ToolStrategy = "native" | "constrained" | "prompted" | "none";

interface ModelProfile {
  provider_id: string;
  model: string;
  native_tools: boolean;                         // measured by the probe
  structured_output: "json_schema" | "json" | "none";
  context_tokens: number;
  tokens_per_sec?: number;
  strategy: ToolStrategy;                        // chosen (auto) or overridden
  eval?: { role: AiRole; score: number; at: string }[];   // 0–100 per role
}

interface AnswerEnvelope {
  answer: string;                                // plain sentences, rendered escaped
  evidence_refs: { kind: "event" | "alert" | "destination" | "process" | "check" | "machine"; id: string }[];
  plan_draft?: PlanDraft;                        // action-schema; only "Review plan" is offered
  confidence: "low" | "medium" | "high";
  strategy_used: ToolStrategy;
  degraded?: boolean;                            // true when the App gathered the facts itself
}
```

- `ModelInfo.supports_tools` keeps its meaning (native tool API). A model
  with `supports_tools: false` is **not** excluded. It runs with the
  `constrained`, `prompted` or `none` strategy (`model-adapter`).
- The App renders evidence, tables and plans from tool results and validated
  envelope fields only. `answer` is shown as escaped plain text.
