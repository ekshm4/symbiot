import type { Theme, ExperienceMode, DemoState } from '../types';

export type EndpointKind = 'ollama' | 'openai' | 'anthropic' | 'daemon';
export interface Endpoint {
  id: string;
  name: string;
  kind: EndpointKind;
  url: string;
  models: string[];
  credentialStored?: boolean;
}
export interface Settings {
  version: 1;
  appearance: { theme: Theme; mode: ExperienceMode; direction: number; sidebar: boolean };
  assistant: { enabled: boolean; endpointId: string; model: string; includeContext: boolean; timeout: number };
  capture: { startup: DemoState };
  endpoints: Endpoint[];
}
export const SETTINGS_KEY = 'symbiot-settings-v1';
const credentials = new Map<string, string>();
export const setCredential = (id: string, key: string) => key.trim() ? credentials.set(id, key.trim()) : credentials.delete(id);
export const getCredential = (id: string) => credentials.get(id) || '';
export const clearCredentials = () => credentials.clear();
export const kinds: Record<EndpointKind, string> = { ollama: 'Ollama', openai: 'OpenAI-compatible', anthropic: 'Anthropic', daemon: 'Symbiot daemon' };

export function defaults(): Settings {
  return {
    version: 1,
    appearance: { theme: 'light', mode: 'Simple', direction: 1, sidebar: true },
    assistant: { enabled: false, endpointId: 'ollama-local', model: '', includeContext: false, timeout: 60 },
    capture: { startup: 'live' },
    endpoints: [{ id: 'ollama-local', name: 'Ollama on this PC', kind: 'ollama', url: 'http://127.0.0.1:11434', models: [] }],
  };
}

export function localHost(host: string): boolean {
  host = host.replace(/^\[|\]$/g, '').toLowerCase();
  if (host === 'localhost' || host.endsWith('.localhost') || host.endsWith('.local') || host === '::1') return true;
  if (host.startsWith('fc') || host.startsWith('fd') || host.startsWith('fe80:')) return host.includes(':');
  const octets = host.split('.').map(Number);
  return octets.length === 4 && octets.every(n => Number.isInteger(n) && n >= 0 && n <= 255) &&
    (octets[0] === 127 || octets[0] === 10 || (octets[0] === 192 && octets[1] === 168) || (octets[0] === 172 && octets[1] >= 16 && octets[1] <= 31) || (octets[0] === 169 && octets[1] === 254));
}

export function normalizeUrl(raw: string): string {
  const input = raw.trim();
  if (!input) throw new Error('Enter an endpoint address.');
  let url: URL;
  try { url = new URL(input.includes('://') ? input : 'http://' + input); }
  catch { throw new Error('Enter a valid address, such as 192.168.1.23:14234.'); }
  if (!['http:', 'https:'].includes(url.protocol)) throw new Error('Use an HTTP or HTTPS endpoint.');
  if (url.username || url.password || url.search || url.hash) throw new Error('Keep credentials, query strings, and fragments out of the endpoint URL.');
  if (url.protocol === 'http:' && !localHost(url.hostname)) throw new Error('Hosted endpoints require HTTPS. HTTP is available for localhost and private LAN addresses.');
  // OpenRouter serves its OpenAI-compatible API under /api/v1. People often
  // paste the website root, the generic /v1 path, or a docs resource URL.
  if (url.hostname.toLowerCase() === 'openrouter.ai') {
    const path = url.pathname.replace(/\/+$/, '');
    if (['', '/v1', '/api', '/api/v1/models', '/api/v1/chat/completions'].includes(path)) url.pathname = '/api/v1';
  }
  return url.toString().replace(/\/+$/, '');
}

function object(value: unknown): Record<string, unknown> {
  if (!value || typeof value !== 'object' || Array.isArray(value)) throw new Error('Invalid settings document.');
  return value as Record<string, unknown>;
}
function text(value: unknown, label: string, max = 200): string {
  if (typeof value !== 'string' || !value.trim() || value.length > max) throw new Error(`Invalid ${label}.`);
  return value.trim();
}
export function validateSettings(value: unknown): Settings {
  const data = object(value);
  if (data.version !== 1) throw new Error('This settings version is not supported.');
  const appearance = object(data.appearance), assistant = object(data.assistant), capture = object(data.capture);
  if (!['light', 'dark'].includes(String(appearance.theme)) || !['Simple', 'Pro'].includes(String(appearance.mode)) || typeof appearance.direction !== 'number' || ![0, 1, 2].includes(appearance.direction) || typeof appearance.sidebar !== 'boolean') throw new Error('Invalid appearance settings.');
  if (!Array.isArray(data.endpoints) || data.endpoints.length > 50) throw new Error('Settings may contain up to 50 endpoints.');
  const ids = new Set<string>();
  const endpoints: Endpoint[] = data.endpoints.map(raw => {
    const item = object(raw), id = text(item.id, 'endpoint ID');
    if (ids.has(id)) throw new Error('Endpoint IDs must be unique.');
    ids.add(id);
    const kind = text(item.kind, 'endpoint type') as EndpointKind;
    if (!Object.hasOwn(kinds, kind)) throw new Error('Unknown endpoint type.');
    if (!Array.isArray(item.models) || item.models.length > 2000) throw new Error('Invalid model list.');
    return { id, name: text(item.name, 'endpoint name', 80), kind, url: normalizeUrl(text(item.url, 'endpoint URL', 2048)), models: [...new Set(item.models.map(v => text(v, 'model ID')))], credentialStored: item.credentialStored === true };
  });
  if (typeof assistant.enabled !== 'boolean' || typeof assistant.includeContext !== 'boolean' || typeof assistant.endpointId !== 'string' || typeof assistant.model !== 'string' || assistant.model.length > 200 || typeof assistant.timeout !== 'number' || !Number.isInteger(assistant.timeout) || assistant.timeout < 10 || assistant.timeout > 300) throw new Error('Invalid assistant settings.');
  const selected = endpoints.find(e => e.id === assistant.endpointId);
  if (assistant.enabled && (!selected || selected.kind === 'daemon' || !assistant.model.trim())) throw new Error('Choose an AI endpoint and model before enabling connected AI.');
  if (!['live', 'loading', 'paused', 'offline', 'empty'].includes(String(capture.startup))) throw new Error('Invalid startup state.');
  // Reconstruct known fields: imported secrets and unrelated properties are never retained.
  return {
    version: 1,
    appearance: { theme: appearance.theme as Theme, mode: appearance.mode as ExperienceMode, direction: Number(appearance.direction), sidebar: appearance.sidebar },
    assistant: { enabled: assistant.enabled, endpointId: assistant.endpointId, model: assistant.model.trim(), includeContext: assistant.includeContext, timeout: assistant.timeout },
    capture: { startup: capture.startup as DemoState }, endpoints,
  };
}
export function loadSettings(): Settings {
  try { const value = localStorage.getItem(SETTINGS_KEY); if (value) return validateSettings(JSON.parse(value)); } catch { /* Use the recoverable defaults for a damaged document. */ }
  const result = defaults();
  try {
    const old = JSON.parse(localStorage.getItem('symbiot-redesign') || '{}');
    if (['light', 'dark'].includes(old.theme)) result.appearance.theme = old.theme;
    if (['Simple', 'Pro'].includes(old.mode)) result.appearance.mode = old.mode;
    if ([0, 1, 2].includes(old.dir)) result.appearance.direction = old.dir;
  } catch { /* No previous preferences. */ }
  return result;
}
export function saveSettings(value: Settings): Settings {
  const valid = validateSettings(value);
  localStorage.setItem(SETTINGS_KEY, JSON.stringify(valid));
  return valid;
}
export function exportSettings(value: Settings): string { const valid = validateSettings(value); return JSON.stringify({ ...valid, endpoints: valid.endpoints.map(({ credentialStored: _stored, ...endpoint }) => endpoint) }, null, 2); }
