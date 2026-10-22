import { useState } from 'react';
import { render, screen, fireEvent, waitFor, cleanup } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import SettingsPanel from './SettingsPanel';
import { defaults, type Settings } from './config';
import { discoverModels } from './connection';
vi.mock('./connection', () => ({ discoverModels: vi.fn(), assistantLabel: (s: Settings) => s.assistant.enabled ? s.assistant.model : 'No AI model enabled' }));
afterEach(() => { cleanup(); vi.clearAllMocks(); });
function Harness() { const [settings, set] = useState(defaults()); return <><SettingsPanel settings={settings} onChange={s => { set(s); return true; }} onClearChat={() => { }}/><output data-testid="settings">{JSON.stringify(settings)}</output></>; }
it('discovers LAN Ollama models after save and activates the chosen model explicitly', async () => {
    vi.mocked(discoverModels).mockResolvedValue(['dolphin-1b-16k:latest', 'qwen2.5:3b']);
    render(<Harness />);
    fireEvent.click(screen.getByRole('tab', { name: 'Endpoints' }));
    fireEvent.click(screen.getByRole('button', { name: 'Ollama' }));
    fireEvent.change(screen.getByLabelText('Endpoint address'), { target: { value: 'http://192.168.1.66:11434' } });
    fireEvent.click(screen.getByRole('button', { name: 'Save endpoint' }));
    await waitFor(() => expect(screen.getByText('Connected · 2 models discovered')).toBeTruthy());
    const select = screen.getByLabelText('Model for Ollama');
    expect(select.tagName).toBe('SELECT');
    fireEvent.change(select, { target: { value: 'qwen2.5:3b' } });
    expect(JSON.parse(screen.getByTestId('settings').textContent!).assistant.enabled).toBe(false);
    fireEvent.click(screen.getByRole('button', { name: 'Use selected model' }));
    expect(JSON.parse(screen.getByTestId('settings').textContent!).assistant).toMatchObject({ enabled: true, model: 'qwen2.5:3b' });
    fireEvent.click(screen.getByRole('tab', { name: 'AI models' }));
    expect(screen.getByLabelText('Model ID').tagName).toBe('SELECT');
    expect((screen.getByLabelText('Model ID') as HTMLSelectElement).value).toBe('qwen2.5:3b');
});
it('shows a discovery failure and still allows an explicit custom model', async () => { vi.mocked(discoverModels).mockRejectedValue(new Error('Endpoint returned HTTP 403. Check access.')); render(<Harness />); fireEvent.click(screen.getByRole('tab', { name: 'Endpoints' })); fireEvent.click(screen.getByRole('button', { name: 'Discover models' })); await waitFor(() => expect(screen.getByText(/Connection failed.*HTTP 403/)).toBeTruthy()); fireEvent.click(screen.getByRole('tab', { name: 'AI models' })); fireEvent.change(screen.getByLabelText('Custom model ID'), { target: { value: 'manual-model' } }); fireEvent.click(screen.getByRole('button', { name: 'Use selected model' })); expect(JSON.parse(screen.getByTestId('settings').textContent!).assistant).toMatchObject({ enabled: true, model: 'manual-model' }); });

it('normalizes a pasted OpenRouter website URL before model discovery', async () => {
    vi.mocked(discoverModels).mockResolvedValue(['openai/gpt-4o']);
    render(<Harness />);
    fireEvent.click(screen.getByRole('tab', { name: 'Endpoints' }));
    fireEvent.click(screen.getByRole('button', { name: 'OpenRouter' }));
    fireEvent.change(screen.getByLabelText('Endpoint address'), { target: { value: 'https://openrouter.ai' } });
    fireEvent.click(screen.getByRole('button', { name: 'Save endpoint' }));
    await waitFor(() => expect(discoverModels).toHaveBeenCalledWith(expect.objectContaining({ url: 'https://openrouter.ai/api/v1', kind: 'openai' }), expect.any(Number)));
    expect(screen.getByText('Connected · 1 model discovered')).toBeTruthy();
});

it('labels a provider 429 as a rate limit rather than a connection failure', async () => {
    vi.mocked(discoverModels).mockRejectedValue(new Error('Provider rate limit reached (HTTP 429). Wait and retry.'));
    render(<Harness />);
    fireEvent.click(screen.getByRole('tab', { name: 'Endpoints' }));
    fireEvent.click(screen.getByRole('button', { name: 'Discover models' }));
    await waitFor(() => expect(screen.getByText(/Rate limited.*HTTP 429/)).toBeTruthy());
    expect(screen.queryByText(/Connection failed/)).toBeNull();
});
