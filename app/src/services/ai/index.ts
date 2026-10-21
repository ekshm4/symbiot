// `AiService` — the App's one way to reach a model.
//
// Everything goes through the Rust engine (`src-tauri/src/ai/`): the role
// picks a versioned prompt file, captured data is wrapped as data, and the
// text is guarded for the endpoint's locality before anything leaves. The
// previous path — a `fetch` in `settings/connection.ts` with its system
// prompt written inline — had none of that, and two paths to a model means
// two sets of rules, one of which nobody is maintaining.

import { invoke } from "@tauri-apps/api/core";
import { getCredential, type Endpoint as StoredEndpoint, type Settings } from "../../design/settings/config";

/** Which prompt, which tools, which rules. */
export type AiRole =
  | "explain" | "copilot" | "operator" | "coding"
  | "summarize" | "label_suggest" | "plan_review";

/** Captured data the answer should be about. Never instruction. */
export interface ContextBlock {
  /** Where it came from — "terminal output", "alert", "process tree". */
  source: string;
  text: string;
}

export interface Turn {
  role: "user" | "assistant";
  content: string;
}

export interface AskAnswer {
  text: string;
  /** Decided by the engine from the endpoint, not by the caller. */
  locality: "local" | "cloud";
  model: string;
  /** Which prompt file produced this. */
  promptVersion: number;
  /** Values the guard masked before the prompt left the machine. */
  redactions: number;
  /** Context that reads like instructions — a warning, not a defence. */
  flagged: string[];
}

export interface RoleStatus {
  role: AiRole;
  ready: boolean;
  version?: number;
  error?: string;
}

/**
 * The endpoint the engine should use, from the settings the user already
 * filled in. The API key travels per call and is never stored.
 */
function endpointFor(settings: Settings): { endpoint: object; timeout: number } {
  const chosen: StoredEndpoint | undefined = settings.endpoints.find(
    (e) => e.id === settings.assistant.endpointId,
  );
  if (!chosen) throw new Error("Choose an AI endpoint in Settings → AI models.");
  if (!settings.assistant.model.trim()) throw new Error("Choose a model in Settings → AI models.");
  return {
    endpoint: {
      id: chosen.id,
      kind: chosen.kind,
      baseUrl: chosen.url,
      model: settings.assistant.model,
      apiKey: getCredential(chosen.id) || null,
      markedCloud: false,
    },
    timeout: settings.assistant.timeout,
  };
}

/** Whether a model is configured and switched on. */
export function available(settings: Settings): boolean {
  return (
    settings.assistant.enabled
    && !!settings.assistant.model.trim()
    && settings.endpoints.some((e) => e.id === settings.assistant.endpointId)
  );
}

export async function ask(
  settings: Settings,
  role: AiRole,
  prompt: string,
  context: ContextBlock[] = [],
  history: Turn[] = [],
): Promise<AskAnswer> {
  if (!available(settings)) {
    throw new Error("Choose and enable an AI model in Settings → AI models first.");
  }
  const { endpoint, timeout } = endpointFor(settings);
  return invoke<AskAnswer>("ai_ask", {
    request: { role, prompt, context, history, endpoint, timeout },
  });
}

/** Which roles this build can serve. A missing prompt file shows up here. */
export async function roles(): Promise<RoleStatus[]> {
  try {
    return await invoke<RoleStatus[]>("ai_roles");
  } catch {
    // No native side: a browser dev session. No role is servable there, and
    // saying so is better than an empty list that reads as "none configured".
    return [];
  }
}
