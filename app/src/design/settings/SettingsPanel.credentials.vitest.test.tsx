import { useState } from 'react';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import SettingsPanel from './SettingsPanel';
import { loadSettings, saveSettings } from './config';

const keyring = vi.hoisted(() => new Map<string, { url: string; kind: string; key: string }>());
vi.mock('@tauri-apps/api/core', () => ({
  isTauri: () => true,
  invoke: vi.fn(async (command: string, args: Record<string, any>) => {
    if (command === 'credential_set') { keyring.set(args.endpointId, { url: args.baseUrl, kind: args.kind, key: args.key }); return; }
    if (command === 'credential_has') {
      const saved = keyring.get(args.endpointId);
      return !!saved && saved.url === args.baseUrl && saved.kind === args.kind;
    }
    if (command === 'credential_delete') { keyring.delete(args.endpointId); return; }
    throw new Error('Unexpected desktop command: ' + command);
  }),
}));
vi.mock('./connection', () => ({ discoverModels: vi.fn().mockResolvedValue([]), assistantLabel: () => 'No AI model enabled' }));
afterEach(() => { cleanup(); keyring.clear(); localStorage.clear(); vi.clearAllMocks(); });
function Harness() {
  const [settings, setSettings] = useState(loadSettings);
  return <SettingsPanel settings={settings} onChange={next => { saveSettings(next); setSettings(next); return true; }} onClearChat={() => {}} />;
}

it('saves an OpenRouter key from the form and shows it after the settings panel remounts', async () => {
  render(<Harness />);
  fireEvent.click(screen.getByRole('tab', { name: 'Endpoints' }));
  fireEvent.click(screen.getByRole('button', { name: 'OpenRouter' }));
  fireEvent.change(screen.getByLabelText('API key'), { target: { value: 'test-api-key' } });
  fireEvent.click(screen.getByRole('button', { name: 'Save endpoint' }));
  await waitFor(() => expect(screen.getByText(/Key saved in desktop keyring/)).toBeTruthy());
  expect(localStorage.getItem('symbiot-settings-v1')).not.toContain('test-api-key');
  expect([...keyring.values()][0]).toMatchObject({ url: 'https://openrouter.ai/api/v1', key: 'test-api-key' });
  cleanup();
  render(<Harness />);
  fireEvent.click(screen.getByRole('tab', { name: 'Endpoints' }));
  await waitFor(() => expect(screen.getByText(/Key saved in desktop keyring/)).toBeTruthy());
});
