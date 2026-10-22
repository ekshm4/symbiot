import React, { useEffect, useId, useRef, useState } from 'react';
import { isTauri } from '@tauri-apps/api/core';
import { defaults, exportSettings, getCredential, kinds, localHost, normalizeUrl, validateSettings, type Endpoint, type EndpointKind, type Settings } from './config';
import { assistantLabel, discoverModels } from './connection';
import { deleteEndpointKey, deleteEndpointKeys, endpointKeyAvailable, saveEndpointKey } from './credentialStore';
import './settings.css';

interface Props { monitoring?: React.ReactNode; settings: Settings; onChange(value: Settings): boolean; onClearChat(): void }
type Tab = 'general' | 'endpoints' | 'assistant' | 'data';
type Draft = Endpoint & { key: string };
const blank = (): Draft => ({ id: crypto.randomUUID(), name: '', kind: 'ollama', url: '', models: [], key: '' });
const presets = {
  ollama: { name: 'Ollama', kind: 'ollama', url: 'http://127.0.0.1:11434' },
  lmstudio: { name: 'LM Studio', kind: 'openai', url: 'http://127.0.0.1:1234/v1' },
  openai: { name: 'OpenAI', kind: 'openai', url: 'https://api.openai.com/v1' },
  anthropic: { name: 'Anthropic', kind: 'anthropic', url: 'https://api.anthropic.com/v1' },
  openrouter: { name: 'OpenRouter', kind: 'openai', url: 'https://openrouter.ai/api/v1' },
  groq: { name: 'Groq', kind: 'openai', url: 'https://api.groq.com/openai/v1' },
  custom: { name: 'Custom OpenAI-compatible', kind: 'openai', url: '' },
} satisfies Record<string, Pick<Endpoint, 'name' | 'kind' | 'url'>>;

function Group({ title, description, children }: { title: string; description?: string; children: React.ReactNode }) {
  return <section className="settings-group"><div className="settings-group-heading"><h2>{title}</h2>{description && <p>{description}</p>}</div>{children}</section>;
}
function Field({ label, description, children }: { label: string; description?: string; children: React.ReactNode }) {
  const descriptionId = useId();
  const controls = React.Children.map(children, child => React.isValidElement(child) && ['input', 'select', 'textarea'].includes(String(child.type)) ? React.cloneElement(child as React.ReactElement<React.HTMLAttributes<HTMLElement>>, { 'aria-label': label, 'aria-describedby': description ? descriptionId : undefined }) : child);
  return <label className="settings-field"><span><strong>{label}</strong>{description && <small id={descriptionId}>{description}</small>}</span>{controls}</label>;
}
export default function SettingsPanel({ monitoring, settings, onChange, onClearChat }: Props) {
  const [tab, setTab] = useState<Tab>('general');
  const [draft, setDraft] = useState<Draft | null>(null);
  const [message, setMessage] = useState('');
  const [error, setError] = useState('');
  const [checks, setChecks] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState<Record<string, boolean>>({});
  const [savingEndpoint, setSavingEndpoint] = useState(false);
  const [keyStatus, setKeyStatus] = useState<Record<string, 'available' | 'missing' | 'error'>>({});
  const [remove, setRemove] = useState<string | null>(null);
  const [pendingImport, setPendingImport] = useState<Settings | null>(null);
  const [reset, setReset] = useState(false);
  const fileInput = useRef<HTMLInputElement>(null);
  const latest = useRef(settings); latest.current = settings;
  const selected = settings.endpoints.find(e => e.id === settings.assistant.endpointId);
  useEffect(() => {
    let cancelled = false;
    for (const endpoint of settings.endpoints.filter(e => e.credentialStored)) {
      void endpointKeyAvailable(endpoint).then(
        available => { if (!cancelled) setKeyStatus(value => ({ ...value, [endpoint.id]: available ? 'available' : 'missing' })); },
        () => { if (!cancelled) setKeyStatus(value => ({ ...value, [endpoint.id]: 'error' })); },
      );
    }
    return () => { cancelled = true; };
  }, [settings.endpoints]);

  const change = (next: Settings) => { setError(''); setMessage(''); if (onChange(next)) { latest.current=next; setMessage('Settings saved on this device.'); return true; } return false; };
  const appearance = (value: Partial<Settings['appearance']>) => change({ ...settings, appearance: { ...settings.appearance, ...value } });
  const assistant = (value: Partial<Settings['assistant']>) => change({ ...settings, assistant: { ...settings.assistant, ...value } });
  const check = async (endpoint: Endpoint) => {
    setBusy(value => ({ ...value, [endpoint.id]: true }));
    setChecks(value => ({ ...value, [endpoint.id]: 'Connecting…' }));
    try {
      const models = await discoverModels(endpoint, Math.min(settings.assistant.timeout, 20));
      const current = latest.current;
      // Ignore a late result if this endpoint was edited or removed during the request.
      if (current.endpoints.some(e => e.id === endpoint.id && e.url === endpoint.url && e.kind === endpoint.kind)) {
        const active=current.assistant.endpointId===endpoint.id;
        const next={...current,endpoints:current.endpoints.map(e=>e.id===endpoint.id?{...e,models}:e),assistant:active&&!current.assistant.model&&models.length?{...current.assistant,model:models[0]}:current.assistant};
        if(onChange(next))latest.current=next;
        setChecks(value => ({ ...value, [endpoint.id]: endpoint.kind === 'daemon' ? 'HTTP health check passed · monitoring uses the local Agent socket' : `Connected · ${models.length} model${models.length === 1 ? '' : 's'} discovered` }));
      }
    } catch (cause) { const detail = String(cause instanceof Error ? cause.message : cause); setChecks(value => ({ ...value, [endpoint.id]: (detail.includes('HTTP 429') ? 'Rate limited · ' : 'Connection failed · ') + detail })); }
    finally { setBusy(value => ({ ...value, [endpoint.id]: false })); }
  };
  const saveEndpoint = async (event: React.FormEvent) => {
    event.preventDefault(); if (!draft || savingEndpoint) return;
    setSavingEndpoint(true);
    try {
      let url = normalizeUrl(draft.url);
      if ((draft.kind === 'openai' || draft.kind === 'anthropic') && new URL(url).pathname === '/') url += '/v1';
      const previous = settings.endpoints.find(e => e.id === draft.id);
      const changedTarget = !!previous && (previous.url !== url || previous.kind !== draft.kind);
      const endpoint: Endpoint = {
        id: draft.id, name: draft.name.trim(), kind: draft.kind, url, models: draft.models,
        credentialStored: !changedTarget && !!previous?.credentialStored,
      };
      if (draft.key.trim()) {
        endpoint.credentialStored = await saveEndpointKey(endpoint, draft.key);
        setKeyStatus(value => ({ ...value, [endpoint.id]: 'available' }));
      } else if (changedTarget && previous?.credentialStored) {
        await deleteEndpointKey(previous.id);
        setKeyStatus(value => ({ ...value, [endpoint.id]: 'missing' }));
      }
      const next = validateSettings({ ...settings, assistant: settings.assistant.endpointId === endpoint.id && (endpoint.kind === 'daemon' || selected?.kind !== endpoint.kind || selected?.url !== endpoint.url) ? { ...settings.assistant, enabled: false, model: '' } : !settings.assistant.enabled && endpoint.kind!=='daemon' ? {...settings.assistant,endpointId:endpoint.id,model:endpoint.models[0]??'',enabled:false} : settings.assistant, endpoints: previous ? settings.endpoints.map(e => e.id === endpoint.id ? endpoint : e) : [...settings.endpoints, endpoint] });
      if (change(next)) { setDraft(null); void check(endpoint); }
    } catch (cause) { setError(cause instanceof Error ? cause.message : String(cause)); }
    finally { setSavingEndpoint(false); }
  };
  const removeEndpoint = async (id: string) => {
    try {
      const endpoint = settings.endpoints.find(e => e.id === id);
      if (endpoint?.credentialStored || !isTauri()) await deleteEndpointKey(id);
      const next = { ...settings, endpoints: settings.endpoints.filter(e => e.id !== id), assistant: settings.assistant.endpointId === id ? { ...settings.assistant, enabled: false, endpointId: '', model: '' } : settings.assistant };
      if (change(next)) { setRemove(null); setKeyStatus(value => { const copy = { ...value }; delete copy[id]; return copy; }); }
    } catch (cause) { setError(cause instanceof Error ? cause.message : String(cause)); }
  };
  const download = () => {
    const url = URL.createObjectURL(new Blob([exportSettings(settings)], { type: 'application/json' }));
    const link = document.createElement('a'); link.href = url; link.download = 'symbiot-settings.json'; link.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000); setMessage('Exported configuration. API keys and chat messages are excluded.');
  };
  const importFile = async (event: React.ChangeEvent<HTMLInputElement>) => {
    setError(''); setMessage(''); const file = event.target.files?.[0]; event.target.value = ''; if (!file) return;
    try {
      if (file.size > 1_000_000) throw new Error('Choose a settings file smaller than 1 MB.');
      const imported = validateSettings(JSON.parse(await file.text()));
      setPendingImport({ ...imported, endpoints: imported.endpoints.map(endpoint => ({ ...endpoint, credentialStored: false })) });
    } catch (cause) { setError(cause instanceof Error ? cause.message : 'Could not read this settings file.'); }
  };
  const forgetKeys = async () => {
    try {
      await deleteEndpointKeys(settings.endpoints);
      const next = { ...settings, endpoints: settings.endpoints.map(endpoint => ({ ...endpoint, credentialStored: false })) };
      if (change(next)) { setKeyStatus({}); setMessage(isTauri() ? 'Saved desktop API keys removed.' : 'Session API keys cleared.'); }
    } catch (cause) { setError(cause instanceof Error ? cause.message : String(cause)); }
  };
  const replaceImported = async () => {
    if (!pendingImport) return;
    try {
      await deleteEndpointKeys(settings.endpoints);
      if (change({ ...pendingImport, assistant: { ...pendingImport.assistant, enabled: false } })) { setPendingImport(null); setChecks({}); setKeyStatus({}); }
    } catch (cause) { setError(cause instanceof Error ? cause.message : String(cause)); }
  };
  const resetAll = async () => {
    try {
      await deleteEndpointKeys(settings.endpoints);
      if (change(defaults())) { setDraft(null); setChecks({}); setKeyStatus({}); setReset(false); }
    } catch (cause) { setError(cause instanceof Error ? cause.message : String(cause)); }
  };
  return <div className="settings-page">
    <header className="settings-heading"><div><span className="settings-eyebrow">Your workspace</span><h1>Settings</h1><p>Make Symbiot work the way you do.</p></div><span className="settings-save-indicator"><i />Saved locally</span></header>
    <div role="tablist" aria-label="Settings sections" className="settings-tabs">{([['general', 'General'], ['endpoints', 'Endpoints'], ['assistant', 'AI models'], ['data', 'Data & portability']] as const).map(([id, title]) => <button key={id} id={'settings-tab-' + id} role="tab" aria-controls={'settings-panel-' + id} aria-selected={tab === id} onClick={() => { setTab(id); setError(''); setMessage(''); }}>{title}</button>)}</div>
    {error && <div className="settings-notice error" role="alert">{error}</div>}
    {message && <div className="settings-notice" role="status">{message}</div>}
    <div role="tabpanel" id={'settings-panel-' + tab} aria-labelledby={'settings-tab-' + tab}>
    {tab === 'general' && <>
      <Group title="Appearance" description="The same interface, tuned to your preferences.">
        <Field label="Theme"><select value={settings.appearance.theme} onChange={e => appearance({ theme: e.target.value as 'light' | 'dark' })}><option value="light">Light</option><option value="dark">Dark</option></select></Field>
        <Field label="Visual direction"><select value={settings.appearance.direction} onChange={e => appearance({ direction: Number(e.target.value) })}><option value="0">Quiet</option><option value="1">Instrument</option><option value="2">Glass</option></select></Field>
        <Field label="Experience" description="Pro reveals more technical detail."><select value={settings.appearance.mode} onChange={e => appearance({ mode: e.target.value as 'Simple' | 'Pro' })}><option value="Simple">Simple</option><option value="Pro">Expert</option></select></Field>
        <Field label="Expanded sidebar"><input type="checkbox" checked={settings.appearance.sidebar} onChange={e => appearance({ sidebar: e.target.checked })} /></Field>
      </Group>
      <Group title="Monitoring" description="Monitoring follows the connected Agent. Start symbiotd to capture real activity; offline mode shows only the last received snapshot.">{monitoring}</Group>
      <Group title="Keyboard & accessibility"><div className="settings-help"><p><kbd>Ctrl / ⌘ K</kbd> Search screens and actions</p><p><kbd>Ctrl / ⌘ ,</kbd> Open Settings</p><p><kbd>Esc</kbd> Dismiss overlays</p><p>Reduced motion follows your operating system. Globe rotation and animated counters respect that preference.</p></div></Group>
    </>}
    {tab === 'endpoints' && <>
      <div className="settings-section-heading"><div><h2>Connected services</h2><p>This PC, another computer on your LAN, or a hosted AI provider. Choose a preset or enter any OpenAI-compatible API address.</p></div><button className="ek-btn" data-variant="primary" onClick={() => { setDraft(blank()); setError(''); }}>Add endpoint</button></div>
      <div className="settings-presets"><span>Quick add · choose a provider or compatible server</span>{Object.entries(presets).map(([id, preset]) => <button className="ek-btn" data-variant="secondary" key={id} onClick={() => setDraft({ ...blank(), ...preset })}>{preset.name}</button>)}</div>
      {draft && <form className="settings-editor" onSubmit={saveEndpoint} aria-label="Endpoint editor"><h3>{settings.endpoints.some(e => e.id === draft.id) ? 'Edit endpoint' : 'New endpoint'}</h3>
        <Field label="Endpoint name"><input autoFocus required maxLength={80} value={draft.name} onChange={e => setDraft({ ...draft, name: e.target.value })} placeholder="Office model server" /></Field>
        <Field label="API type"><select value={draft.kind} onChange={e => setDraft({ ...draft, kind: e.target.value as EndpointKind, models: [] })}>{Object.entries(kinds).map(([id, name]) => <option key={id} value={id}>{name}</option>)}</select></Field>
        <Field label="Endpoint address" description={draft.kind === 'openai' || draft.kind === 'anthropic' ? 'A /v1 prefix is added when no path is given. Keep custom API paths if your server requires them.' : 'Use the server address and port. No http:// prefix is needed for a private LAN address.'}><input required value={draft.url} onChange={e => setDraft({ ...draft, url: e.target.value })} placeholder="192.168.1.23:14234" spellCheck={false} autoCapitalize="none" /></Field>
        <Field label="API key" description="Optional for local servers. Desktop keys are saved in your OS keyring; browser preview keys last only until the page closes. Keys stay out of settings exports."><input type="password" autoComplete="off" value={draft.key} onChange={e => setDraft({ ...draft, key: e.target.value })} placeholder={settings.endpoints.some(e => e.id === draft.id) ? "Leave blank to keep the saved key" : "Enter only if your server requires it"} /></Field>
        <div className="settings-actions"><button className="ek-btn" data-variant="primary" type="submit" disabled={savingEndpoint}>{savingEndpoint ? "Saving…" : "Save endpoint"}</button><button className="ek-btn" data-variant="secondary" type="button" onClick={() => setDraft(null)}>Cancel</button></div>
      </form>}
      {!settings.endpoints.length && <div className="settings-empty">No endpoints yet. Add Ollama, OpenAI, Anthropic, OpenRouter, Groq, LM Studio, or any OpenAI-compatible server to get started.</div>}
      <div className="settings-endpoint-list">{settings.endpoints.map(endpoint => <article key={endpoint.id} className="settings-endpoint"><div className="settings-endpoint-top"><div><h3>{endpoint.name}</h3><code>{endpoint.url}</code></div><span className="settings-pill">{kinds[endpoint.kind]}</span></div><div className="settings-endpoint-meta"><span>{localHost(new URL(endpoint.url).hostname) ? 'Local / LAN' : 'Hosted'} · {endpoint.url.startsWith('https:') ? 'HTTPS' : 'HTTP · unencrypted'}</span><span>{endpoint.models.length} saved models{isTauri() ? endpoint.credentialStored ? keyStatus[endpoint.id] === 'available' ? ' · Key saved in desktop keyring' : keyStatus[endpoint.id] === 'missing' ? ' · Saved key missing — re-enter it' : keyStatus[endpoint.id] === 'error' ? ' · Keyring unavailable — unlock it' : ' · Checking saved key…' : ' · No key saved' : getCredential(endpoint.id) ? ' · Key set for this session' : ' · No session key'}</span></div>
        {endpoint.kind!=='daemon' && endpoint.models.length>0 && <div className="settings-actions"><label className="settings-field"><span>Chat model</span><select aria-label={'Model for '+endpoint.name} value={settings.assistant.endpointId===endpoint.id?settings.assistant.model:endpoint.models[0]} onChange={e=>assistant({endpointId:endpoint.id,model:e.target.value,enabled:false})}>{endpoint.models.map(model=><option key={model} value={model}>{model}</option>)}</select></label><button className="ek-btn" data-variant="primary" onClick={()=>{const model=settings.assistant.endpointId===endpoint.id?settings.assistant.model:endpoint.models[0];if(assistant({endpointId:endpoint.id,model,enabled:true}))setMessage('Assistant ready · '+model);}}>Use selected model</button></div>}
        {checks[endpoint.id] && <p className={'settings-check ' + (/^(Connection failed|Rate limited)/.test(checks[endpoint.id]) ? 'error' : '')} role="status">{checks[endpoint.id]}</p>}
        <div className="settings-actions"><button className="ek-btn" data-variant="secondary" disabled={busy[endpoint.id]} onClick={() => void check(endpoint)}>{busy[endpoint.id] ? 'Connecting…' : endpoint.kind === 'daemon' ? 'Test connection' : 'Discover models'}</button><button className="ek-btn" data-variant="ghost" onClick={() => { setDraft({ ...endpoint, key: isTauri() ? '' : getCredential(endpoint.id) }); setError(''); }}>Edit</button><button className="ek-btn" data-variant="ghost" onClick={() => setRemove(endpoint.id)}>Remove</button></div>
        {remove === endpoint.id && <div className="settings-notice"><p>Remove {endpoint.name}? If it is active, the assistant will be disabled.</p><div className="settings-actions"><button className="ek-btn" data-variant="danger" onClick={() => removeEndpoint(endpoint.id)}>Remove endpoint</button><button className="ek-btn" data-variant="secondary" onClick={() => setRemove(null)}>Keep endpoint</button></div></div>}
      </article>)}</div>
      <p className="settings-footnote">Discovery checks the selected API; it does not download models. Daemon HTTP health checks are separate from the local Agent socket connection.</p>
    </>}
    {tab === 'assistant' && <>
      <Group title="Assistant model" description="Choose the service and model used when you send a question.">
        <Field label="AI endpoint"><select value={selected?.kind !== 'daemon' ? settings.assistant.endpointId : ''} onChange={e => assistant({ endpointId: e.target.value, model: '', enabled: false })}><option value="">Choose an endpoint</option>{settings.endpoints.filter(e => e.kind !== 'daemon').map(e => <option key={e.id} value={e.id}>{e.name}</option>)}</select></Field>
        <Field label="Model ID" description="Choose a discovered model, or enter a custom ID below."><select value={selected?.models.includes(settings.assistant.model)?settings.assistant.model:''} onChange={e=>assistant({model:e.target.value,enabled:false})}><option value="">Choose a model</option>{selected?.models.map(model=><option key={model} value={model}>{model}</option>)}</select></Field>
        {selected && <div className="settings-help settings-actions"><button className="ek-btn" data-variant="secondary" disabled={busy[selected.id]} onClick={()=>void check(selected)}>{busy[selected.id]?'Discovering…':'Refresh models'}</button><button className="ek-btn" data-variant="primary" disabled={!settings.assistant.model.trim()} onClick={()=>assistant({enabled:true})}>Use selected model</button></div>}
        <Field label="Custom model ID" description="Works with OpenAI-compatible APIs, including custom gateways. Enter the exact model ID accepted by your server."><input value={settings.assistant.model} onChange={e=>assistant({model:e.target.value,enabled:false})} maxLength={200} placeholder="Exact chat model ID"/></Field>
        <div className="settings-help"><div className="settings-actions"><button className="ek-btn" data-variant="secondary" disabled={!selected || selected.kind === 'daemon' || !settings.assistant.model.trim()} onClick={() => { if (selected) change({ ...settings, endpoints: settings.endpoints.map(e => e.id === selected.id ? { ...e, models: [...new Set([...e.models, settings.assistant.model.trim()])] } : e) }); }}>Save model to endpoint</button>{selected && <small>{selected.models.length} model IDs saved</small>}</div></div>
        <Field label="Use connected AI" description="Off disables AI answers. Turning this on sends your questions and recent conversation to the selected endpoint."><input type="checkbox" checked={settings.assistant.enabled} disabled={!selected || selected.kind === 'daemon' || !settings.assistant.model.trim()} onChange={e => assistant({ enabled: e.target.checked })} /></Field>
        <Field label="Include screen context" description="Also attach the screen name and context chips. Only real Agent data is attached; disconnected snapshots are marked stale."><input type="checkbox" checked={settings.assistant.includeContext} onChange={e => assistant({ includeContext: e.target.checked })} /></Field>
        <Field label="Request timeout" description="Allow extra time when a local model needs to load."><select value={settings.assistant.timeout} onChange={e => assistant({ timeout: Number(e.target.value) })}>{[10, 20, 30, 60, 120, 300].map(n => <option key={n} value={n}>{n} seconds</option>)}</select></Field>
      </Group>
      <div className="settings-notice"><strong>{assistantLabel(settings)}</strong><p>{settings.assistant.enabled ? `Questions are sent to ${selected?.url}. ${settings.assistant.includeContext ? 'Screen context is included.' : 'Screen context is not included.'}` : 'No model requests are made until you enable connected AI and send a question.'}</p><p>Desktop API keys are saved in your OS keyring and used after restart. Browser preview keys last only for this session. Provider usage charges may apply to hosted models.</p></div>
    </>}
    {tab === 'data' && <>
      <Group title="Move your configuration" description="Transfer endpoints, model choices, and appearance settings. API keys and conversations stay out of the file."><div className="settings-help"><div className="settings-actions"><button className="ek-btn" data-variant="secondary" onClick={download}>Export settings</button><button className="ek-btn" data-variant="secondary" onClick={() => fileInput.current?.click()}>Import settings</button><input ref={fileInput} hidden type="file" accept=".json,application/json" aria-label="Settings file" onChange={event => void importFile(event)} /></div><p>Use the project's Git transfer bundle when moving the source code and task history.</p></div></Group>
      {pendingImport && <div className="settings-notice"><strong>Review imported configuration</strong><p>{pendingImport.endpoints.length} endpoints · {pendingImport.appearance.theme} theme · connected AI will be turned off until you re-enable it.</p><div className="settings-actions"><button className="ek-btn" data-variant="primary" onClick={() => void replaceImported()}>Replace settings</button><button className="ek-btn" data-variant="secondary" onClick={() => setPendingImport(null)}>Cancel import</button></div></div>}
      <Group title="Session & defaults"><div className="settings-help"><p>Assistant conversations stay on this device and follow you between pages. Each connected computer has its own conversation.</p><div className="settings-actions"><button className="ek-btn" data-variant="secondary" onClick={() => { onClearChat(); setMessage('This computer’s assistant conversation was cleared.'); }}>Clear this computer’s conversation</button><button className="ek-btn" data-variant="secondary" onClick={() => void forgetKeys()}>{isTauri() ? 'Forget saved API keys' : 'Forget session API keys'}</button><button className="ek-btn" data-variant="ghost" onClick={() => setReset(true)}>Reset settings…</button></div></div></Group>
      {reset && <div className="settings-notice"><p>Reset appearance, endpoints, and AI preferences? Your project files and Git history are unaffected.</p><div className="settings-actions"><button className="ek-btn" data-variant="danger" onClick={() => void resetAll()}>Reset all settings</button><button className="ek-btn" data-variant="secondary" onClick={() => setReset(false)}>Keep settings</button></div></div>}
    </>}
    </div>
  </div>;
}
