import { useState } from 'react';
import type { Row, Resource, Rpc } from '../runtime';

export default function ConfigPreview({ config, rpc }: { config: Resource<Row>; rpc: Rpc }) {
  const [section, setSection] = useState('capture');
  const [changes, setChanges] = useState('{}');
  const [current, setCurrent] = useState<Row>(config.value ?? {});
  const [result, setResult] = useState<Row | null>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const load = async (name = section) => {
    setBusy(true); setError(''); setResult(null);
    try { const reply = await rpc('tools.call', { tool: 'config.get', args: { section: name } }); const data = reply?.ok === true ? reply.output : reply; if (reply?.ok === false) throw new Error(reply.error?.message ?? 'Could not read configuration'); setCurrent(data); }
    catch (e) { setError(e instanceof Error ? e.message : String(e)); }
    finally { setBusy(false); }
  };
  const preview = async () => {
    setBusy(true); setError(''); setResult(null);
    try { const parsed = JSON.parse(changes); const reply = await rpc('tools.call', { tool: 'config.preview', args: { section, generation: current.generation, changes: parsed } }); const data = reply?.ok === true ? reply.output : reply; if (reply?.ok === false) throw new Error(reply.error?.message ?? 'Preview failed'); setResult(data); }
    catch (e) { setError(e instanceof Error ? e.message : String(e)); }
    finally { setBusy(false); }
  };
  return <section aria-label="Configuration preview"><h3>Effective Agent configuration</h3><p>Values include their source. Preview validates a proposed JSON diff against this generation; it never saves or applies it.</p><label>Section <select aria-label="Configuration section" value={section} onChange={e => { const next=e.target.value; setSection(next); setChanges('{}'); void load(next); }}><option value="capture">Capture</option><option value="storage">Storage</option><option value="api">API</option></select></label> <button type="button" disabled={busy} onClick={() => void load()}>Reload</button><p>Generation: <code>{current.generation ?? 'unavailable'}</code></p><details><summary>Effective values and origins</summary><pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{JSON.stringify({values:current.values,origins:current.origins},null,2)}</pre></details><label>Proposed changes (JSON object)<textarea aria-label="Proposed configuration changes" rows={6} value={changes} onChange={e=>setChanges(e.target.value)} placeholder='{"queue_capacity": 2048}' /></label><button type="button" disabled={busy || !current.generation} onClick={() => void preview()}>Preview only</button>{error&&<p role="alert">{error}</p>}{result&&<div role="status"><strong>Preview only · not written or applied</strong><pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{JSON.stringify(result,null,2)}</pre></div>}{config.state==='error'&&<small>Initial read: {config.error}</small>}</section>;
}
