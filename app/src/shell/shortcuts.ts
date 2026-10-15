// Keyboard navigation — `01-frontend/01-ui-shell/navigation-and-tabs`,
// behaviour 2 (`Ctrl+1…9`, `Ctrl+Tab`, `Ctrl+Shift+Tab`) and the `Alt+←/→` half
// of behaviour 5.
//
// Both hooks bind on `window` rather than on the tab strip, because the section
// acceptance criteria require keyboard-only use of every flow: the shortcuts
// have to work while focus is inside a view, which is where it is almost all
// the time.

import { useEffect } from "react";
import type { Navigator } from "./Navigator";

/** The pure part of behaviour 2, so the index arithmetic is testable alone. */
export function nextTabIndex(
  current: number, count: number, direction: 1 | -1,
): number {
  if (count === 0) return -1;
  // Wraps, because "cycle" is what behaviour 2 says. Stopping at the ends
  // would make Ctrl+Tab feel broken on the last tab.
  return (current + direction + count) % count;
}

export interface TabShortcutOptions {
  /** Tab ids in the order they are shown. */
  ids: readonly string[];
  activeId: string;
  onSelect: (id: string) => void;
  /** False while a modal or the palette owns the keyboard. */
  enabled?: boolean;
  target?: Pick<Window, "addEventListener" | "removeEventListener">;
}

export function useTabShortcuts({
  ids, activeId, onSelect, enabled = true, target,
}: TabShortcutOptions): void {
  useEffect(() => {
    if (!enabled) return;
    const host = target ?? window;

    const onKeyDown = (e: Event) => {
      const ev = e as KeyboardEvent;
      if (!ev.ctrlKey || ev.altKey || ev.metaKey) return;

      if (ev.key === "Tab") {
        const at = ids.indexOf(activeId);
        const to = nextTabIndex(at < 0 ? 0 : at, ids.length, ev.shiftKey ? -1 : 1);
        if (to < 0) return;
        ev.preventDefault();
        onSelect(ids[to]!);
        return;
      }

      if (ev.shiftKey) return;
      if (!/^[1-9]$/.test(ev.key)) return;
      const wanted = Number(ev.key) - 1;
      // Ctrl+5 with three tabs does NOTHING. Clamping to the last tab would
      // move the user somewhere they did not ask for.
      if (wanted >= ids.length) return;
      ev.preventDefault();
      onSelect(ids[wanted]!);
    };

    host.addEventListener("keydown", onKeyDown);
    return () => host.removeEventListener("keydown", onKeyDown);
  }, [ids, activeId, onSelect, enabled, target]);
}

export interface NavigatorShortcutOptions {
  nav: Navigator;
  enabled?: boolean;
  target?: Pick<Window, "addEventListener" | "removeEventListener">;
}

export function useNavigatorShortcuts({
  nav, enabled = true, target,
}: NavigatorShortcutOptions): void {
  useEffect(() => {
    if (!enabled) return;
    const host = target ?? window;

    const onKeyDown = (e: Event) => {
      const ev = e as KeyboardEvent;
      if (!ev.altKey || ev.ctrlKey || ev.metaKey) return;
      if (ev.key === "ArrowLeft") {
        ev.preventDefault();
        nav.back();
      } else if (ev.key === "ArrowRight") {
        ev.preventDefault();
        nav.forward();
      }
    };

    host.addEventListener("keydown", onKeyDown);
    return () => host.removeEventListener("keydown", onKeyDown);
  }, [nav, enabled, target]);
}

/**
 * Ctrl/⌘+, — the settings shortcut every desktop app has.
 *
 * Separate from `useNavigatorShortcuts` because it is not navigation history:
 * it is one key opening one screen, and folding it in would make a hook named
 * for the Navigator do something else as well.
 */
export function useSettingsShortcut(
  open: () => void,
  { enabled = true, target }: { enabled?: boolean; target?: NavigatorShortcutOptions["target"] } = {},
): void {
  useEffect(() => {
    if (!enabled) return;
    const host = target ?? window;
    const onKeyDown = (e: Event) => {
      const ev = e as KeyboardEvent;
      if (ev.key !== "," || !(ev.ctrlKey || ev.metaKey) || ev.altKey) return;
      ev.preventDefault();
      open();
    };
    host.addEventListener("keydown", onKeyDown);
    return () => host.removeEventListener("keydown", onKeyDown);
  }, [open, enabled, target]);
}

/**
 * Ctrl/⌘+K — open the command palette, which every app with a search box has.
 *
 * Here rather than inside `JumpMenu` because the palette's open state belongs
 * to the shell: the top bar's search box opens the same panel, and two owners
 * of one piece of state is how they come to disagree.
 */
export function useCommandPaletteShortcut(
  open: () => void,
  { enabled = true, target }: { enabled?: boolean; target?: NavigatorShortcutOptions["target"] } = {},
): void {
  useEffect(() => {
    if (!enabled) return;
    const host = target ?? window;
    const onKeyDown = (e: Event) => {
      const ev = e as KeyboardEvent;
      if (ev.key !== "k" && ev.key !== "K") return;
      if (!(ev.ctrlKey || ev.metaKey) || ev.altKey) return;
      ev.preventDefault();
      open();
    };
    host.addEventListener("keydown", onKeyDown);
    return () => host.removeEventListener("keydown", onKeyDown);
  }, [open, enabled, target]);
}
