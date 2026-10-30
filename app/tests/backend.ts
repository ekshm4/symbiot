import type { Page } from '@playwright/test';
const status = { capture: 'capturing', latency: { net_ms: 2, proc_ms: 1 }, modules: [{ id: 'capture.process', enabled: true, health: 'ok', note: 'Kernel process capture' }], dropped: 0, kill_switch: 'off', active_profile: 'routine-maintenance', version: '0.1.0', remote_operator_enabled: false, cloud_sources_enabled: false, deep_inspection: { enabled: false, apps: 0 }, route_probes_enabled: false, events_per_sec: 4, rss_mb: 18.5 };
const event = { schema: { version: '1' }, '@timestamp': new Date().toISOString(), event: { id: 'evt-real', sequence: 1, ingested: '', kind: 'event', category: 'network', type: 'connection', action: 'connect', outcome: 'success', module: 'capture.network' }, agent: { id: 'machine', version: '1' }, host: { hostname: 'backend-host' }, symbiot: { redactions: [] }, process: { pid: 42, start_ms:100, name: 'observed-worker' }, destination: { ip: '192.0.2.45', port: 443 } };
const alert = { schema: { version: '1' }, alert: { id: 'alert-1', created: new Date().toISOString(), updated: new Date().toISOString(), status: 'open', severity: 4, risk_label: 'ACT NOW', category: 'network', confidence: 'high' }, summary: { what: 'Observed connection needs review', why: 'Reported by a detection rule.', todo: 'Review the destination.' }, technical: { title: 'A real rule finding' }, detector: { type: 'rule', id: 'rule-1' }, evidence: { event_ids: ['evt-real'], primary: { process: 'observed-worker', destination: '192.0.2.45' } }, suggested_actions: [{ tool: 'response.block_ip', args: { ip: '192.0.2.45' }, label: 'Block observed address' }], agent: { id: 'machine' } };
export async function backend(page: Page, overrides:Record<string,any>={}, statusOverrides:Record<string,any>={}) {
    const runtimeStatus = {...status, ...statusOverrides};
    alert.alert.status="open";
    const requests: {
        method: string;
        params: any;
    }[] = [];
    let offline = false, unapplied = false;
    let plan: any = null;
    const reply = (method: string, params: any) => { if(method !== 'tools.call' && Object.hasOwn(overrides,method))return typeof overrides[method] === 'function' ? overrides[method](params) : overrides[method]; switch (method) {
        case 'system.hello': return { agent: { id: 'machine', hostname: 'backend-host', version: '1' }, role: 'owner' };
        case 'system.status': return runtimeStatus;
        case 'tools.list': return { tools: [] };
        case 'events.query': return { items: [event], cursor: '1' };
        case 'alerts.query': return { items: [alert] };
        case 'alerts.set_status':
            alert.alert.status = params.action === 'resolve' ? 'resolved' : params.action === 'false-positive' ? 'false_positive' : 'acknowledged';
            return { alert, persisted: true };
        case 'actions.list': return { items: plan ? [plan] : [] };
        case 'actions.plan':
            plan = { id: 'plan-1', title: params.title, goal: params.goal, profile: 'routine-maintenance', source: 'user_request', requested_by: { type: 'human', id: 'person', display: 'You' }, state: 'proposed', steps: params.steps.map((s: any) => ({ ...s, id: 's1', description: 'Block the observed address', technical: s.tool + ' ' + JSON.stringify(s.args), state: 'awaiting_confirm', gate: 'confirm', effect: 'destructive', reversible: true })) };
            return { plan, ran: [] };
        case 'actions.confirm':
            if (!unapplied)
                throw { code: 'DENIED_BY_ACTOR', message: 'The browser bridge cannot confirm.' };
            plan = { ...plan, state: 'completed', steps: plan.steps.map((s: any) => ({ ...s, state: 'succeeded', result: { applied: false, reason: 'No privileged helper' } })) };
            return { plan, ran: [{ applied: false }] };
        case 'actions.cancel':
            plan.state = 'cancelled';
            return { plan };
        case 'audit.query': return { items: [{ id: 'audit-1', timestamp: new Date().toISOString(), kind: 'plan.created', actor: 'human:person', data: { reason: 'Observed action' }, hash: 'abcd' }], chain: { ok: true, checked: 1 } };
        case 'tools.call':
            if(Object.hasOwn(overrides,params.tool))return typeof overrides[params.tool]==='function'?overrides[params.tool](params.args):overrides[params.tool];
            switch (params.tool) {
                case 'destinations.list': return { items: [{ ip: '192.0.2.45', times_seen: 2, verdict: 'watch', domains: [], programs: [{ executable: 'observed-worker' }], geo: { city: null, country: null } }] };
                case 'network.process_rollup': return { items: [{ pid: 42, executable: 'observed-worker', connections: { open: 1, total: 2 } }] };
                case 'system_map.get_process_tree': return { items: [{ pid: 42, start_ms:100, identity_available:true, app_id:'observed.desktop',app_name:'observed-worker',owner_uid:1000,name: 'observed-worker', cpu_percent: 1.2, description: 'sleeping', children: [] }] };
                case 'rules.list': return { items: [{ id: 'rule-1', what: 'Observed rule', enabled: true, mode: 'alert' }] };
                default: return { items: [] };
            }
            ;
        default: throw { code: 'NOT_FOUND', message: 'Not implemented' };
    } };
    await page.route('http://127.0.0.1:5184/**', async (route) => { if (offline)
        return route.abort(); const url = new URL(route.request().url()); if (url.pathname === '/events')
        return route.fulfill({ contentType: 'text/event-stream', body: '' }); if (url.pathname === '/status')
        return route.fulfill({ json: runtimeStatus }); const body = route.request().postDataJSON(); requests.push(body); try {
        await route.fulfill({ json: { result: reply(body.method, body.params ?? {}) } });
    }
    catch (error) {
        await route.fulfill({ json: { error } });
    } });
    return { requests, setOffline: (v: boolean) => offline = v, setUnapplied: () => unapplied = true };
}
export async function nav(page: Page, label: string) { await page.locator('nav button').filter({ hasText: label }).click(); }
