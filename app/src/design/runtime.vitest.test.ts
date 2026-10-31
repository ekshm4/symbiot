import { afterEach, describe, expect, it, vi } from 'vitest';
import { AppRuntime, initialSnapshot, isHostKeyVerificationFailure, mergeEvents, type Connection } from './runtime';
import { dataModel, makeModels, type Host } from './models';
import type { SymbiotEvent, AgentStatus } from '../contracts/types';
const status: AgentStatus = { capture: 'capturing', latency: { net_ms: 2, proc_ms: 1 }, modules: [], dropped: 0, kill_switch: 'off', active_profile: 'routine-maintenance', version: '0.1.0', remote_operator_enabled: false, cloud_sources_enabled: false, deep_inspection: { enabled: false, apps: 0 }, route_probes_enabled: false };
const event = (id: string, sequence: number): SymbiotEvent => ({ schema: { version: '1' }, '@timestamp': new Date(1700000000000 + sequence * 1000).toISOString(), event: { id, sequence, ingested: '', kind: 'event', category: 'process', type: 'start', action: 'exec', outcome: 'success', module: 'capture.process' }, agent: { id: 'test', version: '1' }, host: { hostname: 'real-host' }, symbiot: { redactions: [] }, process: { pid: sequence, name: 'observed-program' } });
function connection() {
    let onStatus: (s: AgentStatus) => void = () => { };
    let push: (items: unknown[], dropped: number) => void = () => { };
    const rpc = vi.fn(async (method: string): Promise<any> => method === 'system.status' ? status : method === 'tools.list' ? { tools: [] } : method === 'tools.call' ? { items: [] } : method === 'events.query' ? { items: [event('a', 1)] } : method === 'actions.plan' ? { plan: { id: 'plan' } } : { items: [] });
    const client = { id: 'test', info: { hostname: 'real-host', version: '1', role: 'owner' }, rpc, status: () => status, onStatus: (fn: typeof onStatus) => { onStatus = fn; return vi.fn(); }, subscribe: (_kind: string, _where: unknown, fn: typeof push) => { push = fn; return vi.fn(); }, dispose: vi.fn() } as unknown as Connection;
    return { client, rpc, offline: () => onStatus({ ...status, capture: 'offline' }), push: (items: unknown[]) => push(items, 0) };
}
afterEach(() => vi.useRealTimers());
describe('replacement runtime', () => {
    it('keeps the Agent connected while listening is off and catches up on resume', async () => {
        const c=connection(),subscribe=vi.spyOn(c.client,'subscribe'),r=new AppRuntime(async()=>c.client,true);
        r.setListening(false);r.start();
        await vi.waitFor(()=>expect(r.snapshot.connection).toBe('connected'));
        expect(subscribe).not.toHaveBeenCalled();
        expect(c.rpc.mock.calls.some(([method])=>method==='events.query')).toBe(false);
        r.setListening(true);
        await vi.waitFor(()=>expect(r.snapshot.events.state).toBe('ready'));
        expect(subscribe).toHaveBeenCalledOnce();
        expect(r.snapshot.events.value.map(row=>row.event.id)).toEqual(['a']);
        r.setListening(false);const before=c.rpc.mock.calls.length;
        await r.refresh();expect(c.rpc.mock.calls).toHaveLength(before);
        expect(r.snapshot.connection).toBe('connected');
        r.stop();
    });
    it('marks an unrecoverable event gap after listening resumes',async()=>{
        const c=connection(),r=new AppRuntime(async()=>c.client,true);r.start();
        await vi.waitFor(()=>expect(r.snapshot.events.value.map(row=>row.event.id)).toEqual(['a']));
        r.setListening(false);
        c.rpc.mockImplementation(async(method:string)=>method==='system.status'?status:method==='events.query'?{items:[event('d',4)]}:method==='tools.list'?{tools:[]}:{items:[]});
        r.setListening(true);
        await vi.waitFor(()=>expect(r.snapshot.events.value.some(row=>row.event.id==='d')).toBe(true));
        expect(r.snapshot.recoveryGap).toBe(true);r.stop();
    });
    it('loads observations and never replaces missing values with demo records', async () => { const c = connection(), r = new AppRuntime(async () => c.client, true); r.start(); await vi.waitFor(() => expect(r.snapshot.events.state).toBe('ready')); expect(r.snapshot.hostname).toBe('real-host'); expect(r.snapshot.events.value[0].process?.name).toBe('observed-program'); expect(dataModel(r.snapshot).EP).toEqual([]); expect(dataModel(r.snapshot).HOME).toBeNull(); r.stop(); });
    it('retains the last complete inventory when a partial generation arrives', async () => {
        const c = connection();
        let treeCalls = 0;
        c.rpc.mockImplementation(async (method: string, params?: any) => {
            if (method === 'system.status') return status;
            if (method === 'tools.call' && params?.tool === 'system_map.get_process_tree') {
                treeCalls++;
                if (treeCalls > 2) throw { data: { code: 'TRANSPORT' }, message: 'Agent disconnected' };
                if (treeCalls === 2) return { items: [{ pid: 2, name: 'partial-only', children: [] }], inventory: { generation: 'agent-a:runtime:2', observed_at: '2026-10-20T08:00:03Z', completeness: 'incomplete', skipped_unreadable: 3, item_count: 1 } };
                return { items: [{ pid: 1, name: 'init', children: [] }],
                    inventory: { generation: 'agent-a:runtime:1', observed_at: '2026-10-20T08:00:00Z',
                        completeness: 'complete', skipped_unreadable: 0, item_count: 1 } };
            }
            if (method === 'tools.call') return { items: [] };
            if (method === 'events.query') return { items: [] };
            if (method === 'tools.list') return { tools: [] };
            return { items: [] };
        });
        const r = new AppRuntime(async () => c.client, true);
        r.start();
        await vi.waitFor(() => expect(r.snapshot.treeMeta.value?.generation).toBe('agent-a:runtime:1'));
        expect(r.snapshot.treeMeta.value?.stale).toBe(false);
        await r.refresh();
        expect(r.snapshot.treeMeta.value?.generation).toBe('agent-a:runtime:1');
        expect(r.snapshot.treeMeta.value?.stale).toBe(true);
        expect(r.snapshot.tree.value[0]?.name).toBe('init');
        await r.refresh();
        expect(r.snapshot.tree.value[0]?.name).toBe('init');
        r.stop();
    });
    it('retains the last complete inventory and marks it stale after transport failure', async () => {
        const c = connection();
        let treeCalls = 0;
        c.rpc.mockImplementation(async (method: string, params?: any) => {
            if (method === 'system.status') return status;
            if (method === 'tools.call' && params?.tool === 'system_map.get_process_tree') {
                treeCalls++;
                if (treeCalls > 1) throw { data: { code: 'TRANSPORT' }, message: 'Agent disconnected' };
                return { items: [{ pid: 1, name: 'init', children: [] }],
                    inventory: { generation: 'agent-a:runtime:1', observed_at: '2026-10-20T08:00:00Z',
                        completeness: 'complete', skipped_unreadable: 0, item_count: 1 } };
            }
            if (method === 'tools.call') return { items: [] };
            if (method === 'events.query') return { items: [] };
            if (method === 'tools.list') return { tools: [] };
            return { items: [] };
        });
        const r = new AppRuntime(async () => c.client, true);
        r.start();
        await vi.waitFor(() => expect(r.snapshot.audit.state).toBe('ready'));
        expect(r.snapshot.treeMeta.value?.generation).toBe('agent-a:runtime:1');
        expect(r.snapshot.treeMeta.value?.stale).toBe(false);
        await r.refresh();
        expect(r.snapshot.treeMeta.value?.stale).toBe(true);
        expect(r.snapshot.tree.value[0]?.name).toBe('init');
        r.stop();
    });
    it('deduplicates event pushes and retains chronological order', () => { const rows = mergeEvents([event('a', 1)], [event('a', 1), event('b', 2)]); expect(rows.map(e => e.event.id)).toEqual(['b', 'a']); });
    it('marks missing tools unavailable and preserves successful resources', async () => { const c = connection(); c.rpc.mockImplementation(async (method: string, params?: any) => { if (method === 'system.status')
        return status; if (method === 'tools.call' && params?.tool === 'destinations.list')
        throw { data: { code: 'NOT_FOUND' }, message: 'No destinations tool' }; return method === 'tools.call' ? { ok: true, output: { items: [] } } : { items: [] }; }); const r = new AppRuntime(async () => c.client, true); r.start(); await vi.waitFor(() => expect(r.snapshot.destinations.state).toBe('unavailable')); expect(r.snapshot.tree.state).toBe('ready'); expect(r.snapshot.destinations.error).toContain('NOT_FOUND'); r.stop(); });
    it('proposing an action never confirms it', async () => { const c = connection(), r = new AppRuntime(async () => c.client, true); r.start(); await vi.waitFor(() => expect(r.snapshot.connection).toBe('connected')); const result=await r.propose('Block observed address', [{ tool: 'response.block_ip', args: { ip: '192.0.2.5' } }]); expect(result.plan._agentId).toBe('test'); expect(c.rpc.mock.calls.some(([method]) => method === 'actions.confirm')).toBe(false); r.stop(); });
    it('reconnects after a disconnect and deduplicates replayed events', async () => { vi.useFakeTimers(); const first = connection(), second = connection(), connect = vi.fn().mockResolvedValueOnce(first.client).mockResolvedValue(second.client), r = new AppRuntime(connect, true); r.start(); await vi.advanceTimersByTimeAsync(0); first.offline(); expect(r.snapshot.connection).toBe('offline'); await vi.advanceTimersByTimeAsync(1000); expect(connect).toHaveBeenCalledTimes(2); second.push([event('a', 1), event('b', 2)]); expect(r.snapshot.events.value.map(e => e.event.id)).toEqual(['b', 'a']); r.stop(); expect(first.client.dispose).toHaveBeenCalled(); expect(second.client.dispose).toHaveBeenCalled(); });
    it('stops automatic SSH retries after a host-key failure until the owner retries', async () => {
        vi.useFakeTimers();
        const local = connection();
        const remote = {kind:'ssh' as const,host:'office',user:'owner',port:22};
        const failure = {code:'SSH',message:'WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED! Host key verification failed.'};
        const connect = vi.fn(async (target:any) => target.kind==='local' ? local.client : Promise.reject(failure));
        const runtime = new AppRuntime(connect,true);
        runtime.start();
        await vi.advanceTimersByTimeAsync(0);
        await expect(runtime.selectTarget(remote)).rejects.toThrow(/Host key verification failed/);
        expect(runtime.snapshot.connection).toBe('offline');
        expect(connect).toHaveBeenCalledTimes(2);
        await vi.advanceTimersByTimeAsync(60000);
        expect(connect).toHaveBeenCalledTimes(2);
        runtime.retry();
        await vi.advanceTimersByTimeAsync(0);
        expect(connect).toHaveBeenCalledTimes(3);
        runtime.stop();
    });
    it('distinguishes host-key verification from ordinary SSH login failures', () => {
        expect(isHostKeyVerificationFailure({code:'SSH',message:'No ED25519 host key is known for office'})).toBe(true);
        expect(isHostKeyVerificationFailure({code:'SSH',message:'Permission denied (publickey). Verify the host fingerprint and key login.'})).toBe(false);
    });
    it('ignores responses from a connection stopped during a load', async () => { const c = connection(); let release: (v: any) => void = () => { }; c.rpc.mockImplementation(async (method: string) => method === 'system.status' ? new Promise(resolve => release = resolve) : { items: [] }); const r = new AppRuntime(async () => c.client, true); r.start(); await Promise.resolve(); r.stop(); release(status); await Promise.resolve(); await Promise.resolve(); expect(r.snapshot.events.value).toEqual([]); });
    it('does not invent coordinates, CPU or signatures', () => { const snap = initialSnapshot(); snap.destinations.value = [{ ip: '192.0.2.4', times_seen: 3, geo: { city: 'Known city', country: 'XX' } }]; snap.tree.value = [{ pid: 5, name: 'process', children: [] }]; const d = dataModel(snap); expect(d.EP[0].lat).toBeNull(); expect(d.EP[0].lon).toBeNull(); expect(d.TREE[0].cpu).toBe('—'); expect(d.TREE[0].signed).toBeNull(); });
    it('handles every supported screen with empty backend resources', () => { for (const screen of ['home', 'globe', 'tree', 'core', 'river', 'events', 'rules', 'audit', 'plans']) {
        const state = { snapshot: initialSnapshot(), screen, mode: 'Simple', pos: {}, gTab: 'Endpoints', gQuery: '', sortDir: { events: 'desc', audit: 'desc' }, evQ: '', evTab: 'all', ruleQ: '', audQ: '', audTab: 'all', lane: 'net' };
        const host = { state, props: { runtime: { rpc: vi.fn(), setProcessScope: vi.fn() } }, setState: vi.fn(), go: vi.fn(), ask: vi.fn() } as unknown as Host;
        expect(() => makeModels(host)).not.toThrow();
    } });
});

it('offers a backend undo only for a step that was applied', () => {
 const snapshot=initialSnapshot(); snapshot.plans.value=[{id:'p1',state:'completed',steps:[{id:'s1',tool:'destinations.set_verdict',state:'succeeded',result:{applied:true},undo:{tool:'destinations.set_verdict',args:{ip:'192.0.2.45',verdict:'watch'}}}]}];
 const propose=vi.fn();const host={state:{snapshot,screen:'plans',mode:'Simple',pos:{},gTab:'Endpoints',gQuery:'',sortDir:{events:'desc',audit:'desc'},evQ:'',evTab:'all',ruleQ:'',audQ:'',audTab:'all',lane:'net'},setState:vi.fn(),go:vi.fn(),ask:vi.fn(),propose} as unknown as Host;
 const model=makeModels(host);expect(model.planSteps[0].canUndo).toBe(true);model.planSteps[0].undo();expect(propose).toHaveBeenCalledWith(expect.stringContaining('Undo'),[{tool:'destinations.set_verdict',args:{ip:'192.0.2.45',verdict:'watch'}}]);
 snapshot.plans.value[0].steps[0].result.applied=false;expect(makeModels(host).planSteps[0].canUndo).toBe(false);
});

it('clears observations and ignores old pushes when selecting another machine',async()=>{
 const local=connection(),remote=connection();Object.defineProperty(remote.client,'id',{value:'remote-agent'});remote.client.info.hostname='office-pc';
 const remoteTarget={kind:'ssh' as const,host:'office',user:'owner',port:22};
 const connect=vi.fn(async(target:any)=>target.kind==='ssh'?remote.client:local.client),r=new AppRuntime(connect,true);
 r.start();await vi.waitFor(()=>expect(r.snapshot.events.state).toBe('ready'));
 const switching=r.selectTarget(remoteTarget);expect(r.snapshot.events.value).toEqual([]);expect(r.snapshot.alerts.value).toEqual([]);
 await switching;local.push([event('wrong-machine',9)]);expect(r.snapshot.events.value.some(e=>e.event.id==='wrong-machine')).toBe(false);
 expect(r.snapshot.hostname).toBe('office-pc');expect(connect).toHaveBeenLastCalledWith(remoteTarget);
 r.stop();
});
