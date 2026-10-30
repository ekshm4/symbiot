import { afterEach, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { defaults, exportSettings, loadSettings, saveSettings, type Endpoint } from './config';
import { discoverModels } from './connection';
import { deleteEndpointKey, endpointKeyAvailable, saveEndpointKey } from './credentialStore';

const keyring = vi.hoisted(() => new Map<string, { url: string; kind: string; key: string }>());
vi.mock('@tauri-apps/api/core', () => ({
  isTauri: () => true,
  invoke: vi.fn(async (command: string, args: Record<string, any>) => {
    if (command === 'credential_set') {
      keyring.set(args.endpointId, { url: args.baseUrl, kind: args.kind, key: args.key });
      return;
    }
    if (command === 'credential_has') {
      const saved = keyring.get(args.endpointId);
      return !!saved && saved.url === args.baseUrl && saved.kind === args.kind;
    }
    if (command === 'credential_delete') { keyring.delete(args.endpointId); return; }
    if (command === 'endpoint_request') return { data: [{ id: 'minimax/minimax-m2:free' }] };
    throw new Error('Unexpected desktop command: ' + command);
  }),
}));
afterEach(() => { keyring.clear(); localStorage.clear(); vi.clearAllMocks(); });

it('keeps a desktop key available after settings reload without writing it into settings or export', async () => {
  const endpoint: Endpoint = { id: 'openrouter-test', name: 'OpenRouter', kind: 'openai', url: 'https://openrouter.ai/api/v1', models: [], credentialStored: true };
  expect(await saveEndpointKey(endpoint, 'test-api-key')).toBe(true);
  const settings = defaults(); settings.endpoints = [endpoint];
  saveSettings(settings);
  const reloaded = loadSettings().endpoints[0];
  expect(reloaded).toMatchObject({ id: endpoint.id, credentialStored: true });
  expect(localStorage.getItem('symbiot-settings-v1')).not.toContain('test-api-key');
  expect(exportSettings(settings)).not.toContain('credentialStored');
  expect(await endpointKeyAvailable(reloaded)).toBe(true);
  expect(await discoverModels(reloaded, 20)).toEqual(['minimax/minimax-m2:free']);
  expect(invoke).toHaveBeenCalledWith('endpoint_request', { request: expect.objectContaining({ endpointId: endpoint.id, apiKey: null }) });
});

it('rejects a saved key for an edited provider address and removes it when deleted', async () => {
  const endpoint: Endpoint = { id: 'custom-id', name: 'Provider', kind: 'openai', url: 'https://openrouter.ai/api/v1', models: [], credentialStored: true };
  await saveEndpointKey(endpoint, 'test-api-key');
  expect(await endpointKeyAvailable({ ...endpoint, url: 'https://other.example/v1' })).toBe(false);
  expect(await endpointKeyAvailable({ ...endpoint, kind: 'anthropic' })).toBe(false);
  await deleteEndpointKey(endpoint.id);
  expect(await endpointKeyAvailable(endpoint)).toBe(false);
});

it('explains a legacy OpenRouter 401 before sending a keyless desktop request', async () => {
  const endpoint: Endpoint = { id: 'old-openrouter', name: 'OpenRouter', kind: 'openai', url: 'https://openrouter.ai/api/v1', models: [] };
  await expect(discoverModels(endpoint, 20)).rejects.toThrow('No API key is saved for OpenRouter');
  expect(invoke).not.toHaveBeenCalled();
});
