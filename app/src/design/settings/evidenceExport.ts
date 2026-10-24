const SECRET_KEY = /token|secret|password|credential|private.?key|authorization|cookie|session.?id/i;
const IPV4 = /\b(?:\d{1,3}\.){3}\d{1,3}\b/g;
const IPV6 = /\b[0-9a-f]{1,4}(?::[0-9a-f]{0,4}){2,7}\b/gi;
const MAC = /\b(?:[\da-f]{2}:){5}[\da-f]{2}\b/gi;
const EMAIL = /\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}\b/gi;
const HOME = /\/(?:home|Users)\/[^/\s]+/g;

export function scrubEvidence(value: any, key = ''): any {
  if (SECRET_KEY.test(key)) return '[redacted]';
  if (typeof value === 'string') return value
    .replace(HOME, '[user-path]')
    .replace(IPV4, '[ip-address]')
    .replace(MAC, '[device-address]')
    .replace(IPV6, '[ip-address]')
    .replace(EMAIL, '[email]');
  if (Array.isArray(value)) return value.map(item => scrubEvidence(item));
  if (value && typeof value === 'object') return Object.fromEntries(
    Object.entries(value).map(([name, item]) => [name, scrubEvidence(item, name)]),
  );
  return value;
}

export type EvidenceSnapshot = {
  agentId?: string;
  events?: { state: string; value?: unknown[] };
  alerts?: { state: string; value?: unknown[] };
  audit?: { state: string; value?: unknown[] };
};

export function buildEvidenceExport(snapshot: EvidenceSnapshot, selected: string[], maxBytes = 2 * 1024 * 1024): { error: string } | { data: any; encoded: string; byteLength: number } {
  let selectedRecordCount = 0;
  const manifest: any = { schema: 'symbiot-evidence-v1', created_at: new Date().toISOString(), agent_id: snapshot.agentId, items: {}, omitted: {}, unavailable: [] };
  const data: any = { manifest };
  for (const name of selected) {
    const resource = (snapshot as any)[name];
    if (!resource || resource.state !== 'ready') { manifest.unavailable.push(name); continue; }
    const rows = (resource.value ?? []) as unknown[];
    selectedRecordCount += rows.length;
    data[name] = rows.slice(0, 250).map(row => scrubEvidence(row));
    manifest.items[name] = data[name].length;
    manifest.omitted[name] = Math.max(0, rows.length - data[name].length);
  }
  let encoded = JSON.stringify(data, null, 2);
  while (new Blob([encoded]).size > maxBytes) {
    const name = [...selected].reverse().find(key => data[key]?.length);
    if (!name) break;
    data[name].pop();
    manifest.omitted[name] = (manifest.omitted[name] ?? 0) + 1;
    manifest.items[name] = data[name].length;
    encoded = JSON.stringify(data, null, 2);
  }
  if (new Blob([encoded]).size > maxBytes || (selectedRecordCount > 0 && selected.every(name => !data[name]?.length))) return { error: 'Selected evidence does not fit within the export limit. Narrow the selection.' };
  return { data, encoded, byteLength: new Blob([encoded]).size };
}
