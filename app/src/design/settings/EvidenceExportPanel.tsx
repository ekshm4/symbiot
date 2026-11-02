import { useState } from 'react';
import type { Snapshot } from '../runtime';
import { buildEvidenceExport } from './evidenceExport';
const CATEGORIES = ['events', 'alerts', 'audit'] as const;

export default function EvidenceExport({ snapshot }: { snapshot: Snapshot }) {
  const [selected, setSelected] = useState<string[]>([]);
  const [message, setMessage] = useState('');
  const toggle = (name: string) => setSelected(value => value.includes(name) ? value.filter(item => item !== name) : [...value, name]);
  const download = () => {
    const result = buildEvidenceExport(snapshot, selected);
    if ('error' in result) { setMessage(result.error); return; }
    const url = URL.createObjectURL(new Blob([result.encoded], { type: 'application/json' }));
    const anchor = document.createElement('a');
    anchor.href = url;
    anchor.download = 'symbiot-evidence.json';
    anchor.click();
    URL.revokeObjectURL(url);
    setMessage('Exported selected local evidence. The manifest records omitted and unavailable records.');
  };
  return <section aria-label="Evidence export">
    <h3>Export local evidence</h3>
    <p>Select retained data to include. Personal paths, network addresses, device addresses, and email addresses are redacted; records are capped and the manifest reports omissions.</p>
    {CATEGORIES.map(name => <label key={name} style={{ display: 'block' }}><input type="checkbox" checked={selected.includes(name)} onChange={() => toggle(name)} />{name}</label>)}
    <button type="button" disabled={!selected.length} onClick={download}>Export selected evidence</button>
    {message && <p role="status">{message}</p>}
  </section>;
}
