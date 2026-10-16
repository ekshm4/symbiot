import React from 'react';
import * as D3 from 'd3';
import * as TopoJSON from 'topojson-client';
import * as DS from './vendor/design-system';
import { renderView } from './View';
import { windowControl } from './desktop';
import type { AppProps, AppState } from './types';
import { IC, TONE, ST, STL, DIRS, SCREENS, NAV, HOME, CORE, LANES, EV_TYPE_ICON, EV_TABS, ACTOR, AUD_TABS, SUGG, ANSWERS, FALLBACK, SUBS, CTX, TREE_DEF, SITES, POLS, MROWS, LEV, SUGS, MODELS, TBLOCKS, CPS, CAN, ADDABLE, ADD_SPOTS, STRIP } from './data';
// This machine's own data, in the same shapes the fixtures had. Every
// table below is the Agent's answer, empty included: a fixture left in
// place as a stand-in would render demo traffic as if it were yours.
import { LIVE, onLiveChange } from '../live/tables';
import './styles/pseudo.css';
import SettingsPanel from './settings/SettingsPanel';
import { loadSettings, saveSettings, type Settings } from './settings/config';
import { complete, assistantLabel, type ChatMessage } from './settings/connection';
const d3: any = D3;
const topojson: any = TopoJSON;
export default class App extends React.Component<AppProps, AppState> {
    [key: string]: any;
    private readonly motionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');
    private aiRequest = 0;
    private aiAbort?: AbortController;
    state: AppState = this.initState();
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
            settings, aiBusy: false,
            screen: s.screen || 'home', theme: p.theme || settings.appearance.theme, mode: p.mode || settings.appearance.mode,
            dir: settings.appearance.direction, demo: p.demoState || settings.capture.startup,
            side: settings.appearance.sidebar, machineOpen: false, machine: 'laptop', demoOpen: false,
            askOpen: false, askTab: 'assistant', askWide: false, msgs: [], askInput: '',
            palOpen: false, pq: '', pIdx: 0, now: Date.now(), cp: 1,
            needs: ['sysupd', 'sofia', 'mic', 'ashburn'], leaving: [],
            gTab: 'Endpoints', gView: 'Map', gQuery: '', gSel: 'moscow', tSel: 'sysupd', lane: 'net',
            fresh: null, evTab: 'all', evV: [], evQ: '',
            ruleOn: { 'R-001': true, 'R-002': true, 'R-003': true, 'R-102': true, 'R-104': true }, ruleTab: 'all', ruleSrc: [], ruleQ: '',
            audTab: 'all', audActors: [], audQ: '',
            planSel: 'docker', dockerDone: 2, planBusy: false, planCancelled: false, hide: false,
            view: { tree: { x: 0, y: 0, k: 1 }, core: { x: 0, y: 0, k: 1 }, canvas: { x: 0, y: 0, k: 1 } },
            insQ: '', insTab: 'all', insSel: 's3', tlsOn: false, polOn: { 0: true, 1: true, 2: true }, polSel: 0,
            modSel: 'config', modOn: { config: true, vuln: true, secret: true, deps: true, fim: true, threat: true }, fixed: {},
            labels: {}, revQ: '', activeModel: 'v3', blocks: [], termQ: '', cpSel: 'cp4', restored: 'cp4',
            cvNodes: [['system', 40, 40], ['chrome', 40, 170], ['shell', 40, 300], ['myapp', 340, 120], ['video', 330, 300], ['audio', 620, 160]].map((a: any) => ({ id: a[0], x: a[1], y: a[2] })),
            cvEdges: [['system', 'myapp'], ['chrome', 'myapp'], ['shell', 'myapp', 'idle'], ['myapp', 'video'], ['myapp', 'audio']], cvSel: null, connFrom: null, connPt: null, stripOpen: false,
            alertId: 'sysupd', confirm: null, pos: {}, vpAnim: false, vpGrab: false, hDot: null,
            sortDir: { events: 'desc', audit: 'desc' }, ctx: ['screen', 'machine'], ctxMenu: false, mention: null,
        };
    }
    componentDidMount() {
        this.tick = setInterval(() => this.setState({ now: Date.now() }), 1000);
        // Re-render when the Agent answers. The tables are module state, so
        // this is the one subscription that keeps every screen current.
        this.offLive = onLiveChange(() => this.setState({ now: Date.now() }));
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
    componentWillUnmount() { this.aiAbort?.abort(); this.aiRequest++; clearInterval(this.tick); this.offLive?.(); clearInterval(this.typer); clearTimeout(this.vpT); document.removeEventListener('keydown', this.onKey); document.removeEventListener('pointerdown', this.onDown); cancelAnimationFrame(this.gRaf); cancelAnimationFrame(this.cuRaf); }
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
        if (pp.demoState !== p.demoState && p.demoState)
            this.setState({ demo: p.demoState });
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
    pushEvent() {
        // The prototype invented an event every tick from a table of four.
        // Events now arrive from the Agent's own push channel and land in
        // `LIVE.events`; a synthetic one here would be traffic this machine
        // never had, in the view people check to see what it did.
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
        this.cancelConnectedAsk();
        const id = crypto.randomUUID(), requestId = ++this.aiRequest;
        const controller = new AbortController(); this.aiAbort = controller;
        const settings = this.state.settings;
        const history: ChatMessage[] = this.state.msgs.filter((m: any) => !m.typing && !m.error && m.text).map((m: any) => ({ role: m.role === 'user' ? 'user' : 'assistant', content: m.text }));
        history.push({ role: 'user', content: question });
        this.setState((s: AppState) => ({ aiBusy: true, askOpen: true, askTab: 'assistant', askInput: '', mention: null, msgs: [...s.msgs, { role: 'user', text: question }, { id, role: 'ai', text: '', typing: true }] }));
        try {
            const answer = await complete(settings, history, (SCREENS[this.state.screen] || 'Alert detail') + '; ' + (this.ctxLabels || []).join(', '), controller.signal);
            if (requestId !== this.aiRequest) return;
            this.setState((s: AppState) => ({ aiBusy: false, msgs: s.msgs.map((m: any) => m.id === id ? { ...m, typing: false, text: answer } : m) }));
        } catch (error) {
            if (requestId !== this.aiRequest) return;
            this.setState((s: AppState) => ({ aiBusy: false, msgs: s.msgs.map((m: any) => m.id === id ? { ...m, typing: false, error: true, text: 'Could not get a model response. ' + String(error instanceof Error ? error.message : error) } : m) }));
        }
    }
    setTheme(theme: any) {
        if (document.startViewTransition && !this.motionQuery.matches)
            document.startViewTransition(() => new Promise((r: any) => this.setState({ theme }, r)));
        else
            this.setState({ theme });
    }
    resolveNeed(id: any, msg: any) {
        this.setState((s: any) => ({ leaving: s.leaving.concat(id) }));
        setTimeout(() => this.setState((s: any) => ({ needs: s.needs.filter((n: any) => n !== id), leaving: s.leaving.filter((n: any) => n !== id) })), 230);
        this.toastType('success', msg, { action: { label: 'Undo', onClick: () => this.setState((s: any) => ({ needs: s.needs.includes(id) ? s.needs : s.needs.concat(id) })) } });
    }
    ask(text: string, preset?: string) {
        if (!text || !text.trim())
            return;
        const q = text.trim();
        if (this.state.settings.assistant.enabled) { void this.connectedAsk(q); return; }
        this.setState((s: any) => ({ askOpen: true, askTab: 'assistant', askInput: '', mention: null, msgs: s.msgs.concat({ role: 'user', text: q }, { role: 'ai', text: '', typing: true }) }));
        const full = preset || ANSWERS[q];
        const type = (ans: any) => {
            let i = 0;
            clearInterval(this.typer);
            this.typer = setInterval(() => {
                i += 3;
                this.setState((s: any) => { const m = s.msgs.slice(); const last = m[m.length - 1]; m[m.length - 1] = { ...last, text: ans.slice(0, i), typing: i < ans.length }; return { msgs: m }; });
                if (i >= ans.length)
                    clearInterval(this.typer);
            }, 16);
        };
        if (full)
            return setTimeout(() => type(full), 350);
        const sc = SCREENS[this.state.screen] || 'Alert detail';
        // The prototype's `window.claude` host is gone: this build has no such
        // host, and the hard-coded facts in that prompt described the demo
        // fixtures rather than this machine. A real model is configured in
        // Settings and answered by `connectedAsk`; with none, say so instead
        // of typing out a canned reply as if something had thought about it.
        setTimeout(() => type(FALLBACK(sc)), 350);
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
    defPos(vp: any, id: any) { if (vp === 'canvas') {
        const n = this.state.cvNodes.find((x: any) => x.id === id) || { x: 0, y: 0 };
        return { x: n.x, y: n.y };
    } if (vp === 'tree')
        return TREE_DEF(LIVE.tree.find((n: any) => n.id === id)); const c = CORE.find((n: any) => n.id === id); return { x: c.x, y: c.y }; }
    drawGlobe(t: any) {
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
        LIVE.ep.forEach((e: any, i: any) => {
            const ll: any = [e.lon, e.lat];
            const sel = this.state.gSel === e.id;
            const tone = col(e.status === 'flagged' ? '--error-text' : e.status === 'watch' ? '--warning-text' : '--gray-9');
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
        if (vis(HOME)) {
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
            ctx.fillText('Kigali · this machine', p[0] + 10, p[1] + 18);
        }
    }
    renderVals(): Record<string, any> {
        const s = this.state, pro = s.mode === 'Pro', scr = s.screen;
        const needsData: any = {
            sysupd: { tag: 'Flagged', t: 'error', title: '.sysupd is sending to Moscow', detail: 'unsigned · child of cron · outbound :4444 → 185.220.101.4', cta: 'Block', q: 'Why is Moscow flagged?', done: 'Blocked .sysupd outbound — logged to audit' },
            sofia: { tag: 'Flagged', t: 'error', title: 'node is talking to a raw IP in Sofia', detail: '91.207.4.18:4242 · block plan failed on step 2', cta: 'Open plan', q: 'Why did the block step fail?' },
            mic: { tag: 'Watch', t: 'warning', title: 'python3 rec.py is holding the mic', detail: '6 min · no call app running · pid 4412', cta: 'Stop', q: "What's holding the mic?", done: 'Mic released by python3 rec.py' },
            ashburn: { tag: 'Watch', t: 'warning', title: 'python3 is calling an EC2 host in Ashburn', detail: 'ec2-54-85-22-141 · 2 connections · HTTPS', cta: 'Mark known', q: 'Is Ashburn safe?', done: 'Ashburn marked as known' },
        };
        const needs = s.needs.map((id: any) => {
            const n = needsData[id];
            const lv = s.leaving.includes(id);
            return { ...n, c: TONE[n.t], op: lv ? 0 : 1, tf: lv ? 'translateX(8px)' : 'none',
                explain: () => this.ask(n.q), open: () => this.setState({ screen: 'alert', alertId: id, askOpen: false, msgs: [] }),
                act: () => id === 'sofia' ? this.setState({ screen: 'plans', planSel: 'block' }) : this.resolveNeed(id, n.done) };
        });
        const actNow = s.needs.filter((n: any) => needsData[n].t === 'error').length, watch = s.needs.length - actNow;
        const needCount = s.needs.length;
        // nav
        let y = 0, hlY = 0;
        const navItems: any = [];
        NAV.forEach((n: any) => {
            if (n.h) {
                navItems.push({ isHead: true, isItem: false, headLabel: s.side ? n.h : '' });
                y += 30;
                return;
            }
            const active = scr === n.id;
            if (active)
                hlY = y;
            const badge = n.id === 'home' ? needCount : n.id === 'globe' ? 2 : n.id === 'plans' ? (LIVE.plans[0].status === 'Awaiting you' && !s.planCancelled && s.dockerDone < 4 ? 1 : 0) : n.id === 'review' ? Object.keys(SUGS).filter((k: any) => !s.labels[k]).length : n.id === 'modules' ? 1 : 0;
            navItems.push({ isHead: false, isItem: true, label: SCREENS[n.id], mask: IC(n.icon), go: () => this.go(n.id), weight: active ? 500 : 400, iconOp: active ? 1 : 0.6,
                showLabel: s.side, hasBadge: s.side && badge > 0, badge, c: TONE[n.id === 'home' || n.id === 'globe' ? 'error' : 'warning'] });
            y += 34;
        });
        // home cards
        const cp = s.cp;
        const sp = (arr: any) => { const mx = Math.max(...arr), mn = Math.min(...arr); return arr.map((v: any, i: any) => (i ? 'L' : 'M') + (i * 120 / (arr.length - 1)).toFixed(1) + ' ' + (32 - (v - mn) / ((mx - mn) || 1) * 28).toFixed(1)).join(' '); };
        const evCount = 1285 + (s.events.length - LIVE.events.length);
        const homeCards = [
            { label: 'Events today', mask: IC('activity'), val: Math.round(evCount * cp).toLocaleString(), numColor: 'var(--text-primary)', spark: sp([9, 8, 8.5, 7, 7.4, 6, 6.6, 5.8, 6.2, 5.4, 5.9, 5]), sparkColor: 'var(--gray-9)', c: TONE.success, chip: '+8% vs yesterday', note: 'captured · redacted first', pro: 'p95 4ms · 0 dropped', go: () => this.go('events') },
            { label: 'Need you', mask: IC('bell'), val: String(Math.round(needCount * cp)), numColor: needCount ? 'var(--error-text)' : 'var(--text-primary)', spark: sp([2, 3, 2.5, 2, 2.6, 3.5, 3, 4, 4.4, 4.2, 5, 5.6]), sparkColor: 'var(--error-text)', c: actNow ? TONE.error : TONE.neutral, chip: actNow + ' act now', note: watch + ' watch', pro: 'oldest open 6 min', go: () => this.setState({ askOpen: true, askTab: 'needs' }) },
            { label: 'Anomalies · last 60 min', mask: IC('radar'), val: String(Math.round(3 * cp)), numColor: 'var(--warning-text)', spark: sp([3, 2.6, 2.8, 2.4, 2.2, 2.6, 3, 2.7, 3.2, 3.6, 4.4, 5.2]), sparkColor: 'var(--warning-text)', c: TONE.warning, chip: '+2 vs prior hour', note: 'isolation forest v3', pro: '58 windows scored · threshold 0.62', go: () => this.go('core') },
            { label: 'Sent off this machine', mask: IC('lock'), val: '0 B', numColor: 'var(--success-text)', spark: 'M0 30 L120 30', sparkColor: 'var(--success-text)', c: TONE.success, chip: '127.0.0.1 only', note: '1 remote call blocked', pro: 'egress guard on · 0 exceptions', go: () => this.go('audit') },
        ].map((k: any, i: any) => ({ ...k, delay: (60 + i * 50) + 'ms' }));
        // globe
        const gq = s.gQuery.toLowerCase();
        let gList;
        if (s.gTab === 'Endpoints') {
            gList = LIVE.ep.filter((e: any) => !gq || (e.city + e.proc + e.ip + e.host).toLowerCase().includes(gq)).map((e: any) => ({ id: e.id, badge: e.cc, title: e.city, sub: e.host + ' · ' + e.proc, meta: e.conns + ' connection' + (e.conns > 1 ? 's' : ''), tag: STL[e.status], c: TONE[ST[e.status]] }));
        }
        else {
            const g: any = {};
            LIVE.ep.forEach((e: any) => { (g[e.proc] = g[e.proc] || []).push(e); });
            gList = Object.keys(g).filter((k: any) => !gq || k.toLowerCase().includes(gq)).map((k: any) => { const es = g[k]; const st = es.some((e: any) => e.status === 'flagged') ? 'flagged' : es.some((e: any) => e.status === 'watch') ? 'watch' : 'ok'; return { id: es[0].id, badge: String(es.length), title: k, sub: es.map((e: any) => e.city).join(' · '), meta: 'pid ' + es[0].pid, tag: STL[st], c: TONE[ST[st]] }; });
        }
        gList = gList.map((g: any, i: any) => {
            const sel = g.id === s.gSel;
            return { ...g, delay: (i * 30) + 'ms', bg: sel ? 'var(--sym-panel)' : 'transparent', ring: sel ? 'var(--shadow-sm)' : 'none', pick: () => this.setState({ gSel: g.id }),
                explain: (e: any) => { e.stopPropagation(); const ep = LIVE.ep.find((x: any) => x.id === g.id); this.setState({ gSel: g.id }); this.ask(s.gTab !== 'Endpoints' ? 'What is ' + g.title + ' connecting to?' : 'Explain the connection to ' + (ep ? ep.city : g.title)); } };
        });
        const ge = LIVE.ep.find((e: any) => e.id === s.gSel) || LIVE.ep[0];
        const gSelItem: any = { ...ge, tag: STL[ge.status], c: TONE[ST[ge.status]] };
        // tree
        const tPos = (n: any) => { const o = s.pos['tree:' + n.id] || TREE_DEF(n); return { x: o.x, y: o.y, w: n.col === 2 ? 210 : 170 }; };
        const tNodes = LIVE.tree.map((n: any, i: any) => {
            const p = tPos(n);
            const sel = s.tSel === n.id;
            const tn = n.status === 'ok' ? null : TONE[ST[n.status]];
            return { ...n, ...p, delay: (i * 35) + 'ms', bg: tn ? tn.bg : 'var(--gray-2)', ring: sel ? '0 0 0 1.5px var(--gray-12)' : '0 0 0 1px ' + (tn ? tn.ring : 'var(--black-a8)'), dot: tn ? tn.fg : n.signed ? 'var(--sym-brand)' : 'var(--gray-8)', pick: () => this.setState({ tSel: n.id }) };
        });
        const tEdges = LIVE.tree.filter((n: any) => n.parent).map((n: any, i: any) => { const par = LIVE.tree.find((x: any) => x.id === n.parent); const a = tPos(par), b = tPos(n); return { d: 'M' + (a.x + 14) + ' ' + (a.y + 28) + ' V' + (b.y + 14) + ' H' + b.x, color: n.status === 'ok' ? 'var(--gray-6)' : TONE[ST[n.status]].fg, delay: (100 + i * 35) + 'ms' }; });
        const tNotes = tNodes.filter((n: any) => n.note).map((n: any) => ({ note: n.note, nx: n.x + n.w + 10, ny: n.y + 6, c: TONE[ST[n.status]] }));
        const tn = LIVE.tree.find((n: any) => n.id === s.tSel) || LIVE.tree[0];
        const tSelItem: any = { ...tn, tag: tn.status === 'ok' ? 'OK' : STL[tn.status], c: TONE[ST[tn.status]], parentName: (tn.parent ? LIVE.tree.find((x: any) => x.id === tn.parent) : null)?.name || '—', signedText: tn.signed ? 'Yes' : 'No — unsigned binary', hasNote: !!tn.note };
        // core
        const cNodes = CORE.map((n: any) => { const tt = n.tone ? TONE[n.tone] : null; const o = s.pos['core:' + n.id]; return { ...n, x: o ? o.x : n.x, y: o ? o.y : n.y, delay: (n.i * 40) + 'ms', bg: tt ? tt.bg : 'var(--gray-2)', ring: tt ? tt.ring : 'var(--black-a8)', fg: tt ? tt.fg : 'var(--text-primary)' }; });
        const cn = (id: any) => cNodes.find((n: any) => n.id === id);
        const curve = (x1: any, y1: any, x2: any, y2: any) => 'M' + x1 + ' ' + y1 + ' C' + (x1 + (x2 - x1) / 2) + ' ' + y1 + ' ' + (x1 + (x2 - x1) / 2) + ' ' + y2 + ' ' + x2 + ' ' + y2;
        const red = cn('red'), sql = cn('sql'), feat = cn('feat'), anom = cn('anom'), iso = cn('iso');
        const cDots: any = [], dotEdges: any = [];
        Object.keys(SUBS).forEach((id: any) => {
            const n = cn(id), subs = SUBS[id];
            subs.forEach((sb: any, j: any) => {
                const cx = n.x - 46, cy = n.y + 21 + (j - (subs.length - 1) / 2) * 14, key = id + ':' + sb[0], on = s.hDot === key;
                cDots.push({ x: cx - 7, y: cy - 7, name: sb[0], color: sb[1] ? TONE[sb[1]].fg : id === 'cam' ? 'var(--gray-7)' : 'var(--sym-brand)', scale: on ? 'scale(1.5)' : 'none', op: on ? 1 : 0, tf: on ? 'none' : 'translateX(4px)',
                    enter: () => this.setState({ hDot: key }), leave: () => this.setState((st: any) => (st.hDot === key ? { hDot: null } : null)) });
                dotEdges.push({ d: curve(cx + 4, cy, n.x, n.y + 21), color: 'var(--gray-6)', dur: '0s' });
            });
        });
        const cEdges = ['net', 'cam', 'mic', 'cmd', 'agent', 'audit'].map((id: any) => { const n = cn(id); return { d: curve(n.x + 140, n.y + 21, red.x, red.y + 21), color: n.tone ? TONE[n.tone].fg : id === 'cam' ? 'var(--gray-5)' : 'var(--gray-8)', dur: id === 'cam' ? '0s' : '1.1s' }; })
            .concat([
            { d: curve(red.x + 140, red.y + 21, 516, 235), color: 'var(--gray-8)', dur: '0.8s' },
            { d: curve(644, 235, sql.x, sql.y + 21), color: 'var(--gray-8)', dur: '0.9s' },
            { d: curve(644, 235, anom.x, anom.y + 21), color: 'var(--error-text)', dur: '0.9s' },
            { d: curve(sql.x + 140, sql.y + 21, feat.x, feat.y + 21), color: 'var(--gray-8)', dur: '1.2s' },
            { d: curve(anom.x + 140, anom.y + 21, iso.x, iso.y + 21), color: 'var(--error-text)', dur: '1.2s' },
        ]).concat(dotEdges);
        // river
        this.rcache = this.rcache || {};
        const lanes = LANES.map((l: any) => {
            if (!this.rcache[l.id]) {
                const dur = 9;
                const kids: any = [];
                for (let i = 0; i < l.n; i++) {
                    const flag = l.id === 'net' && i === 3;
                    kids.push(React.createElement('span', { key: i, style: { position: 'absolute', left: 0, top: 'calc(50% - 3px)', width: flag ? 7 : 6, height: flag ? 7 : 6, borderRadius: 999, background: flag ? 'var(--error-text)' : l.id === 'mic' ? 'var(--warning-text)' : 'var(--gray-9)', animation: 'symFlow ' + (dur + (i % 3)) + 's linear infinite', animationDelay: (-(i * (dur / l.n)) - (i % 2) * 0.7) + 's' } }));
                }
                this.rcache[l.id] = React.createElement(React.Fragment, null, kids);
            }
            return { ...l, rateText: l.rate ? l.rate + '/min' : 'off', particles: this.rcache[l.id], bg: s.lane === l.id ? 'var(--gray-2)' : 'transparent', pins: l.pins.map((p: any) => ({ ...p, c: TONE[p.t] })), pick: () => this.setState({ lane: l.id }) };
        });
        const laneSel = lanes.find((l: any) => l.id === s.lane) || lanes[0];
        // tables
        const chip = (key: any, label: any, icon: any, on: any, toggle: any) => ({ label, mask: IC(icon), toggle, bg: on ? 'var(--gray-12)' : 'var(--sym-panel)', fg: on ? 'var(--white)' : 'var(--text-primary)', ring: on ? 'var(--gray-12)' : 'var(--black-a8)' });
        const tog = (arr: any, v: any) => arr.includes(v) ? arr.filter((x: any) => x !== v) : arr.concat(v);
        const txt = (text: any, o?: any) => ({ isText: true, text, font: 'var(--font-sans)', size: '13px', color: 'var(--text-primary)', ...o });
        const mono = (text: any, o?: any) => txt(text, { font: 'var(--font-mono)', size: '12px', ...o });
        let tb: any = null;
        if (scr === 'events') {
            const q = s.evQ.toLowerCase();
            const base = s.events.filter((e: any) => (!q || (e.prog + e.what + e.type).toLowerCase().includes(q)) && (!s.evV.length || s.evV.includes(e.verdict)));
            const tabs = EV_TABS.map((t: any) => [t[0], t[1] + '  ' + base.filter((e: any) => !t[2] || t[2].includes(e.type)).length, t[2]]);
            const cur = tabs.find((t: any) => t[0] === s.evTab) || tabs[0];
            const rows = base.filter((e: any) => !cur[2] || cur[2].includes(e.type)).map((e: any) => ({ bg: s.fresh === e.id ? 'var(--info-bg)' : 'transparent', cells: [
                    mono(e.time, { color: 'var(--text-secondary)' }), txt(e.type, { hasIcon: true, mask: IC(EV_TYPE_ICON[e.type]) }), mono(pro ? e.prog + ' · ' + e.pid : e.prog), txt(e.what),
                    e.verdict ? { isChip: true, text: e.verdict, c: TONE[e.verdict === 'Flagged' ? 'error' : e.verdict === 'Watch' ? 'warning' : 'info'] } : txt('—', { color: 'var(--text-tertiary)' })
                ] }));
            tb = { title: 'Event stream', desc: 'Everything Symbiot captured, newest first. Secrets are masked before anything is written.', q: s.evQ, setQ: (e: any) => this.setState({ evQ: e.target.value }),
                tabs: tabs.map((t: any) => t[1]), tab: cur[1], setTab: (v: any) => { const f = tabs.find((t: any) => t[1] === v); f && this.setState({ evTab: f[0] }); },
                chipLabel: 'Verdict', chips: [['Flagged', 'circle-alert'], ['Watch', 'triangle-alert'], ['Redacted', 'eye-off']].map((c: any) => chip(c[0], c[0], c[1], s.evV.includes(c[0]), () => this.setState({ evV: tog(s.evV, c[0]) }))),
                cols: '84px 120px ' + (pro ? '190px' : '140px') + ' minmax(0,1fr) 90px', head: ['Time', 'Type', 'Program', 'What happened', 'Verdict'], rows,
                foot: s.demo === 'live' ? 'Live · new events stream in at the top' : 'Showing the last snapshot' };
        }
        else if (scr === 'rules') {
            const q = s.ruleQ.toLowerCase();
            const modes: any = [['all', 'All', null], ['det', 'Detect', 'Detect'], ['res', 'Respond', 'Respond'], ['pre', 'Pre-label', 'Pre-label']];
            const base = LIVE.rules.filter((r: any) => (!q || (r.id + r.name + r.rule).toLowerCase().includes(q)) && (!s.ruleSrc.length || s.ruleSrc.includes(r.src)));
            const tabs = modes.map((m: any) => [m[0], m[1] + '  ' + base.filter((r: any) => !m[2] || r.mode === m[2]).length, m[2]]);
            const cur = tabs.find((t: any) => t[0] === s.ruleTab) || tabs[0];
            const rows = base.filter((r: any) => !cur[2] || r.mode === cur[2]).map((r: any) => {
                const on = s.ruleOn[r.id];
                const cells: any = [mono(r.id, { color: 'var(--text-secondary)' }), txt(r.name, { hasIcon: true, mask: IC(r.src === 'Copilot' ? 'sparkles' : 'shield-check') }), { isChip: true, text: r.mode, c: TONE[r.mode === 'Respond' ? 'warning' : r.mode === 'Detect' ? 'info' : 'neutral'] }, mono(r.rule)];
                if (pro)
                    cells.push(mono(String(r.hits), { color: 'var(--text-secondary)' }));
                cells.push({ isToggle: true, trackBg: on ? 'var(--gray-12)' : 'var(--gray-6)', knob: on ? 'translateX(12px)' : 'none', toggle: () => { this.setState((st: any) => ({ ruleOn: { ...st.ruleOn, [r.id]: !on } })); this.toast((on ? 'Paused ' : 'Enabled ') + r.id + ' · ' + r.name); } });
                return { bg: on ? 'transparent' : 'var(--gray-2)', cells };
            });
            tb = { title: 'Rules', desc: 'Detect, pre-label and respond rules. Respond rules only ever propose a plan.', q: s.ruleQ, setQ: (e: any) => this.setState({ ruleQ: e.target.value }),
                tabs: tabs.map((t: any) => t[1]), tab: cur[1], setTab: (v: any) => { const f = tabs.find((t: any) => t[1] === v); f && this.setState({ ruleTab: f[0] }); },
                chipLabel: 'Source', chips: [['Built-in', 'shield-check'], ['Copilot', 'sparkles']].map((c: any) => chip(c[0], c[0], c[1], s.ruleSrc.includes(c[0]), () => this.setState({ ruleSrc: tog(s.ruleSrc, c[0]) }))),
                cols: '64px 200px 96px minmax(0,1fr) ' + (pro ? '56px ' : '') + '40px', head: ['ID', 'Name', 'Mode', 'Rule'].concat(pro ? ['Hits 24h', 'On'] : ['On']), rows, foot: Object.values(s.ruleOn).filter(Boolean).length + ' of 5 rules active · changes are logged to the audit log' };
        }
        else if (scr === 'audit') {
            const q = s.audQ.toLowerCase();
            const base = LIVE.audit.filter((a: any) => (!q || (a.input + a.kind + a.actor).toLowerCase().includes(q)) && (!s.audActors.length || s.audActors.includes(a.actor)));
            const tabs = AUD_TABS.map((t: any) => [t[0], t[1] + '  ' + base.filter((a: any) => !t[2] || t[2].includes(a.kind)).length, t[2]]);
            const cur = tabs.find((t: any) => t[0] === s.audTab) || tabs[0];
            const rows = base.filter((a: any) => !cur[2] || cur[2].includes(a.kind)).map((a: any) => {
                const kindTone: Record<string, string> = { 'AI call': 'info', 'Remote call': 'error', Blocked: 'error', Denied: 'error', Confirmation: 'neutral', Action: 'neutral' };
                const kt = kindTone[a.kind] || 'neutral';
                const cells: any = [mono(a.time, { color: 'var(--text-secondary)' }), txt(ACTOR[a.actor][1], { hasIcon: true, mask: IC(ACTOR[a.actor][0]) }), { isChip: true, text: a.kind, c: TONE[kt] }, mono(a.input)];
                if (pro)
                    cells.push(mono(a.hash, { color: 'var(--text-tertiary)' }));
                return { bg: 'transparent', cells };
            });
            tb = { title: 'Audit log', verified: true, desc: 'Every action, confirmation and AI call — append-only, each entry hashed with the one before it.', q: s.audQ, setQ: (e: any) => this.setState({ audQ: e.target.value }),
                tabs: tabs.map((t: any) => t[1]), tab: cur[1], setTab: (v: any) => { const f = tabs.find((t: any) => t[1] === v); f && this.setState({ audTab: f[0] }); },
                chipLabel: 'Actor', chips: Object.keys(ACTOR).map((k: any) => chip(k, k, ACTOR[k][0], s.audActors.includes(k), () => this.setState({ audActors: tog(s.audActors, k) }))),
                cols: '84px 210px 120px minmax(0,1fr)' + (pro ? ' 100px' : ''), head: ['Time', 'Actor', 'Kind', 'Input'].concat(pro ? ['Hash'] : []), rows, foot: '1,284 entries · chain verified at 19:57:02' };
        }
        if (scr === 'inspect')
            tb = this.inspectTb(s, pro, txt, mono);
        if (tb) {
            tb.rows = tb.rows.map((r: any) => ({ cursor: 'default', pick: () => { }, ...r }));
            tb.hasDetail = !!tb.hasDetail;
            tb.hasNote = !!tb.hasNote;
            tb.detail = tb.detail || { title: '', sub: '', chip: '', c: TONE.neutral, groups: [], explain: () => { }, cta: '' };
            tb.note = tb.note || { text: '', cta: '', act: () => { }, c: TONE.neutral, mask: 'none' };
            const sk = scr === 'events' || scr === 'audit' ? scr : '', dir = sk ? s.sortDir[sk] : null;
            if (dir === 'asc')
                tb.rows = tb.rows.slice().reverse();
            tb.head = tb.head.map((h: any) => { const so = !!sk && h === 'Time'; return { label: h, sortable: so, plain: !so, arrow: IC(dir === 'asc' ? 'arrow-up' : 'arrow-down'), sort: () => this.setState((st: any) => ({ sortDir: { ...st.sortDir, [sk]: st.sortDir[sk] === 'asc' ? 'desc' : 'asc' } })) }; });
            tb.empty = tb.rows.length === 0;
            tb.verified = !!tb.verified;
        }
        // plans
        const plans = LIVE.plans.map((p: any, i: any) => {
            let st = p.status, tone = p.tone;
            if (p.id === 'docker') {
                if (s.planCancelled) {
                    st = 'Cancelled';
                    tone = 'neutral';
                }
                else if (s.dockerDone >= 4) {
                    st = 'Done';
                    tone = 'success';
                }
            }
            return { ...p, status: st, c: TONE[tone], delay: (i * 50) + 'ms', ring: s.planSel === p.id ? '0 0 0 1.5px var(--gray-12)' : 'var(--sym-shadow)', pick: () => this.setState({ planSel: p.id }) };
        });
        const pSel = plans.find((p: any) => p.id === s.planSel) || plans[0];
        const isDocker = pSel.id === 'docker';
        const done = isDocker ? s.dockerDone : (pSel.done || 0);
        const planSteps = pSel.steps.map((st: any, i: any) => {
            let state = 'Pending', tone = 'none', mask = IC('circle'), spin = 'none';
            const failed = pSel.failed === i;
            if (i < done) {
                state = 'Done';
                tone = 'success';
                mask = IC('check');
            }
            else if (failed) {
                state = 'Failed';
                tone = 'error';
                mask = IC('x');
            }
            else if (isDocker && i === done && !s.planCancelled) {
                if (s.planBusy) {
                    state = 'Running';
                    tone = 'info';
                    mask = IC('loader-circle');
                    spin = 'symSpin 800ms linear infinite';
                }
                else {
                    state = 'Next';
                    tone = 'info';
                    mask = IC('play');
                }
            }
            else if (pSel.status === 'Denied' || (isDocker && s.planCancelled)) {
                state = 'Skipped';
                tone = 'neutral';
                mask = IC('minus');
            }
            const t = TONE[tone];
            return { explain: () => this.ask('Explain this step: ' + st[0] + ' (' + st[1] + ')'), title: st[0], cmd: st[1], hasNote: !!st[2] || failed, note: failed ? pSel.failNote : st[2], noteColor: failed ? 'var(--error-text)' : 'var(--text-secondary)', state, c: tone === 'none' ? TONE.neutral : t, mask, spin,
                dotBg: i < done ? 'var(--gray-12)' : tone === 'none' ? 'var(--sym-panel)' : t.bg, dotFg: i < done ? 'var(--white)' : tone === 'none' ? 'var(--text-tertiary)' : t.fg, dotRing: i < done ? 'var(--gray-12)' : tone === 'none' ? 'var(--black-a8)' : t.ring,
                lineOp: i === pSel.steps.length - 1 ? 0 : 1, fill: i < done ? 'scaleY(1)' : 'scaleY(0)', titleColor: state === 'Pending' || state === 'Skipped' ? 'var(--text-secondary)' : 'var(--text-primary)' };
        });
        const planActive = isDocker && !s.planCancelled && s.dockerDone < 4;
        // palette
        const palAll = Object.keys(SCREENS).map((k: any) => ({ label: SCREENS[k], group: 'View', icon: NAV.find((n: any) => n.id === k)?.icon || 'settings', run: () => this.go(k) })).concat([
            { label: 'Ask the assistant', group: 'Action', icon: 'sparkles', run: () => this.setState({ palOpen: false, askOpen: true, askTab: 'assistant' }) },
            { label: s.theme === 'dark' ? 'Switch to light theme' : 'Switch to dark theme', group: 'Action', icon: s.theme === 'dark' ? 'sun' : 'moon', run: () => { this.setState({ palOpen: false }); this.setTheme(s.theme === 'dark' ? 'light' : 'dark'); } },
            { label: pro ? 'Switch to Simple mode' : 'Switch to Pro mode', group: 'Action', icon: 'terminal', run: () => this.setState({ palOpen: false, mode: pro ? 'Simple' : 'Pro' }) },
            { label: s.demo === 'paused' ? 'Resume capture' : 'Pause capture', group: 'Action', icon: s.demo === 'paused' ? 'play' : 'pause', run: () => this.setState({ palOpen: false, demo: s.demo === 'paused' ? 'live' : 'paused' }) },
            { label: s.side ? 'Collapse sidebar' : 'Expand sidebar', group: 'Action', icon: 'panel-left', run: () => this.setState({ palOpen: false, side: !s.side }) },
            { label: 'Block .sysupd outbound', group: 'Entity', icon: 'shield-alert', run: () => { this.setState({ palOpen: false }); s.needs.includes('sysupd') ? this.resolveNeed('sysupd', needsData.sysupd.done) : this.toast('.sysupd is already blocked'); } },
        ]);
        const pq = s.pq.toLowerCase();
        const palF = palAll.filter((p: any) => !pq || p.label.toLowerCase().includes(pq) || p.group.toLowerCase().includes(pq));
        const pIdx = Math.min(s.pIdx, Math.max(0, palF.length - 1));
        this.palF = palF;
        this.pIdxC = pIdx;
        const palItems = palF.map((p: any, i: any) => ({ ...p, mask: IC(p.icon), bg: i === pIdx ? 'var(--gray-3)' : 'transparent', hover: () => this.setState({ pIdx: i }) }));
        // status
        const capMap: any = { live: ['Capturing', 'success', true, 'net 4ms · proc 1ms'], empty: ['Capturing', 'success', true, 'net 4ms · proc 1ms'], loading: ['Starting', 'neutral', false, 'connecting…'], paused: ['Paused', 'warning', false, 'since ' + this.fmt(s.now - 180000)], offline: ['Disconnected', 'error', false, 'symbiotd unreachable'] };
        const cm: any = capMap[s.demo];
        const cap: any = { label: cm[0], c: TONE[cm[1]], ping: cm[2] ? 'symPing 1.6s var(--ease-out) infinite' : 'none', metrics: pro && s.demo === 'live' ? cm[3] + ' · mem 212MB · queue 0' : cm[3] };
        const bannerMap: any = {
            paused: { t: 'warning', icon: 'pause', text: 'Capture is paused. Nothing is being recorded until you resume.', cta: 'Resume', act: () => this.setState({ demo: 'live' }) },
            offline: { t: 'error', icon: 'circle-alert', text: "Can't reach symbiotd on 127.0.0.1:7341. Showing the last snapshot from 20:05.", cta: 'Retry', act: () => { this.setState({ demo: 'loading' }); setTimeout(() => this.setState({ demo: 'live' }), 1400); } },
        };
        const bm = bannerMap[s.demo];
        const banner = bm ? { ...bm, c: TONE[bm.t], mask: IC(bm.icon) } : { c: TONE.neutral, mask: 'none', text: '', cta: '', act: () => { } };
        const demos = [['live', 'Live'], ['loading', 'Loading'], ['paused', 'Paused'], ['offline', 'Offline'], ['empty', 'Empty']].map((d: any) => ({ label: d[1], mark: s.demo === d[0] ? '✓' : '', pick: () => this.setState({ demo: d[0] as AppState["demo"], demoOpen: false }) }));
        const machines = [['laptop', 'this machine · laptop', 'Kigali · live'], ['studio', 'studio-desktop', 'last seen 2 h ago'], ['homelab', 'homelab-nuc', 'last seen yesterday']].map((m: any) => ({ name: m[1], sub: m[2], mark: s.machine === m[0] ? '✓' : '', pick: () => { this.setState({ machine: m[0], machineOpen: false }); if (m[0] !== 'laptop')
                this.toast('Viewing ' + m[1] + ' — read-only snapshot'); } }));
        const ctxAll = [{ id: 'screen', label: (SCREENS[scr] || 'Alert detail') + (scr === 'home' ? ' · ' + needCount + ' alerts' : ''), icon: 'layout-grid', group: 'View' }].concat(CTX.map((c: any) => ({ id: c[0], label: c[0] === 'machine' ? 'machine · ' + s.machine : c[1], icon: c[2], group: c[3] })));
        const ctxChips = s.ctx.map((id: any) => ctxAll.find((c: any) => c.id === id)).filter(Boolean).map((c: any) => ({ ...c, mask: IC(c.icon), remove: () => this.setState((st: any) => ({ ctx: st.ctx.filter((x: any) => x !== c.id) })) }));
        this.ctxLabels = ctxChips.map((c: any) => c.label);
        const addCtx = (id: any) => this.setState((st: any) => ({ ctx: st.ctx.includes(id) ? st.ctx : st.ctx.concat(id), ctxMenu: false }));
        const ctxOptions = ctxAll.filter((c: any) => !s.ctx.includes(c.id)).map((c: any) => ({ ...c, mask: IC(c.icon), pick: () => addCtx(c.id) }));
        const mq = s.mention;
        const mentionItems = mq == null ? [] : ctxOptions.filter((c: any) => !mq || c.label.toLowerCase().includes(mq) || c.group.toLowerCase().includes(mq)).slice(0, 6).map((c: any, i: any) => ({ ...c, bg: i === 0 ? 'var(--gray-3)' : 'transparent', pick: (e: any) => { e && e.preventDefault(); this.setState((st: any) => ({ askInput: st.askInput.replace(/@[\w.-]*$/, ''), mention: null })); addCtx(c.id); } }));
        this.mentionItems = mentionItems;
        const msgs = s.msgs.map((m: any) => ({ ...m, typing: !!m.typing, justify: m.role === 'user' ? 'flex-end' : 'flex-start', bg: m.role === 'user' ? 'var(--gray-12)' : 'var(--gray-2)', fg: m.role === 'user' ? 'var(--white)' : 'var(--text-primary)', ring: m.role === 'user' ? 'none' : '0 0 0 1px var(--black-a8)' }));
        const showSkeleton = s.demo === 'loading', showEmpty = s.demo === 'empty';
        const dirKey = ['quiet', 'instrument', 'glass'][s.dir] || 'quiet';
        return {
            ...this.pagesVals(s, pro),
            isSettings: scr === 'settings', openSettings: () => this.go('settings'), navHighlightOpacity: scr === 'settings' ? 0 : 1,
            settingsPanel: scr === 'settings' ? <SettingsPanel settings={s.settings} onChange={this.updateSettings} onClearChat={() => { this.cancelConnectedAsk(); clearInterval(this.typer); this.setState({ msgs: [] }); }} /> : null,
            assistantModelLabel: assistantLabel(s.settings), aiBusy: s.aiBusy, stopAI: this.cancelConnectedAsk,
            assistantPrivacyLabel: s.settings.assistant.enabled ? 'AI questions sent to ' + (s.settings.endpoints.find(endpoint => endpoint.id === s.settings.assistant.endpointId)?.name || 'selected endpoint') : '127.0.0.1 only · nothing leaves this machine',
            theme: s.theme, dirKey, pro, screenLabel: SCREENS[scr] || 'Alert detail', screenTitle: SCREENS[scr] || 'Alert detail',
            machineLabel: s.machine === 'laptop' ? 'this machine · laptop' : (machines.find((m: any) => m.mark) || machines[0]).name, machines, machine: s.machine, machineOpenAttr: s.machineOpen ? '' : null,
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
            goLive: () => this.setState({ demo: 'live' }),
            isHome: scr === 'home', isGlobe: scr === 'globe', isTree: scr === 'tree', isCore: scr === 'core', isRiver: scr === 'river', isTable: !!tb, isPlans: scr === 'plans',
            needHead: actNow ? '· ' + actNow + ' thing' + (actNow > 1 ? 's' : '') + ' need you' : watch ? '· Nothing urgent — ' + watch + ' on watch' : '· Nothing needs you', needHeadColor: actNow ? 'var(--error-text)' : 'var(--success-text)',
            clock: this.fmt(s.demo === 'offline' ? 1 : s.now), liveWord: s.demo === 'live' ? 'live' : s.demo, goGlobe: () => this.go('globe'),
            homeCards, needs, needSummary: actNow + ' act now · ' + watch + ' watch',
            gTabs: ['Endpoints', 'Processes'], gTab: s.gTab, setGTab: (v: any) => this.setState({ gTab: v }), gQuery: s.gQuery, setGQuery: (e: any) => this.setState({ gQuery: e.target.value }), gList,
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
            tNodes, tEdges, tNotes, tSelItem, askAboutSel: () => this.ask(tn.id === 'sysupd' ? 'What started .sysupd?' : 'Explain ' + tn.name),
            cNodes, cEdges, cDots, coreRate: s.demo === 'live' ? 324 + (s.now / 1000 % 7 | 0) : 324,
            lanes, laneSel,
            tb: tb || { title: '', desc: '', q: '', setQ: () => { }, tabs: [], tab: '', setTab: () => { }, chipLabel: '', chips: [], cols: '1fr', head: [], rows: [], foot: '', empty: false, verified: false },
            plans, planSel: pSel, planSteps, planActive, planInactive: !planActive, planBusy: s.planBusy,
            runLabel: s.planBusy ? 'Running…' : 'Run next step', planFoot: 'Step ' + Math.min(4, s.dockerDone + 1) + ' of 4 · every action is logged to the audit log',
            runStep: () => { if (s.planBusy)
                return; this.setState({ planBusy: true }); setTimeout(() => { this.setState((st: any) => ({ planBusy: false, dockerDone: st.dockerDone + 1 })); this.toastType('success', s.dockerDone === 2 ? 'Removed 6 images · freed 2.4 GB' : 'Plan finished · logged to audit'); }, 1500); },
            pausePlan: () => this.toast('Plan paused at step ' + (s.dockerDone + 1)),
            cancelPlan: () => { this.setState({ planCancelled: true }); this.toastType('error', 'Plan cancelled', { description: 'Remaining steps skipped. Logged to audit.' }); },
            cap, themeLabel: s.theme === 'dark' ? 'Dark' : 'Light', themeMask: IC(s.theme === 'dark' ? 'moon' : 'sun'), toggleTheme: () => this.setTheme(s.theme === 'dark' ? 'light' : 'dark'),
            modeX: pro ? 'translateX(52px)' : 'none', simpleColor: pro ? 'var(--text-secondary)' : 'var(--white)', proColor: pro ? 'var(--white)' : 'var(--text-secondary)',
            setSimple: () => this.setState({ mode: 'Simple' }), setPro: () => this.setState({ mode: 'Pro' }),
            demoLabel: (demos.find((d: any) => d.mark) || demos[0]).label, demos, demoOpenAttr: s.demoOpen ? '' : null, toggleDemo: () => this.setState((st: any) => ({ demoOpen: !st.demoOpen, machineOpen: false })),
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
            tv: this.vpApi('tree', 820, 470), cv: this.vpApi('core', 1070, 470), vpCursor: s.vpGrab ? 'grabbing' : 'grab',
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
                        this.toastType('success', 'Connected ' + CAN[d.conn][0] + ' → ' + CAN[tgt.id][0], { description: 'Symbiot will watch this path' });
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
    inspectTb(s: any, pro: any, txt: any, mono: any) {
        const q = s.insQ.toLowerCase();
        const verdict = (r: any) => r.tone === 'hot' ? ['Flagged', 'error'] : r.tone === 'warn' ? ['Watch', 'warning'] : r.tone === 'off' ? ['Blocked', 'neutral'] : r.pol ? ['Policy', 'info'] : ['OK', 'success'];
        const base = SITES.filter((r: any) => !q || (r.host + r.ip + r.method).toLowerCase().includes(q));
        const T: any = [['all', 'All', () => true], ['flag', 'Flagged & watch', (r: any) => r.tone === 'hot' || r.tone === 'warn'], ['pol', 'Policy applied', (r: any) => r.pol]];
        const tabs = T.map((t: any) => [t[0], t[1] + '  ' + base.filter(t[2]).length, t[2]]);
        const cur = tabs.find((t: any) => t[0] === s.insTab) || tabs[0];
        const sel = SITES.find((r: any) => r.id === s.insSel) || SITES[0];
        const rows = base.filter(cur[2]).map((r: any) => { const v = verdict(r); const cells: any = [mono(r.method, { color: 'var(--text-secondary)' }), txt(r.host, { hasIcon: true, mask: IC('globe') }), mono(r.ip), mono(r.size)]; if (pro)
            cells.push(mono(r.tls, { color: 'var(--text-secondary)' })); cells.push({ isChip: true, text: v[0], c: TONE[v[1]] }); return { bg: r.id === sel.id ? 'var(--gray-2)' : 'transparent', cursor: 'pointer', pick: () => this.setState({ insSel: r.id }), cells }; });
        const sv = verdict(sel), mod = (v: any) => /redacted|stripped|blocked|null|generic|policy/.test(v);
        const grp = (label: any, list: any) => ({ label, rows: list.map((h: any) => ({ k: h[0], v: h[1], color: mod(h[1]) ? 'var(--info-text)' : 'var(--text-primary)' })) });
        return { title: 'Deep inspection', desc: 'Requests your apps make, with headers — secrets and cookies redacted before display.', q: s.insQ, setQ: (e: any) => this.setState({ insQ: e.target.value }),
            tabs: tabs.map((t: any) => t[1]), tab: cur[1], setTab: (v: any) => { const f = tabs.find((t: any) => t[1] === v); f && this.setState({ insTab: f[0] }); },
            chipLabel: '', chips: [], cols: '80px minmax(0,1fr) 120px 72px ' + (pro ? '84px ' : '') + '80px', head: ['Method', 'Host', 'IP', 'Size'].concat(pro ? ['TLS'] : []).concat(['Verdict']), rows,
            foot: 'Headers only · bodies are never stored · click a row for headers',
            hasDetail: true, detail: { title: sel.method + ' ' + sel.host, sub: sel.time + ' · ' + sel.ip + ' · ' + sel.tls + (sel.status ? ' · ' + sel.status : ''), chip: sv[0], c: TONE[sv[1]], groups: [grp('Request headers', sel.req), grp('Response', sel.res)], cta: 'Explain this request', explain: () => this.ask('Explain this request: ' + sel.method + ' ' + sel.host + ' (' + sel.ip + ')') },
            hasNote: true, note: s.tlsOn ? { text: 'TLS interception is on — HTTPS headers are decrypted locally. Bodies are never stored.', cta: 'Manage in Privacy policies', act: () => this.go('privacy'), c: TONE.success, mask: IC('lock-open') } : { text: 'TLS interception is off — HTTPS shows host and size only. It can only be turned on from Privacy policies.', cta: 'Open Privacy policies', act: () => this.go('privacy'), c: TONE.info, mask: IC('info') } };
    }
    runCmd(text: any) {
        const q = (text || '').trim();
        if (!q)
            return;
        const d = new Date(), time = [d.getHours(), d.getMinutes(), d.getSeconds()].map((n: any) => String(n).padStart(2, '0')).join(':');
        const known: any = { whoami: ['atlas'], pwd: ['/home/atlas/repos/symbiot'], date: [d.toString().slice(0, 24)], uptime: [' ' + time + ' up 3 days,  4:12,  1 user,  load average: 0.42, 0.38, 0.35'], 'git status': ['On branch main', 'Changes not staged:', '  modified:   src/capture/redact.rs', '  modified:   README.md'], ls: ['Cargo.toml  README.md  src'] };
        const isCmd = /^(ls|pwd|whoami|date|uptime|git|echo|cat|env|ps|cd|npm|cargo|docker|sudo|kill|grep|curl|python3?|node)\b/.test(q);
        const ms = Math.floor(Math.random() * 60) + 8;
        const b = isCmd ? { id: 'u' + Date.now(), cmd: q, header: time + ' · lines · ' + ms + ' ms', kind: 'lines', lines: (known[q] || (q.indexOf('echo ') === 0 ? [q.slice(5)] : ['(output captured · ' + (ms % 30 + 3) + ' lines · secrets masked)'])).map((k: any) => ({ k })) }
            : { id: 'u' + Date.now(), cmd: q, header: time + ' · plan drafted', kind: 'plan', planText: 'Symbiot turned this into a plan. Nothing runs until you confirm each step in Plans.' };
        this.setState((st: any) => ({ blocks: st.blocks.concat(b), termQ: '' }));
        setTimeout(() => { if (this.termEl)
            this.termEl.scrollTop = this.termEl.scrollHeight; }, 30);
    }
    addNode(id: any) {
        const s = this.state;
        if (s.cvNodes.some((n: any) => n.id === id))
            return;
        const spot = ADD_SPOTS[s.cvNodes.length - 6] || [460, 30];
        this.setState({ cvNodes: s.cvNodes.concat({ id, x: spot[0], y: spot[1] }), cvSel: id });
        this.toast('Added ' + CAN[id][0] + ' — drag its port to connect it');
    }
    pagesVals(s: any, pro: any) {
        const scr = s.screen, o: any = {};
        ['privacy', 'modules', 'review', 'training', 'terminal', 'diff', 'canvas', 'alert'].forEach((k: any) => { o['is' + k[0].toUpperCase() + k.slice(1)] = scr === k; });
        const confirm = (cfg: any) => this.setState({ confirm: cfg });
        // privacy
        const actT: any = { strip: 'warning', rewrite: 'info', block: 'error' };
        const ps = POLS[s.polSel] || POLS[0], psOn = !!s.polOn[s.polSel];
        o.pv = { tlsTitle: s.tlsOn ? 'Interception is on' : 'Interception is off', tlsChip: s.tlsOn ? 'On' : 'Off', tlsC: s.tlsOn ? TONE.success : TONE.neutral,
            tlsText: s.tlsOn ? 'A local certificate lets Deep inspection read HTTPS headers. Bodies are never stored, and nothing leaves this machine.' : 'This is the only place interception can be turned on. It installs a local certificate so Deep inspection can read HTTPS headers — bodies are never stored.',
            tlsCta: s.tlsOn ? 'Turn off interception' : 'Turn on interception…', tlsVariant: s.tlsOn ? 'secondary' : 'danger',
            tlsAct: () => { if (s.tlsOn) {
                this.setState({ tlsOn: false });
                this.toast('TLS interception turned off');
            }
            else
                confirm({ kicker: 'Consent · TLS interception', icon: 'lock', title: 'Turn on TLS interception?', changes: ['Installs a local certificate authority in your system trust store', 'Deep inspection can read HTTPS headers for every app', 'Bodies are never stored · nothing leaves this machine'], cmd: 'symbiot tls enable --local-ca', cta: 'Turn on', run: () => { this.setState({ tlsOn: true }); this.toastType('success', 'TLS interception is on', { description: 'Local certificate installed · logged to audit' }); } }); },
            activeCount: Object.values(s.polOn).filter(Boolean).length + ' of ' + POLS.length + ' active',
            pols: POLS.map((p: any, i: any) => { const on = !!s.polOn[i]; return { title: p[0], sub: p[1], stateText: on ? 'On' : 'Off', delay: (i * 50) + 'ms', ring: s.polSel === i ? '0 0 0 1.5px var(--gray-12)' : 'var(--sym-shadow)', trackBg: on ? 'var(--gray-12)' : 'var(--gray-6)', knob: on ? 'translateX(12px)' : 'none', pick: () => this.setState({ polSel: i }), toggle: (e: any) => { e.stopPropagation(); this.setState((st: any) => ({ polOn: { ...st.polOn, [i]: !on } })); this.toast((on ? 'Paused · ' : 'Enabled · ') + p[0]); } }; }),
            sel: { title: ps[0], req: ps[2], offNote: !psOn, lines: ps[3].map((l: any) => ({ before: l[0], act: l[1], c: TONE[actT[l[1]]], deco: psOn ? 'line-through' : 'none', beforeColor: psOn ? 'var(--text-tertiary)' : 'var(--text-primary)', hasAfter: psOn && !!l[2], after: l[2] || '' })) } };
        // modules
        const mods = LIVE.mods.map((m: any, i: any) => {
            const on = !!s.modOn[m.id], rows = MROWS[m.id] || [], fails = rows.filter((r: any) => r[2] !== 'ok' && !s.fixed[m.id + r[0]]).length;
            const st = !on ? ['Off', 'neutral'] : m.st === 'degraded' ? ['Degraded', 'warning'] : ['Running', 'success'];
            return { ...m, on, st: st[0], c: TONE[st[1]], mask: IC(m.icon), delay: (i * 30) + 'ms', ring: s.modSel === m.id ? '0 0 0 1.5px var(--gray-12)' : 'var(--sym-shadow)', sub: !on ? 'Off' : m.id === 'config' ? fails + ' checks failing' : fails + ' finding' + (fails === 1 ? '' : 's'), pick: () => this.setState({ modSel: m.id }) };
        });
        const mm = mods.find((m: any) => m.id === s.modSel) || mods[0], mrows = MROWS[mm.id] || [];
        const passed = mm.passed + mrows.filter((r: any) => r[2] !== 'ok' && s.fixed[mm.id + r[0]]).length, pct = mm.total ? Math.round(passed / mm.total * 100) : 0;
        const failing = mrows.filter((r: any) => r[2] !== 'ok' && !s.fixed[mm.id + r[0]]).length;
        o.md = { list: mods, summary: mods.filter((m: any) => m.on).length + ' of ' + mods.length + ' running · every fix goes through a plan',
            sel: { ...mm, pct: mm.on && mm.total ? pct + '%' : '—', dash: mm.on && mm.total ? 100 - pct : 100, ringColor: pct >= 95 ? 'var(--success-text)' : pct >= 70 ? 'var(--warning-text)' : 'var(--error-text)', isOn: mm.on, isOff: !mm.on,
                passedText: !mm.on ? 'Not running' : !mm.total ? 'First scan scheduled' : mm.id === 'config' ? passed + ' of ' + mm.total + ' checks passed' : passed.toLocaleString() + ' of ' + mm.total.toLocaleString() + ' ' + mm.unit + ' clean',
                toggleLabel: mm.on ? 'Turn off' : 'Turn on', toggle: () => { this.setState((st: any) => ({ modOn: { ...st.modOn, [mm.id]: !mm.on } })); this.toast(mm.name + (mm.on ? ' turned off' : ' turned on')); } },
            checksHead: mm.id === 'config' ? 'Checks' : 'Findings', checksMeta: failing + ' failing' + (mm.id === 'config' ? ' · showing ' + mrows.length + ' of ' + mm.total : ''), noRows: mrows.length === 0,
            rows: mrows.map((r: any) => {
                const fx = !!s.fixed[mm.id + r[0]], t = fx ? 'ok' : r[2];
                return { id: r[0], title: r[1], chip: t === 'hot' ? 'Fail' : t === 'warn' ? 'Warn' : fx ? 'Fixed' : 'Pass', c: TONE[t === 'hot' ? 'error' : t === 'warn' ? 'warning' : 'success'], canFix: !fx && r[2] !== 'ok' && !!r[3], showCmd: pro && !fx && !!r[3], cmd: r[3] || '',
                    fix: () => confirm({ kicker: mm.name + ' · fix', icon: 'wrench', title: r[1], changes: ['Runs the fix below with your permission', 'Re-runs the check right after', 'Saves a checkpoint you can restore'], cmd: r[3], cta: 'Run fix', run: () => { this.setState((st: any) => ({ fixed: { ...st.fixed, [mm.id + r[0]]: true } })); this.toastType('success', 'Fixed · ' + r[1], { description: 'Logged to audit · checkpoint saved' }); } }) };
            }) };
        // review + training
        const labeled = 742 + Object.keys(s.labels).length;
        const segs = (n: any) => Array.from({ length: n }, (_: any, i: any) => ({ bg: i < Math.round(labeled / 1000 * n) ? 'var(--success-text)' : 'var(--gray-4)', delay: (i * 12) + 'ms' }));
        const setLabel = (id: any, l: any) => { this.setState((st: any) => ({ labels: { ...st.labels, [id]: l } })); this.toast('Labeled ' + l.toLowerCase(), { action: { label: 'Undo', onClick: () => this.setState((st: any) => { const x: any = { ...st.labels }; delete x[id]; return { labels: x }; }) } }); };
        const pending = LEV.filter((e: any) => SUGS[e.id] && !s.labels[e.id]), rq = s.revQ.toLowerCase();
        o.rv = { labeled: labeled.toLocaleString(), more: (1000 - labeled) + ' more to reach the training gate', segs: segs(20), pendingN: pending.length, pendingText: pending.length + ' pending', q: s.revQ, setQ: (e: any) => this.setState({ revQ: e.target.value }), noCards: pending.length === 0,
            rows: LEV.filter((e: any) => !rq || (e.what + e.type).toLowerCase().includes(rq)).map((e: any) => { const l = s.labels[e.id]; return { ...e, mask: IC(EV_TYPE_ICON[e.type]), hasLabel: !!l, noLabel: !l, label: l || '', c: TONE[l === 'Suspicious' ? 'error' : 'success'], hasSug: !l && !!SUGS[e.id], normal: () => setLabel(e.id, 'Normal'), susp: () => setLabel(e.id, 'Suspicious') }; }),
            cards: pending.map((e: any) => { const sg = SUGS[e.id], other = sg[0] === 'Normal' ? 'Suspicious' : 'Normal'; return { id: e.id, what: e.what, text: 'Suggests ' + sg[0].toLowerCase() + ' — ' + sg[1], approveLabel: 'Approve · ' + sg[0], otherLabel: 'Label ' + other.toLowerCase() + ' instead', approve: () => setLabel(e.id, sg[0]), other: () => setLabel(e.id, other) }; }) };
        const gate = labeled >= 1000;
        o.tr = { count: labeled.toLocaleString(), segs: segs(40), gateChip: gate ? 'Gate met' : 'Gate not met', gateC: TONE[gate ? 'success' : 'warning'], gateMask: IC(gate ? 'circle-check' : 'triangle-alert'),
            note: gate ? 'Ready to train.' : (1000 - labeled) + ' more labeled events needed. Nightly retrain is skipped until the gate is met.', trainDisabled: !gate,
            train: () => this.toast('Training started'), goReview: () => this.go('review'), exportDs: () => this.toast('Exported labels → ~/symbiot-dataset.csv', { description: labeled + ' rows · stays on this machine' }),
            models: MODELS.map((m: any, i: any) => ({ ...m, delay: (i * 60) + 'ms', active: m.tag === s.activeModel, notActive: m.tag !== s.activeModel, switchLabel: 'Switch to ' + m.tag, rollback: () => confirm({ kicker: 'Training · model version', icon: 'graduation-cap', title: 'Score with ' + m.tag + ' from now on?', changes: ['New events are scored with ' + m.tag, 'Past scores stay as they are', 'You can switch back any time'], cmd: 'symbiot model use ' + m.tag, cta: 'Switch model', run: () => { this.setState({ activeModel: m.tag }); this.toastType('success', 'Now scoring with ' + m.tag); } }) })) };
        // terminal
        o.term = { q: s.termQ, setQ: (e: any) => this.setState({ termQ: e.target.value }), key: (e: any) => { if (e.key === 'Enter')
                this.runCmd(s.termQ); }, run: () => this.runCmd(s.termQ), scrollRef: (el: any) => { this.termEl = el; },
            blocks: TBLOCKS.concat(s.blocks).map((b: any) => ({ ...b, isTable: b.kind === 'table', isLines: b.kind === 'lines', isPlan: b.kind === 'plan', hasExit: b.kind !== 'plan', exitC: TONE.success, exitText: 'exit 0', rows: b.rows || [],
                lines: (b.lines || []).map((l: any) => ({ k: l.k, v: l.v || '', masked: !!l.masked, plain: !l.masked })), planText: b.planText || '',
                copy: () => { try {
                    navigator.clipboard.writeText(b.cmd);
                }
                catch (er) { } this.toast('Copied “' + b.cmd + '”'); }, rerun: () => this.runCmd(b.cmd), openPlan: () => this.go('plans'),
                explain: () => this.ask('Explain: ' + b.cmd, b.explainText || ('“' + b.cmd + '” ran in your watched bash session. Output was captured and secrets were masked before anything was written.')) })) };
        // diff
        const cp = CPS.find((c: any) => c.id === s.cpSel) || CPS[0];
        o.df = { sel: cp, add: '+' + cp.lines.filter((l: any) => l[0] === '+').length, del: '−' + cp.lines.filter((l: any) => l[0] === '-').length, isCurrent: s.restored === cp.id, notCurrent: s.restored !== cp.id,
            list: CPS.map((c: any, i: any) => ({ ...c, delay: (i * 50) + 'ms', ring: c.id === cp.id ? '0 0 0 1.5px var(--gray-12)' : 'var(--sym-shadow)', dot: s.restored === c.id ? 'var(--sym-brand)' : 'transparent', dotRing: s.restored === c.id ? 'var(--sym-brand)' : 'var(--gray-8)', pick: () => this.setState({ cpSel: c.id }) })),
            lines: cp.lines.map((l: any) => ({ a: String(l[1]), b: String(l[2]), sign: l[0] === '-' ? '−' : l[0] === '+' ? '+' : '', text: l[3] || ' ', bg: l[0] === '+' ? 'var(--success-bg)' : l[0] === '-' ? 'var(--error-bg)' : 'transparent', fg: l[0] === '+' ? 'var(--success-text)' : l[0] === '-' ? 'var(--error-text)' : 'var(--text-tertiary)' })),
            restore: () => { this.setState({ restored: cp.id }); this.toastType('success', 'Restored “' + cp.title + '”', { description: 'New checkpoint saved · logged to audit' }); } };
        // canvas
        const cvp = (n: any) => s.pos['canvas:' + n.id] || { x: n.x, y: n.y };
        const nodes = s.cvNodes.map((n: any, i: any) => { const p = cvp(n), c = CAN[n.id]; return { id: n.id, name: c[0], tags: c[1], x: p.x, y: p.y, delay: (i * 40) + 'ms', ring: s.cvSel === n.id ? '0 0 0 1.5px var(--gray-12)' : '0 0 0 1px var(--black-a8)', portRing: s.connFrom === n.id ? 'var(--gray-12)' : 'var(--sym-brand)' }; });
        const np = (id: any) => nodes.find((n: any) => n.id === id);
        const cc = (x1: any, y1: any, x2: any, y2: any) => { const mx = x1 + Math.max(40, (x2 - x1) / 2); return 'M' + x1 + ' ' + y1 + ' C' + mx + ' ' + y1 + ' ' + (x2 - Math.max(40, (x2 - x1) / 2)) + ' ' + y2 + ' ' + x2 + ' ' + y2; };
        const edges = s.cvEdges.map((e: any) => { const a = np(e[0]), b = np(e[1]); if (!a || !b)
            return null; const idle = e[2] === 'idle'; return { d: cc(a.x + 160, a.y + 25, b.x, b.y + 25), color: idle ? 'var(--gray-7)' : 'var(--sym-brand)', dash: idle ? '2 6' : '4 6', anim: idle ? 'none' : 'symDash 1s linear infinite' }; }).filter(Boolean);
        const from = s.connFrom && np(s.connFrom), fc = s.cvSel && CAN[s.cvSel];
        o.cvs = { nodes, edges, nodeCount: String(nodes.length), edgeCount: String(s.cvEdges.length), hasTemp: !!(from && s.connPt), tempD: from && s.connPt ? cc(from.x + 160, from.y + 25, s.connPt.x, s.connPt.y) : '',
            palette: ADDABLE.map((id: any) => { const added = s.cvNodes.some((n: any) => n.id === id); return { label: CAN[id][0], mask: IC(CAN[id][4]), added, op: added ? 0.45 : 1, add: () => this.addNode(id) }; }),
            hasSel: !!fc, sel: fc ? { name: fc[0], desc: fc[2], mask: IC(fc[4]), rows: fc[3].map((r: any) => ({ k: r[0], v: r[1], font: r[2] ? 'var(--font-mono)' : 'var(--font-sans)' })) } : { name: '', desc: '', mask: 'none', rows: [] },
            closeSel: () => this.setState({ cvSel: null }), askSel: () => fc && this.ask('What can ' + fc[0] + ' reach?'),
            stripOpen: s.stripOpen, stripIcon: IC(s.stripOpen ? 'chevron-down' : 'chevron-up'), toggleStrip: () => this.setState({ stripOpen: !s.stripOpen }), goEvents: () => this.go('events'),
            strip: STRIP.map((r: any) => ({ time: r[0], type: r[1], mask: IC(EV_TYPE_ICON[r[1]]), prog: r[2], what: r[3] })) };
        o.cnv = this.vpApi('canvas', 1080, 440);
        // alert detail
        const al = LIVE.alerts[s.alertId] || LIVE.alerts.sysupd, open = s.needs.includes(s.alertId);
        o.al = { ...al, c: TONE[al.t], sevMask: IC(al.t === 'error' ? 'octagon-alert' : 'triangle-alert'), hasMitre: !!al.mitre, isOpen: open, isResolved: !open, goal: al.plan ? al.plan.goal : '',
            ev: al.ev.map((r: any) => ({ k: r[0], v: r[1], hasGo: !!r[2], goLabel: 'Open ' + (SCREENS[r[2]] || ''), go: () => this.go(r[2]) })),
            hasPlan: !!al.plan,
            steps: (al.plan ? al.plan.steps : []).map((st: any, i: any) => ({ n: String(i + 1), title: st[0], cmd: st[1] })),
            approve: () => { if (!al.plan) return; confirm({ kicker: 'Plan · ' + al.sev, icon: 'list-checks', title: al.plan.goal, changes: al.plan.steps.map((x: any) => x[0]), cmd: al.plan.steps.map((x: any) => x[1]).join(' && '), cta: 'Approve & run', run: () => this.resolveNeed(s.alertId, al.done) }); },
            explain: () => this.ask(al.q), dismiss: () => this.resolveNeed(s.alertId, 'Marked as normal — the model will learn from this'), back: () => this.go('home') };
        // confirm modal
        if (s.confirm)
            this.lastCf = s.confirm;
        const cf = s.confirm || this.lastCf || { kicker: '', title: '', changes: [], cmd: '', cta: 'Confirm', icon: 'shield-check' };
        o.cf = { ...cf, mask: IC(cf.icon || 'shield-check') };
        o.cfOpenAttr = s.confirm ? '' : null;
        o.cfCancel = () => this.setState({ confirm: null });
        o.cfOk = () => { const run = s.confirm && s.confirm.run; this.setState({ confirm: null }); run && run(); };
        o.cfBackdrop = (e: any) => { if (e.target === e.currentTarget)
            this.setState({ confirm: null }); };
        return o;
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
