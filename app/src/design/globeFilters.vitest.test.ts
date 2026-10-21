import { expect, it } from 'vitest';
import { visibleDestinations } from './globeFilters';

it('keeps destination lists and map input consistent across search and location filters', () => {
    const items = [
        {id: 'mapped', city: 'Kigali', proc: 'Browser', ip: '192.0.2.1', host: 'example.test', locationKind: 'approximate', raw: {programs: [{executable: '/bin/browser'}]}},
        {id: 'local', city: 'Local', proc: 'Backup', ip: '192.168.1.2', host: 'Local network', locationKind: 'local', raw: {programs: [{executable: '/bin/backup'}]}},
        {id: 'unknown', city: 'Unknown', proc: 'Program unavailable', ip: '192.0.2.3', host: 'Location unknown', locationKind: 'unknown', raw: {programs: []}},
    ];
    expect(visibleDestinations(items, ' BROWSER ', 'approximate').map(e => e.id)).toEqual(['mapped']);
    expect(visibleDestinations(items, '', 'local').map(e => e.id)).toEqual(['local']);
    expect(visibleDestinations(items, '', 'unattributed').map(e => e.id)).toEqual(['unknown']);
    expect(visibleDestinations(items, 'example', 'unknown')).toEqual([]);
    expect(visibleDestinations(items)).toEqual(items);
});
