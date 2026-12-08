// A fake `AiService` for building and testing the AI screens with no model and
// no `mock-llm` process — `01-frontend/05-ai-ui`.
//
// It follows the one rule `app/src/testkit` holds to: never fake a capability.
// With no model configured `available()` is false and `ask` yields
// NO_MODEL_CONFIGURED rather than inventing an answer, because an invented
// answer is what teaches a screen to depend on something that was never built.
//
// It lives under the feature's own directory rather than in `app/src/testkit`
// because the AI fakes belong to this section and `testkit` is shared.

import type {
  AiActivity, AiChunk, AiService, AskInput, AiRole, ModelInfo, RouteConfig, Vote,
} from "../types";

export interface FakeAiOptions {
  models?: ModelInfo[];
  routes?: RouteConfig[];
  /**
   * What `ask` yields, in order. A function receives the input so a script can
   * answer differently per question.
   */
  script?: AiChunk[] | ((input: AskInput) => AiChunk[]);
  /** Delay between chunks, so a test can observe a partial answer. */
  chunkDelayMs?: number;
}

export interface FakeAiService extends AiService {
  /** Every ask, in order, so a test can prove the panel asked what it showed. */
  readonly asks: readonly { role: AiRole; input: AskInput }[];
  readonly cancels: number;
  /** Activity records, with the votes applied. Local only, by construction. */
  readonly activity: readonly AiActivity[];
  setModels(models: ModelInfo[]): void;
}

export function createFakeAiService(opts: FakeAiOptions = {}): FakeAiService {
  let models = opts.models ?? [];
  const routes = opts.routes ?? [];
  const asks: { role: AiRole; input: AskInput }[] = [];
  const activity: AiActivity[] = [];
  const listeners = new Set<(a: AiActivity) => void>();
  let cancels = 0;
  let cancelled = false;

  const service: FakeAiService = {
    asks,
    activity,
    get cancels() {
      return cancels;
    },

    setModels(next) {
      models = next;
    },

    available() {
      // D-013: AI is optional. No model means not available, full stop.
      return models.length > 0;
    },

    models: () => models,
    routes: () => routes,

    async *ask(role, input) {
      asks.push({ role, input });
      cancelled = false;

      if (models.length === 0) {
        yield {
          type: "error",
          code: "NO_MODEL_CONFIGURED",
          message: "No AI model added yet.",
        };
        return;
      }

      const script =
        typeof opts.script === "function" ? opts.script(input) : (opts.script ?? []);

      for (const chunk of script) {
        // Cancellation has to be checked BETWEEN chunks, not only at the start:
        // behaviour 9 gives Stop one second, and a generator that only checked
        // up front would keep streaming until the script ran out.
        if (cancelled) return;
        if (opts.chunkDelayMs) {
          await new Promise((r) => setTimeout(r, opts.chunkDelayMs));
        }
        if (cancelled) return;

        if (chunk.type === "done") {
          const model = models[0]!;
          const record: AiActivity = {
            request_id: chunk.request_id,
            role,
            model: model.display,
            locality: model.locality,
            tools: script.filter((c) => c.type === "tool").map((c) => c.name),
            at: "1970-01-01T00:00:00Z",
            vote: null,
          };
          activity.push(record);
          for (const cb of listeners) cb(record);
        }

        yield chunk;
      }
    },

    cancel() {
      cancels += 1;
      cancelled = true;
    },

    onActivity(cb) {
      listeners.add(cb);
      return () => listeners.delete(cb);
    },

    recordVote(requestId: string, vote: Vote | null) {
      const at = activity.findIndex((a) => a.request_id === requestId);
      if (at < 0) {
        // Voting on an answer with no activity record would silently lose the
        // vote, so it is an error rather than a no-op.
        throw new Error(`no AI activity record for request ${requestId}`);
      }
      const updated: AiActivity = { ...activity[at]!, vote };
      activity[at] = updated;
      for (const cb of listeners) cb(updated);
    },
  };

  return service;
}

/** A local model, for the common case. */
export const LOCAL_MODEL: ModelInfo = {
  provider_id: "ollama-home",
  model: "llama3.1:8b",
  display: "llama3.1:8b",
  locality: "local",
  context_tokens: 8192,
  supports_tools: true,
  supports_streaming: true,
  supports_images: false,
};

/** A cloud model, for the badge and privacy paths. */
export const CLOUD_MODEL: ModelInfo = {
  provider_id: "anthropic-main",
  model: "claude-sonnet",
  display: "claude-sonnet",
  locality: "cloud",
  context_tokens: 200000,
  supports_tools: true,
  supports_streaming: true,
  supports_images: true,
};
