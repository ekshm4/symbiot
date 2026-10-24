const SECRET_KEY = /token|secret|password|credential|private.?key|authorization|cookie|session.?id/i;
const IPV4 = /\b(?:\d{1,3}\.){3}\d{1,3}\b/g;
// Candidate matching is deliberately wider than IPv6 syntax; validate each match
// before replacing it so timestamps and colon-separated labels stay readable.
const IPV6_CANDIDATE = /(^|[^0-9A-Za-z_:.])(\[[0-9A-Za-z:.%_-]+\]|[0-9A-Za-z:.%_-]*:[0-9A-Za-z:.%_-]+)(?=$|[^0-9A-Za-z_.])/g;
function isIpv6(candidate: string): boolean {
  let address = candidate.startsWith('[') && candidate.endsWith(']') ? candidate.slice(1, -1) : candidate;
  const zone = address.indexOf('%');
  if (zone >= 0) {
    if (!/^[A-Za-z0-9_.-]+$/.test(address.slice(zone + 1))) return false;
    address = address.slice(0, zone);
  }
  if (!address.includes(':') || address.includes(':::')) return false;
  const compressed = address.includes('::');
  if (compressed && address.indexOf('::') !== address.lastIndexOf('::')) return false;
  const parts = address.split(':').filter(Boolean);
  let width = parts.length;
  const tail = parts.at(-1);
  if (tail?.includes('.')) {
    const octets = tail.split('.');
    if (octets.length !== 4 || octets.some(part => !/^\d{1,3}$/.test(part) || Number(part) > 255)) return false;
    parts.pop();
    width += 1; // An embedded IPv4 address occupies two 16-bit groups.
  }
  if (!parts.every(part => /^[0-9a-f]{1,4}$/i.test(part))) return false;
  return compressed ? width < 8 : width === 8;
}
function redactIpv6(text: string): string {
  return text.replace(IPV6_CANDIDATE, (match, prefix: string, candidate: string) =>
    prefix + (isIpv6(candidate) ? '[ip-address]' : candidate));
}
const MAC = /\b(?:[\da-f]{2}:){5}[\da-f]{2}\b/gi;
const EMAIL = /\b[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}\b/gi;
const HOME = /\/(?:home|Users)\/[^/\s]+/g;

export function scrubEvidence(value: any, key = ''): any {
  if (SECRET_KEY.test(key)) return '[redacted]';
  if (typeof value === 'string') return redactIpv6(value
    .replace(HOME, '[user-path]')
    .replace(MAC, '[device-address]')
    .replace(EMAIL, '[email]'))
    .replace(IPV4, '[ip-address]');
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
  let byteLength = new Blob([encoded]).size;
  for (const name of [...selected].reverse()) {
    if (byteLength <= maxBytes) break;
    const rows = data[name] as unknown[] | undefined;
    if (!rows?.length) continue;
    const omittedBeforeLimit = manifest.omitted[name] ?? 0;
    let low = 0, high = rows.length;
    // Keep the largest prefix that fits; this bounds serialization work even
    // when hundreds of records must be omitted.
    while (low < high) {
      const middle = Math.ceil((low + high) / 2);
      data[name] = rows.slice(0, middle);
      manifest.items[name] = middle;
      manifest.omitted[name] = omittedBeforeLimit + rows.length - middle;
      const candidate = JSON.stringify(data, null, 2);
      if (new Blob([candidate]).size <= maxBytes) low = middle;
      else high = middle - 1;
    }
    data[name] = rows.slice(0, low);
    manifest.items[name] = low;
    manifest.omitted[name] = omittedBeforeLimit + rows.length - low;
    encoded = JSON.stringify(data, null, 2);
    byteLength = new Blob([encoded]).size;
  }
  if (byteLength > maxBytes || (selectedRecordCount > 0 && selected.every(name => !data[name]?.length))) return { error: 'Selected evidence does not fit within the export limit. Narrow the selection.' };
  return { data, encoded, byteLength };
}
