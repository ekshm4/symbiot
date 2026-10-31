import { beforeEach, expect, it, vi } from 'vitest';
const native = vi.hoisted(() => ({ isTauri: true, granted: false, response: 'granted' as string, send: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ isTauri: () => native.isTauri }));
vi.mock('@tauri-apps/plugin-notification', () => ({
  isPermissionGranted: vi.fn(async () => native.granted),
  requestPermission: vi.fn(async () => native.response),
  sendNotification: native.send,
}));
import { isPermissionGranted, requestPermission } from '@tauri-apps/plugin-notification';
import { hasDesktopNoticePermission, requestDesktopNoticePermission, sendGenericDesktopNotice } from './desktopNotifications';
beforeEach(() => { native.isTauri = true; native.granted = false; native.response = 'granted'; native.send.mockReset(); vi.mocked(isPermissionGranted).mockClear(); vi.mocked(requestPermission).mockClear(); });
it('checks current native permission state', async () => {
  expect(await hasDesktopNoticePermission()).toBe(false);
  native.granted = true;
  expect(await hasDesktopNoticePermission()).toBe(true);
});
it('requests the Tauri native permission only when it is not already granted', async () => {
  expect(await requestDesktopNoticePermission()).toBe(true);
  expect(requestPermission).toHaveBeenCalledOnce();
  native.granted = true;
  expect(await requestDesktopNoticePermission()).toBe(true);
  expect(requestPermission).toHaveBeenCalledOnce();
});
it('keeps the preference off when the native permission is denied', async () => {
  native.response = 'denied';
  expect(await requestDesktopNoticePermission()).toBe(false);
});
it('sends one generic native notice only when permission is granted', async () => {
  native.granted = true;
  expect(await sendGenericDesktopNotice()).toBe(true);
  expect(native.send).toHaveBeenCalledWith({ title: 'Symbiot', body: 'A Symbiot alert needs attention.' });
  native.granted = false;
  expect(await sendGenericDesktopNotice()).toBe(false);
  expect(native.send).toHaveBeenCalledOnce();
});
it('names the computer when a background alert needs attention',async()=>{
  native.granted=true;
  expect(await sendGenericDesktopNotice('Office PC')).toBe(true);
  expect(native.send).toHaveBeenCalledWith({title:'Symbiot',body:'An alert on Office PC needs attention.'});
});
