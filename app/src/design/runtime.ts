import {LOCAL,targetKey,type MachineTarget} from './machines';
import type { AgentClient, AgentStatus, SymbiotEvent, ToolDescriptor } from '../contracts/types';
import { toAlert } from '../features/user-layer/alerts/live';
import type { Alert } from '../features/user-layer/types';
// Raw records remain at the protocol boundary; presentation adapters narrow fields.
export type Row = Record<string, any>;
export type Rpc = (method: string, params?: object) => Promise<any>;
export interface Connection extends AgentClient {
    rpc: Rpc;
    dispose(): void;
    setStatusPollInterval?(ms:number):void;
}
export interface Resource<T> {
    value: T;
    state: 'loading' | 'ready' | 'error' | 'unavailable';
    error: string;
    updated: number | null;
}
export interface InventoryMeta { generation: string; observed_at: string; completeness: "complete" | "incomplete"; skipped_unreadable: number; item_count: number; stale: boolean; }
export interface Snapshot {
    connection: 'connecting' | 'connected' | 'offline';
    listening: boolean;
    target?: MachineTarget;
    connectionEpoch?: number;
    hostname: string;
    platform?: 'linux' | 'windows';
    agentId: string;
    connectionIdentity: {id?:string;kind:string;address:string;host_key_verification?:string;verification_detail?:string} | null;
    status: AgentStatus | null;
    error: string;
    lastSeen: number | null;
    dropped: number;
    recoveryGap: boolean;
    tools: Resource<ToolDescriptor[]>;
    events: Resource<SymbiotEvent[]>;
    alerts: Resource<Alert[]>;
    destinations: Resource<Row[]>;
    rollups: Resource<Row[]>;
    tree: Resource<Row[]>;
    treeMeta: Resource<InventoryMeta | null>;
    rules: Resource<Row[]>;
    plans: Resource<Row[]>;
    reconciliation: Resource<Row[]>;
    audit: Resource<Row[]>;
    clients: Resource<Row[]>;
    config: Resource<Row>;
    traffic: Resource<Row>;
    requests: Resource<Row[]>;
    policies: Resource<Row[]>;
    learning: Resource<Row>;
    labels: Resource<Row>;
    terminal: Resource<Row>;
    checkpoints: Resource<Row[]>;
    canvas: Resource<Row>;
    scope: Resource<Row>;
    chain: Row | null;
}
export function resource<T>(value: T): Resource<T> { return { value, state: 'loading', error: '', updated: null }; }
export function initialSnapshot(): Snapshot {
    return { connection: 'connecting', listening:true, hostname: 'this machine', agentId: '', connectionIdentity:null, status: null, error: '', lastSeen: null, dropped: 0, recoveryGap: false,
        tools: resource([]), events: resource([]), alerts: resource([]), destinations: resource([]), rollups: resource([]), tree: resource([]), treeMeta: resource(null),
        rules: resource([]), plans: resource([]), reconciliation:resource([]), audit: resource([]), clients: resource([]), config: resource({}), traffic:resource({}), requests:resource([]), policies:resource([]), learning:resource({}), labels:resource({}), terminal:resource({}), checkpoints:resource([]), canvas:resource({}), scope:resource({items:[]}), chain: null };
}
export function errorText(error: unknown): string {
    const e = error as {
        code?: string | number;
        data?: {
            code?: string;
        };
        message?: string;
    };
    return [e?.data?.code ?? e?.code, e?.message ?? (typeof error === 'string' ? error : 'The request failed.')].filter(Boolean).join(': ');
}
export function isHostKeyVerificationFailure(error: unknown): boolean {
    const message = typeof error === 'string' ? error : normalizeError(error).message;
    return /remote host identification has changed|host key verification failed|possible dns spoofing detected|no [^\n]*host key is known|offending [^\n]*host key/i.test(message);
}
export function normalizeError(error: unknown): {
    code: string;
    message: string;
} {
    const e = error as {
        code?: string | number;
        data?: {
            code?: string;
        };
        message?: string;
    };
    return { code: String(e?.data?.code ?? e?.code ?? 'TRANSPORT'), message: e?.message ?? String(error) };
}
export function mergeEvents(old: SymbiotEvent[], incoming: SymbiotEvent[]): SymbiotEvent[] {
    const rows = new Map(old.map(e => [e.event.id, e]));
    for (const e of incoming)
        if (e?.event?.id && e['@timestamp'])
            rows.set(e.event.id, e);
    return [...rows.values()].sort((a, b) => Date.parse(b['@timestamp']) - Date.parse(a['@timestamp']) || b.event.sequence - a.event.sequence).slice(0, 2000);
}
const unavailable = (error: unknown) => ['NOT_FOUND', '-32601', 'MODULE_DISABLED'].includes(normalizeError(error).code);
export class AppRuntime {
    snapshot = initialSnapshot();
    target: MachineTarget=LOCAL;
    private listeners = new Set<() => void>();
    private connection: Connection | null = null;
    private disposers: (() => void)[] = [];
    private eventOff?: () => void;
    private listening = true;
    private retryTimer?: ReturnType<typeof setTimeout>;
    private pollTimer?: ReturnType<typeof setTimeout>;
    private epoch = 0;
    private retryDelay = 1000;
    private stopped = true;
    private polling = false;
    private sequence = 0;
    private mutations = new Set<string>();
    private processScope: {pid:number;start_ms:number}[] | null=null;
    private scopeEpoch=0;
    setProcessScope = (processes:{pid:number;start_ms:number}[]|null) => {const next=processes?[...processes].sort((a,b)=>a.pid-b.pid||a.start_ms-b.start_ms):null;if(JSON.stringify(next)===JSON.stringify(this.processScope))return;this.processScope=next;this.scopeEpoch++;this.patch({scope:resource({items:[]})});void this.refresh();};
    constructor(private connect: (target:MachineTarget) => Promise<Connection | null>, readonly native: boolean) { }
    onChange = (fn: () => void) => { this.listeners.add(fn); return () => { this.listeners.delete(fn); }; };
    private publish() { for (const fn of this.listeners)
        fn(); }
    private patch(next: Partial<Snapshot>) { this.snapshot = { ...this.snapshot, ...next }; this.publish(); }
    start() { if (!this.stopped)
        return; this.stopped = false; void this.open(); }
    stop() { this.stopped = true; this.epoch++; clearTimeout(this.retryTimer); clearTimeout(this.pollTimer); this.cleanup(); }
    private cleanup() { this.eventOff?.();this.eventOff=undefined;for (const off of this.disposers.splice(0))
        off(); this.connection?.dispose(); this.connection = null; }
    setListening(enabled:boolean) {
        if(this.listening===enabled)return;
        this.listening=enabled;this.patch({listening:enabled});
        this.connection?.setStatusPollInterval?.(enabled?1000:30000);
        if(!enabled){clearTimeout(this.pollTimer);this.eventOff?.();this.eventOff=undefined;return;}
        if(this.connection&&this.snapshot.connection==='connected'){
            const epoch=this.epoch;this.subscribeEvents(epoch);void this.refresh(epoch).then(()=>{if(!this.stopped&&epoch===this.epoch&&this.listening)this.schedule(epoch);});
        }
    }
    retry = () => { if (this.stopped)
        return; clearTimeout(this.retryTimer); clearTimeout(this.pollTimer); this.cleanup(); void this.open(); };
    async selectTarget(target:MachineTarget, listening=true) {
        if(!this.native)throw Error('Remote computers use SSH in the desktop app.');
        if(this.mutations.size)throw Error('Wait for the current action before changing machines.');
        if(targetKey(target)===targetKey(this.target)&&this.snapshot.connection==='connected'){this.setListening(listening);return;}
        this.epoch++;clearTimeout(this.retryTimer);clearTimeout(this.pollTimer);this.cleanup();
        this.target=target;this.listening=listening;this.sequence=0;this.processScope=null;this.scopeEpoch++;this.polling=false;
        this.snapshot={...initialSnapshot(),listening,target,hostname:target.kind==='ssh'?target.host:'this machine'};this.publish();
        if(!this.stopped)await this.open();
        if(this.snapshot.connection==='offline')throw Error(this.snapshot.error);
    }
    private async open() {
        const epoch = ++this.epoch;
        this.patch({ connection: 'connecting', error: '' });
        try {
            const connection = await this.connect(this.target);
            if (this.stopped || epoch !== this.epoch) {
                connection?.dispose();
                return;
            }
            if (!connection)
                throw new Error('No Agent socket is reachable. Start symbiotd, then retry.');
            this.connection = connection;
            connection.setStatusPollInterval?.(this.listening?1000:30000);
            const status = await connection.rpc('system.status');
            if (this.stopped || epoch !== this.epoch)
                return;
            if (this.snapshot.agentId && this.snapshot.agentId !== connection.id) {
                this.sequence = 0;
                this.snapshot = initialSnapshot();
            }
            this.retryDelay = 1000;
            this.patch({ connection: 'connected', target:this.target, connectionEpoch:epoch, hostname: connection.info.hostname, platform:connection.info.platform??(this.target.kind==='ssh'?this.target.platform??'linux':undefined), agentId: connection.id, connectionIdentity:connection.info.connection??null, status, lastSeen: Date.now(), error: '' });
            this.disposers.push(connection.onStatus(s => {
                if (this.stopped || epoch !== this.epoch)
                    return;
                if (s.capture === 'offline') {
                    this.failed(new Error('Agent disconnected; retained values are the last snapshot.'));
                    return;
                }
                this.patch({ status: s, lastSeen: Date.now() });
            }));
            if(this.listening){
                this.subscribeEvents(epoch);
                await this.refresh(epoch);
                if (!this.stopped && epoch === this.epoch && this.listening)this.schedule(epoch);
            }
        }
        catch (e) {
            if (epoch === this.epoch && !this.stopped)
                this.failed(e);
        }
    }
    private subscribeEvents(epoch:number){
        if(this.eventOff||!this.connection||!this.listening)return;
        this.eventOff=this.connection.subscribe('events',null,(items,dropped)=>{
            if(this.stopped||epoch!==this.epoch||!this.listening)return;
            this.acceptEvents(items as SymbiotEvent[]);
            if(dropped)this.patch({dropped:this.snapshot.dropped+dropped,recoveryGap:true});
        });
    }
    private failed(error: unknown) {
        this.epoch++;
        clearTimeout(this.pollTimer);
        this.cleanup();
        this.patch({ connection: 'offline', error: errorText(error) });
        clearTimeout(this.retryTimer);
        if (this.target.kind === 'ssh' && isHostKeyVerificationFailure(error)) return;
        this.retryTimer = setTimeout(() => void this.open(), this.retryDelay);
        this.retryDelay = Math.min(30000, this.retryDelay * 2);
    }
    private schedule(epoch: number) {
        this.pollTimer = setTimeout(async () => {
            await this.refresh(epoch);
            if (!this.stopped && epoch === this.epoch && this.listening)
                this.schedule(epoch);
        }, 3000);
    }
    rpc: Rpc = async (method, params = {}) => {
        if (!this.connection || this.snapshot.connection !== 'connected')
            throw { code: 'NOT_CONNECTED', message: 'No Agent is connected.' };
        try {
            return await this.connection.rpc(method, params);
        }
        catch (e) {
            throw normalizeError(e);
        }
    };
    private acceptEvents(items: SymbiotEvent[]) {
        const valid = items.filter(e => e?.event?.id && typeof e.event.sequence === 'number');
        if (valid.length)
            this.sequence = Math.max(this.sequence, ...valid.map(e => e.event.sequence));
        this.patch({ events: { value: mergeEvents(this.snapshot.events.value, valid), state: 'ready', error: '', updated: Date.now() } });
    }
    async refresh(epoch = this.epoch) {
        if (!this.listening || this.polling || !this.connection || this.snapshot.connection !== 'connected')
            return;
        this.polling = true;
        const call = this.connection.rpc;
        const originAgentId=this.connection.id;
        const scopeEpoch=this.scopeEpoch,scope=this.processScope;
        const load = async (key: keyof Snapshot, fn: () => Promise<any>, map = (v: any) => v.items ?? []) => {
            try {
                const reply = await fn();
                if (epoch !== this.epoch || this.stopped || !this.listening || (key==='scope' && scopeEpoch!==this.scopeEpoch))
                    return;
                if (key === 'events') {
                    const rows = reply.items ?? [];
                    if (rows.length && this.sequence && Math.min(...rows.map((e: SymbiotEvent) => e.event.sequence)) > this.sequence + 1)
                        this.patch({ recoveryGap: true });
                    this.acceptEvents(rows);
                }
                else {
                    if (key === 'tree') {
                        const meta = reply.inventory && typeof reply.inventory.generation === 'string'
                            ? { ...reply.inventory, stale: false } as InventoryMeta : null;
                        const previous = this.snapshot.treeMeta.value;
                        if (meta?.completeness === 'incomplete' && previous?.completeness === 'complete') {
                            // Keep the last complete generation visible; partial refresh is evidence of a gap, not a replacement.
                            this.patch({ treeMeta: { ...this.snapshot.treeMeta, value: { ...previous, stale: true }, state: 'error', error: 'The latest process scan was incomplete.' } });
                        } else {
                            this.patch({ tree: { value: map(reply), state: 'ready', error: '', updated: Date.now() },
                                treeMeta: { value: meta, state: meta ? 'ready' : 'unavailable', error: '', updated: Date.now() } });
                        }
                    } else {
                        this.patch({ [key]: { value: map(reply), state: 'ready', error: '', updated: Date.now() } });
                    }
                    if (key === 'audit')
                        this.patch({ chain: reply.chain ?? null });
                }
            }
            catch (e) {
                if (epoch !== this.epoch || this.stopped || !this.listening || (key==='scope' && scopeEpoch!==this.scopeEpoch))
                    return;
                const prior = this.snapshot[key] as Resource<unknown>;
                const unsupported = unavailable(e);
                const message = unsupported && this.snapshot.platform === 'windows'
                    ? 'This feature is unavailable on the connected Windows Agent. See Settings → Monitoring for capture coverage.'
                    : errorText(e);
                this.patch({ [key]: { ...prior, state: unsupported ? 'unavailable' : 'error', error: message } });
                if (key === 'tree' && this.snapshot.treeMeta.value) {
                    const priorMeta = this.snapshot.treeMeta;
                    this.patch({ treeMeta: { ...priorMeta, value: { ...priorMeta.value!, stale: true }, state: 'error', error: errorText(e) } });
                }
            }
        };
        const tool = async (name: string, args = {}) => {
            const reply = await call('tools.call', { tool: name, args });
            if (reply && typeof reply.ok === 'boolean') {
                if (!reply.ok)
                    throw reply.error;
                return reply.output;
            }
            // The current daemon returns a read's raw output. Contract mocks may
            // return ToolResult; accept both at this single protocol boundary.
            return reply;
        };
        try {
            // Always fetch the newest window, including after daemon restart. The Agent's
            // cursor is a tail cursor, not history pagination; never claim a total.
            await Promise.allSettled([
                load('tools', () => call('tools.list'), r => r.tools ?? []),
                load('events', () => call('events.query', { limit: 1000 })),
                load('alerts', () => call('alerts.query', { limit: 1000 }), r => (r.items ?? []).map(toAlert).filter(Boolean)),
                load('destinations', () => tool('destinations.list', { limit: 1000 })),
                load('rollups', () => tool('network.process_rollup')),
                load('tree', () => tool('system_map.get_process_tree')),
                load('rules', () => tool('rules.list')),
                load('plans', () => call('actions.list'),r=>(r.items??[]).map((plan:Row)=>({...plan,_agentId:originAgentId}))),
                load('reconciliation', () => call('actions.list'),r=>(r.reconciliation??[])),
                load('audit', () => call('audit.query', { limit: 1000 })),
                load('clients', () => tool('pairing.list_clients')),
                load('config', () => tool('config.get', {section:'capture'}), reply => reply),
                load('traffic',()=>tool('traffic.status'),r=>r),
                load('requests',()=>tool('traffic.requests')),
                load('policies',()=>tool('privacy.list')),
                load('learning',()=>tool('ml.dataset_health'),r=>r),
                load('labels',()=>tool('ml.labels'),r=>r.labels ?? {}),
                load('terminal',()=>tool('terminal.history'),r=>r),
                load('checkpoints',()=>tool('checkpoints.list')),
                load('canvas',()=>tool('canvas.get'),r=>r),
                ...(scope?[load('scope',()=>tool('network.group_destinations',{processes:scope} as any),r=>r)]:[]),
            ]);
        }
        finally {
            this.polling = false;
        }
    }
    async propose(title: string, steps: {
        tool: string;
        args: object;
    }[], alertId?: string, source?:'copilot_draft'): Promise<Row> {
        const originAgentId=this.snapshot.agentId;
        return this.mutate('proposal', async () => {const reply=await this.rpc('actions.plan', { title, goal: title, source:source??(alertId ? 'alert' : 'user_request'), ...(alertId ? { alert_id: alertId } : {}), steps });return {...reply,...(reply.plan?{plan:{...reply.plan,_agentId:originAgentId}}:{})};});
    }
    async action(method: string, plan: string, step?: string): Promise<Row> {
        return this.mutate(plan, () => this.rpc(method, { plan, ...(step ? { step } : {}) }));
    }
    async triage(id: string, action: 'ack' | 'resolve' | 'false-positive'): Promise<Row> {
        return this.mutate(id, () => this.rpc('alerts.set_status', { id, action }));
    }
    private async mutate(key: string, fn: () => Promise<Row>) {
        if (this.mutations.has(key))
            throw new Error('This request is already in progress.');
        this.mutations.add(key);
        try {
            return await fn();
        }
        finally {
            this.mutations.delete(key);
            await this.refresh();
        }
    }
}
export async function defaultRuntime(): Promise<AppRuntime> {
    const { isTauri } = await import('@tauri-apps/api/core');
    const native = isTauri();
    return new AppRuntime(async target => {
        if (native) {
            const { connectTauriAgent } = await import('../tauri/agentClient');
            return connectTauriAgent({propagateErrors:true,...(target.kind==='ssh'?{ssh:{host:target.host,user:target.user,port:target.port,platform:target.platform??'linux'}}:{})});
        }
        const base = import.meta.env.VITE_SYMBIOT_BRIDGE;
        if (!base)
            throw new Error('Browser monitoring needs VITE_SYMBIOT_BRIDGE. Use the desktop app for the local socket.');
        const { BridgeAgentClient } = await import('../dev/bridgeAgent');
        const client = new BridgeAgentClient(base);
        try {
            const hello = await client.rpc('system.hello', { client: 'symbiot-browser', protocol: '1.0' });
            Object.assign(client.info, hello.agent);
            return client;
        }
        catch (e) {
            client.dispose();
            throw e;
        }
    }, native);
}
