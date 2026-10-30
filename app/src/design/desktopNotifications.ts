import { isTauri } from '@tauri-apps/api/core';

export async function hasDesktopNoticePermission(): Promise<boolean> {
  if (isTauri()) {
    const native = await import('@tauri-apps/plugin-notification');
    return native.isPermissionGranted();
  }
  return typeof window.Notification === 'function' && window.Notification.permission === 'granted';
}

export async function requestDesktopNoticePermission(): Promise<boolean> {
  if (isTauri()) {
    const native = await import('@tauri-apps/plugin-notification');
    if (await native.isPermissionGranted()) return true;
    return (await native.requestPermission()) === 'granted';
  }
  if (typeof window.Notification !== 'function') return false;
  const permission = window.Notification.permission === 'default'
    ? await window.Notification.requestPermission()
    : window.Notification.permission;
  return permission === 'granted';
}

export async function sendGenericDesktopNotice(): Promise<boolean> {
  if (isTauri()) {
    const native = await import('@tauri-apps/plugin-notification');
    if (!(await native.isPermissionGranted())) return false;
    native.sendNotification({ title: 'Symbiot', body: 'A Symbiot alert needs attention.' });
    return true;
  }
  if (typeof window.Notification !== 'function' || window.Notification.permission !== 'granted') return false;
  new window.Notification('Symbiot', { body: 'A Symbiot alert needs attention.' });
  return true;
}
