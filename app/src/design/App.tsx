import React from 'react';
import * as D3 from 'd3';
import * as TopoJSON from 'topojson-client';
import * as DS from './vendor/design-system';
import { renderView } from './View';
import { windowControl } from './desktop';
import type { AppProps, AppState } from './types';
import { IC, TONE, DIRS, SCREENS, NAV, TREE_DEF } from './static';
import { makeModels, pagesModels, dataModel, fmt } from './models';
import { errorText, type Snapshot, type Row } from './runtime';
import './styles/pseudo.css';
import SettingsPanel from './settings/SettingsPanel';
import { loadSettings, saveSettings, type Settings } from './settings/config';
import { redact } from './settings/redact';
import { complete, assistantLabel, type ChatMessage } from './settings/connection';
const d3: any = D3;
const topojson: any = TopoJSON;
export default class App extends React.Component<AppProps, AppState> {
    [key: string]: any;
    private readonly motionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');
    private aiRequest = 0;
    private aiAbort?: AbortController;
    state: AppState = this.initState();
    private runtimeOff?: () => void;
    private mounted = false;
    get liveData() { return dataModel(this.state.snapshot); }
    render() { return renderView(this.renderVals()); }
    initState(): AppState {
        let s: any = {};
        try {
            s = JSON.parse(localStorage.getItem('symbiot-redesign') || '{}');
        }
        catch (e) { }
        const p = this.props;
        const settings = loadSettings();
        return {
            settings, aiBusy: false, snapshot: this.props.runtime.snapshot,
            screen: s.screen || 'home', theme: p.theme || settings.appearance.theme, mode: p.mode || settings.appearance.mode,
            dir: settings.appearance.direction, demo: 'loading',
            side: settings.appearance.sidebar, machineOpen: false, machine: 'laptop', demoOpen: false,
            askOpen: false, askTab: 'assistant', askWide: false, msgs: [], askInput: '',
            palOpen: false, pq: '', pIdx: 0, now: Date.now(), cp: 1,
            needs: [], leaving: [],
            gTab: 'Endpoints', gView: 'Map', gQuery: '', gSel: '', tSel: '', lane: 'net',
            events: [], fresh: null, evTab: 'all', evV: [], evQ: '',
            ruleOn: {}, ruleTab: 'all', ruleSrc: [], ruleQ: '',
            audTab: 'all', audActors: [], audQ: '',
            planSel: '', dockerDone: 2, planBusy: false, planCancelled: false, hide: false,
            view: { tree: { x: 0, y: 0, k: 1 }, core: { x: 0, y: 0, k: 1 }, canvas: { x: 0, y: 0, k: 1 } },
            insQ: '', insTab: 'all', insSel: 's3', tlsOn: false, polOn: { 0: true, 1: true, 2: true }, polSel: 0,
            modSel: '', modOn: {}, fixed: {},
            labels: {}, revQ: '', activeModel: 'v3', blocks: [], termQ: '', cpSel: 'cp4', restored: 'cp4',
            cvNodes: [],
            cvEdges: [], cvSel: null, connFrom: null, connPt: null, stripOpen: false,
            alertId: '', confirm: null, pos: {}, vpAnim: false, vpGrab: false, hDot: null,
            sortDir: { events: 'desc', audit: 'desc' }, ctx: ['screen', 'machine'], ctxMenu: false, mention: null,
        };
    }
    componentDidMount() {
        this.mounted = true;
        this.runtimeOff = this.props.runtime.onChange(() => {
            const snapshot = this.props.runtime.snapshot;
            this.setState({ snapshot, demo: snapshot.connection === 'connecting' ? 'loading' : snapshot.connection === 'offline' ? 'offline' : snapshot.status?.capture === 'paused' ? 'paused' : 'live' });
        });
        this.tick = setInterval(() => this.setState({ now: Date.now() }), 1000);

        this.onKey = (e: any) => {
            if ((e.metaKey || e.ctrlKey) && e.key === ',') { e.preventDefault(); this.go('settings'); return; }
            if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
                e.preventDefault();
                this.setState((s: any) => ({ palOpen: !s.palOpen, pq: '', pIdx: 0 }));
            }
            else if (e.key === 'Escape')
                this.setState({ palOpen: false, askOpen: false, machineOpen: false, demoOpen: false, confirm: null });
        };
        this.onDown = (e: any) => { if (!e.target.closest('[data-pop]')) {
            if (this.state.machineOpen || this.state.demoOpen)
                this.setState({ machineOpen: false, demoOpen: false });
        } if (this.state.ctxMenu && !e.target.closest('[data-ctx]'))
            this.setState({ ctxMenu: false }); };
        document.addEventListener('keydown', this.onKey);
        document.addEventListener('pointerdown', this.onDown);
        this.rot = [-30, -15];
        this.gk = 1;
        this.gkT = 1;
        this.gpan = [0, 0];
        this.gpanT = [0, 0];
        const loadLand = () => {
            if (!topojson)
                return setTimeout(loadLand, 200);
            fetch('/data/land-110m.json').then((r: any) => r.json()).then((w: any) => { this.land = topojson.feature(w, w.objects.land); }).catch(() => { });
        };
        loadLand();
        if (this.state.screen === 'home')
            this.countUp();
    }
    componentWillUnmount() { this.mounted = false; this.runtimeOff?.(); this.aiAbort?.abort(); this.aiRequest++; clearInterval(this.tick); clearInterval(this.live); clearInterval(this.typer); clearTimeout(this.vpT); document.removeEventListener('keydown', this.onKey); document.removeEventListener('pointerdown', this.onDown); cancelAnimationFrame(this.gRaf); cancelAnimationFrame(this.cuRaf); }
    componentDidUpdate(pp: any) {
        const p = this.props;
        pp = this.prevP || p;
        this.prevP = p;
        const ps = this.prevS || this.state;
        this.prevS = this.state;
        if (pp.theme !== p.theme && p.theme)
            this.setState({ theme: p.theme });
        if (pp.mode !== p.mode && p.mode)
            this.setState({ mode: p.mode });

        const s = this.state;
        if (s.settings.appearance.theme !== s.theme || s.settings.appearance.mode !== s.mode || s.settings.appearance.direction !== s.dir || s.settings.appearance.sidebar !== s.side) {
            try {
                const settings = saveSettings({ ...s.settings, appearance: { theme: s.theme, mode: s.mode, direction: s.dir, sidebar: s.side } });
                this.setState({ settings });
            } catch { this.toastType('error', 'Could not save appearance settings'); }
        }
        if (ps.screen !== s.screen && s.screen === 'home')
            this.countUp();
        if (ps.palOpen !== s.palOpen && s.palOpen)
            setTimeout(() => this.palInput && this.palInput.focus(), 30);
        if (ps.msgs !== s.msgs && this.chatEl)
            this.chatEl.scrollTop = this.chatEl.scrollHeight;
        if (ps.screen !== s.screen || ps.theme !== s.theme || ps.mode !== s.mode || ps.dir !== s.dir) {
            try {
                localStorage.setItem('symbiot-redesign', JSON.stringify({ screen: s.screen, theme: s.theme, mode: s.mode, dir: s.dir }));
            }
            catch (e) { }
        }
    }
    toast(t: string, o?: any) { const T = DS && DS.Toaster; T && T.toast && T.toast(t, o); }
    toastType(type: string, t: string, o?: any) { const T = DS && DS.Toaster; T && T.toast && (T.toast[type] ? T.toast[type](t, o) : T.toast(t, o)); }
    countUp() {
        if (this.motionQuery.matches) { this.setState({ cp: 1 }); return; }
        cancelAnimationFrame(this.cuRaf);
        const t0 = performance.now();
        const step = (t: any) => { const p = Math.min(1, (t - t0) / 900); this.setState({ cp: 1 - Math.pow(1 - p, 3) }); if (p < 1)
            this.cuRaf = requestAnimationFrame(step); };
        this.cuRaf = requestAnimationFrame(step);
    }
    go(screen: any) { this.cancelConnectedAsk(); this.setState({ screen, palOpen: false, msgs: this.state.screen === screen ? this.state.msgs : [] }); }
    updateSettings = (value: Settings): boolean => {
        try {
            const settings = saveSettings(value);
            this.cancelConnectedAsk();
            this.setState({ settings, theme: settings.appearance.theme, mode: settings.appearance.mode, dir: settings.appearance.direction, side: settings.appearance.sidebar });
            return true;
        } catch (error) { this.toastType('error', 'Could not save settings', { description: String(error instanceof Error ? error.message : error) }); return false; }
    };
    cancelConnectedAsk = () => {
        this.aiAbort?.abort(); this.aiAbort = undefined; this.aiRequest++;
        if (this.state.aiBusy) this.setState((s: AppState) => ({ aiBusy: false, msgs: s.msgs.map((m: any) => m.typing ? { ...m, typing: false, text: m.text || 'Stopped waiting for the model.' } : m) }));
    };
    async connectedAsk(question: string) {
        question = redact(question);
        this.cancelConnectedAsk();
        const id = crypto.randomUUID(), requestId = ++this.aiRequest;
        const controller = new AbortController(); this.aiAbort = controller;
        const settings = this.state.settings;
        const history: ChatMessage[] = this.state.msgs.filter((m: any) => !m.typing && !m.error && m.text).map((m: any) => ({ role: m.role === 'user' ? 'user' : 'assistant', content: m.text }));
        history.push({ role: 'user', content: question });
        this.setState((s: AppState) => ({ aiBusy: true, askOpen: true, askTab: 'assistant', askInput: '', mention: null, msgs: [...s.msgs, { role: 'user', text: question }, { id, role: 'ai', text: '', typing: true }] }));
        try {
            const answer = await complete(settings, history, this.aiContext(), controller.signal);
            if (requestId !== this.aiRequest) return;
            this.setState((s: AppState) => ({ aiBusy: false, msgs: s.msgs.map((m: any) => m.id === id ? { ...m, typing: false, text: redact(answer) } : m) }));
        } catch (error) {
            if (requestId !== this.aiRequest) return;
            this.setState((s: AppState) => ({ aiBusy: false, msgs: s.msgs.map((m: any) => m.id === id ? { ...m, typing: false, error: true, text: 'Could not get a model response. ' + String(error instanceof Error ? error.message : error) } : m) }));
        }
    }
    aiContext(): string {
        const snap: Snapshot = this.state.snapshot;
        return JSON.stringify({ screen: SCREENS[this.state.screen] || 'Alert detail', connection: snap.connection,
            ...(this.state.ctx.includes('machine') ? { hostname: snap.hostname, capture: snap.status?.capture } : {}),
            ...(this.state.ctx.includes('screen') ? this.state.screen === 'alert' ? { alert: snap.alerts.value.find(a => a.alert.id === this.state.alertId) } : this.state.screen === 'plans' ? { plan: snap.plans.value.find(p => p.id === this.state.planSel) } : { alerts: snap.alerts.value.slice(0, 5), events: snap.events.value.slice(0, 10) } : {}) });
    }
    setTheme(theme: any) {
        if (document.startViewTransition && !this.motionQuery.matches)
            document.startViewTransition(() => new Promise((r: any) => this.setState({ theme }, r)));
        else
            this.setState({ theme });
    }
    unavailable(reason: string) { this.toastType('warning', 'Unavailable', { description: reason }); }
    ask(text: string) {
        if (!text?.trim()) return;
        if (this.state.settings.assistant.enabled) { void this.connectedAsk(text.trim()); return; }
        this.setState({ askOpen: true, askTab: 'assistant', msgs: [{ role: 'ai', text: 'No AI model is enabled. Choose an endpoint and model in Settings.', typing: false }] });
    }
    async propose(title: string, steps: { tool: string; args: object }[], alertId?: string) {
        if (this.state.planBusy) return;
        this.setState({ planBusy: true });
        try {
            const reply = await this.props.runtime.propose(title, steps, alertId);
            if (!this.mounted) return;
            this.setState({ screen: 'plans', planSel: reply.plan.id, askOpen: false });
            this.confirmStep(reply.plan);
        } catch (e) { this.toastType('error', 'Plan was not created', { description: errorText(e) }); }
        finally { if (this.mounted) this.setState({ planBusy: false }); }
    }
    confirmStep(plan: Row) {
        const step = plan.steps?.find((s: Row) => ['awaiting_confirm', 'pending', 'confirmed'].includes(s.state));
        if (!step) { this.unavailable('There is no step awaiting confirmation.'); return; }
        this.setState({ confirm: { kicker: 'Plan · human confirmation', icon: 'list-checks', title: step.description || step.tool,
            changes: [step.description || step.tool, 'Profile: ' + plan.profile, step.reversible ? 'Reversible through the reported undo tool.' : 'This step has no guaranteed undo.'],
            cmd: step.technical || step.tool + ' ' + JSON.stringify(step.args ?? {}), cta: 'Confirm next step',
            run: () => this.planOperation('actions.confirm', plan, step.id) } });
    }
    async planOperation(method: string, plan: Row, step?: string) {
        if (this.state.planBusy) return;
        this.setState({ planBusy: true });
        try {
            const reply = await this.props.runtime.action(method, plan.id, step);
            const unapplied = reply.ran?.some((r: Row) => r.applied === false) || reply.plan?.steps?.some((r: Row) => r.result?.applied === false);
            this.toastType(unapplied ? 'warning' : 'success', unapplied ? 'Recorded; change was not applied' : 'Agent updated the plan', { description: unapplied ? 'The Agent cannot apply this operation in this build. See the step result.' : reply.plan?.state });
            if (this.mounted) this.setState({ confirm: null });
        } catch (e) { this.toastType('error', 'Action was not completed', { description: errorText(e) }); }
        finally { if (this.mounted) this.setState({ planBusy: false }); }
    }
    async triage(id: string, action: 'ack' | 'resolve' | 'false-positive') {
        try {
            const reply = await this.props.runtime.triage(id, action);
            this.toastType(reply.persisted ? 'success' : 'warning', reply.persisted ? 'Alert status saved' : 'Alert updated in memory only', { description: reply.persisted ? 'Recorded by the Agent.' : 'This decision may not survive an Agent restart.' });
        } catch (e) { this.toastType('error', 'Alert status was not saved', { description: errorText(e) }); }
    }
    vpRef(vp: any, W: any, H: any) {
        return (el: any) => {
            if (!el)
                return;
            this.vpEl = this.vpEl || {};
            this.vpEl[vp] = el;
            if (!el.__w) {
                el.__w = 1;
                el.addEventListener('wheel', (ev: any) => { ev.preventDefault(); const r = el.getBoundingClientRect(); this.zoomAt(vp, ev.clientX - r.left, ev.clientY - r.top, Math.exp(-ev.deltaY * 0.0015)); }, { passive: false });
            }
            this.fitted = this.fitted || {};
            if (this.fitted[vp] !== el) {
                this.fitted[vp] = el;
                requestAnimationFrame(() => this.fit(vp, W, H, false));
            }
        };
    }
    fit(vp: any, W: any, H: any, anim: any) {
        const el = this.vpEl && this.vpEl[vp];
        if (!el)
            return;
        const w = el.clientWidth, h = el.clientHeight - 48;
        const k = Math.min(1, w / W, h / H);
        this.setState((s: any) => ({ view: { ...s.view, [vp]: { x: Math.max(12, (w - W * k) / 2), y: Math.max(8, (h - H * k) / 2), k } }, vpAnim: anim }));
        if (anim) {
            clearTimeout(this.vpT);
            this.vpT = setTimeout(() => this.setState({ vpAnim: false }), 360);
        }
    }
    zoomAt(vp: any, mx: any, my: any, f: any) {
        this.setState((s: any) => { const v = s.view[vp]; const k = Math.max(0.4, Math.min(2.5, v.k * f)); const r = k / v.k; return { view: { ...s.view, [vp]: { k, x: mx - (mx - v.x) * r, y: my - (my - v.y) * r } } }; });
    }
    zoomBtn(vp: any, f: any) {
        const el = this.vpEl && this.vpEl[vp];
        if (!el)
            return;
        this.setState({ vpAnim: true });
        this.zoomAt(vp, el.clientWidth / 2, el.clientHeight / 2, f);
        clearTimeout(this.vpT);
        this.vpT = setTimeout(() => this.setState({ vpAnim: false }), 360);
    }
    defPos(vp: any, id: any) { const { TREE, CORE } = this.liveData; if (vp === 'canvas') {
        const n = this.state.cvNodes.find((x: any) => x.id === id) || { x: 0, y: 0 };
        return { x: n.x, y: n.y };
    } if (vp === 'tree')
        return TREE_DEF(TREE.find((n: any) => n.id === id) || {col:0,row:0}); const c = CORE.find((n: any) => n.id === id); return { x: c?.x ?? 0, y: c?.y ?? 0 }; }
    drawGlobe(t: any) {
        const { EP, HOME } = this.liveData;
        const reducedMotion = this.motionQuery.matches;
        if (reducedMotion) t = 0;
        const c = this.gCanvas;
        if (!c || !d3)
            return;
        const host = c.parentElement;
        const w = host.clientWidth, h = host.clientHeight;
        const dpr = window.devicePixelRatio || 1;
        if (c.width !== Math.round(w * dpr) || c.height !== Math.round(h * dpr)) {
            c.width = Math.round(w * dpr);
            c.height = Math.round(h * dpr);
            c.style.width = w + 'px';
            c.style.height = h + 'px';
        }
        const ctx = c.getContext('2d');
        ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
        ctx.clearRect(0, 0, w, h);
        const cs = getComputedStyle(c);
        const col = (n: any) => cs.getPropertyValue(n).trim();
        const globe = this.state.gView === '3D globe';
        this.gk += (this.gkT - this.gk) * (reducedMotion ? 1 : 0.18);
        this.gpan = [this.gpan[0] + (this.gpanT[0] - this.gpan[0]) * 0.18, this.gpan[1] + (this.gpanT[1] - this.gpan[1]) * 0.18];
        let proj;
        if (globe) {
            if (!this.drag && !reducedMotion)
                this.rot[0] += 0.06;
            proj = d3.geoOrthographic().rotate(this.rot).fitExtent([[40, 40], [w - 40, h - 40]], { type: 'Sphere' });
        }
        else
            proj = d3.geoNaturalEarth1().fitExtent([[24, 70], [w - 24, h - 50]], { type: 'Sphere' });
        proj.scale(proj.scale() * this.gk);
        if (!globe) {
            const tr = proj.translate();
            proj.translate([tr[0] + this.gpan[0], tr[1] + this.gpan[1]]);
        }
        this.proj = proj;
        const path = d3.geoPath(proj, ctx);
        ctx.beginPath();
        path({ type: 'Sphere' });
        ctx.fillStyle = col('--gray-2');
        ctx.fill();
        ctx.strokeStyle = col('--gray-5');
        ctx.lineWidth = 1;
        ctx.stroke();
        ctx.beginPath();
        path(d3.geoGraticule10());
        ctx.strokeStyle = col('--gray-4');
        ctx.lineWidth = 0.5;
        ctx.stroke();
        if (this.land) {
            ctx.beginPath();
            path(this.land);
            ctx.fillStyle = col('--gray-5');
            ctx.fill();
        }
        const center: any = [-this.rot[0], -this.rot[1]];
        const vis = (ll: any) => !globe || d3.geoDistance(ll, center) < Math.PI / 2 - 0.02;
        this.hits = [];
        EP.forEach((e: any, i: any) => {
            if (e.lon == null || e.lat == null) return;
            const ll: any = [e.lon, e.lat];
            const sel = this.state.gSel === e.id;
            const tone = col(e.status === 'flagged' ? '--error-text' : e.status === 'watch' ? '--warning-text' : '--gray-9');
            if (HOME) {
            ctx.beginPath();
            path({ type: 'LineString', coordinates: [HOME, ll] });
            ctx.strokeStyle = tone;
            ctx.globalAlpha = sel ? 1 : e.status === 'ok' ? 0.4 : 0.8;
            ctx.lineWidth = sel ? 2 : 1.2;
            ctx.stroke();
            ctx.globalAlpha = 1;
            const ph = ((t / (e.status === 'ok' ? 3400 : 1700)) + i * 0.19) % 1;
            const pt = d3.geoInterpolate(HOME, ll)(ph);
            if (vis(pt)) {
                const p = proj(pt);
                ctx.beginPath();
                ctx.arc(p[0], p[1], sel ? 3 : 2.2, 0, 7);
                ctx.fillStyle = tone;
                ctx.fill();
            }
            }
            if (vis(ll)) {
                const p = proj(ll);
                this.hits.push([e.id, p[0], p[1]]);
                if (e.status === 'flagged') {
                    const r = (t / 900 + i * 0.3) % 1;
                    ctx.beginPath();
                    ctx.arc(p[0], p[1], 4 + r * 10, 0, 7);
                    ctx.strokeStyle = tone;
                    ctx.globalAlpha = 1 - r;
                    ctx.lineWidth = 1.2;
                    ctx.stroke();
                    ctx.globalAlpha = 1;
                }
                ctx.beginPath();
                ctx.arc(p[0], p[1], sel ? 5 : 3.5, 0, 7);
                ctx.fillStyle = tone;
                ctx.fill();
                if (sel) {
                    ctx.font = '600 12px ' + col('--font-sans');
                    ctx.fillStyle = col('--gray-12');
                    ctx.fillText(e.city, p[0] + 9, p[1] - 7);
                }
            }
        });
        if (HOME && vis(HOME)) {
            const p = proj(HOME);
            const r = (t / 1400) % 1;
            const b = col('--sym-brand');
            ctx.beginPath();
            ctx.arc(p[0], p[1], 5 + r * 14, 0, 7);
            ctx.strokeStyle = b;
            ctx.globalAlpha = 1 - r;
            ctx.lineWidth = 1.5;
            ctx.stroke();
            ctx.globalAlpha = 1;
            ctx.beginPath();
            ctx.arc(p[0], p[1], 5, 0, 7);
            ctx.fillStyle = col('--white');
            ctx.fill();
            ctx.lineWidth = 2.5;
            ctx.strokeStyle = b;
            ctx.stroke();
            ctx.font = '500 12px ' + col('--font-sans');
            ctx.fillStyle = col('--gray-12');
            ctx.fillText(this.state.snapshot.hostname, p[0] + 10, p[1] + 18);
        }
    }
    renderVals(): Record<string, any> {
        const s = this.state, pro = s.mode === 'Pro', scr = s.screen;
        const { needs, actNow, watch, needCount, navItems, hlY, homeCards, gList, gSelItem, tNodes, tEdges, tNotes, tn, tSelItem, cNodes, cEdges, cDots, lanes, laneSel, tb, plans, pSel, planSteps, planActive, EP, TREE, coreRate } = makeModels(this);
        const snap: Snapshot = s.snapshot;
        // palette
        const palAll = Object.keys(SCREENS).map((k: any) => ({ label: SCREENS[k], group: 'View', icon: NAV.find((n: any) => n.id === k)?.icon || 'settings', run: () => this.go(k) })).concat([
            { label: 'Ask the assistant', group: 'Action', icon: 'sparkles', run: () => this.setState({ palOpen: false, askOpen: true, askTab: 'assistant' }) },
            { label: s.theme === 'dark' ? 'Switch to light theme' : 'Switch to dark theme', group: 'Action', icon: s.theme === 'dark' ? 'sun' : 'moon', run: () => { this.setState({ palOpen: false }); this.setTheme(s.theme === 'dark' ? 'light' : 'dark'); } },
            { label: pro ? 'Switch to Simple mode' : 'Switch to Pro mode', group: 'Action', icon: 'terminal', run: () => this.setState({ palOpen: false, mode: pro ? 'Simple' : 'Pro' }) },
            { label: s.demo === 'paused' ? 'Resume capture' : 'Pause capture', group: 'Action', icon: s.demo === 'paused' ? 'play' : 'pause', run: () => { this.setState({palOpen:false}); this.propose(s.demo === 'paused' ? 'Resume capture' : 'Pause capture', [{tool:s.demo === 'paused' ? 'capture.resume' : 'capture.pause',args:{}}]); } },
            { label: s.side ? 'Collapse sidebar' : 'Expand sidebar', group: 'Action', icon: 'panel-left', run: () => this.setState({ palOpen: false, side: !s.side }) },
        ]);
        const pq = s.pq.toLowerCase();
        const palF = palAll.filter((p: any) => !pq || p.label.toLowerCase().includes(pq) || p.group.toLowerCase().includes(pq));
        const pIdx = Math.min(s.pIdx, Math.max(0, palF.length - 1));
        this.palF = palF;
        this.pIdxC = pIdx;
        const palItems = palF.map((p: any, i: any) => ({ ...p, mask: IC(p.icon), bg: i === pIdx ? 'var(--gray-3)' : 'transparent', hover: () => this.setState({ pIdx: i }) }));
        // status
        const cap = { label: snap.connection === 'connected' ? snap.status?.capture === 'paused' ? 'Paused' : 'Capturing' : snap.connection === 'connecting' ? 'Connecting' : 'Disconnected', c: TONE[snap.connection === 'connected' ? 'success' : 'warning'], ping: 'none', metrics: snap.connection === 'connected' ? 'net ' + fmt(snap.status?.latency?.net_ms) + 'ms · proc ' + fmt(snap.status?.latency?.proc_ms) + 'ms' : snap.error || 'connecting…' };
        const bm = snap.connection !== 'connected' || snap.status?.capture === 'paused';
        const banner = { c: TONE.warning, mask: IC('info'), text: snap.connection !== 'connected' ? (snap.error || 'Connecting to the Agent…') + (snap.lastSeen ? ' Last snapshot at ' + this.fmt(snap.lastSeen) + '.' : '') : 'Capture is paused. Nothing new is being recorded.', cta: snap.connection !== 'connected' ? 'Retry' : 'Resume', act: snap.connection !== 'connected' ? this.props.runtime.retry : () => this.propose('Resume capture', [{tool:'capture.resume',args:{}}]) };
        const demos: any[] = [];
        const machines = [{ name: snap.hostname, sub: snap.connection, mark: '✓', pick: () => this.setState({ machineOpen: false }) }];
        const CTX = [['machine', snap.hostname, 'laptop', 'Machine']];
        const SUGG: Record<string, string[]> = { home: ['Explain the current capture status', 'Summarize the open alerts', 'What can this Agent do?'] };
        const ctxAll = [{ id: 'screen', label: (SCREENS[scr] || 'Alert detail') + (scr === 'home' ? ' · ' + needCount + ' alerts' : ''), icon: 'layout-grid', group: 'View' }].concat(CTX.map((c: any) => ({ id: c[0], label: c[0] === 'machine' ? 'machine · ' + snap.hostname : c[1], icon: c[2], group: c[3] })));
        const ctxChips = s.ctx.map((id: any) => ctxAll.find((c: any) => c.id === id)).filter(Boolean).map((c: any) => ({ ...c, mask: IC(c.icon), remove: () => this.setState((st: any) => ({ ctx: st.ctx.filter((x: any) => x !== c.id) })) }));
        this.ctxLabels = ctxChips.map((c: any) => c.label);
        const addCtx = (id: any) => this.setState((st: any) => ({ ctx: st.ctx.includes(id) ? st.ctx : st.ctx.concat(id), ctxMenu: false }));
        const ctxOptions = ctxAll.filter((c: any) => !s.ctx.includes(c.id)).map((c: any) => ({ ...c, mask: IC(c.icon), pick: () => addCtx(c.id) }));
        const mq = s.mention;
        const mentionItems = mq == null ? [] : ctxOptions.filter((c: any) => !mq || c.label.toLowerCase().includes(mq) || c.group.toLowerCase().includes(mq)).slice(0, 6).map((c: any, i: any) => ({ ...c, bg: i === 0 ? 'var(--gray-3)' : 'transparent', pick: (e: any) => { e && e.preventDefault(); this.setState((st: any) => ({ askInput: st.askInput.replace(/@[\w.-]*$/, ''), mention: null })); addCtx(c.id); } }));
        this.mentionItems = mentionItems;
        const msgs = s.msgs.map((m: any) => ({ ...m, typing: !!m.typing, justify: m.role === 'user' ? 'flex-end' : 'flex-start', bg: m.role === 'user' ? 'var(--gray-12)' : 'var(--gray-2)', fg: m.role === 'user' ? 'var(--white)' : 'var(--text-primary)', ring: m.role === 'user' ? 'none' : '0 0 0 1px var(--black-a8)' }));
        const showSkeleton = false, showEmpty = false;
        const dirKey = ['quiet', 'instrument', 'glass'][s.dir] || 'quiet';
        return {
            ...pagesModels(this),
            isSettings: scr === 'settings', openSettings: () => this.go('settings'), navHighlightOpacity: scr === 'settings' ? 0 : 1,
            settingsPanel: scr === 'settings' ? <SettingsPanel monitoring={<div className="settings-help"><p>{snap.hostname} · {snap.connection}</p><p>Profile: {snap.status?.active_profile ?? 'unknown'} · Agent {snap.status?.version ?? 'unavailable'}</p><button className="ek-btn" data-variant="secondary" onClick={this.props.runtime.retry}>Reconnect Agent</button><details><summary>Capture configuration · read-only</summary>{snap.config.state === 'ready' ? <pre style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{JSON.stringify(snap.config.value,null,2)}</pre> : <p>{snap.config.error || snap.config.state}</p>}</details><p>Paired clients: {snap.clients.state === 'ready' ? snap.clients.value.length : snap.clients.state}</p>{snap.clients.value.map(client => <div key={client.id}><span>{client.name} · {client.role}</span><button className="ek-btn" data-variant="secondary" onClick={() => this.propose('Revoke ' + client.name, [{tool:'pairing.revoke_client',args:{client_id:client.id}}])}>Revoke via plan</button></div>)}</div>} settings={s.settings} onChange={this.updateSettings} onClearChat={() => { this.cancelConnectedAsk(); clearInterval(this.typer); this.setState({ msgs: [] }); }} /> : null,
            assistantModelLabel: assistantLabel(s.settings), aiBusy: s.aiBusy, stopAI: this.cancelConnectedAsk,
            assistantPrivacyLabel: s.settings.assistant.enabled ? 'AI questions sent to ' + (s.settings.endpoints.find(endpoint => endpoint.id === s.settings.assistant.endpointId)?.name || 'selected endpoint') : '127.0.0.1 only · nothing leaves this machine',
            homeTitle: snap.connection !== 'connected' ? 'Agent not connected' : actNow ? actNow + ' things need you' : snap.status?.capture === 'paused' ? 'Capture is paused' : 'Monitoring this machine',
            noNeedsText: snap.alerts.state !== 'ready' ? 'Alert status is unavailable.' : 'No open alerts in the loaded window.',
            endpointCount: EP.length, flaggedEndpoints: EP.filter(e => e.status === 'flagged').length, processCount: TREE.length,
            signedCount: '—', processWatch: '—', geoNote: 'Locations unavailable without Agent coordinates. Destination sightings are listed at left.',
            riverCount: lanes.reduce((n, l) => n + l.n, 0), resourceNotice: this.resourceNotice(),
            theme: s.theme, dirKey, pro, screenLabel: SCREENS[scr] || 'Alert detail', screenTitle: SCREENS[scr] || 'Alert detail',
            machineLabel: snap.hostname, machines, machine: s.machine, machineOpenAttr: s.machineOpen ? '' : null,
            toggleMachine: () => this.setState((st: any) => ({ machineOpen: !st.machineOpen, demoOpen: false })),
            openPalette: () => this.setState({ palOpen: true, pq: '', pIdx: 0 }),
            openAsk: () => this.setState((st: any) => ({ askOpen: !(st.askOpen && st.askTab === 'assistant'), askTab: 'assistant' })),
            openNeeds: () => this.setState((st: any) => ({ askOpen: !(st.askOpen && st.askTab === 'needs'), askTab: 'needs' })),
            hasNeeds: needCount > 0, needCount, noNeeds: needCount === 0,
            winCtl: async (event: React.MouseEvent<HTMLButtonElement>) => {
                try {
                    if (!await windowControl(event.currentTarget.getAttribute('aria-label') || ''))
                        this.toast('Window controls are available in the desktop app.');
                }
                catch (error) {
                    this.toastType('error', 'Window action failed', { description: String(error) });
                }
            },
            sideW: s.side ? 228 : 64, sideOpen: s.side, nav: navItems, hlY, toggleSide: () => this.setState({ side: !s.side }),
            showBanner: !!bm && scr !== 'settings', banner, showSkeleton: showSkeleton && scr !== 'settings', showEmpty: showEmpty && scr !== 'settings', showContent: scr !== 'settings' && !showSkeleton && !showEmpty && !s.hide, contentOp: s.demo === 'offline' ? 0.6 : 1,
            goLive: () => this.props.runtime.refresh(),
            isHome: scr === 'home', isGlobe: scr === 'globe', isTree: scr === 'tree', isCore: scr === 'core', isRiver: scr === 'river', isTable: !!tb, isPlans: scr === 'plans',
            needHead: snap.alerts.state !== 'ready' ? '· Alert status unavailable' : actNow ? '· ' + actNow + ' thing' + (actNow > 1 ? 's' : '') + ' need you' : watch ? '· Nothing urgent — ' + watch + ' on watch' : '· Nothing needs you', needHeadColor: snap.alerts.state !== 'ready' ? 'var(--text-tertiary)' : actNow ? 'var(--error-text)' : 'var(--success-text)',
            clock: this.fmt(snap.lastSeen ?? s.now), liveWord: s.demo === 'live' ? 'live' : s.demo, goGlobe: () => this.go('globe'),
            homeCards, needs, needSummary: actNow + ' act now · ' + watch + ' watch',
            gTabs: ['Endpoints', 'Processes'], gTab: s.gTab, setGTab: (v: any) => this.setState({ gTab: v }), gQuery: s.gQuery, setGQuery: (e: any) => this.setState({ gQuery: e.target.value }), gList,
            blockDestination: () => gSelItem.id && this.propose('Block ' + gSelItem.ip, [{tool:'response.block_ip',args:{ip:gSelItem.ip,direction:'out'}}]),
            markDestination: () => gSelItem.id && this.propose('Mark ' + gSelItem.ip + ' as known', [{tool:'destinations.set_verdict',args:{ip:gSelItem.ip,verdict:'ok'}}]),
            gViews: ['Map', '3D globe'], gView: s.gView, setGView: (v: any) => this.setState({ gView: v }), gSelItem,
            gHint: s.gView === 'Map' ? 'Scroll to zoom · drag to pan · click a dot' : 'Drag to rotate · scroll to zoom · click a dot', gCursor: 'grab',
            gRef: (el: any) => { if (el && !el.__w) {
                el.__w = 1;
                el.addEventListener('wheel', (ev: any) => { ev.preventDefault(); this.gkT = Math.max(0.7, Math.min(6, this.gkT * Math.exp(-ev.deltaY * 0.0015))); }, { passive: false });
            } this.gCanvas = el; cancelAnimationFrame(this.gRaf); if (el) {
                const loop = (t: any) => { this.drawGlobe(t); this.gRaf = requestAnimationFrame(loop); };
                this.gRaf = requestAnimationFrame(loop);
            } },
            gDown: (e: React.PointerEvent<HTMLCanvasElement>) => { e.currentTarget.setPointerCapture(e.pointerId); this.drag = { x: e.clientX, y: e.clientY, moved: false }; },
            gMove: (e: any) => { if (!this.drag)
                return; const dx = e.clientX - this.drag.x, dy = e.clientY - this.drag.y; if (Math.abs(dx) + Math.abs(dy) > 3)
                this.drag.moved = true; if (this.state.gView === 'Map') {
                this.gpanT = [this.gpanT[0] + dx, this.gpanT[1] + dy];
                this.gpan = this.gpanT.slice();
            }
            else {
                this.rot[0] += dx * 0.35 / this.gk;
                this.rot[1] = Math.max(-60, Math.min(60, this.rot[1] - dy * 0.35 / this.gk));
            } this.drag.x = e.clientX; this.drag.y = e.clientY; },
            gZin: () => { this.gkT = Math.min(6, this.gkT * 1.35); }, gZout: () => { this.gkT = Math.max(0.7, this.gkT / 1.35); }, gReset: () => { this.gkT = 1; this.gpanT = [0, 0]; this.rot = [-30, -15]; },
            gUp: (e: any) => { const d = this.drag; this.drag = null; if (e.type === 'pointercancel' || (d && d.moved))
                return; const r = e.currentTarget.getBoundingClientRect(); const x = e.clientX - r.left, y = e.clientY - r.top; let best = null, bd = 14; (this.hits || []).forEach((h: any) => { const dd = Math.hypot(h[1] - x, h[2] - y); if (dd < bd) {
                bd = dd;
                best = h[0];
            } }); if (best)
                this.setState({ gSel: best }); },
            tNodes, tEdges, tNotes, tSelItem, askAboutSel: () => this.ask('Explain this observed process: ' + tn.name),
            cNodes, cEdges, cDots, coreRate,
            lanes, laneSel,
            tb: tb || { title: '', desc: '', q: '', setQ: () => { }, tabs: [], tab: '', setTab: () => { }, chipLabel: '', chips: [], cols: '1fr', head: [], rows: [], foot: '', empty: false, verified: false },
            plans, planSel: pSel, planSteps, planActive, planInactive: !planActive, planBusy: s.planBusy,
            runLabel: s.planBusy ? 'Running…' : 'Run next step', planFoot: (pSel.steps?.length ?? 0) + ' steps · profile ' + (pSel.profile ?? '—'),
            runStep: () => this.confirmStep(pSel), pausePlan: () => this.unavailable('This Agent does not support pausing a plan.'),
            cancelPlan: () => this.planOperation('actions.cancel', pSel),
            cap, themeLabel: s.theme === 'dark' ? 'Dark' : 'Light', themeMask: IC(s.theme === 'dark' ? 'moon' : 'sun'), toggleTheme: () => this.setTheme(s.theme === 'dark' ? 'light' : 'dark'),
            modeX: pro ? 'translateX(52px)' : 'none', simpleColor: pro ? 'var(--text-secondary)' : 'var(--white)', proColor: pro ? 'var(--white)' : 'var(--text-secondary)',
            setSimple: () => this.setState({ mode: 'Simple' }), setPro: () => this.setState({ mode: 'Pro' }),
            demoLabel: cap.label, demos, demoOpenAttr: s.demoOpen ? '' : null, toggleDemo: () => this.setState((st: any) => ({ demoOpen: !st.demoOpen, machineOpen: false })),
            askW: s.askWide ? 640 : 400, askO: s.askOpen ? 1 : 0, askT: s.askOpen ? 'scale(1)' : 'scale(0.96) translateY(-4px)', askPE: s.askOpen ? 'auto' : 'none',
            askIsNeeds: s.askTab === 'needs', askIsAsst: s.askTab === 'assistant',
            askNeedsColor: s.askTab === 'needs' ? 'var(--text-primary)' : 'var(--text-tertiary)', askAsstColor: s.askTab === 'assistant' ? 'var(--text-primary)' : 'var(--text-tertiary)',
            askNeedsLine: s.askTab === 'needs' ? 'inset 0 -2px 0 var(--gray-12)' : 'none', askAsstLine: s.askTab === 'assistant' ? 'inset 0 -2px 0 var(--gray-12)' : 'none',
            askTabNeeds: () => this.setState({ askTab: 'needs' }), askTabAsst: () => this.setState({ askTab: 'assistant' }),
            toggleWide: () => this.setState({ askWide: !s.askWide }), closeAsk: () => this.setState({ askOpen: false }),
            noMsgs: s.msgs.length === 0, msgs, suggestions: (SUGG[scr] || SUGG.home).map((t: any, i: any) => ({ text: t, delay: (i * 40) + 'ms', ask: () => this.ask(t) })),
            chatRef: (el: any) => { this.chatEl = el; },
            askInput: s.askInput,
            setAskInput: (e: any) => { const v = e.target.value; const m = v.match(/(?:^|\s)@([\w.-]*)$/); this.setState({ askInput: v, mention: m ? m[1].toLowerCase() : null }); },
            askKey: (e: any) => {
                if (s.mention != null && this.mentionItems.length) {
                    if (e.key === 'Enter' || e.key === 'Tab') {
                        e.preventDefault();
                        this.mentionItems[0].pick(undefined);
                        return;
                    }
                    if (e.key === 'Escape') {
                        e.stopPropagation();
                        this.setState({ mention: null });
                        return;
                    }
                }
                if (e.key === 'Enter')
                    this.ask(s.askInput);
            },
            sendAsk: () => this.ask(s.askInput),
            askInRef: (el: any) => { this.askIn = el; },
            atBtn: () => { this.setState((st: any) => ({ askInput: st.askInput + (st.askInput && !/\s$/.test(st.askInput) ? ' @' : '@'), mention: '' })); setTimeout(() => this.askIn && this.askIn.focus(), 0); },
            ctxChips, ctxOptions, ctxNone: ctxOptions.length === 0, ctxMenuOpenAttr: s.ctxMenu ? '' : null, toggleCtxMenu: () => this.setState((st: any) => ({ ctxMenu: !st.ctxMenu })),
            mentionOpen: mentionItems.length > 0, mentionItems,
            tv: this.vpApi('tree', Math.max(820, ...TREE.map(n => n.col * 150 + 230)), Math.max(470, TREE.length * 40 + 70)), cv: this.vpApi('core', 1070, 470), vpCursor: s.vpGrab ? 'grabbing' : 'grab',
            vpDown: (e: any) => { if (e.button !== 0 || e.target.closest('[data-novp]'))
                return; const el = e.currentTarget, port = e.target.closest('[data-port]'), node = e.target.closest('[data-node]'); this.vpD = { vp: el.dataset.vp, conn: port ? port.dataset.port : null, node: node ? node.dataset.node : null, x: e.clientX, y: e.clientY, moved: false }; try {
                el.setPointerCapture(e.pointerId);
            }
            catch (er) { } this.setState({ vpGrab: !port, vpAnim: false, connFrom: port ? port.dataset.port : null, connPt: null }); },
            vpMove: (e: any) => {
                const d = this.vpD;
                if (!d)
                    return;
                if (d.conn) {
                    const el = this.vpEl[d.vp], r = el.getBoundingClientRect(), v = this.state.view[d.vp as keyof AppState["view"]];
                    d.moved = true;
                    this.setState({ connPt: { x: (e.clientX - r.left - v.x) / v.k, y: (e.clientY - r.top - v.y) / v.k } });
                    return;
                }
                const dx = e.clientX - d.x, dy = e.clientY - d.y;
                if (!d.moved && Math.abs(dx) + Math.abs(dy) < 3)
                    return;
                d.moved = true;
                d.x = e.clientX;
                d.y = e.clientY;
                this.setState((st: any): any => { const v = st.view[d.vp]; if (d.node) {
                    const key = d.vp + ':' + d.node, cur = st.pos[key] || this.defPos(d.vp, d.node);
                    return { pos: { ...st.pos, [key]: { x: cur.x + dx / v.k, y: cur.y + dy / v.k } } };
                } return { view: { ...st.view, [d.vp]: { ...v, x: v.x + dx, y: v.y + dy } } }; });
            },
            vpUp: () => {
                const d = this.vpD;
                this.vpD = null;
                if (!d)
                    return;
                this.setState({ vpGrab: false });
                if (d.conn) {
                    const pt = this.state.connPt;
                    this.setState({ connFrom: null, connPt: null });
                    if (!pt)
                        return;
                    const tgt = this.state.cvNodes.map((n: any) => ({ id: n.id, p: this.state.pos['canvas:' + n.id] || n })).find((n: any) => pt.x >= n.p.x - 8 && pt.x <= n.p.x + 168 && pt.y >= n.p.y - 8 && pt.y <= n.p.y + 58);
                    if (tgt && tgt.id !== d.conn && !this.state.cvEdges.some((e: any) => e[0] === d.conn && e[1] === tgt.id)) {
                        this.setState((st: any) => ({ cvEdges: st.cvEdges.concat([[d.conn, tgt.id]]) }));
                        this.toastType('success', 'Connected ' + d.conn + ' → ' + tgt.id, { description: 'Local layout only.' });
                    }
                    return;
                }
                if (!d.moved && d.node && d.vp === 'tree')
                    this.setState({ tSel: d.node });
                if (!d.moved && d.node && d.vp === 'canvas')
                    this.setState({ cvSel: d.node });
            },
            goAudit: (e: any) => { e.preventDefault(); this.setState({ askOpen: false }); this.go('audit'); },
            palOpenAttr: s.palOpen ? '' : null, palBackdrop: (e: any) => { if (e.target === e.currentTarget)
                this.setState({ palOpen: false }); },
            palRef: (el: any) => { this.palInput = el; }, pq: s.pq, setPq: (e: any) => this.setState({ pq: e.target.value, pIdx: 0 }), palItems, palEmpty: palF.length === 0,
            palKey: (e: any) => {
                if (e.key === 'ArrowDown') {
                    e.preventDefault();
                    e.stopPropagation();
                    this.setState({ pIdx: Math.min(this.palF.length - 1, this.pIdxC + 1) });
                }
                else if (e.key === 'ArrowUp') {
                    e.preventDefault();
                    e.stopPropagation();
                    this.setState({ pIdx: Math.max(0, this.pIdxC - 1) });
                }
                else if (e.key === 'Enter') {
                    const it = this.palF[this.pIdxC];
                    it && it.run();
                }
                else
                    e.stopPropagation();
            },
            showPicker: false, dirNames: DIRS, dir: s.dir, setDir: (i: any) => this.setState({ dir: i }),
            replay: () => { this.setState({ hide: true }); requestAnimationFrame(() => requestAnimationFrame(() => { this.setState({ hide: false }); if (this.state.screen === 'home')
                this.countUp(); })); },
        };
    }
    resourceNotice(): string {
        const snap: Snapshot = this.state.snapshot;
        const keys: Record<string, string[]> = { home: ['alerts','events'], globe: ['destinations','rollups'], tree: ['tree'], river: ['events'], events: ['events'], rules: ['rules'], audit: ['audit'], plans: ['plans'], review: ['alerts'] };
        return (keys[this.state.screen] ?? []).map(k => { const r = snap[k as keyof Snapshot] as any; return r?.state === 'loading' ? 'Loading ' + k + '…' : r?.state === 'error' || r?.state === 'unavailable' ? k + ': ' + r.error + (r.updated ? ' · showing last snapshot' : '') : ''; }).filter(Boolean).join(' · ');
    }
    vpApi(vp: keyof AppState["view"], W: number, H: number) {
        const s = this.state, v = s.view[vp];
        return { tf: 'translate(' + v.x + 'px,' + v.y + 'px) scale(' + v.k + ')', pct: Math.round(v.k * 100) + '%', trans: s.vpAnim ? 'transform 340ms var(--ease-out)' : 'none', ref: this.vpRef(vp, W, H),
            zin: () => this.zoomBtn(vp, 1.2), zout: () => this.zoomBtn(vp, 1 / 1.2),
            reset: () => { this.setState((st: any) => { const p: any = { ...st.pos }; Object.keys(p).forEach((k: any) => { if (k.indexOf(vp + ':') === 0)
                delete p[k]; }); return { pos: p }; }); this.fit(vp, W, H, true); } };
    }
    fmt(ms: any) { const d = ms === 1 ? new Date(2026, 9, 9, 20, 5, 46) : new Date(ms); return [d.getHours(), d.getMinutes(), d.getSeconds()].map((n: any) => String(n).padStart(2, '0')).join(':'); }
}
