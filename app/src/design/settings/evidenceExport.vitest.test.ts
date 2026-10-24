import { expect, it } from 'vitest';
import { buildEvidenceExport, scrubEvidence } from './evidenceExport';

it('redacts nested secrets, personal paths, network and device addresses, and email', () => {
  expect(scrubEvidence({ event: { path: '/home/alice/private/report.txt', destination: '203.0.113.44', label: 'known' }, credentials: { api_token: 'never-export' }, items: [{ privateKey: 'abc', text: 'from /Users/bob/Desktop to 10.0.0.5 and 2001:db8::1, aa:bb:cc:dd:ee:ff, alice@example.test' }] })).toEqual({ event: { path: '[user-path]/private/report.txt', destination: '[ip-address]', label: 'known' }, credentials: '[redacted]', items: [{ privateKey: '[redacted]', text: 'from [user-path]/Desktop to [ip-address] and [ip-address], [device-address], [email]' }] });
});

it('drops whole records until the serialized byte cap is met and reports every omission', () => {
  const result = buildEvidenceExport({ agentId: 'a', events: { state: 'ready', value: [{ detail: 'keep' }, { detail: 'x'.repeat(600) }] } }, ['events'], 480);
  if ('error' in result) throw new Error(result.error);
  expect(result.byteLength).toBeLessThanOrEqual(480);
  expect(result.data.events).toEqual([{ detail: 'keep' }]);
  expect(result.data.manifest.items.events).toBe(1);
  expect(result.data.manifest.omitted.events).toBe(1);
});

it('refuses one oversized record that cannot fit with the manifest', () => {
  const result = buildEvidenceExport({ events: { state: 'ready', value: [{ detail: 'x'.repeat(5000) }] } }, ['events'], 1024);
  expect('error' in result ? result.error : '').toMatch(/does not fit/);
});

it('permits a manifest-only export when the selected source is genuinely empty', () => {
  const result = buildEvidenceExport({ events: { state: 'ready', value: [] } }, ['events'], 1024);
  if ('error' in result) throw new Error(result.error);
  expect(result.data.manifest.items.events).toBe(0);
  expect(result.data.manifest.omitted.events).toBe(0);
});

it('redacts compressed, mapped, bracketed, and scoped IPv6 without changing timestamps', () => {
  expect(scrubEvidence('loopback ::1; mapped ::ffff:192.0.2.1; url [2001:db8::1]:443; scoped fe80::1%eth0; time 12:34:56')).toBe('loopback [ip-address]; mapped [ip-address]; url [ip-address]:443; scoped [ip-address]; time 12:34:56');
});

it('fits a bounded prefix and preserves omission counts across selected sources', () => {
  const events = Array.from({ length: 250 }, (_, index) => ({ index, detail: 'x'.repeat(100) }));
  const result = buildEvidenceExport({ audit: { state: 'ready', value: [{ action: 'reviewed' }] }, events: { state: 'ready', value: events } }, ['audit', 'events'], 2000);
  if ('error' in result) throw new Error(result.error);
  expect(result.byteLength).toBeLessThanOrEqual(2000);
  expect(result.data.audit).toEqual([{ action: 'reviewed' }]);
  expect(result.data.events.length).toBeGreaterThan(0);
  expect(result.data.events.length).toBeLessThan(250);
  expect(result.data.manifest.items.events + result.data.manifest.omitted.events).toBe(250);
});
