// Provider presets — `01-frontend/05-ai-ui/model-settings-ui`, behaviour 1:
// "Presets prefill base URLs (Ollama `http://127.0.0.1:11434/v1`, LM Studio
// `http://127.0.0.1:1234/v1`)."
//
// The presets exist so a non-coder never has to know what a base URL is. The
// two local ones are first because they are the ones that keep P1 true.

import type { Locality, ProviderKind } from "../types";

export interface ProviderPreset {
  id: string;
  /** What the user picks, in their words. */
  label: string;
  kind: ProviderKind;
  /** Prefilled URL, or "" when only the user can know it. */
  base_url: string;
  /** null when it depends on the URL the user types. */
  locality: Locality | null;
  /** Whether a key is needed. The key itself never enters the webview. */
  needsKey: boolean;
  hint: string;
}

export const PROVIDER_PRESETS: readonly ProviderPreset[] = [
  {
    id: "ollama",
    label: "Ollama (on this machine)",
    kind: "openai_compatible",
    base_url: "http://127.0.0.1:11434/v1",
    locality: "local",
    needsKey: false,
    hint: "Runs on this machine — nothing leaves it.",
  },
  {
    id: "lmstudio",
    label: "LM Studio (on this machine)",
    kind: "openai_compatible",
    base_url: "http://127.0.0.1:1234/v1",
    locality: "local",
    needsKey: false,
    hint: "Runs on this machine — nothing leaves it.",
  },
  {
    id: "openai_compatible",
    label: "Another OpenAI-compatible address",
    kind: "openai_compatible",
    // Deliberately empty. Guessing a URL here would either be wrong or send
    // the user's questions somewhere they did not choose.
    base_url: "",
    locality: null,
    needsKey: false,
    hint: "Anything that speaks the OpenAI API. Local or not, depending on the address.",
  },
  {
    id: "anthropic",
    label: "Anthropic",
    kind: "anthropic",
    base_url: "https://api.anthropic.com",
    locality: "cloud",
    needsKey: true,
    hint: "Sends your question to Anthropic, redacted first.",
  },
  {
    id: "google",
    label: "Google",
    kind: "google",
    base_url: "https://generativelanguage.googleapis.com",
    locality: "cloud",
    needsKey: true,
    hint: "Sends your question to Google, redacted first.",
  },
];

const LOOPBACK = /^(127\.\d+\.\d+\.\d+|localhost|\[?::1\]?|0\.0\.0\.0)$/i;
const PRIVATE_LAN =
  /^(10\.\d+\.\d+\.\d+|192\.168\.\d+\.\d+|172\.(1[6-9]|2\d|3[01])\.\d+\.\d+|.+\.local)$/i;

/**
 * `llm-provider-interface.md` §1: locality is "auto-detected from base_url host
 * (loopback/LAN = local), user may override to 'cloud' only".
 *
 * Anything unrecognised — including a URL that does not parse — is CLOUD. The
 * failure modes are not symmetric: calling a cloud endpoint "local" tells the
 * user nothing leaves their machine while it does, and that is the one claim
 * the whole product rests on.
 */
export function localityForBaseUrl(url: string): Locality {
  let host: string;
  try {
    host = new URL(url).hostname;
  } catch {
    return "cloud";
  }
  if (host === "") return "cloud";
  if (LOOPBACK.test(host)) return "local";
  if (PRIVATE_LAN.test(host)) return "local";
  return "cloud";
}

/**
 * The locality to show for a preset and the URL currently in the form. A preset
 * with a fixed locality keeps it; "cloud" can never be downgraded to "local" by
 * typing a loopback address into Anthropic's form.
 */
export function presetLocality(preset: ProviderPreset, baseUrl: string): Locality {
  if (preset.locality === "cloud") return "cloud";
  if (preset.locality === "local") return "local";
  return localityForBaseUrl(baseUrl);
}
