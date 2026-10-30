import { afterEach, expect, it, vi } from 'vitest';
import { discoverModels } from './connection';
import { clearCredentials, setCredential, type Endpoint } from './config';

afterEach(() => { vi.unstubAllGlobals(); clearCredentials(); });

it('discovers OpenRouter models at the API path with the session key', async () => {
  const fetcher = vi.fn().mockResolvedValue(new Response(JSON.stringify({ data: [{ id: 'openai/gpt-4o' }] }), { status: 200, headers: { 'Content-Type': 'application/json' } }));
  vi.stubGlobal('fetch', fetcher);
  const endpoint: Endpoint = { id: 'openrouter-test', name: 'OpenRouter', kind: 'openai', url: 'https://openrouter.ai/v1', models: [] };
  setCredential(endpoint.id, 'test-session-key');
  expect(await discoverModels(endpoint, 20)).toEqual(['openai/gpt-4o']);
  expect(fetcher).toHaveBeenCalledTimes(1);
  const [url, options] = fetcher.mock.calls[0];
  expect(url).toBe('https://openrouter.ai/api/v1/models');
  expect(options.headers.Authorization).toBe('Bearer test-session-key');
});

it('explains an OpenRouter 429 without repeating a generic server error', async () => {
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('{}', { status: 429 })));
  const endpoint: Endpoint = { id: 'openrouter-test', name: 'OpenRouter', kind: 'openai', url: 'https://openrouter.ai/api/v1', models: [] };
  await expect(discoverModels(endpoint, 20)).rejects.toThrow('Provider rate limit reached (HTTP 429). Wait and retry, choose another model, or check your provider usage and limits.');
});
