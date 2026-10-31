import { afterEach, expect, it, vi } from 'vitest';
import { complete, discoverModels } from './connection';
import { clearCredentials, defaults, setCredential, type Endpoint } from './config';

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

it('normalizes a native function call into the coding step protocol', async () => {
  const endpoint:Endpoint={id:'native-coding-test',name:'Native',kind:'openai',url:'http://127.0.0.1:11435/v1',models:[]};
  const settings=defaults();settings.endpoints=[endpoint];settings.assistant={...settings.assistant,enabled:true,endpointId:endpoint.id,model:'native-test'};
  const fetcher=vi.fn().mockResolvedValue(new Response(JSON.stringify({choices:[{message:{tool_calls:[{function:{name:'submit_coding_step',arguments:'{"tool":"list_dir","args":{"path":"."}}'}}]}}]}),{status:200}));
  vi.stubGlobal('fetch',fetcher);
  expect(await complete(settings,[{role:'user',content:'inspect'}],'',undefined,'coding')).toBe('{"tool":"list_dir","args":{"path":"."}}');
  expect(JSON.parse(fetcher.mock.calls[0][1].body).tools[0].function.name).toBe('submit_coding_step');
});

it('falls back to structured JSON when native tools are rejected', async () => {
  const endpoint:Endpoint={id:'structured-coding-test',name:'Structured',kind:'openai',url:'http://127.0.0.1:11436/v1',models:[]};
  const settings=defaults();settings.endpoints=[endpoint];settings.assistant={...settings.assistant,enabled:true,endpointId:endpoint.id,model:'structured-test'};
  const fetcher=vi.fn()
    .mockResolvedValueOnce(new Response('{}',{status:400}))
    .mockResolvedValueOnce(new Response(JSON.stringify({choices:[{message:{content:'{"plan":["read it"]}'}}]}),{status:200}));
  vi.stubGlobal('fetch',fetcher);
  expect(await complete(settings,[{role:'user',content:'plan'}],'',undefined,'coding')).toBe('{"plan":["read it"]}');
  expect(JSON.parse(fetcher.mock.calls[1][1].body).response_format).toEqual({type:'json_object'});
});
