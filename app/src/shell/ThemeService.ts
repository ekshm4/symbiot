// The `ThemeService` — `01-frontend/01-ui-shell/status-bar`, behaviour 6:
// "Theme toggle cycles dark → light → system; Pro toggle switches
// `ui.view_mode`."
//
// It writes `data-theme` and `data-motion` on the document root, which is where
// `ui/tokens.css` reads them: the light palette lives under
// `:root[data-theme="light"]` and both reduce-motion switches under
// `:root[data-motion="off"]` and the OS media query. Nothing else in the App
// touches those attributes, so there is exactly one way the theme can change.

import { SETTING, settingOr, type SettingsStore } from "./settings";

export type ThemePref = "dark" | "light" | "system";
export type ResolvedTheme = "dark" | "light";
export type ViewMode = "simple" | "pro";

/** The cycle order behaviour 6 names. */
export const THEME_CYCLE: readonly ThemePref[] = ["dark", "light", "system"];

export interface ThemeService {
  /** What the user chose, which may be "system". */
  theme(): ThemePref;
  setTheme(next: ThemePref): void;
  /** Advance one step through dark → light → system → dark. */
  cycleTheme(): ThemePref;
  /** What is actually on screen; "system" resolves through the OS preference. */
  resolved(): ResolvedTheme;
  viewMode(): ViewMode;
  setViewMode(next: ViewMode): void;
  toggleViewMode(): ViewMode;
  motion(): boolean;
  setMotion(on: boolean): void;
  onChange(cb: () => void): () => void;
}

export interface ThemeServiceOptions {
  settings: SettingsStore;
  /** The element carrying the attributes; the document root in the App. */
  root: { setAttribute(name: string, value: string): void };
  /**
   * The OS preference, injected. jsdom has no `matchMedia`, and a service that
   * reached for it directly could not be tested at all — which is how a theme
   * bug reaches a user.
   */
  prefersDark?: () => boolean;
}

function osPrefersDark(): boolean {
  const mm = (globalThis as { matchMedia?: (q: string) => { matches: boolean } }).matchMedia;
  // With no matchMedia, dark is the documented default (config-schema.md §2).
  return mm ? mm("(prefers-color-scheme: dark)").matches : true;
}

export function createThemeService({
  settings, root, prefersDark = osPrefersDark,
}: ThemeServiceOptions): ThemeService {
  const listeners = new Set<() => void>();

  const read = () => settingOr<ThemePref>(settings, SETTING.theme);
  const resolve = (pref: ThemePref): ResolvedTheme =>
    pref === "system" ? (prefersDark() ? "dark" : "light") : pref;

  const apply = () => {
    root.setAttribute("data-theme", resolve(read()));
    root.setAttribute(
      "data-motion",
      settingOr<boolean>(settings, SETTING.motion) ? "on" : "off",
    );
    for (const cb of listeners) cb();
  };

  // Apply on construction, so the App never paints one theme and then the other.
  apply();

  const service: ThemeService = {
    theme: read,
    resolved: () => resolve(read()),

    setTheme(next) {
      settings.set(SETTING.theme, next);
      apply();
    },

    cycleTheme() {
      const at = THEME_CYCLE.indexOf(read());
      // An unrecognised stored value (a hand-edited app.toml) starts the cycle
      // rather than wedging it: indexOf returns -1 and -1 + 1 is 0.
      const next = THEME_CYCLE[(at + 1) % THEME_CYCLE.length]!;
      service.setTheme(next);
      return next;
    },

    viewMode: () => settingOr<ViewMode>(settings, SETTING.viewMode),

    setViewMode(next) {
      settings.set(SETTING.viewMode, next);
      for (const cb of listeners) cb();
    },

    toggleViewMode() {
      const next: ViewMode = service.viewMode() === "pro" ? "simple" : "pro";
      service.setViewMode(next);
      return next;
    },

    motion: () => settingOr<boolean>(settings, SETTING.motion),

    setMotion(on) {
      settings.set(SETTING.motion, on);
      apply();
    },

    onChange(cb) {
      listeners.add(cb);
      return () => listeners.delete(cb);
    },
  };

  return service;
}
