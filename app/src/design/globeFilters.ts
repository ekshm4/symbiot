import type { Row } from './runtime';

// Shared by the list, map markers and selected destination details.
export function visibleDestinations<T extends Row>(items: T[], query = '', location = 'all'): T[] {
    const text = query.trim().toLowerCase();
    return items.filter(e => (!location || location === 'all' || location === e.locationKind ||
        (location === 'unattributed' && !e.raw.programs?.length)) &&
        [e.city, e.proc, e.ip, e.host].join(' ').toLowerCase().includes(text));
}
