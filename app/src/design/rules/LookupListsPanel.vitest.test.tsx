import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, it, vi } from 'vitest';
import LookupListsPanel from './LookupListsPanel';

it('loads Agent lists, adds values, and refreshes the saved revision', async () => {
  const rpc = vi.fn().mockResolvedValueOnce({ ok: true, output: { revision: 0, digest: 'sha256:0', available: true, lists: [] } })
    .mockResolvedValueOnce({ ok: true, output: { name: 'trusted_ips', count: 2, revision: 1 } })
    .mockResolvedValueOnce({ ok: true, output: { revision: 1, digest: 'sha256:1', available: true, lists: [{ name: 'trusted_ips', kind: 'ip', count: 2 }] } });
  render(<LookupListsPanel rpc={rpc} connected replayRevision={null} onReplayRevisionChange={vi.fn()}/>);
  await screen.findByText(/No lists saved yet/);
  fireEvent.change(screen.getByLabelText('List name'), { target: { value: 'trusted_ips' } });
  fireEvent.change(screen.getByLabelText('Values, one per line'), { target: { value: '203.0.113.9\n203.0.113.10' } });
  fireEvent.click(screen.getByRole('button', { name: 'Add values' }));
  await screen.findByText(/Saved trusted_ips/);
  expect(rpc).toHaveBeenCalledWith('tools.call', { tool: 'lookups.update', args: { name: 'trusted_ips', kind: 'ip', values: ['203.0.113.9', '203.0.113.10'], append: true } });
  expect(screen.getByText('trusted_ips · ip · 2')).toBeTruthy();
  expect(screen.getByText('Revision 1 · 1 lists')).toBeTruthy();
});

it('requires an explicit replace choice to clear a list', async () => {
  const rpc = vi.fn().mockResolvedValueOnce({ ok: true, output: { revision: 3, available: true, lists: [{ name: 'blocked', kind: 'domain', count: 1 }] } })
    .mockResolvedValueOnce({ ok: true, output: { name: 'blocked', count: 0, revision: 4 } })
    .mockResolvedValueOnce({ ok: true, output: { revision: 4, available: true, lists: [{ name: 'blocked', kind: 'domain', count: 0 }] } });
  render(<LookupListsPanel rpc={rpc} connected replayRevision={null} onReplayRevisionChange={vi.fn()}/>);
  fireEvent.click(await screen.findByText('blocked · domain · 1'));
  fireEvent.click(screen.getByRole('button', { name: 'Add values' }));
  expect(await screen.findByRole('alert')).toHaveProperty('textContent', 'Enter at least one value, or select Replace to clear a list.');
  fireEvent.click(screen.getByLabelText(/Replace all values/));
  fireEvent.click(screen.getByRole('button', { name: 'Replace list' }));
  await waitFor(() => expect(rpc).toHaveBeenCalledWith('tools.call', { tool: 'lookups.update', args: { name: 'blocked', kind: 'domain', values: [], append: false } }));
});

it('offers retained revisions for replay without changing live lists', async () => {
  const rpc = vi.fn().mockResolvedValue({ ok: true, output: { revision: 3, revisions: [0, 1, 2, 3], available: true, lists: [] } });
  const select = vi.fn();
  render(<LookupListsPanel rpc={rpc} connected replayRevision={null} onReplayRevisionChange={select}/>);
  await screen.findByText('Revision 3 · 0 lists');
  fireEvent.change(screen.getByLabelText('Replay list revision'), { target: { value: '1' } });
  expect(select).toHaveBeenCalledWith(1);
  expect(rpc).not.toHaveBeenCalledWith('tools.call', expect.objectContaining({ tool: 'lookups.update' }));
});
