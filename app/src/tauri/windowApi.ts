// The real `WindowApi`, backed by the Tauri window — `window-and-titlebar`.
//
// `src/shell/windowApi.ts` declares the interface and ships
// `createFakeWindowApi`, which is what jsdom tests and a browser dev session
// use. This is the other implementation: the one that moves an actual window.
//
// It lives outside `src/shell/` on purpose. The shell must not import Tauri:
// the App has to keep running in a plain browser against the dev bridge, and a
// top-level `@tauri-apps/api` import in a shell module would break every jsdom
// test and the browser session with it.
//
// Almost everything here is a core Tauri command rather than something custom
// in `src-tauri`. Re-wrapping each one in Rust would be a second
// implementation to keep correct, with its permission surface duplicated
// beside it; `src-tauri/capabilities/default.json` is what grants these.

import { getCurrentWindow } from "@tauri-apps/api/window";
import { invoke } from "@tauri-apps/api/core";
import type {
  ResizeEdge,
  WindowApi,
  WindowPosition,
  WindowSize,
} from "../shell/windowApi";

/**
 * True only inside a Tauri webview.
 *
 * Checked rather than assumed, because the same bundle is served to a browser
 * by `vite`. Calling the window API there throws, and the title bar would be
 * dead with no explanation — so the App falls back to the fake and the window
 * buttons visibly do nothing, which is the honest outcome for a browser tab.
 */
export function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export function createTauriWindowApi(): WindowApi {
  const w = getCurrentWindow();
  return {
    async minimize() {
      await w.minimize();
    },
    async toggleMaximize() {
      // Tauri's own toggle, so the window manager stays the source of truth.
      // A maximised flag kept in the App drifts the moment a tiling WM or a
      // keyboard shortcut changes the window, and then the button does the
      // opposite of what the window needs.
      await w.toggleMaximize();
    },
    async isMaximized() {
      return w.isMaximized();
    },
    async close({ closeToTray }) {
      // The one genuinely custom command. Quitting needs the app handle, and
      // hiding needs a tray to come back from — `src-tauri` owns both, and
      // the App owns the branch because the App reads `ui.close_to_tray`.
      await invoke("window_close", { closeToTray });
    },
    async startResizeDragging(edge: ResizeEdge) {
      // Behaviour 4: a frameless window has no system resize edges, so the
      // title bar draws eight hit areas and hands the direction back. The
      // edge names in `ResizeEdge` are exactly Tauri's own.
      await w.startResizeDragging(edge);
    },
    async setSize(s: WindowSize) {
      const { LogicalSize } = await import("@tauri-apps/api/dpi");
      await w.setSize(new LogicalSize(s.width, s.height));
    },
    async setPosition(p: WindowPosition) {
      const { LogicalPosition } = await import("@tauri-apps/api/dpi");
      await w.setPosition(new LogicalPosition(p.x, p.y));
    },
  };
}

/**
 * Behaviour 2: the title bar is the drag region.
 *
 * Separate from `WindowApi` because the fake has nothing to fake here — a
 * browser cannot start a window drag at all, and a no-op is the correct
 * browser behaviour rather than a gap.
 */
export async function startWindowDrag(): Promise<void> {
  if (!isTauri()) return;
  await getCurrentWindow().startDragging();
}
