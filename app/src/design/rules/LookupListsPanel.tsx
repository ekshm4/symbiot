import { useCallback, useEffect, useState, type FormEvent } from 'react';
import type { Rpc } from '../runtime';

type ListSummary = { name: string; kind: string; count: number };
type CatalogSummary = { revision: number; digest: string; revisions?: number[]; available: boolean; error?: string | null; lists: ListSummary[] };
const kinds = ['ip', 'cidr', 'domain', 'hash', 'string'] as const;
const field = { minHeight: 34, border: '1px solid var(--gray-6)', borderRadius: 6, background: 'var(--sym-bg)', color: 'var(--text-primary)', padding: '6px 9px', font: 'inherit' };
function output(reply: any) {
  if (reply?.ok === false) throw new Error(reply.error?.message ?? 'Agent request failed');
  return reply?.ok === true ? reply.output : reply;
}

export default function LookupListsPanel({ rpc, connected, replayRevision, onReplayRevisionChange }: { rpc: Rpc; connected: boolean; replayRevision: number | null; onReplayRevisionChange: (revision: number | null) => void }) {
  const [catalog, setCatalog] = useState<CatalogSummary | null>(null);
  const [name, setName] = useState('');
  const [kind, setKind] = useState<(typeof kinds)[number]>('ip');
  const [values, setValues] = useState('');
  const [replace, setReplace] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const load = useCallback(async () => {
    const result = output(await rpc('tools.call', { tool: 'lookups.list', args: {} }));
    setCatalog(result);
  }, [rpc]);
  useEffect(() => {
    if (!connected) return;
    let live = true;
    void rpc('tools.call', { tool: 'lookups.list', args: {} }).then(reply => {
      if (live) setCatalog(output(reply));
    }).catch(err => { if (live) setError(err instanceof Error ? err.message : String(err)); });
    return () => { live = false; };
  }, [connected, rpc]);
  useEffect(() => {
    if (catalog?.revisions && replayRevision !== null && !catalog.revisions.includes(replayRevision)) onReplayRevisionChange(null);
  }, [catalog?.revision, replayRevision]);
  const save = async (event: FormEvent) => {
    event.preventDefault();
    if (!connected || busy) return;
    setError(''); setNotice(''); setBusy(true);
    try {
      const selected = catalog?.lists.find(item => item.name === name);
      if (selected && selected.kind !== kind && !replace) throw new Error('Choose the existing list type or replace the list.');
      const entries = values.split(/\r?\n/).map(value => value.trim()).filter(Boolean);
      if (!entries.length && !replace) throw new Error('Enter at least one value, or select Replace to clear a list.');
      const result = output(await rpc('tools.call', { tool: 'lookups.update', args: { name: name.trim(), kind, values: entries, append: !replace } }));
      await load();
      setValues(''); setReplace(false);
      setNotice('Saved ' + result.name + ' · ' + result.count + ' values · revision ' + result.revision);
    } catch (err) { setError(err instanceof Error ? err.message : String(err)); }
    finally { setBusy(false); }
  };
  const choose = (list: ListSummary) => { setName(list.name); setKind(list.kind as (typeof kinds)[number]); setReplace(false); setValues(''); setError(''); setNotice(''); };
  return <section aria-label="Named rule lists" style={{ background: 'var(--sym-panel)', borderRadius: 'var(--sym-r)', boxShadow: 'var(--sym-shadow)', padding: '18px 20px', display: 'grid', gap: 12 }}>
    <div><h2 style={{ margin: 0, fontSize: 16 }}>Named rule lists</h2><p style={{ margin: '5px 0 0', color: 'var(--text-secondary)' }}>Rules can check saved IPs, networks, domains, hashes, and text. Lists belong to the selected Agent and are used by live alerts and replay.</p></div>
    {!connected ? <p role="status">Connect to an Agent to manage its lists.</p> : <>
      {catalog && <div style={{ display: 'flex', alignItems: 'center', gap: 10, flexWrap: 'wrap' }}><p style={{ margin: 0, color: 'var(--text-tertiary)' }}>Revision {catalog.revision} · {catalog.lists.length} lists</p><label>Replay list revision <select aria-label="Replay list revision" value={replayRevision ?? 'latest'} onChange={event => onReplayRevisionChange(event.target.value === 'latest' ? null : Number(event.target.value))} style={field}><option value="latest">Latest</option>{(catalog.revisions ?? []).filter(revision => revision !== catalog.revision).map(revision => <option key={revision} value={revision}>Revision {revision}</option>)}</select></label></div>}
      {catalog?.available === false && <p role="alert">Saved lists could not be loaded: {catalog.error ?? 'Agent error'}. Rules requiring them are skipped.</p>}
      {!!catalog?.lists.length && <div style={{ display: 'flex', flexWrap: 'wrap', gap: 8 }}>{catalog.lists.map(list => <button key={list.name} type="button" onClick={() => choose(list)} style={{ ...field, cursor: 'pointer' }}>{list.name} · {list.kind} · {list.count}</button>)}</div>}
      {catalog?.lists.length === 0 && <p style={{ margin: 0, color: 'var(--text-secondary)' }}>No lists saved yet. Add one below, then reference its name in a rule.</p>}
      <form onSubmit={event => void save(event)} style={{ display: 'grid', gap: 10, maxWidth: 660 }}>
        <div style={{ display: 'flex', gap: 10, flexWrap: 'wrap' }}><label style={{ display: 'grid', gap: 4, flex: '2 1 200px' }}>List name<input required maxLength={80} pattern="[A-Za-z0-9._-]+" value={name} onChange={event => setName(event.target.value)} placeholder="trusted_addresses" style={field}/></label><label style={{ display: 'grid', gap: 4, flex: '1 1 120px' }}>Value type<select value={kind} onChange={event => setKind(event.target.value as (typeof kinds)[number])} style={field}>{kinds.map(item => <option key={item} value={item}>{item === 'cidr' ? 'Network (CIDR)' : item === 'ip' ? 'IP address' : item === 'hash' ? 'File hash' : item === 'domain' ? 'Domain' : 'Text'}</option>)}</select></label></div>
        <label style={{ display: 'grid', gap: 4 }}>Values, one per line<textarea value={values} onChange={event => setValues(event.target.value)} rows={4} placeholder={kind === 'ip' ? '203.0.113.9' : kind === 'cidr' ? '10.0.0.0/24' : kind === 'domain' ? 'example.org' : kind === 'hash' ? 'SHA-256 or SHA-1 hex value' : 'Text to match'} style={{ ...field, resize: 'vertical' }}/></label>
        <label style={{ display: 'flex', gap: 7, alignItems: 'center' }}><input type="checkbox" checked={replace} onChange={event => setReplace(event.target.checked)}/>Replace all values in this list (an empty value field clears it)</label>
        <div><button type="submit" disabled={busy || !catalog?.available} style={{ ...field, cursor: 'pointer', background: 'var(--gray-12)', color: 'var(--gray-1)', opacity: busy || !catalog?.available ? .55 : 1 }}>{busy ? 'Saving…' : replace ? 'Replace list' : 'Add values'}</button> <button type="button" disabled={busy} onClick={() => void load().catch(err => setError(err instanceof Error ? err.message : String(err)))} style={{ ...field, cursor: 'pointer' }}>Refresh</button></div>
      </form>
      {error && <p role="alert" style={{ color: 'var(--error-text)', margin: 0 }}>{error}</p>}
      {notice && <p role="status" style={{ color: 'var(--success-text)', margin: 0 }}>{notice}</p>}
    </>}
  </section>;
}
