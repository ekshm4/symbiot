// Where the Assistant's model lives, and what it is allowed to be.
//
// Ported from the design's `settings/config.ts`. Two things are deliberately
// stricter here than in the prototype:
//
//   * an endpoint on plain HTTP is only accepted for loopback and private LAN
//     addresses — a hosted provider over http:// would put the question, the
//     context and the API key on the wire in clear;
//   * the API key is held in memory for the session only. It is never written
//     to the settings store and never included in an export, because an export
//     is a file people mail to themselves.
//
// The important consequence of this file is P1: Symbiot says "nothing leaves
// this machine", and a hosted model makes that false. So `isLocal` is computed
// here, and the status bar's claim is derived from it rather than hard-coded.

import type { SettingsStore } from "../../shell/settings";

export type EndpointKind = "ollama" | "openai" | "anthropic";

export interface Endpoint {
  id: string;
  name: string;
  kind: EndpointKind;
  /** Normalised, no trailing slash, no credentials, no query. */
  url: string;
  /** Model ids discovered or typed, saved so the picker has them offline. */
  models: string[];
}

export interface AiSettings {
  version: 1;
  /** Off until a human turns it on. Nothing is sent before that. */
  enabled: boolean;
  endpointId: string;
  model: string;
  /** Whether the screen name and context chips go with the question. */
  includeContext: boolean;
  /** Seconds. A local model that has to load is slow the first time. */
  timeoutSec: number;
  endpoints: Endpoint[];
}

export const KINDS: Record<EndpointKind, string> = {
  ollama: "Ollama",
  openai: "OpenAI-compatible",
  anthropic: "Anthropic",
};

/** The design's quick-add presets. */
export const PRESETS: ReadonlyArray<{ id: string; name: string; kind: EndpointKind; url: string }> = [
  { id: "ollama", name: "Ollama", kind: "ollama", url: "http://127.0.0.1:11434" },
  { id: "lmstudio", name: "LM Studio", kind: "openai", url: "http://127.0.0.1:1234/v1" },
  { id: "openai", name: "OpenAI", kind: "openai", url: "https://api.openai.com/v1" },
  { id: "anthropic", name: "Anthropic", kind: "anthropic", url: "https://api.anthropic.com/v1" },
];

/** The store key. One JSON blob, under the same dotted namespace as the rest. */
export const AI_SETTING = "ai.assistant";

export function aiDefaults(): AiSettings {
  return {
    version: 1,
    enabled: false,
    endpointId: "ollama-local",
    model: "",
    includeContext: false,
    timeoutSec: 60,
    endpoints: [{
      id: "ollama-local", name: "Ollama on this machine", kind: "ollama",
      url: "http://127.0.0.1:11434", models: [],
    }],
  };
}

// ---------------------------------------------------------------- credentials

const credentials = new Map<string, string>();

/** Session only. Never written to the store, never exported. */
export function setCredential(id: string, key: string): void {
  const k = key.trim();
  if (k) credentials.set(id, k);
  else credentials.delete(id);
}
export function getCredential(id: string): string {
  return credentials.get(id) ?? "";
}
export function clearCredentials(): void {
  credentials.clear();
}

// ---------------------------------------------------------------- addresses

/** Loopback, link-local, or an RFC 1918 / ULA address: this machine or its LAN. */
export function isLocalHost(host: string): boolean {
  const h = host.replace(/^\[|\]$/g, "").toLowerCase();
  if (h === "localhost" || h.endsWith(".localhost") || h.endsWith(".local") || h === "::1") {
    return true;
  }
  if (h.includes(":")) {
    return h.startsWith("fc") || h.startsWith("fd") || h.startsWith("fe80:");
  }
  const o = h.split(".").map(Number);
  if (o.length !== 4 || !o.every((n) => Number.isInteger(n) && n >= 0 && n <= 255)) return false;
  return (
    o[0] === 127 || o[0] === 10
    || (o[0] === 192 && o[1] === 168)
    || (o[0] === 172 && o[1] >= 16 && o[1] <= 31)
    || (o[0] === 169 && o[1] === 254)
  );
}

/** Whether using this endpoint keeps everything on this machine or its LAN. */
export function isLocalEndpoint(e: Endpoint | undefined): boolean {
  if (!e) return true;
  try {
    return isLocalHost(new URL(e.url).hostname);
  } catch {
    return false;
  }
}

export function normalizeUrl(raw: string): string {
  const input = raw.trim();
  if (!input) throw new Error("Enter an endpoint address.");
  let url: URL;
  try {
    url = new URL(input.includes("://") ? input : `http://${input}`);
  } catch {
    throw new Error("Enter a valid address, such as 192.168.1.23:11434.");
  }
  if (url.protocol !== "http:" && url.protocol !== "https:") {
    throw new Error("Use an HTTP or HTTPS endpoint.");
  }
  if (url.username || url.password || url.search || url.hash) {
    throw new Error("Keep credentials, query strings and fragments out of the address.");
  }
  if (url.protocol === "http:" && !isLocalHost(url.hostname)) {
    // The question, the context and the key would all be readable on the way.
    throw new Error(
      "A hosted endpoint must be HTTPS. Plain HTTP is allowed only for this "
      + "machine and private LAN addresses.",
    );
  }
  return url.toString().replace(/\/+$/, "");
}

// ---------------------------------------------------------------- validation

function asObject(v: unknown): Record<string, unknown> {
  if (!v || typeof v !== "object" || Array.isArray(v)) throw new Error("Invalid settings.");
  return v as Record<string, unknown>;
}

function asText(v: unknown, what: string, max = 200): string {
  if (typeof v !== "string" || !v.trim() || v.length > max) throw new Error(`Invalid ${what}.`);
  return v.trim();
}

/**
 * Rebuild the settings from known fields only.
 *
 * Reconstructed rather than spread: an imported file is untrusted input (P5),
 * and anything it carries that this type does not name — an `apiKey`, say — is
 * dropped here rather than silently stored.
 */
export function validateAi(value: unknown): AiSettings {
  const d = asObject(value);
  if (d.version !== 1) throw new Error("This settings version is not supported.");
  if (!Array.isArray(d.endpoints) || d.endpoints.length > 50) {
    throw new Error("Settings may hold up to 50 endpoints.");
  }
  const ids = new Set<string>();
  const endpoints: Endpoint[] = d.endpoints.map((raw) => {
    const e = asObject(raw);
    const id = asText(e.id, "endpoint id");
    if (ids.has(id)) throw new Error("Endpoint ids must be unique.");
    ids.add(id);
    const kind = asText(e.kind, "endpoint type") as EndpointKind;
    if (!Object.hasOwn(KINDS, kind)) throw new Error("Unknown endpoint type.");
    if (!Array.isArray(e.models) || e.models.length > 2000) throw new Error("Invalid model list.");
    return {
      id,
      name: asText(e.name, "endpoint name", 80),
      kind,
      url: normalizeUrl(asText(e.url, "endpoint address", 2048)),
      models: [...new Set(e.models.map((m) => asText(m, "model id")))],
    };
  });

  const enabled = d.enabled === true;
  const endpointId = typeof d.endpointId === "string" ? d.endpointId : "";
  const model = typeof d.model === "string" ? d.model.trim() : "";
  if (model.length > 200) throw new Error("Invalid model id.");
  const timeoutSec = typeof d.timeoutSec === "number" ? d.timeoutSec : 60;
  if (!Number.isInteger(timeoutSec) || timeoutSec < 10 || timeoutSec > 300) {
    throw new Error("The timeout must be between 10 and 300 seconds.");
  }
  const selected = endpoints.find((e) => e.id === endpointId);
  if (enabled && (!selected || !model)) {
    throw new Error("Choose an endpoint and a model before turning the assistant on.");
  }

  return {
    version: 1, enabled, endpointId, model,
    includeContext: d.includeContext === true,
    timeoutSec, endpoints,
  };
}

// ---------------------------------------------------------------- the store

export function loadAi(settings: SettingsStore): AiSettings {
  const raw = settings.get<unknown>(AI_SETTING);
  if (raw === undefined) return aiDefaults();
  try {
    return validateAi(raw);
  } catch {
    // A damaged or hand-edited blob falls back to the defaults rather than
    // taking the Assistant down with it. The user's own file is still there.
    return aiDefaults();
  }
}

export function saveAi(settings: SettingsStore, value: AiSettings): AiSettings {
  const valid = validateAi(value);
  settings.set(AI_SETTING, valid);
  return valid;
}

/** The JSON an export writes. Keys are not in it, because they are not in it. */
export function exportAi(value: AiSettings): string {
  return JSON.stringify(validateAi(value), null, 2);
}

/** What the Assistant badge says. */
export function assistantLabel(ai: AiSettings): string {
  if (!ai.enabled) return "NO MODEL CONFIGURED";
  const e = ai.endpoints.find((x) => x.id === ai.endpointId);
  if (!e) return "NO ENDPOINT SELECTED";
  return `${isLocalEndpoint(e) ? "LOCAL" : "HOSTED"} · ${ai.model}`;
}

/** True when nothing the Assistant does would leave this machine or its LAN. */
export function staysOnThisMachine(ai: AiSettings): boolean {
  if (!ai.enabled) return true;
  return isLocalEndpoint(ai.endpoints.find((e) => e.id === ai.endpointId));
}

