import type { AgentClient, AgentStatus, SymbiotEvent, ToolDescriptor } from '../contracts/types';
import { toAlert } from '../features/user-layer/alerts/live';
import type { Alert } from '../features/user-layer/types';
// Raw records remain at the protocol boundary; presentation adapters narrow fields.
export type Row = Record<string, any>;
export type Rpc = (method: string, params?: object) => Promise<any>;
export interface Connection extends AgentClient {
    rpc: Rpc;
    dispose(): void;
}
export interface Resource<T> {
    value: T;
    state: 'loading' | 'ready' | 'error' | 'unavailable';
    error: string;
    updated: number | null;
}
export interface Snapshot {
    connection: 'connecting' | 'connected' | 'offline';
    hostname: string;
    agentId: string;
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
    rules: Resource<Row[]>;
    plans: Resource<Row[]>;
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
    return { connection: 'connecting', hostname: 'this machine', agentId: '', status: null, error: '', lastSeen: null, dropped: 0, recoveryGap: false,
        tools: resource([]), events: resource([]), alerts: resource([]), destinations: resource([]), rollups: resource([]), tree: resource([]),
        rules: resource([]), plans: resource([]), audit: resource([]), clients: resource([]), config: resource({}), traffic:resource({}), requests:resource([]), policies:resource([]), learning:resource({}), labels:resource({}), terminal:resource({}), checkpoints:resource([]), canvas:resource({}), scope:resource({items:[]}), chain: null };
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
    private listeners = new Set<() => void>();
    private connection: Connection | null = null;
    private disposers: (() => void)[] = [];
    private retryTimer?: ReturnType<typeof setTimeout>;
    private pollTimer?: ReturnType<typeof setTimeout>;
    private epoch = 0;
    private retryDelay = 1000;
    /**
     * How often this machine is re-read.
     *
     * The machine on screen is worth 3 s; the others are worth a slower
     * clock, because all they owe the window is a switcher dot and an alert
     * badge. N machines at the foreground rate is N times the work for
     * screens nobody is looking at.
     */
    private pollMs = 3000;
    private stopped = true;
    private polling = false;
    private sequence = 0;
    private mutations = new Set<string>();
    private processScope: {pid:number;start_ms:number}[] | null=null;
    private scopeEpoch=0;
    setProcessScope = (processes:{pid:number;start_ms:number}[]|null) => {const next=processes?[...processes].sort((a,b)=>a.pid-b.pid||a.start_ms-b.start_ms):null;if(JSON.stringify(next)===JSON.stringify(this.processScope))return;this.processScope=next;this.scopeEpoch++;this.patch({scope:resource({items:[]})});void this.refresh();};
    constructor(private connect: () => Promise<Connection | null>, readonly native: boolean) { }
    onChange = (fn: () => void) => { this.listeners.add(fn); return () => { this.listeners.delete(fn); }; };
    private publish() { for (const fn of this.listeners)
        fn(); }
    private patch(next: Partial<Snapshot>) { this.snapshot = { ...this.snapshot, ...next }; this.publish(); }
    start() { if (!this.stopped)
        return; this.stopped = false; void this.open(); }
    stop() { this.stopped = true; this.epoch++; clearTimeout(this.retryTimer); clearTimeout(this.pollTimer); this.cleanup(); }
    private cleanup() { for (const off of this.disposers.splice(0))
        off(); this.connection?.dispose(); this.connection = null; }
    retry = () => { if (this.stopped)
        return; clearTimeout(this.retryTimer); clearTimeout(this.pollTimer); this.cleanup(); void this.open(); };
    private async open() {
        const epoch = ++this.epoch;
        this.patch({ connection: 'connecting', error: '' });
        try {
            const connection = await this.connect();
            if (this.stopped || epoch !== this.epoch) {
                connection?.dispose();
                return;
            }
            if (!connection)
                throw new Error('No Agent socket is reachable. Start symbiotd, then retry.');
            this.connection = connection;
            const status = await connection.rpc('system.status');
            if (this.stopped || epoch !== this.epoch)
                return;
            if (this.snapshot.agentId && this.snapshot.agentId !== connection.id) {
                this.sequence = 0;
                this.snapshot = initialSnapshot();
            }
            this.retryDelay = 1000;
            this.patch({ connection: 'connected', hostname: connection.info.hostname, agentId: connection.id, status, lastSeen: Date.now(), error: '' });
            this.disposers.push(connection.onStatus(s => {
                if (this.stopped || epoch !== this.epoch)
                    return;
                if (s.capture === 'offline') {
                    this.failed(new Error('Agent disconnected; retained values are the last snapshot.'));
                    return;
                }
                this.patch({ status: s, lastSeen: Date.now() });
            }));
            this.disposers.push(connection.subscribe('events', null, (items, dropped) => {
                if (this.stopped || epoch !== this.epoch)
                    return;
                this.acceptEvents(items as SymbiotEvent[]);
                if (dropped)
                    this.patch({ dropped: this.snapshot.dropped + dropped, recoveryGap: true });
            }));
            await this.refresh(epoch);
            if (!this.stopped && epoch === this.epoch)
                this.schedule(epoch);
        }
        catch (e) {
            if (epoch === this.epoch && !this.stopped)
                this.failed(e);
        }
    }
    private failed(error: unknown) {
        this.epoch++;
        clearTimeout(this.pollTimer);
        this.cleanup();
        this.patch({ connection: 'offline', error: errorText(error) });
        clearTimeout(this.retryTimer);
        this.retryTimer = setTimeout(() => void this.open(), this.retryDelay);
        this.retryDelay = Math.min(30000, this.retryDelay * 2);
    }
    private schedule(epoch: number) {
        this.pollTimer = setTimeout(async () => {
            await this.refresh(epoch);
            if (!this.stopped && epoch === this.epoch)
                this.schedule(epoch);
        }, this.pollMs);
    }
    /** 3 s for the machine on screen; slower for the rest. */
    setPollInterval(ms: number) { this.pollMs = Math.max(1000, ms); }
    /**
     * What this App will not send to this machine.
     *
     * Over an SSH tunnel the far Agent sees a local login by your own uid and
     * cannot tell it apart from one, so it CANNOT enforce the remote-operator
     * rules it would enforce over mTLS. This is the App declining to send —
     * a preference, not a permission, and it is worded that way wherever it
     * is shown. The Agent's own answer wins the moment it starts enforcing.
     */
    aiActionsAllowed = true;
    machineName = 'this machine';
    rpc: Rpc = async (method, params = {}) => {
        if (!this.connection || this.snapshot.connection !== 'connected')
            throw { code: 'NOT_CONNECTED', message: 'No Agent is connected.' };
        const actor = (params as { actor?: string }).actor;
        if (!this.aiActionsAllowed && actor && actor !== 'human' && !actor.startsWith('human:'))
            throw {
                code: 'REMOTE_NOT_ALLOWED',
                message: `This App does not send AI actions to ${this.machineName}. Turn them on for this machine in Settings → Machines.`,
            };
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
        if (this.polling || !this.connection || this.snapshot.connection !== 'connected')
            return;
        this.polling = true;
        const call = this.connection.rpc;
        const scopeEpoch=this.scopeEpoch,scope=this.processScope;
        const load = async (key: keyof Snapshot, fn: () => Promise<any>, map = (v: any) => v.items ?? []) => {
            try {
                const reply = await fn();
                if (epoch !== this.epoch || this.stopped || (key==='scope' && scopeEpoch!==this.scopeEpoch))
                    return;
                if (key === 'events') {
                    const rows = reply.items ?? [];
                    if (rows.length === 1000 && this.sequence && Math.min(...rows.map((e: SymbiotEvent) => e.event.sequence)) > this.sequence + 1)
                        this.patch({ recoveryGap: true });
                    this.acceptEvents(rows);
                }
                else {
                    this.patch({ [key]: { value: map(reply), state: 'ready', error: '', updated: Date.now() } });
                    if (key === 'audit')
                        this.patch({ chain: reply.chain ?? null });
                }
            }
            catch (e) {
                if (epoch !== this.epoch || this.stopped || (key==='scope' && scopeEpoch!==this.scopeEpoch))
                    return;
                const prior = this.snapshot[key] as Resource<unknown>;
                this.patch({ [key]: { ...prior, state: unavailable(e) ? 'unavailable' : 'error', error: errorText(e) } });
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
                load('plans', () => call('actions.list')),
                load('audit', () => call('audit.query', { limit: 1000 })),
                load('clients', () => tool('pairing.list_clients')),
                load('config', () => tool('config.get', {section:'capture'}), reply => reply.values ?? {}),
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
        return this.mutate('proposal', () => this.rpc('actions.plan', { title, goal: title, source:source??(alertId ? 'alert' : 'user_request'), ...(alertId ? { alert_id: alertId } : {}), steps }));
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
/**
 * How a machine is connected.
 *
 * The local machine may be FOUND — the native side knows the usual socket
 * paths. Any other machine is reached at the path the user gave for it and
 * nowhere else: falling back to a local search would quietly show this
 * machine's data under the other machine's name.
 */
export function connectFactory(native: boolean, machine: { id: string; socket?: string }) {
    return async (): Promise<Connection | null> => {
        if (native) {
            const { connectTauriAgent } = await import('../tauri/agentClient');
            return connectTauriAgent({ machine: machine.id, socket: machine.socket });
        }
        if (machine.id !== 'local')
            throw new Error('Another machine needs the desktop app: a browser cannot open a socket.');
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
    };
}

export async function defaultRuntime(): Promise<AppRuntime> {
    const { isTauri } = await import('@tauri-apps/api/core');
    const native = isTauri();
    return new AppRuntime(connectFactory(native, { id: 'local' }), native);
}
