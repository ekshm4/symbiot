// The window operations the title bar needs — `window-and-titlebar`.
//
// Behind an interface for two reasons. The real implementation is Tauri's
// window API, which does not exist in a browser or a jsdom test; and behaviour
// 5 (close to tray or quit) is a branch that has to be TESTABLE, because
// getting it wrong either strands the App invisibly or kills it when the user
// wanted it hidden.

import { SETTING, settingOr, type SettingsStore } from "./settings";

export interface WindowSize { width: number; height: number }
export interface WindowPosition { x: number; y: number }

export type ResizeEdge =
  | "North" | "South" | "East" | "West"
  | "NorthEast" | "NorthWest" | "SouthEast" | "SouthWest";

export interface WindowApi {
  minimize(): Promise<void>;
  toggleMaximize(): Promise<void>;
  isMaximized(): Promise<boolean>;
  /** Behaviour 5: hide to tray if ui.close_to_tray, else quit. */
  close(opts: { closeToTray: boolean }): Promise<void>;
  /** Behaviour 4: frameless Linux windows have no system resize edges. */
  startResizeDragging(edge: ResizeEdge): Promise<void>;
  setSize(s: WindowSize): Promise<void>;
  setPosition(p: WindowPosition): Promise<void>;
}

/** Defaults and bounds from behaviour 1. */
export const WINDOW_DEFAULTS = {
  width: 1280, height: 800, minWidth: 960, minHeight: 600,
} as const;

/** Clamp a restored size to the minimum behaviour 1 states. */
export function clampSize(s: WindowSize): WindowSize {
  return {
    width: Math.max(s.width, WINDOW_DEFAULTS.minWidth),
    height: Math.max(s.height, WINDOW_DEFAULTS.minHeight),
  };
}

export interface SavedWindowState {
  size?: WindowSize;
  position?: WindowPosition;
}

/**
 * Behaviour 1: start at the last saved size and position, default 1280x800,
 * never below 960x600. A saved size smaller than the minimum is clamped rather
 * than honoured — restoring a window too small to use is worse than ignoring
 * what was saved.
 */
export function restoreWindowState(saved: SavedWindowState | null): {
  size: WindowSize;
  position: WindowPosition | null;
} {
  const size = saved?.size
    ? clampSize(saved.size)
    : { width: WINDOW_DEFAULTS.width, height: WINDOW_DEFAULTS.height };
  return { size, position: saved?.position ?? null };
}

/**
 * Behaviour 5: "Closing the window hides the App to the system tray if
 * `ui.close_to_tray` is true, else quits; the Agent is unaffected either way."
 *
 * The default is TRUE (`window-and-titlebar`'s Settings table), and a missing
 * key resolves to it rather than to false: a fresh install that quits on close
 * also stops showing alerts, and a user who never opened settings never asked
 * for that.
 */
export function closeToTrayFromSettings(settings: SettingsStore): boolean {
  return settingOr<boolean>(settings, SETTING.closeToTray);
}

/**
 * The whole close path, in one place. It touches the WINDOW only — there is no
 * Agent handle here to reach for, which is how "the Agent is unaffected either
 * way" is kept true rather than remembered. `symbiotd` is a service with its
 * own lifetime; closing a window must never stop capture.
 */
export async function closeWindow(
  api: WindowApi, settings: SettingsStore,
): Promise<void> {
  await api.close({ closeToTray: closeToTrayFromSettings(settings) });
}

/** A no-op implementation that records calls, for tests and browser dev. */
export function createFakeWindowApi(initial: { maximized?: boolean } = {}) {
  const calls: string[] = [];
  let maximized = initial.maximized ?? false;
  const api: WindowApi & { calls: string[]; maximized: () => boolean } = {
    calls,
    maximized: () => maximized,
    async minimize() { calls.push("minimize"); },
    async toggleMaximize() { maximized = !maximized; calls.push("toggleMaximize"); },
    async isMaximized() { return maximized; },
    async close({ closeToTray }) {
      calls.push(closeToTray ? "hide-to-tray" : "quit");
    },
    async startResizeDragging(edge) { calls.push(`resize:${edge}`); },
    async setSize(s) { calls.push(`setSize:${s.width}x${s.height}`); },
    async setPosition(p) { calls.push(`setPosition:${p.x},${p.y}`); },
  };
  return api;
}
