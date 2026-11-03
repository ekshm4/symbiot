import { isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

export const isWindowsDesktop=()=>isTauri()&&/^Win/i.test(navigator.platform);
export const hasNativeTerminal=()=>isTauri()&&!isWindowsDesktop();

export async function windowControl(action: string): Promise<boolean> {
  if (!isTauri()) return false;
  const window = getCurrentWindow();
  if (action === 'Minimize') await window.minimize();
  else if (action === 'Maximize') await window.toggleMaximize();
  else if (action === 'Close') await window.close();
  return true;
}

export async function startWindowDrag(event: React.PointerEvent): Promise<void> {
  if (event.button !== 0 || !isTauri()) return;
  if ((event.target as HTMLElement).closest('button,input,a,[data-pop]')) return;
  await getCurrentWindow().startDragging();
}
