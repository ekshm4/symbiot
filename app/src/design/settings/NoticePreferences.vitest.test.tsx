import { render, screen, fireEvent } from '@testing-library/react';
import { beforeEach, expect, it, vi } from 'vitest';
import NoticePreferences from './NoticePreferences';
const permission = vi.hoisted(() => ({ request: vi.fn(), granted: vi.fn() }));
vi.mock('../desktopNotifications', () => ({ requestDesktopNoticePermission: permission.request, hasDesktopNoticePermission: permission.granted }));
beforeEach(() => { localStorage.clear(); permission.request.mockReset().mockResolvedValue(false); permission.granted.mockReset().mockResolvedValue(true); });
it('starts with notices off and builds a digest from retained alerts only', () => {
  const snapshot: any = { alerts: { state: 'ready', value: [{ alert: { created: new Date().toISOString(), status: 'open', severity: 'act_now' } }, { alert: { created: new Date().toISOString(), status: 'resolved', severity: 'watch' } }] } };
  render(<NoticePreferences snapshot={snapshot} />);
  expect(localStorage.getItem('symbiot.desktop-notices-enabled')).toBeNull();
  fireEvent.click(screen.getByRole('button', { name: 'Build 24-hour digest' }));
  expect(screen.getByText(/2 retained alerts · 1 still open · 1 need attention/)).toBeTruthy();
});
it('keeps notices off when the desktop permission is unavailable or denied', async () => {
  render(<NoticePreferences snapshot={{ alerts: { state: 'unavailable', value: [] } } as any} />);
  fireEvent.click(screen.getByRole('button', { name: 'Enable desktop notices' }));
  expect(await screen.findByText(/Permission is unavailable or was not granted/)).toBeTruthy();
  expect(permission.request).toHaveBeenCalledOnce();
  expect(localStorage.getItem('symbiot.desktop-notices-enabled')).toBeNull();
});
it('enables notices only after native permission is granted', async () => {
  permission.request.mockResolvedValue(true);
  render(<NoticePreferences snapshot={{ alerts: { state: 'unavailable', value: [] } } as any} />);
  fireEvent.click(screen.getByRole('button', { name: 'Enable desktop notices' }));
  expect(await screen.findByText(/Notices enabled for new alerts/)).toBeTruthy();
  expect(localStorage.getItem('symbiot.desktop-notices-enabled')).toBe('true');
});

it('turns notices off when operating-system permission has been revoked', async () => {
  localStorage.setItem('symbiot.desktop-notices-enabled', 'true');
  permission.granted.mockResolvedValue(false);
  render(<NoticePreferences snapshot={{ alerts: { state: 'unavailable', value: [] } } as any} />);
  expect(await screen.findByText(/System notification permission was revoked/)).toBeTruthy();
  expect(localStorage.getItem('symbiot.desktop-notices-enabled')).toBe('false');
  expect(screen.getByRole('button', { name: 'Enable desktop notices' })).toBeTruthy();
});

it('fails closed when the operating-system permission check fails', async () => {
  localStorage.setItem('symbiot.desktop-notices-enabled', 'true');
  permission.granted.mockRejectedValue(new Error('plugin unavailable'));
  render(<NoticePreferences snapshot={{ alerts: { state: 'unavailable', value: [] } } as any} />);
  expect(await screen.findByText(/permission could not be checked. Notices are off/)).toBeTruthy();
  expect(localStorage.getItem('symbiot.desktop-notices-enabled')).toBe('false');
  expect(screen.getByRole('button', { name: 'Enable desktop notices' })).toBeTruthy();
});
