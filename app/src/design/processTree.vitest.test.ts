import { describe, it, expect } from 'vitest';
import { initialSnapshot, type Row } from './runtime';
import { treeFacts, treePresentation } from './processTree';
function fixture() { const s = initialSnapshot(); s.tree.value = [{ pid: 1, start_ms: 1, name: 'systemd', owner_uid: 0, kind: 'system', children: [{ pid: 20, start_ms: 20, name: 'browser', owner_uid: 1000, app_id: 'browser.desktop', app_name: 'Browser', grouping_source: 'desktop_entry', children: [{ pid: 21, start_ms: 21, name: 'network-helper', owner_uid: 1000, children: [] }] }, { pid: 30, start_ms: 30, name: 'backup', owner_uid: 0, service_unit: 'backup.service', kind: 'service', children: [] }, { pid: 40, start_ms: 40, name: 'python', executable: '/workspace/a/python', owner_uid: 1000, children: [] }, { pid: 41, start_ms: 41, name: 'python', executable: '/workspace/b/python', owner_uid: 1000, children: [] }] }]; s.rollups.value = [{ pid: 21, start_ms: 21, connections: { open: 2, total: 4 }, destinations: ['192.0.2.2'] }, { pid: 40, start_ms: 999, connections: { open: 99, total: 100 } }]; s.events.value = [{ '@timestamp': '2026-10-15T12:00:00Z', event: { id: 'e', category: 'network' }, process: { pid: 30, start_ms: 30 } } as any]; s.alerts.value = [{ alert: { id: 'a', status: 'open' }, evidence: { event_ids: ['e'] }, summary: { what: 'Backup finding' } } as any]; return s; }
describe('program tree', () => {
    it('makes Everything reveal the inventory and opens filtered network branches', () => {
        const s = fixture();
        const all = treePresentation(s, {filter: 'all'});
        expect(all.rows.filter(r => !r.group).length).toBe(all.total);
        expect(treePresentation(s, {filter: 'network'}).rows.some(r => r.pid === 21)).toBe(true);
        expect(treePresentation(s, {filter: 'background'}).rows.some(r => r.name === 'python')).toBe(true);
    });
    it('reveals a deeply nested alert while keeping explicit collapse available', () => {
        const s = fixture();
        s.tree.value[0].children[0].children[0].children = [{pid: 22, start_ms: 22, name: 'deep-helper', owner_uid: 1000, children: []}];
        s.events.value[0].process = {pid: 22, start_ms: 22} as any;
        expect(treePresentation(s, {}).rows.some(r => r.pid === 22)).toBe(true);
        expect(treePresentation(s, {expanded: {'21:21': false}}).rows.some(r => r.pid === 22)).toBe(false);
    });
    it('groups app helpers without merging unrelated names', () => { const f = treeFacts(fixture()); expect(f.groups.get('app:1000:browser.desktop')!.members.map((p: Row) => p.pid)).toEqual([20, 21]); expect(f.byId.get('40:40')!.groupId).not.toBe(f.byId.get('41:41')!.groupId); expect(f.byId.get('40:40')!.open).toBe(0); });
    it('keeps background activity accessible and opens alerted service branches', () => { const t = treePresentation(fixture(), {}); expect(t.total).toBe(6); expect(t.matched).toBe(6); expect(t.rows.some(r => r.id === 'category:background')).toBe(true); expect(t.rows.some(r => r.name === 'backup')).toBe(true); expect(t.rows.some(r => r.name === 'network-helper')).toBe(false); const expanded = treePresentation(fixture(), { expanded: { 'app:1000:browser.desktop': true } }); expect(expanded.rows.some(r => r.name === 'network-helper')).toBe(true); });
    it('filters by real open connections and retains parent context in Expert', () => { const s = fixture(); const t = treePresentation(s, { filter: 'network', expert: true, query: 'helper' }); expect(t.matched).toBe(1); expect(t.rows.map(r => r.pid)).toEqual([1, 20, 21]); expect(t.rows[0].context).toBe(true); });
    it('search expands matching groups and reports an empty result', () => { expect(treePresentation(fixture(), { query: 'network-helper' }).rows.some(r => r.pid === 21)).toBe(true); expect(treePresentation(fixture(), { query: 'no-such-app' }).matched).toBe(0); });
    it('links only alerts with an exact process identity', () => { const s = fixture(); expect(treePresentation(s, { filter: 'attention' }).matched).toBe(1); s.events.value[0].process!.start_ms = 999; const f = treeFacts(s); expect(f.byId.get('30:30')!.alerts).toHaveLength(0); expect(f.unassignedAlerts).toBe(1); });
    it('preserves a selection across filters and distinguishes process replacement', () => { const s = fixture(); expect(treePresentation(s, { selected: '20:20', filter: 'background' }).selection?.pid).toBe(20); s.tree.value[0].children[0].start_ms = 200; expect(treePresentation(s, { selected: '20:20' }).selection).toBeNull(); });
    it('keeps thousands of helpers collapsed without dropping inventory', () => { const s = initialSnapshot(); s.tree.value = [{ pid: 1, start_ms: 1, name: 'app', app_id: 'large', owner_uid: 1000, children: Array.from({ length: 2500 }, (_, i) => ({ pid: i + 2, start_ms: i + 2, name: 'helper', owner_uid: 1000, children: [] })) }]; const t = treePresentation(s, {}); expect(t.total).toBe(2501); expect(t.rows).toHaveLength(2); expect(t.groups.values().next().value!.members).toHaveLength(2501); });
});
