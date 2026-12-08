import { IC, TONE, ST, STL, NAV, SCREENS, EV_TYPE_ICON, EV_TABS, AUD_TABS } from './static';
import type { Row, Snapshot } from './runtime';
import type { Alert } from '../features/user-layer/types';
import {serviceModels} from './serviceModels';
import LookupListsPanel from './rules/LookupListsPanel';
import {devicePresentation} from './devicePresentation';
import { visibleDestinations } from './globeFilters';
import { homeLocation, connectionDetails } from './globeConnections';
import { globeAttribution } from './globeAttribution';
import {processRows,treePresentation,TREE_FILTERS} from './processTree';
// The migrated JSX has an open view-model boundary. Protocol resources are typed
// in runtime.ts; only this adapter and the supplied renderer use open rows.
export interface Host {
    state: any;
    terminal?:import('./terminalController').TerminalController;
    reviewTerminalCommand?(command:string):void;
    openWorkspace?(path:string):void;
    closeWorkspace?():void;
    applyChangeSet?(blockId:string,changeSetId:string):void;
    undoChangeSet?(blockId:string,changeSetId:string):void;
    rejectChangeSet?(blockId:string):void;
    props: {
        runtime: import('./runtime').AppRuntime;
    };
    setState(next: any): void;
    go(screen: string): void;
    ask(text: string): void;
    propose(title: string, steps: {
        tool: string;
        args: object;
    }[], alertId?: string, source?:'copilot_draft'): void;
    triage(id: string, action: 'ack' | 'resolve' | 'false-positive'): void;
    confirmStep(plan: Row): void;
    planOperation(method: string, plan: Row, step?: string): void;
    unavailable(reason: string): void;
    exportDataset(): void;
    labelEvent(id:string,label:string): void;
    saveCanvas(): void;
    runCommand(command?:string, intent?:'command'|'ai'|'plan'|'build'): void;
}
export const unavailableScreens: Record<string, string> = {};
export const fmt = (v: unknown) => typeof v === 'number' && Number.isFinite(v) ? v.toLocaleString(undefined, { maximumFractionDigits: 1 }) : '—';
export const time = (v?: string) => v && Number.isFinite(Date.parse(v)) ? new Date(v).toLocaleTimeString([], { hour12: false }) : '—';
const tone = (t?: string) => TONE[t ?? 'neutral'] ?? TONE.neutral;
const labelType = (c: string) => ({ network: 'Network', dns: 'DNS', process: 'Process', action: 'Action', agent: 'Agent run', ai: 'AI call', device: 'Device' }[c] ?? c);
export function dataModel(snap: Snapshot) {
    const EP = snap.destinations.value.map(d => ({ ...globeAttribution(d), id: d.ip, ip: d.ip ?? '—', city: d.geo?.city ?? d.ip ?? 'Unknown destination', cc: d.geo?.country ?? '—', lon: typeof d.geo?.longitude === 'number' ? d.geo.longitude : null, lat: typeof d.geo?.latitude === 'number' ? d.geo.latitude : null, host: d.domains?.join(', ') || (d.location_kind==='local'?'Local network':typeof d.geo?.latitude==='number'?'Approximate IP location':'Location unknown'), proc: d.programs?.map((p: Row) => p.executable).join(', ') || 'Program unavailable', pid: '—', conns: d.times_seen, status: ['ok', 'watch', 'flagged'].includes(d.verdict) ? d.verdict : 'unknown', why: d.why ?? '', locationKind:d.location_kind??(d.aggregate?'local':typeof d.geo?.latitude==='number'&&typeof d.geo?.longitude==='number'?'approximate':'unknown'), raw: d }));
    const TREE=processRows(snap.tree.value);
    const related = new Map<string, Alert>();
    for (const a of snap.alerts.value)
        for (const id of a.evidence.event_ids)
            related.set(id, a);
    const EVENTS = snap.events.value.map(e => { const a = related.get(e.event.id), device=devicePresentation(e); return { id: e.event.id, time: time(e['@timestamp']), timestamp: e['@timestamp'], type: labelType(e.event.category), prog: device?.name ?? e.process?.name ?? e.event.module, pid: e.process?.pid ?? '—', what: device?.summary ?? [e.event.action, e.destination?.ip ? '→ ' + e.destination.ip + (e.destination.port ? ':' + e.destination.port : '') : '', e.process?.executable ?? ''].filter(Boolean).join(' · '), verdict: a ? (a.alert.severity >= 4 ? 'Flagged' : 'Watch') : e.symbiot.redactions?.length ? 'Redacted' : '', raw: e }; });
    const stages = [['net', 'Network', 40, 30, 'network'], ['cam', 'Camera', 40, 100, null], ['mic', 'Mic', 40, 170, null], ['cmd', 'Processes', 40, 240, 'process'], ['agent', 'Agent runs', 40, 310, null], ['audit', 'Self-audit', 40, 380, null], ['red', 'Redaction', 270, 214, null], ['sql', 'Encrypted store', 660, 100, null], ['feat', 'Features', 840, 100, null], ['anom', 'Rule alerts', 660, 330, null], ['iso', 'Isolation forest', 840, 330, null]];
    const CORE = stages.map(([id, name, x, y, key], i) => ({ id, name, x: Number(x) + 70, y: Number(y), i, sub: key && snap.status?.capture_sources?.[String(key)] ? fmt(snap.status.capture_sources[String(key)].admitted) + ' admitted' : id === 'anom' ? fmt(snap.alerts.value.length) + ' in loaded window' : ['iso', 'feat', 'cam', 'mic', 'agent'].includes(String(id)) ? 'Unavailable' : 'not measured', tone: undefined }));
    return { EP, TREE, EVENTS, CORE, HOME: homeLocation(snap) };
}
export function makeModels(h: Host) {
    const s = h.state, snap: Snapshot = s.snapshot, pro = s.mode === 'Pro', scr = s.screen;
    const data=dataModel(snap);
    const {TREE,EVENTS,CORE,HOME}=data;
    const EP=s.globeScope?dataModel({...snap,destinations:{...snap.destinations,value:snap.scope.value.items??[]}}).EP:data.EP;
    const tree=treePresentation(snap,{filter:s.treeFilter,query:s.treeQuery,expert:pro,expanded:s.treeExpanded,selected:s.tSel});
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
    const visibleEP = visibleDestinations(EP, s.gQuery, s.gLocation);
    let gList: Row[] = visibleEP.map(e => ({ id: e.id, badge: e.cc, title: e.city, sub: 'App: '+e.apps+' · Domain: '+e.domains, meta: s.globeScope?'Observed for selected app':fmt(e.conns)+' host sightings', tag: STL[e.status] ?? 'Unknown', c: tone(ST[e.status]) }));
    if (s.gTab === 'Processes')
        gList = snap.rollups.value.filter(r => (!s.globeScope||s.globeScope.processes.some((p:Row)=>p.pid===r.pid&&p.start_ms===r.start_ms))&&String(r.executable ?? '').toLowerCase().includes(s.gQuery.toLowerCase())).map(r => ({ id: String(r.pid)+':'+r.start_ms, badge: String(r.pid ?? '—'), title: r.executable ?? 'Unknown program', sub: r.line ?? '', meta: fmt(r.connections?.total) + ' observed · ' + fmt(r.connections?.open) + ' open', tag: 'Observed', c: TONE.neutral }));
    gList = gList.map(g => ({ ...g, bg: s.gSel === g.id ? 'var(--sym-panel)' : 'transparent', ring: s.gSel === g.id ? 'var(--shadow-sm)' : 'none', delay: '0ms', pick: () => {if(s.gTab==='Processes'){const r=snap.rollups.value.find(r=>String(r.pid)+':'+r.start_ms===g.id);if(r&&typeof r.start_ms==='number'){h.setState({globeScope:{id:g.id,name:g.title,processes:[{pid:r.pid,start_ms:r.start_ms}]},gTab:'Endpoints',gSel:''});h.props.runtime.setProcessScope([{pid:r.pid,start_ms:r.start_ms}]);}}else h.setState({gSel:g.id});}, explain: (e: any) => { e.stopPropagation(); h.ask('Explain this observed destination or program: ' + g.title); } }));
    const ge = visibleEP.find(e => e.id === s.gSel) ?? visibleEP[0] ?? { id: '', city: 'No destination selected', cc: '—', proc: '—', pid: '—', ip: '—', host: 'No destination records available', apps: 'App not identified', domains: 'Domain not observed', status: 'unknown' };
    const details = connectionDetails(snap, ge.ip, s.globeScope?.processes);
    const remoteName = ge.city + (ge.cc && ge.cc !== '—' ? ', ' + ge.cc : '') + ' · ' + ge.ip;
    const gSelItem = { ...ge, ...details, from: details.direction === 'inbound' ? remoteName : details.localName, to: details.direction === 'inbound' ? details.localName : remoteName, tag: STL[ge.status] ?? 'Unknown', c: tone(ST[ge.status]) };
    const pos = (n:Row)=>({x:30+n.col*220,y:24+n.row*48,...s.pos['tree:'+n.id],w:210});
    const toggle=(id:string)=>{const row=tree.rows.find(r=>r.id===id);h.setState({treeExpanded:{...s.treeExpanded,[id]:!row?.expanded}});};
    const tNodes=tree.rows.map(n=>({...n,...pos(n),cpu:n.group?n.members.length+' programs':n.cpu,delay:'0ms',bg:n.context?'var(--gray-1)':'var(--gray-2)',ring:s.tSel===n.id?'0 0 0 1.5px var(--gray-12)':'0 0 0 1px var(--black-a8)',dot:n.alerts?.length?'var(--warning-text)':'var(--gray-8)',pick:()=>n.category?toggle(n.id):h.setState({tSel:n.id,treeSelection:{id:n.id,name:n.name}}),toggle:()=>toggle(n.id),summary:(n.alerts?.length?n.alerts.length+' alerts · ':'')+((n.group?n.members.some((p:Row)=>!!p.rollup):!!n.rollup)?(n.open??0)+' attributed open connections':'No attributed network data')}));
    const byId=new Map(tree.rows.map(n=>[n.id,n]));
    const tEdges=tree.rows.filter(n=>byId.has(n.parent)).map(n=>{const a=pos(byId.get(n.parent)!),b=pos(n);return {d:'M'+(a.x+12)+' '+(a.y+34)+' V'+(b.y+16)+' H'+b.x,color:'var(--gray-6)',delay:'0ms'};});
    const tn:Row=tree.selection??{id:'',name:s.treeSelection?.name?'Selected program is no longer running':'Choose an app or program',members:[],identities:[],alerts:[],cmd:'Select a node to see what it is doing.',cpu:'—'};
    const matchingRollups=tn.members?.map((p:Row)=>tree.rollups.get(p.id)).filter(Boolean)??[];
    const openConnections=matchingRollups.reduce((n:number,r:Row)=>n+(r.connections?.open??0),0),observedConnections=matchingRollups.reduce((n:number,r:Row)=>n+(r.connections?.total??0),0);
    const tSelItem={...tn,tag:tn.alerts?.length?tn.alerts.length+' open alerts':'Observed',c:tn.alerts?.length?TONE.warning:TONE.neutral,parentName:tree.byId.get(tn.parent)?.name??'—',signedText:'Not reported',cmd:tn.group?'Grouped by '+tn.grouping:tn.cmd,hasNote:true,note:tn.group?'Includes its helpers and background processes. Expand the group to inspect them.':'Activity shown comes from this Agent. Background activity alone is not a warning.',openConnections,observedConnections,members:tn.members??[],alerts:tn.alerts??[],identities:tn.identities??[],networkKnown:matchingRollups.length>0};
    const cNodes = CORE.map(n => ({ ...n, ...(s.pos['core:' + n.id] ?? {}), delay: '0ms', bg: 'var(--gray-2)', ring: 'var(--black-a8)', fg: n.sub === 'Unavailable' ? 'var(--text-tertiary)' : 'var(--text-primary)' }));
    const cEdges: Row[] = [];
    const edge = (from: string, to: string) => { const a = cNodes.find(n => n.id === from)!, b = cNodes.find(n => n.id === to)!; cEdges.push({ d: 'M' + (a.x + 140) + ' ' + (a.y + 21) + ' C' + (a.x + 220) + ' ' + (a.y + 21) + ' ' + (b.x - 80) + ' ' + (b.y + 21) + ' ' + b.x + ' ' + (b.y + 21), color: 'var(--gray-6)', dur: '0s' }); };
    ['net', 'cmd'].forEach(id => edge(id, 'red'));
    edge('red', 'sql');
    edge('red', 'anom');
    const since = Date.now() - 300000;
    const categories = [['net', 'Network', ['Network', 'DNS']], ['proc', 'Processes', ['Process']], ['device', 'Devices', ['Device']], ['agent', 'Agent runs', ['Agent run']], ['audit', 'Actions', ['Action', 'AI call']]];
    const lanes = categories.map(([id, name, types]) => { const ev = EVENTS.filter(e => (types as string[]).includes(e.type) && Date.parse(e.timestamp) >= since); return { id, name, topLabel:id==='device'?'Top devices':'Top programs', rate: ev.length / 5, rateText: (ev.length / 5).toFixed(1) + '/min · 5 min window', n: ev.length, top: [...new Set(ev.map(e => e.prog))].slice(0, 5).join(' · ') || '—', last: ev[0]?.time ?? '—', pins: [], bg: s.lane === id ? 'var(--gray-2)' : 'transparent', pick: () => h.setState({ lane: id }), particles: <>{ev.map(e => <span key={e.id} title={e.what} style={{ position: 'absolute', left: Math.min(100, Math.max(0, (Date.parse(e.timestamp) - since) / 300000 * 100)) + '%', top: 'calc(50% - 3px)', width: e.verdict ? 7 : 6, height: e.verdict ? 7 : 6, borderRadius: e.verdict ? 0 : 999, transform: e.verdict ? 'rotate(45deg)' : undefined, background: e.verdict ? 'var(--warning-text)' : 'var(--gray-9)' }}/>)}</> }; });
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
        tb = table('Event stream', 'Everything this Agent captured. Secrets are redacted before storage.', s.evQ, (e: any) => h.setState({ evQ: e.target.value }), tabs.map((t: any) => t[1]), cur[1], (v: string) => h.setState({ evTab: tabs.find((t: any) => t[1] === v)?.[0] }), ['Time', 'Type', 'Program / device', 'What happened', 'Verdict'], visible.map(e => ({ cells: [mono(e.time), txt(e.type, { hasIcon: true, mask: IC(EV_TYPE_ICON[e.type] ?? 'activity') }), mono(e.prog + (pro ? ' · ' + e.pid : '')), txt(e.what), e.verdict ? { isChip: true, text: e.verdict, c: TONE[e.verdict === 'Flagged' ? 'error' : 'warning'] } : txt('—')] })), '84px 120px ' + (pro ? '190px' : '140px') + ' minmax(0,1fr) 90px', 'Newest ' + EVENTS.length + ' loaded · ' + snap.dropped + ' dropped notifications' + (snap.recoveryGap ? ' · recovery window may be incomplete' : ''));
    }
    if (scr === 'rules') {
        const rows = snap.rules.value.filter(r => (r.id + ' ' + r.name + ' ' + JSON.stringify(r.summary ?? '')).toLowerCase().includes(s.ruleQ.toLowerCase()));
        tb = table('Rules', 'Enable or disable the rules actually used by this Agent. Changes require a plan.', s.ruleQ, (e: any) => h.setState({ ruleQ: e.target.value }), ['All'], 'All', () => { }, ['ID', 'Name', 'Mode', 'Rule', ...(pro ? ['Hits'] : []), 'State'], rows.map(r => ({ cells: [mono(r.id), txt(r.name ?? r.title ?? r.id), txt(r.mode ?? 'Detect'), mono(r.error ?? r.summary?.what ?? r.description ?? r.what ?? '—'), ...(pro ? [mono(fmt(r.hits))] : []), r.error ? txt('Failed') : {isToggle:true,on:!!r.enabled,trackBg:r.enabled?'var(--gray-12)':'var(--gray-5)',knob:r.enabled?'translateX(12px)':'none',toggle:(e:any)=>{e.stopPropagation();h.propose('Set rule '+r.id,[{tool:'rules.set_enabled',args:{id:r.id,enabled:!r.enabled}}]);}} ] })), '80px 200px 96px minmax(0,1fr) ' + (pro ? '56px ' : '') + '80px', snap.rules.value.length + ' rules reported · changes are saved by the Agent');
        const replayKey=snap.agentId+':'+String(snap.connectionEpoch??'');
        const replay=s.rulesReplayKey===replayKey?s.rulesReplay:null;
        const replayRevision=s.rulesReplaySelectionKey===replayKey?s.rulesReplayRevision??null:null;
        const replayError=s.rulesReplayKey===replayKey?s.rulesReplayError:'';
        tb.lookupPanel=<LookupListsPanel key={replayKey} rpc={h.props.runtime.rpc} connected={snap.connection==='connected'} replayRevision={replayRevision} onReplayRevisionChange={revision=>h.setState({rulesReplaySelectionKey:replayKey,rulesReplayRevision:revision,rulesReplay:null,rulesReplayError:''})}/>;
        tb.hasNote=true;
        tb.note={c:TONE.neutral,text:'Replay up to 100 retained events against the active rules using '+(replayRevision===null?'the latest list revision':'list revision '+replayRevision)+'. Results are temporary and do not create alerts.',cta:s.rulesReplayBusy?'Replaying…':'Replay recent events',act:async()=>{
            if(h.state.rulesReplayBusy || snap.connection!=='connected')return;
            h.setState({rulesReplayBusy:true,rulesReplayError:'',rulesReplayKey:replayKey});
            try{
                const reply=await h.props.runtime.rpc('tools.call',{tool:'rules.replay',args:replayRevision===null?{limit:100}:{limit:100,list_revision:replayRevision}});
                if(reply?.ok===false)throw Error(reply.error?.message??'Replay failed');
                const result=reply?.ok===true?reply.output:reply;
                if(h.state.snapshot.agentId+':'+String(h.state.snapshot.connectionEpoch??'')===replayKey)
                    h.setState({rulesReplay:result,rulesReplayError:''});
            }catch(error){
                if(h.state.snapshot.agentId+':'+String(h.state.snapshot.connectionEpoch??'')===replayKey)
                    h.setState({rulesReplayError:error instanceof Error?error.message:String(error)});
            }finally{h.setState({rulesReplayBusy:false});}
        }};
        if(replayError)tb.guidance='Replay failed: '+replayError;
        else if(replay){
            const matched=(replay.alerts??[]).slice(0,3).map((a:Row)=>a.rule_id+': '+(a.what??'matched')).join(' · ');
            const skipped=replay.list_rule_count&&replay.list_evaluation==='unavailable'?' '+replay.list_rule_count+' named-list rules could not be evaluated; their alerts are excluded.':replay.list_evaluation==='partial'?' Some named-list rules were skipped because their lists are missing.':'';
            const bounded=replay.input_truncated||replay.output_truncated?' This is a bounded, incomplete sample.':'';
            const ioc=replay.content_matches?.available?' '+(replay.content_matches.trust==='verified'?'Verified':'Unverified')+' IOC preview: '+replay.content_matches.match_count+' matches; these are not alerts.':'';
            tb.guidance='Replay used list revision '+(replay.list_revision??'unknown')+'. Replay checked '+(replay.evaluated_rule_count??replay.active_rule_count??'—')+' rules against '+replay.event_count+' retained events and found '+replay.generated_alert_count+' alert matches.'+skipped+bounded+ioc+(matched?' '+matched:' No evaluated rule matched this sample.');
        }

    }
    if (scr === 'inspect') {
        const tab=s.insTab==='http'||s.insTab==='tls'?s.insTab:'observed';
        const observed=snap.destinations.value.filter(r=>JSON.stringify(r).toLowerCase().includes(s.insQ.toLowerCase()));
        const requests=snap.requests.value.filter(r=>JSON.stringify(r).toLowerCase().includes(s.insQ.toLowerCase()) && (tab==='tls'?!!r.tls:!r.tls));
        const proxyAddress=snap.traffic.value.address;
        const proxyRunning=!!snap.traffic.value.running;
        const network=snap.status?.capture_sources?.network;
        if(tab==='observed'){
            tb=table('Deep inspection','Observed outbound destinations and the programs associated with them on this Agent.',s.insQ,(e:any)=>h.setState({insQ:e.target.value}),['Observed traffic','Proxy HTTP','TLS tunnels'],'Observed traffic',(v:string)=>h.setState({insTab:v==='Proxy HTTP'?'http':v==='TLS tunnels'?'tls':'observed',insSel:''}),['Last seen','App','Domain or address','Connections','Verdict'],observed.map(r=>({id:r.ip,pick:()=>h.setState({insSel:r.ip}),cells:[mono(time(r.last_seen)),txt(globeAttribution(r).apps),txt(r.domains?.join(', ')||r.ip),mono(fmt(r.times_seen)),txt(r.verdict??'—')]})), '90px 170px minmax(0,1fr) 96px 90px',observed.length+' of '+snap.destinations.value.length+' observed destinations');
            const selected=observed.find(r=>r.ip===s.insSel)??observed[0];
            const appNames=new Set(snap.destinations.value.flatMap(r=>(r.programs??[]).map((p:Row)=>p.executable?.split('/').filter(Boolean).at(-1)).filter(Boolean)));
            const domainNames=new Set(snap.destinations.value.flatMap(r=>r.domains??[]).filter(Boolean));
            const reviewCount=snap.destinations.value.filter(r=>r.verdict==='watch'||r.verdict==='flagged').length;
            tb.guidance=snap.destinations.state==='error'||snap.destinations.state==='unavailable'?'Destination read failed: '+snap.destinations.error:
                snap.destinations.value.length?'Observed destinations: '+snap.destinations.value.length+'; identified apps: '+appNames.size+'; domains: '+domainNames.size+'; marked for review: '+reviewCount+'. Select a row to inspect its evidence. App and domain attribution is approximate; one address can serve many sites.':
                snap.connection!=='connected'?'Connect to an Agent to inspect its traffic.':
                snap.status?.capture!=='capturing'?'Capture is '+(snap.status?.capture??'unavailable')+'. Start or resume Agent capture, then make a new network connection.':
                network?.admitted?'Network capture admitted '+network.admitted+' events since Agent start, but no destination record is available. Check Agent capture health and refresh this page.':
                'No outbound destinations have been observed on this Agent. Make a new network connection on that machine and check that network capture is enabled in Modules.';
            tb.hasNote=true;tb.note={c:TONE.neutral,text:'HTTP paths and redacted headers require an app configured for this Agent’s explicit proxy. Ordinary network observation does not reveal page content.',cta:proxyRunning?'Open proxy':'Start proxy',act:()=>proxyRunning?h.setState({insTab:'http',insSel:''}):h.propose('Start proxy',[{tool:'traffic.start',args:{}}])};
            if(selected){const attribution=globeAttribution(selected);tb.hasDetail=true;tb.detail={title:selected.domains?.join(', ')||selected.ip,sub:selected.ip,chip:selected.verdict??'Observed',c:TONE.neutral,groups:[{label:'Observed connection',rows:[{k:'Programs',v:attribution.apps},{k:'Domains',v:attribution.domains},{k:'First seen',v:selected.first_seen??'—'},{k:'Last seen',v:selected.last_seen??'—'},{k:'Connections',v:String(selected.times_seen??'—')},{k:'Bytes sent',v:String(selected.bytes?.out??'—')},{k:'Bytes received',v:String(selected.bytes?.in??'—')},{k:'Location',v:[selected.geo?.city,selected.geo?.country].filter(Boolean).join(', ')||'Unknown'},{k:'Network',v:selected.as?.org??'Unknown'}]}],cta:'Explain observation',explain:()=>h.ask('Explain this observed destination, including uncertainty about program and domain attribution: '+JSON.stringify(selected))};}
        }else{
            tb=table('Deep inspection','Requests sent through the Agent’s explicit local proxy. HTTPS tunnels reveal the destination host, never page content.',s.insQ,(e:any)=>h.setState({insQ:e.target.value}),['Observed traffic','Proxy HTTP','TLS tunnels'],tab==='tls'?'TLS tunnels':'Proxy HTTP',(v:string)=>h.setState({insTab:v==='Observed traffic'?'observed':v==='TLS tunnels'?'tls':'http',insSel:''}),['Time','Method','Host','Path','Status'],requests.map(r=>({id:r.id,pick:()=>h.setState({insSel:r.id}),cells:[mono(time(r.time)),mono(r.method),txt(r.host),mono(r.path),txt(r.status)]})), '84px 90px 180px minmax(0,1fr) 70px',requests.length+' matching of '+snap.requests.value.length+' retained requests · 500 maximum');
            const selected=requests.find(r=>r.id===s.insSel)??requests[0];
            const port=String(proxyAddress??'').split(':').pop();
            tb.guidance=snap.traffic.state==='error'||snap.traffic.state==='unavailable'?'Proxy status read failed: '+snap.traffic.error:
                snap.requests.state==='error'||snap.requests.state==='unavailable'?'Proxy request history failed to load: '+snap.requests.error:
                proxyRunning&&!snap.requests.value.length?'The proxy is listening, but no app has sent a request through it yet. On the selected Agent machine, set a browser or app HTTP and HTTPS proxy host to 127.0.0.1 and port '+port+', then open a new site. Starting the proxy alone does not redirect traffic.':
                proxyRunning?'Requests retained: '+snap.requests.value.length+'. For new requests, keep the app or browser on this Agent machine configured with proxy 127.0.0.1:'+port+'. HTTPS CONNECT reveals only the destination host.':
                'The proxy is stopped. Start it, then configure an app or browser on the selected Agent machine to use its shown local address. Starting the proxy does not redirect system traffic.';
            tb.hasNote=true;tb.note={c:TONE.neutral,text:proxyRunning?'Listening on http://'+proxyAddress+' on the selected Agent machine. This is local to that machine; HTTPS is CONNECT passthrough.':'The explicit proxy is stopped.',cta:proxyRunning?'Stop proxy':'Start proxy',act:()=>h.propose(proxyRunning?'Stop proxy':'Start proxy',[{tool:proxyRunning?'traffic.stop':'traffic.start',args:{}}])};
            if(selected){tb.hasDetail=true;tb.detail={title:selected.host||selected.method,sub:time(selected.time),chip:selected.tls?'TLS passthrough':'HTTP · '+selected.status,c:TONE.neutral,groups:[{label:'Request',rows:[{k:'Method',v:selected.method},{k:'Path',v:selected.path},{k:'Time',v:selected.duration_ms+' ms'},{k:'Error',v:selected.error??'—'}]},{label:'Headers · redacted',rows:(selected.headers??[]).map((r:Row)=>({k:r.name,v:r.value}))},{label:'Applied policies',rows:(selected.changes??[]).map((r:Row)=>({k:r.header,v:r.before+' → '+(r.after??'removed')}))}],cta:'Explain request',explain:()=>h.ask('Explain this captured request: '+JSON.stringify(selected))};}
        }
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
        tb.rows = tb.rows.map((r: Row) => ({ ...r, bg: 'transparent', cursor: r.pick?'pointer':'default', pick: r.pick ?? (() => { }) }));
        tb.empty = !tb.rows.length;
    }
    const plans: Row[] = snap.plans.value.map(p => ({ ...p, status: p.state, title: p.title ?? p.id, kind: p.source ?? '—', by: typeof p.requested_by === 'object' ? p.requested_by.display ?? p.requested_by.id ?? 'Agent' : p.requester ?? 'Agent', source: p.source ?? '—', sub: p.goal ?? '', c: tone(p.state === 'failed' ? 'error' : p.state === 'completed' ? 'success' : 'neutral'), delay: '0ms', ring: s.planSel === p.id ? '0 0 0 1.5px var(--gray-12)' : 'var(--sym-shadow)', pick: () => h.setState({ planSel: p.id }) }));
    const pSel: Row = plans.find(p => p.id === s.planSel) ?? plans[0] ?? { id: '', title: 'No plans yet', status: '—', state: 'empty', goal: 'Plans appear here when a supported action is proposed.', source: '—', profile: '—', steps: [], c: TONE.neutral };
    const planSteps = (pSel.steps ?? []).map((st: Row, i: number) => { const c = tone(st.state === 'failed' || st.state === 'denied' ? 'error' : st.state === 'succeeded' ? 'success' : 'neutral'); return { id: st.id, title: st.description || st.tool, cmd: st.technical || st.tool + ' ' + JSON.stringify(st.args ?? {}), state: st.state, c, mask: IC(st.state === 'succeeded' ? 'check' : st.state === 'failed' ? 'x' : 'circle'), spin: 'none', hasNote: !!st.error || st.result?.applied === false, note: st.result?.applied === false ? 'Not applied: ' + (st.result.reason ?? st.result.would ?? 'Agent limitation') : st.error?.message, noteColor: 'var(--warning-text)', dotBg: c.bg, dotFg: c.fg, dotRing: c.ring, lineOp: i === (pSel.steps?.length ?? 0) - 1 ? 0 : 1, fill: st.state === 'succeeded' ? 'scaleY(1)' : 'scaleY(0)', titleColor: 'var(--text-primary)', explain: () => h.ask('Explain this plan step: ' + JSON.stringify(st)), canUndo: st.state === 'succeeded' && st.result?.applied !== false && !!st.undo?.tool, undo: () => h.propose('Undo ' + (st.description || st.tool), [{tool:st.undo.tool,args:st.undo.args ?? {}}]), canRetry: st.state === 'failed', canSkip: st.state === 'failed', retry: () => h.planOperation('actions.retry_step', pSel, st.id), skip: () => h.planOperation('actions.skip_step', pSel, st.id) }; });
    const planActive = !!pSel.id && !['completed', 'cancelled', 'failed'].includes(pSel.state);
    return { tree, TREE_FILTERS, needs, actNow, watch, needCount, navItems, hlY, homeCards, gList, ge, gSelItem, tNodes, tEdges, tNotes: [], tn, tSelItem, cNodes, cEdges, cDots: [], lanes, laneSel, tb, plans, pSel, planSteps, planActive, EP, TREE, CORE, HOME, coreRate: snap.status?.events_per_sec != null ? Math.round(snap.status.events_per_sec * 60) : '—' };
}
export function pagesModels(h: Host) {
    const s = h.state, snap: Snapshot = s.snapshot, scr = s.screen;
    const mods = snap.status?.modules ?? [], selected = mods.find(m => m.id === s.modSel) ?? mods[0];
    const list = mods.map(m => ({ id: m.id, name: m.id, mask: IC('blocks'), st: m.health, c: tone(m.health === 'failed' ? 'error' : m.health === 'ok' ? 'success' : 'neutral'), sub: m.note ?? m.last_error ?? m.health, ring: m.id === selected?.id ? '0 0 0 1.5px var(--gray-12)' : 'var(--sym-shadow)', pick: () => h.setState({ modSel: m.id }) }));
    const al = snap.alerts.value.find(a => a.alert.id === s.alertId), suggested = al?.suggested_actions ?? [];
    const cf = s.confirm ?? { kicker: '', title: '', changes: [], cmd: '', cta: 'Confirm', icon: 'shield-check' };
    return { isModules: scr === 'modules', isReview: scr === 'review', isAlert: scr === 'alert',
        md: { list, summary: mods.filter(m => m.enabled).length + ' of ' + mods.length + ' modules enabled · Agent reported', sel: { name: selected?.id ?? 'No modules reported', pct: '—', dash: 100, ringColor: 'var(--gray-7)', isOn: !!selected?.enabled, isOff: false, st: selected?.health ?? 'unavailable', desc: selected?.note ?? selected?.last_error ?? '', meta: 'Reported by system.status', passedText: 'Scan totals are not reported', toggleLabel: snap.status?.capture==='paused'?'Resume capture':'Pause capture',toggleDisabled:!selected?.id?.startsWith('capture.'), toggle: () => h.propose(snap.status?.capture==='paused'?'Resume capture':'Pause capture',[{tool:snap.status?.capture==='paused'?'capture.resume':'capture.pause',args:{}}]), c: tone(selected?.health === 'ok' ? 'success' : 'neutral') }, checksHead: 'Health', checksMeta: 'Status from system.status', noRows: false, rows: selected ? [{ id: selected.id, title: selected.note ?? selected.last_error ?? selected.health, chip: selected.health, c: tone(selected.health === 'failed' ? 'error' : 'neutral'), canFix: false, showCmd: false }] : [] },
        al: { title: al?.summary.what ?? 'No alert selected', summary: [al?.summary.why, al?.summary.todo].filter(Boolean).join(' '), meta: al ? al.alert.status + ' · ' + time(al.alert.created) : '', what: al?.summary.what ?? 'No alert selected', why: al?.summary.why ?? 'Select an alert from Home.', todo: al?.summary.todo ?? '', sev: al?.alert.risk_label ?? '—', c: tone((al?.alert.severity ?? 0) >= 4 ? 'error' : 'warning'), sevMask: IC('triangle-alert'), hasMitre: false, isOpen: !!al && ['open', 'acknowledged'].includes(al.alert.status), isResolved: !!al && ['resolved', 'false_positive'].includes(al.alert.status), goal: al?.summary.todo ?? 'No suggested action', ev: al ? Object.entries(al.evidence.primary ?? {}).map(([k, v]) => ({ k, v: typeof v === 'object' ? JSON.stringify(v) : String(v), hasGo: false })) : [], steps: suggested.map((st, i) => ({ n: String(i + 1), title: st.label, cmd: st.tool + ' ' + JSON.stringify(st.args) })), approve: () => { if (al && suggested.length)
                h.propose(al.summary.todo || al.summary.what, suggested.map(a => ({ tool: a.tool, args: a.args })), al.alert.id);
            else
                h.unavailable('This alert has no supported suggested action.'); }, explain: () => al && h.ask('Explain this alert: ' + JSON.stringify(al)), dismiss: () => al && h.triage(al.alert.id, 'false-positive'), ack: () => al && h.triage(al.alert.id, 'ack'), resolve: () => al && h.triage(al.alert.id, 'resolve'), back: () => h.go('home'), hasActions: suggested.length > 0 },
        ...serviceModels(h),
        cf: { ...cf, mask: IC(cf.icon ?? 'shield-check') }, cfOpenAttr: s.confirm ? '' : null, cfCancel: () => !s.planBusy && h.setState({ confirm: null }), cfOk: async () => { if (s.planBusy)
            return; await s.confirm?.run?.(); }, cfBackdrop: (e: any) => { if (e.target === e.currentTarget && !s.planBusy)
            h.setState({ confirm: null }); } };
}
