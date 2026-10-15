import { IC, TONE, ST, STL, NAV, SCREENS, TREE_DEF, EV_TYPE_ICON, EV_TABS, AUD_TABS } from './static';
import type { Row, Snapshot } from './runtime';
import type { Alert } from '../features/user-layer/types';
// The migrated JSX has an open view-model boundary. Protocol resources are typed
// in runtime.ts; only this adapter and the supplied renderer use open rows.
export interface Host {
    state: any;
    props: {
        runtime: import('./runtime').AppRuntime;
    };
    setState(next: any): void;
    go(screen: string): void;
    ask(text: string): void;
    propose(title: string, steps: {
        tool: string;
        args: object;
    }[], alertId?: string): void;
    triage(id: string, action: 'ack' | 'resolve' | 'false-positive'): void;
    confirmStep(plan: Row): void;
    planOperation(method: string, plan: Row, step?: string): void;
    unavailable(reason: string): void;
}
export const unavailableScreens: Record<string, string> = {
    inspect: 'This Agent does not capture HTTP requests or decrypt TLS. No inspection records are available.',
    privacy: 'This Agent does not provide privacy policy editing or TLS certificate installation.',
    training: 'This Agent has no anomaly model, training service, or labeled dataset export.',
    terminal: 'This Agent does not provide watched shell sessions or command execution.',
    diff: 'This Agent does not provide file checkpoints, configuration diffs, or restore operations.',
    canvas: 'This Agent does not provide canvas workflows or a workflow execution service.',
};
export const fmt = (v: unknown) => typeof v === 'number' && Number.isFinite(v) ? v.toLocaleString(undefined, { maximumFractionDigits: 1 }) : '—';
export const time = (v?: string) => v && Number.isFinite(Date.parse(v)) ? new Date(v).toLocaleTimeString([], { hour12: false }) : '—';
const tone = (t?: string) => TONE[t ?? 'neutral'] ?? TONE.neutral;
const labelType = (c: string) => ({ network: 'Network', dns: 'DNS', process: 'Process', action: 'Action', agent: 'Agent run', ai: 'AI call', device: 'Device' }[c] ?? c);
export function dataModel(snap: Snapshot) {
    const EP = snap.destinations.value.map(d => ({ id: d.ip, ip: d.ip ?? '—', city: d.geo?.city ?? d.ip ?? 'Unknown destination', cc: d.geo?.country ?? '—', lon: typeof d.geo?.longitude === 'number' ? d.geo.longitude : null, lat: typeof d.geo?.latitude === 'number' ? d.geo.latitude : null, host: d.domains?.join(', ') || 'DNS name unavailable', proc: d.programs?.map((p: Row) => p.executable).join(', ') || 'Program unavailable', pid: '—', conns: d.times_seen, status: ['ok', 'watch', 'flagged'].includes(d.verdict) ? d.verdict : 'unknown', why: d.why ?? '', raw: d }));
    const TREE: Row[] = [];
    const walk = (nodes: Row[], parent: string | null, depth: number) => nodes.forEach(n => { const id = String(n.pid); TREE.push({ id, pid: n.pid, name: n.name ?? 'Unknown process', parent, cpu: typeof n.cpu_percent === 'number' ? n.cpu_percent.toFixed(1) + '% (lifetime)' : '—', signed: null, cmd: n.description || 'Command line not reported by Agent', col: depth, row: TREE.length, status: 'unknown', note: '', raw: n }); walk(n.children ?? [], id, depth + 1); });
    walk(snap.tree.value, null, 0);
    const related = new Map<string, Alert>();
    for (const a of snap.alerts.value)
        for (const id of a.evidence.event_ids)
            related.set(id, a);
    const EVENTS = snap.events.value.map(e => { const a = related.get(e.event.id); return { id: e.event.id, time: time(e['@timestamp']), timestamp: e['@timestamp'], type: labelType(e.event.category), prog: e.process?.name ?? e.event.module, pid: e.process?.pid ?? '—', what: [e.event.action, e.destination?.ip ? '→ ' + e.destination.ip + (e.destination.port ? ':' + e.destination.port : '') : '', e.process?.executable ?? ''].filter(Boolean).join(' · '), verdict: a ? (a.alert.severity >= 4 ? 'Flagged' : 'Watch') : e.symbiot.redactions?.length ? 'Redacted' : '', raw: e }; });
    const stages = [['net', 'Network', 40, 30, 'network'], ['cam', 'Camera', 40, 100, null], ['mic', 'Mic', 40, 170, null], ['cmd', 'Processes', 40, 240, 'process'], ['agent', 'Agent runs', 40, 310, null], ['audit', 'Self-audit', 40, 380, null], ['red', 'Redaction', 270, 214, null], ['sql', 'Encrypted store', 660, 100, null], ['feat', 'Features', 840, 100, null], ['anom', 'Rule alerts', 660, 330, null], ['iso', 'Isolation forest', 840, 330, null]];
    const CORE = stages.map(([id, name, x, y, key], i) => ({ id, name, x: Number(x) + 70, y: Number(y), i, sub: key && snap.status?.capture_sources?.[String(key)] ? fmt(snap.status.capture_sources[String(key)].admitted) + ' admitted' : id === 'anom' ? fmt(snap.alerts.value.length) + ' in loaded window' : ['iso', 'feat', 'cam', 'mic', 'agent'].includes(String(id)) ? 'Unavailable' : 'not measured', tone: undefined }));
    return { EP, TREE, EVENTS, CORE, HOME: null as [
            number,
            number
        ] | null };
}
export function makeModels(h: Host) {
    const s = h.state, snap: Snapshot = s.snapshot, pro = s.mode === 'Pro', scr = s.screen;
    const { EP, TREE, EVENTS, CORE, HOME } = dataModel(snap);
    const alerts = snap.alerts.value.filter(a => ['open', 'acknowledged'].includes(a.alert.status));
    const open = (id: string) => h.setState({ screen: 'alert', alertId: id, askOpen: false });
    const needs = alerts.map(a => ({ id: a.alert.id, tag: a.alert.risk_label, t: a.alert.severity >= 4 ? 'error' : 'warning', c: tone(a.alert.severity >= 4 ? 'error' : 'warning'), title: a.summary.what, detail: a.summary.why, cta: 'Review', op: 1, tf: 'none', open: () => open(a.alert.id), act: () => open(a.alert.id), explain: () => h.ask('Explain this alert: ' + a.summary.what) }));
    const actNow = alerts.filter(a => a.alert.severity >= 4).length, watch = alerts.length - actNow, needCount = alerts.length;
    let y = 0, hlY = 0;
    const navItems: Row[] = [];
    NAV.forEach((n: Row) => { if (n.h) {
        navItems.push({ isHead: true, headLabel: s.side ? n.h : '' });
        y += 30;
        return;
    } const active = scr === n.id; if (active)
        hlY = y; const badge = n.id === 'home' ? needCount : n.id === 'plans' ? snap.plans.value.filter(p => p.steps?.some((t: Row) => t.state === 'awaiting_confirm')).length : n.id === 'review' ? needCount : 0; navItems.push({ isItem: true, label: SCREENS[n.id], mask: IC(n.icon), go: () => h.go(n.id), weight: active ? 500 : 400, iconOp: active ? 1 : 0.6, showLabel: s.side, hasBadge: s.side && badge > 0, badge, c: TONE.warning }); y += 34; });
    const card = (label: string, icon: string, val: string, note: string, chip: string, go: string) => ({ label, mask: IC(icon), val, note, chip, pro: note, numColor: 'var(--text-primary)', spark: '', sparkColor: 'var(--gray-9)', c: TONE.neutral, delay: '0ms', go: () => h.go(go) });
    const homeCards = [card('Events loaded', 'activity', snap.events.state === 'ready' ? fmt(EVENTS.length) : '—', 'Newest 2,000 maximum · not a daily total', snap.events.state, 'events'), card('Need you', 'bell', snap.alerts.state === 'ready' ? fmt(needCount) : '—', watch + ' watch', actNow + ' act now', 'home'), card('Events per second', 'activity', fmt(snap.status?.events_per_sec), 'Agent measurement', 'Capture rate', 'core'), card('Agent memory', 'cpu', typeof snap.status?.rss_mb === 'number' ? fmt(snap.status.rss_mb) + ' MB' : '—', 'Agent measurement', 'Local runtime', 'modules')];
    let gList: Row[] = EP.filter(e => (e.city + ' ' + e.proc + ' ' + e.ip + ' ' + e.host).toLowerCase().includes(s.gQuery.toLowerCase())).map(e => ({ id: e.id, badge: e.cc, title: e.city, sub: e.host + ' · ' + e.proc, meta: fmt(e.conns) + ' sightings', tag: STL[e.status] ?? 'Unknown', c: tone(ST[e.status]) }));
    if (s.gTab === 'Processes')
        gList = snap.rollups.value.filter(r => String(r.executable ?? '').toLowerCase().includes(s.gQuery.toLowerCase())).map(r => ({ id: r.executable, badge: String(r.pid ?? '—'), title: r.executable ?? 'Unknown program', sub: r.line ?? '', meta: fmt(r.connections?.total) + ' observed · ' + fmt(r.connections?.open) + ' open', tag: 'Observed', c: TONE.neutral }));
    gList = gList.map(g => ({ ...g, bg: s.gSel === g.id ? 'var(--sym-panel)' : 'transparent', ring: s.gSel === g.id ? 'var(--shadow-sm)' : 'none', delay: '0ms', pick: () => h.setState({ gSel: g.id }), explain: (e: any) => { e.stopPropagation(); h.ask('Explain this observed destination or program: ' + g.title); } }));
    const ge = EP.find(e => e.id === s.gSel) ?? EP[0] ?? { id: '', city: 'No destination selected', cc: '—', proc: '—', pid: '—', ip: '—', host: 'No destination records available', status: 'unknown' };
    const gSelItem = { ...ge, tag: STL[ge.status] ?? 'Unknown', c: tone(ST[ge.status]) };
    const pos = (n: Row) => ({ ...TREE_DEF(n), ...(s.pos['tree:' + n.id] ?? {}), w: 170 });
    const tNodes = TREE.map(n => ({ ...n, ...pos(n), delay: '0ms', bg: 'var(--gray-2)', ring: s.tSel === n.id ? '0 0 0 1.5px var(--gray-12)' : '0 0 0 1px var(--black-a8)', dot: 'var(--gray-8)', pick: () => h.setState({ tSel: n.id }) }));
    const byId = new Map(TREE.map(n => [n.id, n]));
    const tEdges = TREE.filter(n => byId.has(n.parent)).map(n => { const a = pos(byId.get(n.parent)!), b = pos(n); return { d: 'M' + (a.x + 14) + ' ' + (a.y + 28) + ' V' + (b.y + 14) + ' H' + b.x, color: 'var(--gray-6)', delay: '0ms' }; });
    const tn = TREE.find(n => n.id === s.tSel) ?? TREE[0] ?? { name: 'No process selected', parent: null, cmd: 'No process records available', cpu: '—', pid: '—' };
    const tSelItem = { ...tn, tag: 'Observed', c: TONE.neutral, parentName: byId.get(tn.parent)?.name ?? '—', signedText: 'Not reported', hasNote: false };
    const cNodes = CORE.map(n => ({ ...n, ...(s.pos['core:' + n.id] ?? {}), delay: '0ms', bg: 'var(--gray-2)', ring: 'var(--black-a8)', fg: n.sub === 'Unavailable' ? 'var(--text-tertiary)' : 'var(--text-primary)' }));
    const cEdges: Row[] = [];
    const edge = (from: string, to: string) => { const a = cNodes.find(n => n.id === from)!, b = cNodes.find(n => n.id === to)!; cEdges.push({ d: 'M' + (a.x + 140) + ' ' + (a.y + 21) + ' C' + (a.x + 220) + ' ' + (a.y + 21) + ' ' + (b.x - 80) + ' ' + (b.y + 21) + ' ' + b.x + ' ' + (b.y + 21), color: 'var(--gray-6)', dur: '0s' }); };
    ['net', 'cmd'].forEach(id => edge(id, 'red'));
    edge('red', 'sql');
    edge('red', 'anom');
    const since = Date.now() - 300000;
    const categories = [['net', 'Network', ['Network', 'DNS']], ['proc', 'Processes', ['Process']], ['device', 'Devices', ['Device']], ['agent', 'Agent runs', ['Agent run']], ['audit', 'Actions', ['Action', 'AI call']]];
    const lanes = categories.map(([id, name, types]) => { const ev = EVENTS.filter(e => (types as string[]).includes(e.type) && Date.parse(e.timestamp) >= since); return { id, name, rate: ev.length / 5, rateText: (ev.length / 5).toFixed(1) + '/min · 5 min window', n: ev.length, top: [...new Set(ev.map(e => e.prog))].slice(0, 5).join(' · ') || '—', last: ev[0]?.time ?? '—', pins: [], bg: s.lane === id ? 'var(--gray-2)' : 'transparent', pick: () => h.setState({ lane: id }), particles: <>{ev.map(e => <span key={e.id} title={e.what} style={{ position: 'absolute', left: Math.min(100, Math.max(0, (Date.parse(e.timestamp) - since) / 300000 * 100)) + '%', top: 'calc(50% - 3px)', width: e.verdict ? 7 : 6, height: e.verdict ? 7 : 6, borderRadius: e.verdict ? 0 : 999, transform: e.verdict ? 'rotate(45deg)' : undefined, background: e.verdict ? 'var(--warning-text)' : 'var(--gray-9)' }}/>)}</> }; });
    const laneSel = lanes.find(l => l.id === s.lane) ?? lanes[0];
    const txt = (text: any, o = {}) => ({ isText: true, text, font: 'var(--font-sans)', size: '13px', color: 'var(--text-primary)', ...o });
    const mono = (text: any, o = {}) => txt(text, { font: 'var(--font-mono)', size: '12px', ...o });
    let tb: any = null;
    const table = (title: string, desc: string, q: string, setQ: any, tabs: any[], tab: string, setTab: any, head: string[], rows: any[], cols: string, foot: string) => ({ title, desc, q, setQ, tabs, tab, setTab, head, rows, cols, foot, chipLabel: '', chips: [], hasDetail: false, hasNote: false, detail: { c: TONE.neutral, groups: [] }, note: { c: TONE.neutral }, verified: false });
    if (scr === 'events') {
        const q = s.evQ.toLowerCase();
        const base = EVENTS.filter(e => (e.prog + ' ' + e.what + ' ' + e.type).toLowerCase().includes(q));
        const tabs = [...EV_TABS, ['proc', 'Processes', ['Process']], ['other', 'Other', null]];
        const cur = tabs.find((t: any) => t[0] === s.evTab) ?? tabs[0];
        const visible = base.filter(e => cur[0] === 'other' ? !['Network', 'Command', 'Mic', 'Camera', 'Agent run', 'Self-audit', 'Process'].includes(e.type) : !cur[2] || cur[2].includes(e.type));
        tb = table('Event stream', 'Everything this Agent captured. Secrets are redacted before storage.', s.evQ, (e: any) => h.setState({ evQ: e.target.value }), tabs.map((t: any) => t[1]), cur[1], (v: string) => h.setState({ evTab: tabs.find((t: any) => t[1] === v)?.[0] }), ['Time', 'Type', 'Program', 'What happened', 'Verdict'], visible.map(e => ({ cells: [mono(e.time), txt(e.type, { hasIcon: true, mask: IC(EV_TYPE_ICON[e.type] ?? 'activity') }), mono(e.prog + (pro ? ' · ' + e.pid : '')), txt(e.what), e.verdict ? { isChip: true, text: e.verdict, c: TONE[e.verdict === 'Flagged' ? 'error' : 'warning'] } : txt('—')] })), '84px 120px ' + (pro ? '190px' : '140px') + ' minmax(0,1fr) 90px', 'Newest ' + EVENTS.length + ' loaded · ' + snap.dropped + ' dropped notifications' + (snap.recoveryGap ? ' · recovery window may be incomplete' : ''));
    }
    if (scr === 'rules') {
        const rows = snap.rules.value.filter(r => (r.id + ' ' + r.name + ' ' + JSON.stringify(r.summary ?? '')).toLowerCase().includes(s.ruleQ.toLowerCase()));
        tb = table('Rules', 'Rules loaded by this Agent. Editing is unavailable in this build.', s.ruleQ, (e: any) => h.setState({ ruleQ: e.target.value }), ['All'], 'All', () => { }, ['ID', 'Name', 'Mode', 'Rule', ...(pro ? ['Hits'] : []), 'State'], rows.map(r => ({ cells: [mono(r.id), txt(r.name ?? r.title ?? r.id), txt(r.mode ?? 'Detect'), mono(r.error ?? r.summary?.what ?? r.description ?? r.what ?? '—'), ...(pro ? [mono(fmt(r.hits))] : []), txt(r.enabled === false ? 'Disabled' : r.error ? 'Failed' : 'Enabled')] })), '80px 200px 96px minmax(0,1fr) ' + (pro ? '56px ' : '') + '80px', snap.rules.value.length + ' rules reported · rule changes are not served');
    }
    if (scr === 'audit') {
        const base = snap.audit.value.filter(r => JSON.stringify(r).toLowerCase().includes(s.audQ.toLowerCase()));
        const cur = AUD_TABS.find((t: any) => t[0] === s.audTab) ?? AUD_TABS[0];
        const kind = (r: Row) => /confirm/.test(r.kind) ? 'Confirmation' : /ai/.test(r.kind) ? 'AI call' : /denied|failed/.test(r.kind) ? 'Denied' : 'Action';
        tb = table('Audit log', 'Append-only records returned by the Agent, with its chain verification result.', s.audQ, (e: any) => h.setState({ audQ: e.target.value }), AUD_TABS.map((t: any) => t[1]), cur[1], (v: string) => h.setState({ audTab: AUD_TABS.find((t: any) => t[1] === v)?.[0] }), ['Time', 'Actor', 'Kind', 'Input', ...(pro ? ['Hash'] : [])], base.filter(r => !cur[2] || cur[2].includes(kind(r))).map(r => ({ cells: [mono(time(r.timestamp ?? r.time)), txt(typeof r.actor === 'string' ? r.actor : JSON.stringify(r.actor ?? '—')), txt(r.kind ?? '—'), mono(r.plan_id || r.target || JSON.stringify(r.data ?? r.input ?? {})), ...(pro ? [mono(r.hash?.slice(0, 12) ?? '—')] : [])] })), '84px 180px 120px minmax(0,1fr)' + (pro ? ' 100px' : ''), snap.chain ? snap.chain.ok ? 'Chain verifies · ' + fmt(snap.chain.checked) + ' records checked' : 'Chain verification failed: ' + (snap.chain.reason ?? 'unknown reason') : 'Chain verification unavailable');
        tb.verified = snap.chain?.ok === true;
    }
    if (tb) {
        const key = scr === 'audit' ? 'audit' : 'events';
        if (s.sortDir[key] === 'asc')
            tb.rows.reverse();
        tb.head = tb.head.map((label: string) => ({ label, sortable: label === 'Time', plain: label !== 'Time', arrow: IC(s.sortDir[key] === 'asc' ? 'arrow-up' : 'arrow-down'), sort: () => h.setState({ sortDir: { ...s.sortDir, [key]: s.sortDir[key] === 'asc' ? 'desc' : 'asc' } }) }));
        tb.rows = tb.rows.map((r: Row) => ({ ...r, bg: 'transparent', cursor: 'default', pick: () => { } }));
        tb.empty = !tb.rows.length;
    }
    const plans: Row[] = snap.plans.value.map(p => ({ ...p, status: p.state, title: p.title ?? p.id, kind: p.source ?? '—', by: typeof p.requested_by === 'object' ? p.requested_by.display ?? p.requested_by.id ?? 'Agent' : p.requester ?? 'Agent', source: p.source ?? '—', sub: p.goal ?? '', c: tone(p.state === 'failed' ? 'error' : p.state === 'completed' ? 'success' : 'neutral'), delay: '0ms', ring: s.planSel === p.id ? '0 0 0 1.5px var(--gray-12)' : 'var(--sym-shadow)', pick: () => h.setState({ planSel: p.id }) }));
    const pSel: Row = plans.find(p => p.id === s.planSel) ?? plans[0] ?? { id: '', title: 'No plans yet', status: '—', state: 'empty', goal: 'Plans appear here when a supported action is proposed.', source: '—', profile: '—', steps: [], c: TONE.neutral };
    const planSteps = (pSel.steps ?? []).map((st: Row, i: number) => { const c = tone(st.state === 'failed' || st.state === 'denied' ? 'error' : st.state === 'succeeded' ? 'success' : 'neutral'); return { id: st.id, title: st.description || st.tool, cmd: st.technical || st.tool + ' ' + JSON.stringify(st.args ?? {}), state: st.state, c, mask: IC(st.state === 'succeeded' ? 'check' : st.state === 'failed' ? 'x' : 'circle'), spin: 'none', hasNote: !!st.error || st.result?.applied === false, note: st.result?.applied === false ? 'Not applied: ' + (st.result.reason ?? st.result.would ?? 'Agent limitation') : st.error?.message, noteColor: 'var(--warning-text)', dotBg: c.bg, dotFg: c.fg, dotRing: c.ring, lineOp: i === (pSel.steps?.length ?? 0) - 1 ? 0 : 1, fill: st.state === 'succeeded' ? 'scaleY(1)' : 'scaleY(0)', titleColor: 'var(--text-primary)', explain: () => h.ask('Explain this plan step: ' + JSON.stringify(st)), canUndo: st.state === 'succeeded' && st.result?.applied !== false && !!st.undo?.tool, undo: () => h.propose('Undo ' + (st.description || st.tool), [{tool:st.undo.tool,args:st.undo.args ?? {}}]), canRetry: st.state === 'failed', canSkip: st.state === 'failed', retry: () => h.planOperation('actions.retry_step', pSel, st.id), skip: () => h.planOperation('actions.skip_step', pSel, st.id) }; });
    const planActive = !!pSel.id && !['completed', 'cancelled', 'failed'].includes(pSel.state);
    return { needs, actNow, watch, needCount, navItems, hlY, homeCards, gList, ge, gSelItem, tNodes, tEdges, tNotes: [], tn, tSelItem, cNodes, cEdges, cDots: [], lanes, laneSel, tb, plans, pSel, planSteps, planActive, EP, TREE, CORE, HOME, coreRate: snap.status?.events_per_sec != null ? Math.round(snap.status.events_per_sec * 60) : '—' };
}
export function pagesModels(h: Host) {
    const s = h.state, snap: Snapshot = s.snapshot, scr = s.screen;
    const mods = snap.status?.modules ?? [], selected = mods.find(m => m.id === s.modSel) ?? mods[0];
    const list = mods.map(m => ({ id: m.id, name: m.id, mask: IC('blocks'), st: m.health, c: tone(m.health === 'failed' ? 'error' : m.health === 'ok' ? 'success' : 'neutral'), sub: m.note ?? m.last_error ?? m.health, ring: m.id === selected?.id ? '0 0 0 1.5px var(--gray-12)' : 'var(--sym-shadow)', pick: () => h.setState({ modSel: m.id }) }));
    const al = snap.alerts.value.find(a => a.alert.id === s.alertId), suggested = al?.suggested_actions ?? [];
    const cf = s.confirm ?? { kicker: '', title: '', changes: [], cmd: '', cta: 'Confirm', icon: 'shield-check' };
    return { isPrivacy: false, isTraining: false, isTerminal: false, isDiff: false, isCanvas: false, isModules: scr === 'modules', isReview: scr === 'review', isAlert: scr === 'alert', unavailable: unavailableScreens[scr] ?? '',
        md: { list, summary: mods.filter(m => m.enabled).length + ' of ' + mods.length + ' modules enabled · Agent reported', sel: { name: selected?.id ?? 'No modules reported', pct: '—', dash: 100, ringColor: 'var(--gray-7)', isOn: !!selected?.enabled, isOff: false, st: selected?.health ?? 'unavailable', desc: selected?.note ?? selected?.last_error ?? '', meta: 'Reported by system.status', passedText: 'Scan totals are not reported', toggleLabel: 'Module controls unavailable', toggle: () => h.unavailable('This Agent does not expose module enable/disable tools.'), c: tone(selected?.health === 'ok' ? 'success' : 'neutral') }, checksHead: 'Health', checksMeta: 'Status from system.status', noRows: false, rows: selected ? [{ id: selected.id, title: selected.note ?? selected.last_error ?? selected.health, chip: selected.health, c: tone(selected.health === 'failed' ? 'error' : 'neutral'), canFix: false, showCmd: false }] : [] },
        rv: { labeled: '—', more: 'Decisions update alert status. They do not train a model.', segs: [], pendingN: 0, pendingText: 'No model suggestions', q: s.revQ, setQ: (e: any) => h.setState({ revQ: e.target.value }), noCards: true, cards: [], rows: snap.alerts.value.filter(a => a.summary.what.toLowerCase().includes(s.revQ.toLowerCase())).map(a => ({ id: a.alert.id, time: time(a.alert.created), type: a.alert.category, what: a.summary.what, mask: IC('tags'), hasLabel: ['false_positive', 'resolved'].includes(a.alert.status), noLabel: ['open', 'acknowledged'].includes(a.alert.status), label: a.alert.status, c: TONE.neutral, hasSug: false, normal: () => h.triage(a.alert.id, 'false-positive'), susp: () => h.triage(a.alert.id, 'ack') })) },
        al: { title: al?.summary.what ?? 'No alert selected', summary: [al?.summary.why, al?.summary.todo].filter(Boolean).join(' '), meta: al ? al.alert.status + ' · ' + time(al.alert.created) : '', what: al?.summary.what ?? 'No alert selected', why: al?.summary.why ?? 'Select an alert from Home.', todo: al?.summary.todo ?? '', sev: al?.alert.risk_label ?? '—', c: tone((al?.alert.severity ?? 0) >= 4 ? 'error' : 'warning'), sevMask: IC('triangle-alert'), hasMitre: false, isOpen: !!al && ['open', 'acknowledged'].includes(al.alert.status), isResolved: !!al && ['resolved', 'false_positive'].includes(al.alert.status), goal: al?.summary.todo ?? 'No suggested action', ev: al ? Object.entries(al.evidence.primary ?? {}).map(([k, v]) => ({ k, v: typeof v === 'object' ? JSON.stringify(v) : String(v), hasGo: false })) : [], steps: suggested.map((st, i) => ({ n: String(i + 1), title: st.label, cmd: st.tool + ' ' + JSON.stringify(st.args) })), approve: () => { if (al && suggested.length)
                h.propose(al.summary.todo || al.summary.what, suggested.map(a => ({ tool: a.tool, args: a.args })), al.alert.id);
            else
                h.unavailable('This alert has no supported suggested action.'); }, explain: () => al && h.ask('Explain this alert: ' + JSON.stringify(al)), dismiss: () => al && h.triage(al.alert.id, 'false-positive'), ack: () => al && h.triage(al.alert.id, 'ack'), resolve: () => al && h.triage(al.alert.id, 'resolve'), back: () => h.go('home'), hasActions: suggested.length > 0 },
        cf: { ...cf, mask: IC(cf.icon ?? 'shield-check') }, cfOpenAttr: s.confirm ? '' : null, cfCancel: () => !s.planBusy && h.setState({ confirm: null }), cfOk: async () => { if (s.planBusy)
            return; await s.confirm?.run?.(); }, cfBackdrop: (e: any) => { if (e.target === e.currentTarget && !s.planBusy)
            h.setState({ confirm: null }); } };
}
