import { render, screen, fireEvent, cleanup } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import MonitoringSettings from './MonitoringSettings';
import { initialSnapshot } from '../runtime';
import { LOCAL } from '../machines';

afterEach(cleanup);

it('keeps the active Agent visible and preserves access to connection and profile actions', () => {
  const snapshot = initialSnapshot();
  snapshot.connection = 'connected';
  snapshot.hostname = 'office-pc';
  snapshot.status = { version: '1.2.3', active_profile: 'read-only', capture: 'running' } as unknown as typeof snapshot.status;
  const onRetry = vi.fn();
  const onPropose = vi.fn();
  const onListen = vi.fn();
  render(<MonitoringSettings snapshot={snapshot} target={LOCAL} machines={[]} native rpc={vi.fn()}
    geoDirectory="" onGeoDirectory={vi.fn()} onSaveMachines={vi.fn()} onConnect={vi.fn().mockResolvedValue(undefined)} onListen={onListen} listenState={()=>({enabled:true,connection:'connected',gap:false,error:''})}
    onRetry={onRetry} onPickHome={vi.fn()} onPropose={onPropose} />);
  expect(screen.getByRole('heading', { name: 'office-pc' })).toBeTruthy();
  expect(screen.getByText('Connected')).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Reconnect Agent' }));
  expect(onRetry).toHaveBeenCalledOnce();
  fireEvent.change(screen.getByLabelText('Execution profile'), { target: { value: 'routine-maintenance' } });
  expect(onPropose).toHaveBeenCalledWith('Change execution profile', [{ tool: 'profiles.set_active', args: { name: 'routine-maintenance' } }]);
  fireEvent.click(screen.getByText('Computers & connection'));
  expect(screen.getByRole('button', { name: 'Connect to this PC' })).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Stop listening to This PC' }));
  expect(onListen).toHaveBeenCalledWith(LOCAL);
  expect(screen.getByText('Connection identity')).toBeTruthy();
  fireEvent.click(screen.getByText('Capture & map'));
  expect(screen.getByRole('button', { name: 'Choose location on map' })).toBeTruthy();
});
