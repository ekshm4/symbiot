import type { Row, Snapshot } from './runtime';
export type TreeFilter = 'overview' | 'attention' | 'network' | 'background' | 'all';
export const TREE_FILTERS = [['overview', 'Apps + attention'], ['attention', 'Needs attention'], ['network', 'Using the network'], ['background', 'Background & system'], ['all', 'Everything']] as const;
export const processKey = (p: Row) => typeof p.start_ms === 'number' && p.identity_available !== false ? String(p.pid) + ':' + p.start_ms : 'unknown:' + p.pid;
export function processRows(roots: Row[]): Row[] { const result: Row[] = []; const visit = (nodes: Row[], parent: string | null, depth: number) => { for (const raw of nodes) {
    const id = processKey(raw);
    result.push({ id, pid: raw.pid, start_ms: raw.start_ms, name: raw.name ?? 'Unknown program', parent, col: depth, row: result.length, cpu: typeof raw.cpu_percent === 'number' ? raw.cpu_percent.toFixed(1) + '% (lifetime)' : '—', signed: null, cmd: raw.description ?? 'Activity details are unavailable', raw });
    visit(raw.children ?? [], id, depth + 1);
} }; visit(roots, null, 0); return result; }
const launchers = new Set(['systemd', 'init', 'bash', 'zsh', 'fish', 'sh', 'gnome-shell', 'plasmashell', 'gnome-session-b']);
export function treeFacts(snap: Snapshot) {
    const processes = processRows(snap.tree.value), byId = new Map(processes.map(p => [p.id, p]));
    const rollups = new Map(snap.rollups.value.filter(r => typeof r.start_ms === 'number' && r.pid > 0).map(r => [processKey(r), r]));
    const events = new Map(snap.events.value.map(e => [e.event.id, e]));
    const alertMap = new Map<string, Row[]>();
    let unassignedAlerts = 0;
    for (const alert of snap.alerts.value.filter(a => ['open', 'acknowledged'].includes(a.alert.status))) {
        const matches = new Set<string>();
        for (const id of alert.evidence.event_ids) {
            const e = events.get(id);
            if (e?.process) {
                const key = processKey(e.process);
                if (!key.startsWith('unknown:') && byId.has(key))
                    matches.add(key);
            }
        }
        if (!matches.size)
            unassignedAlerts++;
        for (const key of matches) {
            alertMap.set(key, [...(alertMap.get(key) ?? []), alert]);
        }
    }
    const groupFor = new Map<string, string>();
    const classify = (p: Row, visited = new Set<string>()): string => {
        if (groupFor.has(p.id))
            return groupFor.get(p.id)!;
        if (visited.has(p.id))
            return 'background:' + p.id;
        visited.add(p.id);
        const r = p.raw;
        let key: string;
        if (r.app_id)
            key = 'app:' + String(r.owner_uid ?? 'unknown') + ':' + r.app_id;
        else if (r.service_unit && !r.service_unit.startsWith('user@') && r.service_unit.endsWith('.service'))
            key = 'service:' + String(r.owner_uid ?? 'unknown') + ':' + r.service_unit;
        else {
            const parent = byId.get(p.parent);
            key = parent && !launchers.has(parent.name) && parent.raw.owner_uid === r.owner_uid ? classify(parent, visited) : (r.kind === 'system' ? 'system:' : 'background:') + p.id;
        }
        groupFor.set(p.id, key);
        return key;
    };
    const groups = new Map<string, Row>();
    for (const p of processes) {
        const key = classify(p);
        const bucket = key.startsWith('app:') ? 'apps' : key.startsWith('service:') || key.startsWith('system:') ? 'system' : 'background';
        let group = groups.get(key);
        if (!group) {
            group = { id: key, name: p.raw.app_name ?? p.raw.service_unit ?? p.name, bucket, members: [], group: true, grouping: p.raw.grouping_source ?? (p.raw.service_unit ? 'service membership' : 'process ancestry') };
            groups.set(key, group);
        }
        group.members.push(p);
        p.groupId = key;
        p.bucket = bucket;
        p.alerts = alertMap.get(p.id) ?? [];
        p.rollup = rollups.get(p.id);
        p.open = p.rollup?.connections?.open ?? 0;
        p.observed = p.rollup?.connections?.total ?? 0;
    }
    for (const group of groups.values()) {
        group.alerts = [...new Map(group.members.flatMap((p: Row) => p.alerts.map((a: Row) => [a.alert.id, a])).map((a: any) => a)).values()];
        group.open = group.members.reduce((n: number, p: Row) => n + p.open, 0);
        group.observed = group.members.reduce((n: number, p: Row) => n + p.observed, 0);
        group.identities = group.members.filter((p: Row) => !p.id.startsWith('unknown:')).map((p: Row) => ({ pid: p.pid, start_ms: p.start_ms }));
    }
    return { processes, byId, groups, rollups, unassignedAlerts };
}
export function treePresentation(snap: Snapshot, options: {
    filter?: TreeFilter;
    query?: string;
    expert?: boolean;
    expanded?: Record<string, boolean>;
    selected?: string;
}) {
    const facts = treeFacts(snap), filter = options.filter ?? 'overview', query = (options.query ?? '').trim().toLowerCase(), expanded = options.expanded ?? {};
    const eligible = facts.processes.filter(p => (filter !== 'attention' || p.alerts.length > 0) && (filter !== 'network' || p.open > 0) && (filter !== 'background' || p.bucket !== 'apps') && (!query || [p.name, p.raw.app_name, p.raw.service_unit, p.raw.executable, p.pid].filter(v => v != null).join(' ').toLowerCase().includes(query)));
    const matchIds = new Set(eligible.map(p => p.id));
    const contextIds = new Set(matchIds);
    for (const p of eligible) {
        let parent = facts.byId.get(p.parent);
        const seen = new Set<string>();
        while (parent && !seen.has(parent.id)) {
            seen.add(parent.id);
            contextIds.add(parent.id);
            parent = facts.byId.get(parent.parent);
        }
    }
    const alertAncestors = new Set<string>();
    for (const process of facts.processes.filter(p => p.alerts.length)) {
        let p: Row | undefined = process;
        while (p && !alertAncestors.has(p.id)) {
            alertAncestors.add(p.id);
            p = facts.byId.get(p.parent);
        }
    }
    const rows: Row[] = [];
    const isOpen = (id: string, defaultOpen = false) => query ? true : expanded[id] ?? (defaultOpen || filter === 'all' || alertAncestors.has(id));
    const add = (item: Row, depth: number, parent: string | null, children: Row[], defaultOpen = false) => { const open = isOpen(item.id, defaultOpen); rows.push({ ...item, col: depth, row: rows.length, parent, expanded: open, childCount: children.length, context: !item.group && !item.category && !matchIds.has(item.id) }); return open; };
    if (options.expert) {
        const children = new Map<string | null, Row[]>();
        for (const p of facts.processes.filter(p => contextIds.has(p.id))) {
            const parent = contextIds.has(p.parent) ? p.parent : null;
            children.set(parent, [...(children.get(parent) ?? []), p]);
        }
        const walk = (parent: string | null, depth: number) => { for (const p of children.get(parent) ?? []) {
            const kids = children.get(p.id) ?? [];
            const hasAlert = p.alerts.length > 0 || kids.some(k => k.alerts.length > 0);
            if (add(p, depth, parent, kids, depth === 0 || hasAlert))
                walk(p.id, depth + 1);
        } };
        walk(null, 0);
    }
    else {
        for (const [bucket, name] of [['apps', 'Apps'], ['background', 'Background activity'], ['system', 'System services']]) {
            const groups = [...facts.groups.values()].filter(g => g.bucket === bucket && g.members.some((p: Row) => matchIds.has(p.id))).sort((a, b) => b.alerts.length - a.alerts.length || a.name.localeCompare(b.name) || a.id.localeCompare(b.id));
            if (!groups.length)
                continue;
            const category = { id: 'category:' + bucket, name, category: true, group: true, members: groups.flatMap(g => g.members.filter((p: Row) => matchIds.has(p.id))), alerts: groups.flatMap(g => g.alerts), open: groups.reduce((n, g) => n + g.open, 0) };
            if (!add(category, 0, null, groups, filter !== 'overview' || bucket === 'apps' || groups.some(g => g.alerts.length)))
                continue;
            for (const g of groups) {
                const members = g.members.filter((p: Row) => contextIds.has(p.id));
                const roots = members.filter((p: Row) => !members.some((q: Row) => q.id === p.parent));
                if (!add(g, 1, category.id, roots, g.alerts.length > 0 || filter === 'network'))
                    continue;
                const walk = (p: Row, depth: number, parent: string) => { const kids = members.filter((q: Row) => q.parent === p.id); if (add(p, depth, parent, kids, depth === 2 || p.alerts.length > 0))
                    kids.forEach((k: Row) => walk(k, depth + 1, p.id)); };
                roots.forEach((p: Row) => walk(p, 2, g.id));
            }
        }
    }
    const selected = facts.groups.get(options.selected ?? '') ?? facts.byId.get(options.selected ?? '');
    const selection: Row | null = selected ? { ...selected, members: selected.group ? selected.members : [selected], identities: (selected.group ? selected.members : [selected]).filter((p: Row) => !p.id.startsWith('unknown:')).map((p: Row) => ({ pid: p.pid, start_ms: p.start_ms })) } : null;
    return { ...facts, rows, selection, matched: eligible.length, total: facts.processes.length, collapsed: contextIds.size - rows.filter(r => !r.group).length, width: Math.max(820, ...rows.map(r => r.col * 220 + 320)), height: Math.max(470, rows.length * 48 + 60) };
}
