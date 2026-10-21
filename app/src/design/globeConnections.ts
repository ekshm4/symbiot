import type {Row, Snapshot} from './runtime';
export function homeLocation(snapshot: Snapshot): [number, number] | null {
    const home = (snapshot.status as any)?.geo?.home;
    return Number.isFinite(home?.longitude) && Math.abs(home.longitude) <= 180 && Number.isFinite(home?.latitude) && Math.abs(home.latitude) <= 90 ? [home.longitude, home.latitude] : null;
}
function networkEvents(snapshot: Snapshot, scope?: Row[] | null) {
    const identities = scope ? new Set(scope.map(p => p.pid + ':' + p.start_ms)) : null;
    return snapshot.events.value.filter(e => e.event.category === 'network' && ['connection', 'end'].includes(e.event.type) && (!identities || typeof e.process?.start_ms === 'number' && identities.has(e.process.pid + ':' + e.process.start_ms)));
}
export function directionsByDestination(snapshot: Snapshot, scope?: Row[] | null) {
    const result = new Map<string, string>();
    for (const event of networkEvents(snapshot, scope)) {
        const ip = event.destination?.ip, direction = event.network?.direction;
        if (!ip || !direction || !['inbound', 'outbound'].includes(direction)) continue;
        const previous = result.get(ip);
        result.set(ip, previous && previous !== direction ? 'both' : direction);
    }
    return result;
}
export function connectionDetails(snapshot: Snapshot, ip: string, scope?: Row[] | null) {
    const events = networkEvents(snapshot, scope).filter(e => e.destination?.ip === ip);
    const directions = new Set(events.map(e => e.network?.direction).filter(d => ['inbound', 'outbound'].includes(d ?? '')));
    const direction = directions.size > 1 ? 'both' : directions.has('inbound') ? 'inbound' : directions.has('outbound') ? 'outbound' : 'unknown';
    const inferred = events.some(e => (e.network as Row)?.direction_confidence === 'inferred_from_ports');
    const local = (snapshot.status as any)?.geo?.home?.label;
    const localName = 'This computer' + (local ? ' · ' + local : ' · ' + snapshot.hostname);
    const addresses = [...new Set(events.map(e => e.source?.ip).filter(Boolean))].slice(0, 4).join(', ');
    const ports = [...new Set(events.map(e => e.destination?.port).filter(p => p != null))].slice(0, 8).join(', ');
    return {direction, inferred, localName, localAddresses: addresses || 'Not reported in the loaded events', remotePorts: ports || 'Not reported in the loaded events',
        directionText: ({inbound: 'Incoming', outbound: 'Outgoing', both: 'Incoming and outgoing', unknown: 'Direction not reported'}[direction]) + (inferred ? ' · inferred from ports' : ''),
        fromLabel: direction === 'inbound' || direction === 'outbound' ? 'From' : 'Local endpoint',
        toLabel: direction === 'inbound' || direction === 'outbound' ? 'To' : 'Remote endpoint',
    };
}
